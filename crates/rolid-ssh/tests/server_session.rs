//! The server session of a connection (ADR 0024): right after a connection is
//! made, one exec channel learns the PID of the process of sshd that serves it
//! and that process's start time. After a reconnection the new connection
//! ends that session, so late requests of the given-up one are refused.
//!
//! The servers here run on this computer, so what the program learned can be
//! compared with `/proc` and `ss`.

mod common;
mod sshd;

use std::time::{Duration, Instant};

use rolid_ssh::{ConnectParams, ServerSession, SessionInfo, SshConnection};

/// How long the tests wait for the session to be learned.
const LEARN: Duration = Duration::from_secs(10);

/// The start time of `pid` as `/proc/<pid>/stat` field 22 gives it.
fn start_of(pid: u32) -> Option<String> {
    let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let rest = &s[s.rfind(')')? + 2..];
    rest.split(' ').nth(19).map(str::to_string)
}

fn boot_id() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap().trim().to_string()
}

/// The PIDs of the processes holding the server's side of its connections.
fn serving(port: u16) -> Vec<u32> {
    let out = std::process::Command::new("ss")
        .args(["-tnpH", "state", "established", &format!("sport = :{port}")])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    out.split("pid=").skip(1).filter_map(|t| t.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).collect()
}

fn known(info: SessionInfo) -> ServerSession {
    match info {
        SessionInfo::Known(s) => s,
        other => panic!("the server session is not known: {other:?}"),
    }
}

fn unknown(info: SessionInfo) -> String {
    match info {
        SessionInfo::Unknown(why) => why,
        other => panic!("the server session should be unknown: {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "tests first (0.9.3): the server session is learned at the connection (ADR 0024)"]
async fn the_session_of_a_connection_is_learned() {
    let Some(srv) = sshd::Sshd::start("sess-known") else { return };
    let conn = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let s = known(conn.server_session_within(LEARN).await);
    assert_eq!(start_of(s.pid).as_deref(), Some(s.start.as_str()), "the start time of {}", s.pid);
    assert_eq!(s.boot.as_deref(), Some(boot_id().as_str()));
    let cmd = std::fs::read_to_string(format!("/proc/{}/cmdline", s.pid)).unwrap_or_default();
    assert!(cmd.contains("sshd"), "pid {} is not sshd: {cmd:?}", s.pid);
    assert!(serving(srv.port).contains(&s.pid), "pid {} holds no socket of the server: {:?}", s.pid, serving(srv.port));
    // The exec of the check is gone; the connection works.
    assert!(conn.answers_within(Duration::from_secs(5)).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "tests first (0.9.3): the server session is learned at the connection (ADR 0024)"]
async fn two_connections_have_two_sessions() {
    let Some(srv) = sshd::Sshd::start("sess-two") else { return };
    let a = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let b = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let (sa, sb) = (known(a.server_session_within(LEARN).await), known(b.server_session_within(LEARN).await));
    assert_ne!(sa.pid, sb.pid);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_server_without_a_shell_leaves_the_session_unknown() {
    let Some(srv) = sshd::Sshd::start_with("sess-sftponly", "ForceCommand internal-sftp") else { return };
    let conn = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let t = Instant::now();
    let why = unknown(conn.server_session_within(LEARN).await);
    assert!(t.elapsed() < Duration::from_secs(6), "{:?}", t.elapsed());
    assert!(!why.is_empty());
    // SFTP still works.
    let fs = conn.sftp().await.expect("sftp");
    use rolid_core::Vfs;
    fs.stat("/").await.expect("stat");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nonsense_output_leaves_the_session_unknown() {
    let Some(srv) = sshd::Sshd::start_with("sess-nonsense", "ForceCommand echo RSID1 pid=1 start=x; echo hello") else { return };
    let conn = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let why = unknown(conn.server_session_within(LEARN).await);
    assert!(!why.is_empty());
    assert!(conn.answers_within(Duration::from_secs(5)).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_refused_exec_leaves_the_session_unknown() {
    // The test server of `common` opens no session channels.
    let dir = common::tmpdir("sess-refused");
    let srv = common::start(common::ServerSpec::password_only("pw"), &dir).await;
    let kh = dir.join("known_hosts");
    let k = common::host_key().public_key().to_openssh().unwrap();
    std::fs::write(&kh, format!("[127.0.0.1]:{} {k}\n", srv.port)).unwrap();
    let p = ConnectParams {
        host: "127.0.0.1".into(),
        port: srv.port,
        user: "tester".into(),
        password: Some("pw".into()),
        known_hosts: Some(kh),
        skip_agent: true,
        skip_default_keys: true,
        ..Default::default()
    };
    let conn = SshConnection::connect(&p).await.expect("connect");
    let why = unknown(conn.server_session_within(LEARN).await);
    assert!(!why.is_empty());
    assert!(conn.answers_within(Duration::from_secs(5)).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_shell_that_hangs_does_not_slow_the_connection() {
    let Some(srv) = sshd::Sshd::start_with("sess-hang", "ForceCommand sleep 30") else { return };
    // The time of a first connection as the base.
    let t = Instant::now();
    let plain = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let base = t.elapsed();
    drop(plain);
    let t = Instant::now();
    let conn = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let took = t.elapsed();
    assert!(took < base + Duration::from_millis(500), "the connection took {took:?}, without the check {base:?}");
    assert!(matches!(conn.server_session(), SessionInfo::Pending | SessionInfo::Unknown(_)));
    let why = unknown(conn.server_session_within(Duration::from_secs(20)).await);
    assert!(!why.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "tests first (0.9.3): the server session is learned at the connection (ADR 0024)"]
async fn through_a_jump_host_the_session_is_the_targets() {
    let Some(jump) = sshd::Sshd::start("sess-jump") else { return };
    let Some(target) = sshd::Sshd::start("sess-target") else { return };
    let own = target.dir.join("both");
    let text = std::fs::read_to_string(&jump.known_hosts).unwrap() + &std::fs::read_to_string(&target.known_hosts).unwrap();
    std::fs::write(&own, text).unwrap();
    let mut j = jump.params(jump.port);
    j.known_hosts = Some(own.clone());
    let mut p = target.params(target.port);
    p.known_hosts = Some(own);
    p.via = Some(Box::new(j));
    let conn = SshConnection::connect(&p).await.expect("connect through the jump host");
    let s = known(conn.server_session_within(LEARN).await);
    assert!(serving(target.port).contains(&s.pid), "pid {} does not serve the target: {:?}", s.pid, serving(target.port));
    assert!(!serving(jump.port).contains(&s.pid));
}
