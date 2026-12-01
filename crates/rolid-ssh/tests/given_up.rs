//! A connection that is given up (lost, stalled, not answering) is cut off at
//! once: its socket is reset and what the kernel still holds for the server is
//! thrown away. Closed the usual way, the kernel keeps sending the requests it
//! holds (SFTP opens, writes, renames) until the line comes back; the server
//! then carries them out after the new connection already did the same work,
//! which left a stray `.filepart` and a file with other content behind in the
//! bad-line test of 0.9.2 (scenario "frozen").
//!
//! A relay between the program and the server tells how the program ended its
//! side: an orderly end (FIN, sent only after everything the kernel holds) or
//! a reset (RST, which throws it away).

mod sshd;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rolid_core::vfs::raw_text;
use rolid_ssh::{Link, SshConnection};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

struct Relay {
    port: u16,
    ended: Arc<Mutex<Option<String>>>,
}

/// Relays one connection to `upstream` and remembers how the client ended it.
/// A reset is reported to whichever side touches the socket first: a write
/// towards the client takes the error, and the read then sees only the end.
async fn relay(upstream: u16) -> Relay {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    let ended = Arc::new(Mutex::new(None));
    let e2 = ended.clone();
    tokio::spawn(async move {
        let (client, _) = l.accept().await.unwrap();
        let server = TcpStream::connect(("127.0.0.1", upstream)).await.unwrap();
        let (mut cr, mut cw) = client.into_split();
        let (mut sr, mut sw) = server.into_split();
        let reset = Arc::new(AtomicBool::new(false));
        let r2 = reset.clone();
        tokio::spawn(async move {
            if let Err(e) = tokio::io::copy(&mut sr, &mut cw).await {
                if e.kind() == std::io::ErrorKind::ConnectionReset {
                    r2.store(true, Ordering::SeqCst);
                }
            }
        });
        let mut buf = vec![0u8; 64 * 1024];
        let how = loop {
            match cr.read(&mut buf).await {
                Ok(0) => {
                    // The server is not told yet, so nothing more goes to the client.
                    tokio::time::sleep(Duration::from_millis(200)).await;
                    break if reset.load(Ordering::SeqCst) { "a reset" } else { "an orderly end" }.to_string();
                }
                Ok(n) => {
                    if sw.write_all(&buf[..n]).await.is_err() {
                        break "the server went away".into();
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => break "a reset".into(),
                Err(e) => break format!("an error: {e}"),
            }
        };
        *e2.lock().unwrap() = Some(how);
    });
    Relay { port, ended }
}

impl Relay {
    /// How the client ended the connection (waits a few seconds for it).
    async fn ended(&self) -> String {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(10) {
            if let Some(how) = self.ended.lock().unwrap().clone() {
                return how;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        "still open".into()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_connection_is_reset_not_closed() {
    let Some(srv) = sshd::Sshd::start("given-up-lost") else { return };
    let r = relay(srv.port).await;
    srv.add_known_port(r.port);
    let link = Link::new(SshConnection::connect(&srv.params(r.port)).await.expect("connect"));
    assert!(link.mark_lost(link.generation(), raw_text("the line froze")));
    assert_eq!(r.ended().await, "a reset");
}

/// The stall limit and the probe after a wake give a connection up with
/// `abandon` (the link learns of it a moment later).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_abandoned_connection_is_reset_not_closed() {
    let Some(srv) = sshd::Sshd::start("given-up-abandoned") else { return };
    let r = relay(srv.port).await;
    srv.add_known_port(r.port);
    let conn = SshConnection::connect(&srv.params(r.port)).await.expect("connect");
    conn.abandon();
    assert_eq!(r.ended().await, "a reset");
    drop(conn);
}

/// Through a jump host the server's requests travel in the jump host's
/// connection: that one is reset.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn through_a_jump_host_its_connection_is_reset() {
    let (Some(jump), Some(target)) = (sshd::Sshd::start("given-up-jump"), sshd::Sshd::start("given-up-target")) else { return };
    let r = relay(jump.port).await;
    jump.add_known_port(r.port);
    let own = jump.dir.join("both_known");
    std::fs::write(&own, std::fs::read_to_string(&jump.known_hosts).unwrap() + &std::fs::read_to_string(&target.known_hosts).unwrap()).unwrap();
    let mut via = jump.params(r.port);
    via.known_hosts = Some(own.clone());
    let mut p = target.params(target.port);
    p.known_hosts = Some(own);
    p.via = Some(Box::new(via));
    let link = Link::new(SshConnection::connect(&p).await.expect("connect through the jump host"));
    assert!(link.mark_lost(link.generation(), raw_text("the line froze")));
    assert_eq!(r.ended().await, "a reset");
}
