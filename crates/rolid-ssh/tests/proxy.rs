//! SOCKS5 and HTTP CONNECT proxies (ADR 0013): small proxies here record
//! what they were asked for, so the tests see that the name goes to the
//! proxy (it is not resolved on this computer) and how the password goes.
mod common;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rolid_ssh::{ConnectParams, Proxy, ProxyCommand, ProxyKind, SshConnection, SshError};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const PW: &str = "pw";
/// Resolved only by the proxies of this test.
const NAME: &str = "srv.rolid-proxy.invalid";

#[derive(Default, Debug)]
struct Seen {
    /// Host and port asked for.
    target: Option<(String, u16)>,
    /// User and password given (SOCKS5 RFC 1929, or HTTP Basic decoded).
    auth: Option<(String, String)>,
}

/// A SOCKS5 proxy: every name goes to 127.0.0.1:`to`. `need` = the user and
/// password it wants; `refuse` = the reply code to give instead.
async fn socks5(to: u16, need: Option<(&'static str, &'static str)>, refuse: Option<u8>) -> (u16, Arc<Mutex<Seen>>) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let s2 = seen.clone();
    tokio::spawn(async move {
        while let Ok((mut c, _)) = l.accept().await {
            let seen = s2.clone();
            tokio::spawn(async move {
                let mut h = [0u8; 2];
                c.read_exact(&mut h).await.ok()?;
                let mut methods = vec![0u8; h[1] as usize];
                c.read_exact(&mut methods).await.ok()?;
                let want = if need.is_some() { 2 } else { 0 };
                if !methods.contains(&want) {
                    c.write_all(&[5, 0xff]).await.ok()?;
                    return None;
                }
                c.write_all(&[5, want]).await.ok()?;
                if let Some((u, p)) = need {
                    let mut v = [0u8; 2];
                    c.read_exact(&mut v).await.ok()?;
                    let mut user = vec![0u8; v[1] as usize];
                    c.read_exact(&mut user).await.ok()?;
                    let mut pl = [0u8; 1];
                    c.read_exact(&mut pl).await.ok()?;
                    let mut pass = vec![0u8; pl[0] as usize];
                    c.read_exact(&mut pass).await.ok()?;
                    let (user, pass) = (String::from_utf8(user).ok()?, String::from_utf8(pass).ok()?);
                    let ok = user == u && pass == p;
                    seen.lock().unwrap().auth = Some((user, pass));
                    c.write_all(&[1, if ok { 0 } else { 1 }]).await.ok()?;
                    if !ok {
                        return None;
                    }
                }
                let mut r = [0u8; 4];
                c.read_exact(&mut r).await.ok()?;
                let host = match r[3] {
                    3 => {
                        let mut n = [0u8; 1];
                        c.read_exact(&mut n).await.ok()?;
                        let mut name = vec![0u8; n[0] as usize];
                        c.read_exact(&mut name).await.ok()?;
                        String::from_utf8(name).ok()?
                    }
                    1 => {
                        let mut a = [0u8; 4];
                        c.read_exact(&mut a).await.ok()?;
                        std::net::Ipv4Addr::from(a).to_string()
                    }
                    _ => return None,
                };
                let mut p = [0u8; 2];
                c.read_exact(&mut p).await.ok()?;
                seen.lock().unwrap().target = Some((host, u16::from_be_bytes(p)));
                if let Some(code) = refuse {
                    c.write_all(&[5, code, 0, 1, 0, 0, 0, 0, 0, 0]).await.ok()?;
                    return None;
                }
                let mut up = TcpStream::connect(("127.0.0.1", to)).await.ok()?;
                // Bound address as a domain name, to test that form of the reply.
                c.write_all(&[5, 0, 0, 3, 9]).await.ok()?;
                c.write_all(b"localhost").await.ok()?;
                c.write_all(&[0, 0]).await.ok()?;
                tokio::io::copy_bidirectional(&mut c, &mut up).await.ok()?;
                Some(())
            });
        }
    });
    (port, seen)
}

/// An HTTP CONNECT proxy: every name goes to 127.0.0.1:`to`; with `need`
/// it wants Basic authentication and answers 407 without it.
async fn http(to: u16, need: Option<(&'static str, &'static str)>) -> (u16, Arc<Mutex<Seen>>) {
    http_with(to, need, 407).await
}

/// [`http`] answering a missing or wrong password with `refusal` (tinyproxy
/// sends 401 for a wrong one).
async fn http_with(to: u16, need: Option<(&'static str, &'static str)>, refusal: u16) -> (u16, Arc<Mutex<Seen>>) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let s2 = seen.clone();
    tokio::spawn(async move {
        while let Ok((mut c, _)) = l.accept().await {
            let seen = s2.clone();
            tokio::spawn(async move {
                let mut head = Vec::new();
                let mut b = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    c.read_exact(&mut b).await.ok()?;
                    head.push(b[0]);
                }
                let head = String::from_utf8(head).ok()?;
                let first = head.lines().next()?.to_string();
                let target = first.strip_prefix("CONNECT ")?.split(' ').next()?.to_string();
                let (h, p) = target.rsplit_once(':')?;
                seen.lock().unwrap().target = Some((h.to_string(), p.parse().ok()?));
                let auth = head.lines().find_map(|l| l.strip_prefix("Proxy-Authorization: Basic ")).map(|b| {
                    use base64ct::Encoding;
                    let d = String::from_utf8(base64ct::Base64::decode_vec(b.trim()).unwrap()).unwrap();
                    let (u, p) = d.split_once(':').unwrap();
                    (u.to_string(), p.to_string())
                });
                seen.lock().unwrap().auth = auth.clone();
                if let Some((u, p)) = need {
                    if auth != Some((u.to_string(), p.to_string())) {
                        c.write_all(format!("HTTP/1.1 {refusal} Not allowed\r\nProxy-Authenticate: Basic realm=\"x\"\r\nContent-Length: 0\r\n\r\n").as_bytes()).await.ok()?;
                        return None;
                    }
                }
                let mut up = TcpStream::connect(("127.0.0.1", to)).await.ok()?;
                c.write_all(b"HTTP/1.1 200 Connection established\r\nVia: test\r\n\r\n").await.ok()?;
                tokio::io::copy_bidirectional(&mut c, &mut up).await.ok()?;
                Some(())
            });
        }
    });
    (port, seen)
}

fn params(srv_port: u16, dir: &Path, proxy: Proxy) -> ConnectParams {
    let k = common::host_key().public_key().to_openssh().unwrap();
    let kh = dir.join("known_hosts");
    std::fs::write(&kh, format!("[{NAME}]:{srv_port} {k}\n")).unwrap();
    ConnectParams {
        host: NAME.into(),
        port: srv_port,
        user: "tester".into(),
        password: Some(PW.into()),
        known_hosts: Some(kh),
        skip_agent: true,
        skip_default_keys: true,
        proxy: Some(proxy),
        ..Default::default()
    }
}

fn proxy(kind: ProxyKind, port: u16, auth: Option<(&str, &str)>) -> Proxy {
    Proxy { kind, host: "127.0.0.1".into(), port, user: auth.map(|a| a.0.into()), password: auth.map(|a| a.1.into()) }
}

#[tokio::test]
async fn socks5_sends_the_name_to_the_proxy() {
    let dir = common::tmpdir("socks5");
    let srv = common::start(common::ServerSpec::password_only(PW), &dir).await;
    let (pp, seen) = socks5(srv.port, None, None).await;
    let c = SshConnection::connect(&params(srv.port, &dir, proxy(ProxyKind::Socks5, pp, None))).await.expect("through SOCKS5");
    assert!(c.answers_within(Duration::from_secs(5)).await);
    assert_eq!(seen.lock().unwrap().target, Some((NAME.to_string(), srv.port)));
}

#[tokio::test]
async fn socks5_with_a_password_and_a_wrong_one() {
    let dir = common::tmpdir("socks5-auth");
    let srv = common::start(common::ServerSpec::password_only(PW), &dir).await;
    let (pp, seen) = socks5(srv.port, Some(("alex", "s3cret")), None).await;
    SshConnection::connect(&params(srv.port, &dir, proxy(ProxyKind::Socks5, pp, Some(("alex", "s3cret"))))).await.expect("with the password");
    assert_eq!(seen.lock().unwrap().auth, Some(("alex".into(), "s3cret".into())));
    let r = SshConnection::connect(&params(srv.port, &dir, proxy(ProxyKind::Socks5, pp, Some(("alex", "wrong"))))).await.map(|_| ());
    assert!(matches!(r, Err(SshError::ProxyAuthFailed { .. })), "{r:?}");
    // No password while the proxy wants one: refused, said clearly.
    let r = SshConnection::connect(&params(srv.port, &dir, proxy(ProxyKind::Socks5, pp, None))).await.map(|_| ());
    assert!(matches!(r, Err(SshError::ProxyAuthFailed { .. })), "{r:?}");
}

#[tokio::test]
async fn a_socks5_refusal_says_why() {
    let dir = common::tmpdir("socks5-refuse");
    let (pp, _) = socks5(1, None, Some(5)).await;
    let e = SshConnection::connect(&params(22, &dir, proxy(ProxyKind::Socks5, pp, None))).await.map(|_| ()).unwrap_err().to_string();
    assert!(e.contains("refused"), "{e}");
}

#[tokio::test]
async fn http_connect_sends_the_name_and_basic_authentication() {
    let dir = common::tmpdir("http");
    let srv = common::start(common::ServerSpec::password_only(PW), &dir).await;
    let (pp, seen) = http(srv.port, None).await;
    SshConnection::connect(&params(srv.port, &dir, proxy(ProxyKind::HttpConnect, pp, None))).await.expect("through HTTP CONNECT");
    assert_eq!(seen.lock().unwrap().target, Some((NAME.to_string(), srv.port)));
    assert_eq!(seen.lock().unwrap().auth, None);
    let srv = common::start(common::ServerSpec::password_only(PW), &dir).await;
    let (pp, seen) = http(srv.port, Some(("alex", "p:ss"))).await;
    SshConnection::connect(&params(srv.port, &dir, proxy(ProxyKind::HttpConnect, pp, Some(("alex", "p:ss"))))).await.expect("with Basic");
    assert_eq!(seen.lock().unwrap().auth, Some(("alex".into(), "p:ss".into())));
    let r = SshConnection::connect(&params(srv.port, &dir, proxy(ProxyKind::HttpConnect, pp, None))).await.map(|_| ());
    assert!(matches!(r, Err(SshError::ProxyAuthFailed { .. })), "407: {r:?}");
}

#[tokio::test]
async fn a_401_for_a_wrong_password_is_a_refused_password_too() {
    let dir = common::tmpdir("http-401");
    let (pp, _) = http_with(1, Some(("alex", "right")), 401).await;
    let r = SshConnection::connect(&params(22, &dir, proxy(ProxyKind::HttpConnect, pp, Some(("alex", "wrong"))))).await.map(|_| ());
    assert!(matches!(r, Err(SshError::ProxyAuthFailed { .. })), "{r:?}");
}

#[tokio::test]
async fn a_proxy_excludes_a_proxy_command_and_a_jump_host() {
    let dir = common::tmpdir("proxy-excl");
    let mut p = params(22, &dir, proxy(ProxyKind::Socks5, 1, None));
    p.proxy_command = Some(ProxyCommand { command: "true".into(), approved: true });
    let e = SshConnection::connect(&p).await.map(|_| ()).unwrap_err().to_string();
    assert!(e.contains("proxy"), "{e}");
    let mut p = params(22, &dir, proxy(ProxyKind::Socks5, 1, None));
    p.via = Some(Box::new(params(22, &dir, proxy(ProxyKind::Socks5, 1, None))));
    let e = SshConnection::connect(&p).await.map(|_| ()).unwrap_err().to_string();
    assert!(e.contains("proxy"), "{e}");
}

#[path = "sshd/mod.rs"]
mod sshd;

/// The real thing: OpenSSH's `ssh -D` as the SOCKS5 proxy, to another
/// OpenSSH server by a name the proxy resolves (`localhost`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn through_ssh_d() {
    let (Some(a), Some(b)) = (sshd::Sshd::start("proxy-d"), sshd::Sshd::start("proxy-target")) else { return };
    let d_port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut ssh = match std::process::Command::new("ssh")
        .args(["-N", "-F", "/dev/null", "-o", "BatchMode=yes", "-o", "StrictHostKeyChecking=yes", "-o", "ExitOnForwardFailure=yes"])
        .arg("-o")
        .arg(format!("UserKnownHostsFile={}", a.known_hosts.display()))
        .arg("-D")
        .arg(format!("127.0.0.1:{d_port}"))
        .args(["-p", &a.port.to_string(), "-l", &a.user, "-i"])
        .arg(&a.client_key)
        .arg("127.0.0.1")
        .stdin(std::process::Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("SKIP: no ssh ({e})");
            return;
        }
    };
    let t = std::time::Instant::now();
    while TcpStream::connect(("127.0.0.1", d_port)).await.is_err() {
        assert!(t.elapsed() < Duration::from_secs(15), "ssh -D did not start");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let kh = b.dir.join("by_name");
    let text = std::fs::read_to_string(&b.known_hosts).unwrap().replace("[127.0.0.1]", "[localhost]");
    std::fs::write(&kh, text).unwrap();
    let mut p = b.params(b.port);
    p.host = "localhost".into();
    p.known_hosts = Some(kh);
    p.proxy = Some(proxy(ProxyKind::Socks5, d_port, None));
    let r = SshConnection::connect(&p).await;
    let answers = match &r {
        Ok(c) => c.answers_within(Duration::from_secs(5)).await,
        Err(_) => false,
    };
    // Ended through its own handle.
    let _ = ssh.kill();
    let _ = ssh.wait();
    r.expect("through ssh -D");
    assert!(answers, "the session through ssh -D answers");
}
