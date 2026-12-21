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

// Ending the session of a given-up connection through a new one.

use rolid_ssh::SessionEnd;

fn alive(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| s.rsplit(") ").next().is_some_and(|r| !r.starts_with('Z')))
}

fn children_of(pid: u32) -> Vec<u32> {
    let mut v = Vec::new();
    for t in std::fs::read_dir(format!("/proc/{pid}/task")).into_iter().flatten().flatten() {
        let c = std::fs::read_to_string(t.path().join("children")).unwrap_or_default();
        v.extend(c.split_whitespace().filter_map(|x| x.parse::<u32>().ok()));
    }
    v
}

/// The children of a session process that stay: the short `sh` that told which
/// session it is (`learn_command`, its script reads `boot_id`) is waited for.
/// When its answer arrives, that `sh` may still be ending, and be gone a
/// moment later (0.9.4: counted as a child of the session, it was no longer
/// there to be ended: "1 children ended, 2 were there"). While it ends it is
/// not a zombie yet, but its command line is already empty, so it cannot be
/// told by its command line alone: under load that was every seventh
/// connection. Nothing else starts a child here, so once it is gone the
/// children do not change.
async fn lasting_children_of(pid: u32) -> Vec<u32> {
    let t = Instant::now();
    loop {
        let kids = children_of(pid);
        let ending = |k: &u32| {
            let cmd = std::fs::read(format!("/proc/{k}/cmdline")).unwrap_or_default();
            !alive(*k) || cmd.is_empty() || String::from_utf8_lossy(&cmd).contains("boot_id")
        };
        if !kids.iter().any(ending) {
            return kids;
        }
        assert!(t.elapsed() < Duration::from_secs(10), "the sh that told the session does not end: {kids:?}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

async fn gone_soon(pid: u32) -> bool {
    let t = Instant::now();
    while alive(pid) && t.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    !alive(pid)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_old_session_and_its_children_are_ended() {
    let Some(srv) = sshd::Sshd::start("sess-end") else { return };
    let a = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let _sftp = a.sftp().await.expect("sftp");
    let sa = known(a.server_session_within(LEARN).await);
    let kids = lasting_children_of(sa.pid).await;
    assert!(!kids.is_empty(), "the SFTP channel has a process");
    let b = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    match b.end_session(&sa).await {
        SessionEnd::Ended { pid, children } => {
            assert_eq!(pid, sa.pid);
            assert!(children as usize >= kids.len(), "{children} children ended, {} were there", kids.len());
        }
        other => panic!("{other:?}"),
    }
    assert!(gone_soon(sa.pid).await, "the session process {} still runs", sa.pid);
    for k in kids {
        assert!(gone_soon(k).await, "the child {k} still runs");
    }
    assert!(b.answers_within(Duration::from_secs(5)).await, "the new connection works");
    let t = Instant::now();
    while !a.is_closed() && t.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(a.is_closed(), "the old connection was closed by the server");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn another_session_of_the_same_user_is_untouched() {
    let Some(srv) = sshd::Sshd::start("sess-other") else { return };
    let a = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let c = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let sa = known(a.server_session_within(LEARN).await);
    let sc = known(c.server_session_within(LEARN).await);
    let b = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    assert!(matches!(b.end_session(&sa).await, SessionEnd::Ended { .. }));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(alive(sc.pid));
    assert!(c.answers_within(Duration::from_secs(5)).await, "another session of the same user was ended");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pid_that_belongs_to_another_process_now_is_not_ended() {
    let Some(srv) = sshd::Sshd::start("sess-reused") else { return };
    let a = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let sa = known(a.server_session_within(LEARN).await);
    let b = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    // A process of the same user under the PID of the record: another start time.
    let mut other = std::process::Command::new("sleep").arg("30").spawn().unwrap();
    let reused = ServerSession { pid: other.id(), ..sa.clone() };
    assert!(matches!(b.end_session(&reused).await, SessionEnd::Unsure(_)));
    // The right process and start time, but of another boot of the server.
    let rebooted = ServerSession { boot: Some("00000000-0000-0000-0000-000000000000".into()), ..sa.clone() };
    assert!(matches!(b.end_session(&rebooted).await, SessionEnd::Unsure(_)));
    // A start time that is not a start time.
    let odd = ServerSession { start: "1;kill -9 1".into(), ..sa.clone() };
    assert!(matches!(b.end_session(&odd).await, SessionEnd::Unsure(_)));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(other.try_wait().unwrap().is_none(), "the other process was ended");
    assert!(alive(sa.pid) && a.answers_within(Duration::from_secs(5)).await, "the session was ended though nothing matched");
    let _ = other.kill();
    let _ = other.wait();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn without_a_shell_on_the_new_connection_nothing_is_ended() {
    let Some(srv) = sshd::Sshd::start("sess-old") else { return };
    let Some(sftp_only) = sshd::Sshd::start_with("sess-noshell", "ForceCommand internal-sftp") else { return };
    let a = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    let sa = known(a.server_session_within(LEARN).await);
    let b = SshConnection::connect(&sftp_only.params(sftp_only.port)).await.expect("connect");
    let t = Instant::now();
    assert!(matches!(b.end_session(&sa).await, SessionEnd::Unsure(_)));
    assert!(t.elapsed() < Duration::from_secs(12), "{:?}", t.elapsed());
    assert!(alive(sa.pid) && a.answers_within(Duration::from_secs(5)).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_link_ends_the_session_of_its_given_up_connection() {
    let Some(srv) = sshd::Sshd::start("sess-link") else { return };
    // The old connection goes over a line that dies: the server does not
    // learn that the connection was given up.
    let line = sshd::Proxy::start(srv.port).await;
    srv.add_known_port(line.port);
    let a = SshConnection::connect(&srv.params(line.port)).await.expect("connect");
    let sa = known(a.server_session_within(LEARN).await);
    let link = rolid_ssh::Link::new(a);
    line.frozen.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(link.mark_lost(link.generation(), rolid_core::vfs::raw_text("lost")));
    assert!(link.has_given_up());
    let b = SshConnection::connect(&srv.params(srv.port)).await.expect("connect");
    link.reconnected(b).await;
    assert!(link.state().is_up());
    assert!(matches!(link.last_session_end(), Some(SessionEnd::Ended { pid, .. }) if pid == sa.pid), "{:?}", link.last_session_end());
    assert!(!link.has_given_up());
    assert!(gone_soon(sa.pid).await);
    assert_eq!(link.unsafe_resumes(), 0);
    drop(line);
}
