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
async fn a_command_and_a_jump_host_exclude_each_other() {
    let dir = common::tmpdir("proxy-jump");
    let marker = dir.join("ran");
    let mut p = params(1, &dir, Some(ProxyCommand { command: format!("touch '{}'", marker.display()), approved: true }));
    p.via = Some(Box::new(params(2, &dir, None)));
    assert!(SshConnection::connect(&p).await.is_err());
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!marker.exists());
}

// ADR 0024: a given-up connection ends its proxy command at once, through the
// command's own handle; what waits on it ends at once, not at the stall limit.

mod sshd;

/// A connection through a relay command to a real sshd; the relay is then
/// stopped (SIGSTOP, a dead line behind the command) with a `stat` waiting.
/// Returns the link, the waiting stat and the relay's PID.
async fn stuck_behind_a_command(
    name: &str,
) -> Option<(sshd::Sshd, std::sync::Arc<rolid_ssh::Link>, tokio::task::JoinHandle<bool>, u32)> {
    use rolid_core::Vfs;
    if !have_python() {
        eprintln!("SKIP: no python3");
        return None;
    }
    let srv = sshd::Sshd::start(name)?;
    let mut p = srv.params(srv.port);
    p.proxy_command = Some(ProxyCommand { command: relay_command(&srv.dir, srv.port), approved: true });
    let link = rolid_ssh::Link::new(SshConnection::connect(&p).await.expect("connected through the command"));
    let fs = std::sync::Arc::new(rolid_ssh::RemoteFs::new(link.clone()));
    fs.stat("/").await.expect("stat before the line goes dead");
    let pid: u32 = std::fs::read_to_string(srv.dir.join("pid")).unwrap().trim().parse().unwrap();
    assert!(std::process::Command::new("kill").args(["-STOP", &pid.to_string()]).status().unwrap().success());
    let f2 = fs.clone();
    let waiting = tokio::spawn(async move { f2.stat("/").await.is_err() });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!waiting.is_finished(), "the stat went through a stopped relay");
    Some((srv, link, waiting, pid))
}

/// A process that has nothing to do with the connection.
fn bystander() -> std::process::Child {
    std::process::Command::new("sleep").arg("30").spawn().unwrap()
}

async fn ends_at_once(waiting: tokio::task::JoinHandle<bool>, pid: u32, other: &mut std::process::Child) {
    let t = Instant::now();
    let failed = tokio::time::timeout(Duration::from_secs(1), waiting).await;
    assert!(matches!(failed, Ok(Ok(true))), "the waiting operation did not fail within 1 s: {failed:?}");
    while alive(pid) && t.elapsed() < Duration::from_secs(2) {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(!alive(pid), "the proxy command still runs {:?} after the connection was given up", t.elapsed());
    assert!(other.try_wait().unwrap().is_none(), "another process was ended");
    let _ = other.kill();
    let _ = other.wait();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "tests first (0.9.3): the proxy command is ended when the connection is given up (ADR 0024)"]
async fn a_lost_connection_ends_its_command_at_once() {
    let Some((_srv, link, waiting, pid)) = stuck_behind_a_command("pc-lost").await else { return };
    let mut other = bystander();
    assert!(link.mark_lost(link.generation(), rolid_core::vfs::raw_text("the line froze")));
    ends_at_once(waiting, pid, &mut other).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "tests first (0.9.3): the proxy command is ended when the connection is given up (ADR 0024)"]
async fn an_abandoned_connection_ends_its_command_at_once() {
    let Some((_srv, link, waiting, pid)) = stuck_behind_a_command("pc-abandon").await else { return };
    let mut other = bystander();
    let (_, conn) = link.current().unwrap();
    conn.abandon();
    ends_at_once(waiting, pid, &mut other).await;
}
