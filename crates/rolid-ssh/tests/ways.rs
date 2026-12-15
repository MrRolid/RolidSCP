//! Several ways to one saved server (ADR 0014, 0025): the ways are tried in
//! order, every way but the last for at most 3 s, and only a failure to
//! connect moves to the next. The server key is checked under the saved
//! server's name on every way (as HostKeyAlias); a different key on any way
//! refuses the connection and no other way is tried. A connection keeps the
//! way it went; the next connection starts again from the first.
//!
//! The ways here are real sshd servers behind relays on this computer; a way
//! that drops its packets is a listening socket with a full queue.

mod sshd;

use std::time::{Duration, Instant};

use rolid_ssh::{hostkeys, ConnectParams, Link, ProxyCommand, SessionEnd, SessionInfo, SshConnection, SshError, WAY_LIMIT};

/// A port whose packets are dropped (the listening queue is full).
struct BlackHole {
    port: u16,
    _held: Vec<tokio::net::TcpStream>,
    _listener: tokio::net::TcpListener,
}

async fn black_hole() -> BlackHole {
    let sock = tokio::net::TcpSocket::new_v4().unwrap();
    sock.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let listener = sock.listen(0).unwrap();
    let addr = listener.local_addr().unwrap();
    let mut held = Vec::new();
    for _ in 0..16 {
        match tokio::time::timeout(Duration::from_millis(300), tokio::net::TcpStream::connect(addr)).await {
            Ok(Ok(s)) => held.push(s),
            _ => return BlackHole { port: addr.port(), _held: held, _listener: listener },
        }
    }
    panic!("the queue of the listening socket never got full");
}

/// A port nobody listens on (refused at once).
fn refused() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().port()
}

/// A saved server whose first way is `first` (a port of 127.0.0.1), the key
/// known only under that name, and further ways to `others`.
fn with_ways(srv: &sshd::Sshd, first: u16, others: &[u16]) -> ConnectParams {
    let alias = hostkeys::host_port("127.0.0.1", first);
    let mut p = srv.params(first);
    p.host_key_alias = Some(alias.clone());
    p.ways = others
        .iter()
        .map(|port| ConnectParams { host_key_alias: Some(alias.clone()), ..srv.params(*port) })
        .collect();
    p
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_way_that_drops_its_packets_is_left_after_3_s() {
    let Some(srv) = sshd::Sshd::start("ways-drop") else { return };
    let hole = black_hole().await;
    let line = sshd::Proxy::start(srv.port).await;
    // The key is known under the first way's name only: the second way is
    // checked under it too.
    let p = with_ways(&srv, hole.port, &[line.port]);
    std::fs::write(&srv.known_hosts, std::fs::read_to_string(&srv.known_hosts).unwrap().replace(&format!("[127.0.0.1]:{}", srv.port), &format!("[127.0.0.1]:{}", hole.port))).unwrap();
    let t = Instant::now();
    let c = SshConnection::connect(&p).await.expect("the second way");
    let took = t.elapsed();
    assert!(took >= WAY_LIMIT - Duration::from_millis(200) && took < WAY_LIMIT + Duration::from_secs(3), "{took:?}");
    assert_eq!(c.way(), 1);
    // Named by the first way, whichever way it went.
    assert_eq!(c.key, format!("{}@127.0.0.1:{}", p.user, hole.port));
    let link = Link::new(c);
    assert_eq!(link.way(), Some(1));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_refused_way_is_left_at_once() {
    let Some(srv) = sshd::Sshd::start("ways-refused") else { return };
    let dead = refused();
    let p = with_ways(&srv, dead, &[srv.port]);
    std::fs::write(&srv.known_hosts, std::fs::read_to_string(&srv.known_hosts).unwrap().replace(&format!("[127.0.0.1]:{}", srv.port), &format!("[127.0.0.1]:{dead}"))).unwrap();
    let t = Instant::now();
    let c = SshConnection::connect(&p).await.expect("the second way");
    assert!(t.elapsed() < Duration::from_secs(2), "{:?}", t.elapsed());
    assert_eq!(c.way(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_last_way_gets_the_full_limit() {
    let Some(srv) = sshd::Sshd::start("ways-last") else { return };
    let (a, b) = (black_hole().await, black_hole().await);
    let mut p = with_ways(&srv, a.port, &[b.port]);
    p.connect_timeout = Some(Duration::from_secs(6));
    for w in &mut p.ways {
        w.connect_timeout = Some(Duration::from_secs(6));
    }
    let t = Instant::now();
    let e = SshConnection::connect(&p).await.err().expect("no way answers");
    let took = t.elapsed();
    assert!(took >= Duration::from_secs(8) && took < Duration::from_secs(12), "3 s + 6 s, took {took:?}");
    assert!(matches!(e, SshError::NoAnswer { .. }), "{e:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_different_key_on_any_way_refuses_and_no_other_way_is_tried() {
    let Some(srv) = sshd::Sshd::start("ways-key") else { return };
    let Some(other) = sshd::Sshd::start("ways-key-other") else { return };
    let line = sshd::Proxy::start(srv.port).await;
    // The first way goes to another server (another key) than the saved one.
    let mut p = with_ways(&srv, srv.port, &[line.port]);
    p.port = other.port;
    p.host_key_alias = Some(hostkeys::host_port("127.0.0.1", srv.port));
    let e = SshConnection::connect(&p).await.err().expect("refused");
    assert!(matches!(e, SshError::HostKeyChanged { .. }), "{e:?}");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(line.accepted.load(std::sync::atomic::Ordering::SeqCst), 0, "another way was tried");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_unknown_key_is_asked_once_and_saved_under_the_servers_name() {
    let Some(srv) = sshd::Sshd::start("ways-unknown") else { return };
    let dead = refused();
    std::fs::write(&srv.known_hosts, "").unwrap();
    let mut p = with_ways(&srv, dead, &[srv.port]);
    let e = SshConnection::connect(&p).await.err().expect("unknown key");
    let SshError::UnknownHostKey { fingerprint, .. } = e else { panic!("{e:?}") };
    p.accept_fingerprint = Some(fingerprint.clone());
    for w in &mut p.ways {
        w.accept_fingerprint = Some(fingerprint.clone());
    }
    let c = SshConnection::connect(&p).await.expect("accepted");
    assert_eq!(c.way(), 1);
    let known = std::fs::read_to_string(&srv.known_hosts).unwrap();
    assert!(known.contains(&format!("[127.0.0.1]:{dead} ")), "{known}");
    assert!(!known.contains(&format!("[127.0.0.1]:{} ", srv.port)), "{known}");
    // Known now under the server's name: no question on either way.
    p.accept_fingerprint = None;
    for w in &mut p.ways {
        w.accept_fingerprint = None;
    }
    SshConnection::connect(&p).await.expect("known");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_next_connection_starts_from_the_first_way_again() {
    let Some(srv) = sshd::Sshd::start("ways-again") else { return };
    let first = sshd::Proxy::start(srv.port).await;
    let second = sshd::Proxy::start(srv.port).await;
    let p = with_ways(&srv, first.port, &[second.port]);
    std::fs::write(&srv.known_hosts, std::fs::read_to_string(&srv.known_hosts).unwrap().replace(&format!("[127.0.0.1]:{}", srv.port), &format!("[127.0.0.1]:{}", first.port))).unwrap();
    first.refuse.store(true, std::sync::atomic::Ordering::SeqCst);
    let c = SshConnection::connect(&p).await.expect("the second way");
    assert_eq!(c.way(), 1);
    // The first way is back: a connection keeps its way, the next one takes the first.
    first.refuse.store(false, std::sync::atomic::Ordering::SeqCst);
    let link = Link::new(c);
    assert_eq!(link.way(), Some(1));
    let again = SshConnection::connect(&p).await.expect("the first way");
    assert_eq!(again.way(), 0);
    link.restore(again);
    assert_eq!(link.way(), Some(0));
}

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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_way_through_a_proxy_command_has_its_session_ended() {
    if !std::process::Command::new("python3").arg("-c").arg("pass").status().is_ok_and(|s| s.success()) {
        eprintln!("SKIP: no python3");
        return;
    }
    let Some(srv) = sshd::Sshd::start("ways-command") else { return };
    let hole = black_hole().await;
    let relay = srv.dir.join("relay.py");
    std::fs::write(&relay, RELAY).unwrap();
    let mut p = with_ways(&srv, hole.port, &[srv.port]);
    std::fs::write(&srv.known_hosts, std::fs::read_to_string(&srv.known_hosts).unwrap().replace(&format!("[127.0.0.1]:{}", srv.port), &format!("[127.0.0.1]:{}", hole.port))).unwrap();
    p.ways[0].proxy_command = Some(ProxyCommand { command: format!("exec python3 '{}' {}", relay.display(), srv.port), approved: true });
    let a = SshConnection::connect(&p).await.expect("the second way");
    assert!(a.way() == 1 && a.through_proxy());
    let SessionInfo::Known(sa) = a.server_session_within(Duration::from_secs(10)).await else { panic!("session not learned") };
    let b = SshConnection::connect(&p).await.expect("again");
    assert!(matches!(b.end_session(&sa).await, SessionEnd::Ended { pid, .. } if pid == sa.pid));
}
