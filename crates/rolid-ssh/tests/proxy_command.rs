//! ProxyCommand (ADR 0012): the connection goes through a command run with
//! `sh -c`; it runs only when approved, and it ends with the connection.
mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use rolid_ssh::{ConnectParams, ProxyCommand, SshConnection, SshError};

const PW: &str = "pw";

/// A relay in one process: standard input and output to 127.0.0.1:PORT.
const RELAY: &str = r#"
import os, socket, sys, threading
s = socket.create_connection(("127.0.0.1", int(sys.argv[1])))
def up():
    while True:
        d = os.read(0, 65536)
        if not d:
            s.shutdown(socket.SHUT_WR)
            return
        s.sendall(d)
threading.Thread(target=up, daemon=True).start()
while True:
    d = s.recv(65536)
    if not d:
        break
    os.write(1, d)
"#;

fn have_python() -> bool {
    std::process::Command::new("python3").arg("-c").arg("pass").status().is_ok_and(|s| s.success())
}

fn params(port: u16, dir: &Path, command: Option<ProxyCommand>) -> ConnectParams {
    let k = common::host_key().public_key().to_openssh().unwrap();
    let kh = dir.join("known_hosts");
    // The key under the name the server is known by (the relay connects to 127.0.0.1).
    std::fs::write(&kh, format!("[127.0.0.1]:{port} {k}\n")).unwrap();
    ConnectParams {
        host: "127.0.0.1".into(),
        port,
        user: "tester".into(),
        password: Some(PW.into()),
        known_hosts: Some(kh),
        skip_agent: true,
        skip_default_keys: true,
        proxy_command: command,
        ..Default::default()
    }
}

/// `echo $$ > pid; exec python3 relay port`: the command's PID stays the relay's.
fn relay_command(dir: &Path, port: u16) -> String {
    let relay = dir.join("relay.py");
    std::fs::write(&relay, RELAY).unwrap();
    format!("echo $$ > '{}'; exec python3 '{}' {port}", dir.join("pid").display(), relay.display())
}

fn alive(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| !s.split(' ').nth(2).is_some_and(|st| st == "Z"))
}

#[tokio::test]
#[ignore = "tests first (0.9.2): ProxyCommand, ADR 0012"]
async fn an_approved_command_carries_the_connection_and_ends_with_it() {
    if !have_python() {
        eprintln!("SKIP: no python3");
        return;
    }
    let dir = common::tmpdir("proxy-ok");
    let srv = common::start(common::ServerSpec::password_only(PW), &dir).await;
    let cmd = relay_command(&dir, srv.port);
    let conn = SshConnection::connect(&params(srv.port, &dir, Some(ProxyCommand { command: cmd, approved: true }))).await.expect("connected through the command");
    let pid: u32 = std::fs::read_to_string(dir.join("pid")).unwrap().trim().parse().unwrap();
    assert!(alive(pid));
    assert!(conn.answers_within(Duration::from_secs(5)).await);
    drop(conn);
    let t = Instant::now();
    while alive(pid) && t.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(!alive(pid), "the command still runs {:?} after the connection ended", t.elapsed());
}

#[tokio::test]
#[ignore = "tests first (0.9.2): ProxyCommand, ADR 0012"]
async fn a_command_not_approved_is_not_run() {
    let dir = common::tmpdir("proxy-no");
    let marker = dir.join("ran");
    let cmd = format!("touch '{}'", marker.display());
    let r = SshConnection::connect(&params(1, &dir, Some(ProxyCommand { command: cmd.clone(), approved: false }))).await.map(|_| ());
    match r {
        Err(SshError::ProxyCommandNotApproved { command, .. }) => assert_eq!(command, cmd),
        r => panic!("{r:?}"),
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!marker.exists());
}

#[tokio::test]
#[ignore = "tests first (0.9.2): ProxyCommand, ADR 0012"]
async fn a_failing_command_says_what_it_wrote() {
    let dir = common::tmpdir("proxy-fail");
    let cmd = "echo 'proxy.example.com: no route' >&2; exit 3".to_string();
    let t = Instant::now();
    let r = SshConnection::connect(&params(1, &dir, Some(ProxyCommand { command: cmd, approved: true }))).await.map(|_| ());
    let e = r.unwrap_err().to_string();
    assert!(e.contains("no route"), "{e}");
    assert!(t.elapsed() < Duration::from_secs(5), "{:?}", t.elapsed());
}

#[tokio::test]
#[ignore = "tests first (0.9.2): ProxyCommand, ADR 0012"]
async fn a_command_and_a_jump_host_exclude_each_other() {
    let dir = common::tmpdir("proxy-jump");
    let marker = dir.join("ran");
    let mut p = params(1, &dir, Some(ProxyCommand { command: format!("touch '{}'", marker.display()), approved: true }));
    p.via = Some(Box::new(params(2, &dir, None)));
    assert!(SshConnection::connect(&p).await.is_err());
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!marker.exists());
}
