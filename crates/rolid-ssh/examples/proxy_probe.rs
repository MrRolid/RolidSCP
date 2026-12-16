//! Manual check of a connection through a SOCKS5 or HTTP CONNECT proxy
//! (ADR 0013), for the test with `ssh -D` and tinyproxy:
//!
//! `cargo run -p rolid-ssh --example proxy_probe -- socks5|http|none PROXY_HOST PROXY_PORT USER@HOST[:PORT] KEY KNOWN_HOSTS`
//!
//! The proxy's user and password come from `PROXY_USER` and `PROXY_PASSWORD`
//! (only for this test). Prints the server's host name (`hostname` run there)
//! and the number of entries of the home folder over SFTP.
//!
//! `PROBE_DEAD_FIRST_WAY=PORT` (0.9.3, ADR 0025): a saved server with two
//! ways, the first directly to PORT of the same name without the proxy (a
//! port nobody listens on), the second as above; the key is checked under
//! the server's name on both. Prints the way that was taken.

use std::sync::atomic::AtomicBool;

use rolid_core::Vfs;
use rolid_ssh::{ConnectParams, Proxy, ProxyKind, SshConnection};

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() != 7 {
        eprintln!("usage: proxy_probe socks5|http|none PROXY_HOST PROXY_PORT USER@HOST[:PORT] KEY KNOWN_HOSTS");
        std::process::exit(2);
    }
    let kind = if a[1] == "http" { ProxyKind::HttpConnect } else { ProxyKind::Socks5 };
    let (user, rest) = a[4].split_once('@').expect("USER@HOST");
    let (host, port) = rest.rsplit_once(':').map(|(h, p)| (h, p.parse().expect("port"))).unwrap_or((rest, 22));
    let mut p = ConnectParams {
        host: host.into(),
        port,
        user: user.into(),
        key_path: Some(a[5].clone().into()),
        known_hosts: Some(a[6].clone().into()),
        skip_agent: true,
        skip_default_keys: true,
        // "none": directly, to compare.
        proxy: (a[1] != "none").then(|| Proxy {
            kind,
            host: a[2].clone(),
            port: a[3].parse().expect("proxy port"),
            user: std::env::var("PROXY_USER").ok().filter(|u| !u.is_empty()),
            password: std::env::var("PROXY_PASSWORD").ok().filter(|p| !p.is_empty()),
        }),
        ..Default::default()
    };
    if let Some(dead) = std::env::var("PROBE_DEAD_FIRST_WAY").ok().and_then(|v| v.parse::<u16>().ok()) {
        p.host_key_alias = Some(rolid_ssh::hostkeys::host_port(&p.host, p.port));
        let second = p.clone();
        p = ConnectParams { port: dead, proxy: None, ways: vec![second], ..p };
    }
    let t = std::time::Instant::now();
    let conn = match SshConnection::connect(&p).await {
        Ok(c) => c,
        Err(e) => {
            println!("RESULT: FAILED {e}");
            std::process::exit(1);
        }
    };
    let mut name = Vec::new();
    let cancel = AtomicBool::new(false);
    let r = conn
        .exec_limited("hostname", &cancel, Some(std::time::Duration::from_secs(10)), &mut |b| {
            name.extend_from_slice(b);
            true
        })
        .await;
    let sftp = conn.sftp().await.expect("sftp");
    let home = sftp.home().await.expect("home");
    let n = sftp.list(&home).await.expect("list").len();
    println!(
        "RESULT: OK in {} ms by way {}, server says it is {:?} (exit {:?}), {n} entries in its home over SFTP",
        t.elapsed().as_millis(),
        conn.way() + 1,
        String::from_utf8_lossy(&name).trim(),
        r.ok().and_then(|x| x.0)
    );
}
