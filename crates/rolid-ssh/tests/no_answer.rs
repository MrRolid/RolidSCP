//! A server that does not answer (0.9.3): when the name cannot be looked up or
//! the TCP connection times out, the error says the server does not answer
//! and to check the network or a firewall (a firewall such as OpenSnitch that
//! drops the packets looks exactly like this), and every attempt tells the
//! address and the phase it ended in, for the log.

mod sshd;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rolid_ssh::{ConnectParams, ConnectTrace, Phase, SshConnection, SshError};

fn traced(mut p: ConnectParams) -> (ConnectParams, Arc<Mutex<ConnectTrace>>) {
    let t = Arc::new(Mutex::new(ConnectTrace::default()));
    p.trace = Some(t.clone());
    (p, t)
}

fn plain(host: &str, port: u16) -> ConnectParams {
    ConnectParams { host: host.into(), port, user: "alex".into(), skip_agent: true, skip_default_keys: true, ..Default::default() }
}

fn says_no_answer(e: &SshError) {
    assert!(matches!(e, SshError::NoAnswer { .. }), "{e:?}");
    let text = e.to_string();
    assert!(text.contains("does not answer, check the network or a firewall"), "{text}");
}

/// A listening socket whose queue is full: further SYNs are dropped, as a
/// firewall that drops packets does. Returns the port and what keeps it full.
async fn black_hole() -> (u16, Vec<tokio::net::TcpStream>, tokio::net::TcpListener) {
    let sock = tokio::net::TcpSocket::new_v4().unwrap();
    sock.bind("127.0.0.1:0".parse().unwrap()).unwrap();
    let listener = sock.listen(0).unwrap();
    let addr = listener.local_addr().unwrap();
    let mut held = Vec::new();
    for _ in 0..16 {
        match tokio::time::timeout(Duration::from_millis(300), tokio::net::TcpStream::connect(addr)).await {
            Ok(Ok(s)) => held.push(s),
            _ => return (addr.port(), held, listener),
        }
    }
    panic!("the queue of the listening socket never got full");
}

#[tokio::test]
async fn a_name_that_cannot_be_looked_up_does_not_answer() {
    let (p, t) = traced(plain("nothing-here.invalid", 22));
    let e = SshConnection::connect(&p).await.err().expect("no such name");
    says_no_answer(&e);
    assert!(e.to_string().contains("nothing-here.invalid"), "{e}");
    let t = t.lock().unwrap().clone();
    assert_eq!(t.phase, Phase::Lookup);
    assert_eq!(t.address, None);
}

#[tokio::test]
async fn a_tcp_connection_that_times_out_does_not_answer() {
    let (port, _held, _l) = black_hole().await;
    let (mut p, t) = traced(plain("127.0.0.1", port));
    p.connect_timeout = Some(Duration::from_secs(2));
    let started = Instant::now();
    let e = SshConnection::connect(&p).await.err().expect("dropped");
    assert!(started.elapsed() < Duration::from_secs(10));
    says_no_answer(&e);
    let t = t.lock().unwrap().clone();
    assert_eq!(t.phase, Phase::Tcp);
    assert_eq!(t.address.as_deref(), Some(format!("127.0.0.1:{port}").as_str()));
}

#[tokio::test]
async fn a_proxy_that_does_not_answer_is_named() {
    let (port, _held, _l) = black_hole().await;
    let mut p = plain("srv.example.com", 22);
    p.connect_timeout = Some(Duration::from_secs(2));
    p.proxy = Some(rolid_ssh::Proxy { kind: rolid_ssh::ProxyKind::Socks5, host: "127.0.0.1".into(), port, user: None, password: None });
    let (p, t) = traced(p);
    let e = SshConnection::connect(&p).await.err().expect("dropped");
    says_no_answer(&e);
    assert!(e.to_string().contains(&format!("127.0.0.1:{port}")), "{e}");
    assert_eq!(t.lock().unwrap().phase, Phase::Proxy);
}

#[tokio::test]
async fn a_refused_connection_is_said_as_before() {
    // The server's computer answered (refused): not a dropped packet.
    let dead = sshd::refused_port();
    let (p, t) = traced(plain("127.0.0.1", dead.port));
    let e = SshConnection::connect(&p).await.err().expect("refused");
    assert!(!matches!(e, SshError::NoAnswer { .. }), "{e:?}");
    assert_eq!(t.lock().unwrap().phase, Phase::Tcp);
}

/// The refused port of the tests stays refused while it is held: no socket
/// can listen there (std and tokio listeners set `SO_REUSEADDR`), and a
/// connection is refused at once.
#[tokio::test]
async fn the_refused_port_cannot_be_taken_while_it_is_held() {
    let dead = sshd::refused_port();
    let at = format!("127.0.0.1:{}", dead.port);
    assert!(std::net::TcpListener::bind(&at).is_err(), "std listener on {at}");
    assert!(tokio::net::TcpListener::bind(&at).await.is_err(), "tokio listener on {at}");
    let e = tokio::net::TcpStream::connect(&at).await.expect_err("refused");
    assert_eq!(e.kind(), std::io::ErrorKind::ConnectionRefused, "{e}");
}

#[tokio::test]
async fn the_phase_of_every_attempt_is_known() {
    let Some(s) = sshd::Sshd::start("no-answer-phases") else { return };
    // Connected.
    let (p, t) = traced(s.params(s.port));
    SshConnection::connect(&p).await.expect("connects");
    let got = t.lock().unwrap().clone();
    assert_eq!(got.phase, Phase::Connected);
    assert_eq!(got.address.as_deref(), Some(format!("127.0.0.1:{}", s.port).as_str()));
    // Unknown server key: the key exchange.
    let (mut p, t) = traced(s.params(s.port));
    p.known_hosts = None;
    assert!(matches!(SshConnection::connect(&p).await, Err(SshError::UnknownHostKey { .. })));
    assert_eq!(t.lock().unwrap().phase, Phase::KeyExchange);
    // Wrong user: the login.
    let (mut p, t) = traced(s.params(s.port));
    p.user = "nobody-here".into();
    assert!(matches!(SshConnection::connect(&p).await, Err(SshError::AuthFailed(_))));
    assert_eq!(t.lock().unwrap().phase, Phase::Login);
    // Every phase has a name for the log.
    for ph in [Phase::Lookup, Phase::Tcp, Phase::Proxy, Phase::ProxyCommand, Phase::JumpHost, Phase::KeyExchange, Phase::Login, Phase::Connected] {
        assert!(!ph.name().is_empty());
    }
}
