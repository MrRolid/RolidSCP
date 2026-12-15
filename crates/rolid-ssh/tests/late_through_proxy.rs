//! Late requests through a proxy (roadmap 0.9.3, ADR 0023 "Not covered"): a
//! given-up connection is cut off with a reset, but the reset reaches only the
//! next hop. A SOCKS5 or HTTP CONNECT proxy, or a proxy command, then closes
//! its own connection to the server the usual way, and what it already passed
//! on is still delivered when the line behind it comes back. The server
//! carries those requests out after the new connection did the same work.
//!
//! The line between the last hop and the server is a relay here that behaves
//! like the kernel of that hop on a dead line: while frozen it holds what it
//! got; a hop that ends with a reset loses what is held, a hop that ends the
//! usual way (FIN) gets it delivered once the line is back.
//!
//! Two faults, each through every kind of way:
//! - a late "open with truncate" of the part file cuts off what the new
//!   connection already wrote there, and the finished file has zeros in it;
//! - a late "open with create" leaves a stray part file next to the finished
//!   file.
//!
//! A direct connection is the control: there the reset reaches the line, and
//! nothing late arrives (ADR 0023).

mod sshd;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rolid_core::vfs::raw_text;
use rolid_core::Vfs;
use rolid_ssh::{ConnectParams, Link, Proxy, ProxyCommand, ProxyKind, RemoteFs, SshConnection};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// How long the line stays dead after the old connection was given up, and
/// how long the server gets to carry out what arrives late.
const SETTLE: Duration = Duration::from_millis(1500);

/// The line in front of the server: each connection can be frozen.
struct Line {
    port: u16,
    conns: Arc<Mutex<Vec<Arc<AtomicBool>>>>,
}

enum End {
    Orderly,
    Reset,
}

impl Line {
    async fn start(upstream: u16) -> Line {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        let conns: Arc<Mutex<Vec<Arc<AtomicBool>>>> = Arc::default();
        let c2 = conns.clone();
        tokio::spawn(async move {
            while let Ok((client, _)) = l.accept().await {
                let Ok(server) = TcpStream::connect(("127.0.0.1", upstream)).await else { continue };
                let frozen = Arc::new(AtomicBool::new(false));
                c2.lock().unwrap().push(frozen.clone());
                tokio::spawn(Self::carry(client, server, frozen));
            }
        });
        Line { port, conns }
    }

    async fn carry(client: TcpStream, server: TcpStream, frozen: Arc<AtomicBool>) {
        let (mut cr, mut cw) = client.into_split();
        let (mut sr, mut sw) = server.into_split();
        let f2 = frozen.clone();
        // Towards the client: held while frozen, given when it is back.
        tokio::spawn(async move {
            let mut buf = vec![0u8; 64 * 1024];
            let mut held = Vec::new();
            loop {
                let r = tokio::time::timeout(Duration::from_millis(20), sr.read(&mut buf)).await;
                let done = match r {
                    Ok(Ok(0) | Err(_)) => true,
                    Ok(Ok(n)) => {
                        held.extend_from_slice(&buf[..n]);
                        false
                    }
                    Err(_) => false,
                };
                if !f2.load(Ordering::SeqCst) && !held.is_empty() {
                    if cw.write_all(&held).await.is_err() {
                        return;
                    }
                    held.clear();
                }
                if done {
                    return;
                }
            }
        });
        // Towards the server: what the hop sent is held while frozen. A reset
        // throws it away, as the hop's kernel would; an orderly end delivers it.
        let mut buf = vec![0u8; 64 * 1024];
        let mut held = Vec::new();
        let end = loop {
            match tokio::time::timeout(Duration::from_millis(20), cr.read(&mut buf)).await {
                Ok(Ok(0)) => break End::Orderly,
                Ok(Ok(n)) => held.extend_from_slice(&buf[..n]),
                Ok(Err(_)) => break End::Reset,
                Err(_) => {}
            }
            if !frozen.load(Ordering::SeqCst) && !held.is_empty() {
                if sw.write_all(&held).await.is_err() {
                    return;
                }
                held.clear();
            }
        };
        while frozen.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        if let End::Orderly = end {
            let _ = sw.write_all(&held).await;
            let _ = sw.shutdown().await;
        }
    }

    /// The line of every connection open now goes dead; new ones get through.
    fn freeze_open(&self) {
        for f in self.conns.lock().unwrap().iter() {
            f.store(true, Ordering::SeqCst);
        }
    }

    /// The line is back.
    fn back(&self) {
        for f in self.conns.lock().unwrap().iter() {
            f.store(false, Ordering::SeqCst);
        }
    }
}

/// A SOCKS5 proxy without a password: every target goes to 127.0.0.1:`to`.
async fn socks5(to: u16) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut c, _)) = l.accept().await {
            tokio::spawn(async move {
                let mut h = [0u8; 2];
                c.read_exact(&mut h).await.ok()?;
                let mut m = vec![0u8; h[1] as usize];
                c.read_exact(&mut m).await.ok()?;
                c.write_all(&[5, 0]).await.ok()?;
                let mut r = [0u8; 4];
                c.read_exact(&mut r).await.ok()?;
                let skip = match r[3] {
                    1 => 4,
                    3 => {
                        let mut n = [0u8; 1];
                        c.read_exact(&mut n).await.ok()?;
                        n[0] as usize
                    }
                    _ => return None,
                };
                let mut rest = vec![0u8; skip + 2];
                c.read_exact(&mut rest).await.ok()?;
                let mut up = TcpStream::connect(("127.0.0.1", to)).await.ok()?;
                c.write_all(&[5, 0, 0, 1, 127, 0, 0, 1, 0, 0]).await.ok()?;
                tokio::io::copy_bidirectional(&mut c, &mut up).await.ok()?;
                Some(())
            });
        }
    });
    port
}

/// An HTTP CONNECT proxy without a password: every target goes to 127.0.0.1:`to`.
async fn http(to: u16) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut c, _)) = l.accept().await {
            tokio::spawn(async move {
                let mut head = Vec::new();
                let mut b = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    c.read_exact(&mut b).await.ok()?;
                    head.push(b[0]);
                }
                let mut up = TcpStream::connect(("127.0.0.1", to)).await.ok()?;
                c.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n").await.ok()?;
                tokio::io::copy_bidirectional(&mut c, &mut up).await.ok()?;
                Some(())
            });
        }
    });
    port
}

/// A proxy command in one process: standard input and output to 127.0.0.1:PORT.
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

#[derive(Clone, Copy, Debug)]
enum Way {
    Direct,
    Socks5,
    Http,
    Command,
}

struct Env {
    srv: sshd::Sshd,
    line: Line,
    params: ConnectParams,
}

/// The server behind a line, reached by `way`; `None` when OpenSSH (or, for
/// the proxy command, python3) is missing.
async fn env(name: &str, way: Way) -> Option<Env> {
    env_with(name, way, "").await
}

/// [`env`] with extra lines of sshd_config.
async fn env_with(name: &str, way: Way, extra: &str) -> Option<Env> {
    if matches!(way, Way::Command) && !std::process::Command::new("python3").arg("-c").arg("pass").status().is_ok_and(|s| s.success()) {
        eprintln!("SKIP: no python3");
        return None;
    }
    let srv = sshd::Sshd::start_with(name, extra)?;
    let line = Line::start(srv.port).await;
    srv.add_known_port(line.port);
    let mut params = srv.params(line.port);
    let proxy = |kind, port| Proxy { kind, host: "127.0.0.1".into(), port, user: None, password: None };
    match way {
        Way::Direct => {}
        Way::Socks5 => params.proxy = Some(proxy(ProxyKind::Socks5, socks5(line.port).await)),
        Way::Http => params.proxy = Some(proxy(ProxyKind::HttpConnect, http(line.port).await)),
        Way::Command => {
            let relay = srv.dir.join("relay.py");
            std::fs::write(&relay, RELAY).unwrap();
            let command = format!("exec python3 '{}' {}", relay.display(), line.port);
            params.proxy_command = Some(ProxyCommand { command, approved: true });
        }
    }
    Some(Env { srv, line, params })
}

impl Env {
    async fn connect(&self) -> (Arc<Link>, RemoteFs) {
        let link = Link::new(SshConnection::connect(&self.params).await.expect("connect"));
        let fs = RemoteFs::new(link.clone());
        (link, fs)
    }

    /// The program connects again after the old connection was given up:
    /// the same link, which first ends the old server session (ADR 0024).
    async fn reconnect(&self, link: &Arc<Link>) -> RemoteFs {
        link.reconnected(SshConnection::connect(&self.params).await.expect("connect again")).await;
        assert!(link.state().is_up());
        RemoteFs::new(link.clone())
    }

    /// The old connection sends "open `part` for writing from the start" into
    /// a dead line and is given up (cut off); the line stays dead meanwhile.
    /// Returns the link, to connect again on.
    async fn late_open(&self, part: &str) -> Arc<Link> {
        let (old, old_fs) = self.connect().await;
        let (_, conn) = old.current().unwrap();
        let _ = conn.server_session_within(Duration::from_secs(10)).await;
        drop(conn);
        // Both SFTP sessions open (the write one is opened by the first write),
        // so the open of the part file is the request that waits on the line.
        let warm = format!("{part}.warm");
        let mut w = old_fs.open_write_at(&warm, 0).await.expect("open");
        w.write_all(b"x").await.unwrap();
        w.shutdown().await.unwrap();
        drop(w);
        old_fs.remove_file(&warm).await.expect("remove");
        self.line.freeze_open();
        let old_fs = Arc::new(old_fs);
        let (fs2, p2) = (old_fs.clone(), part.to_string());
        let pending = tokio::spawn(async move { fs2.open_write_at(&p2, 0).await.map(|_| ()) });
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!pending.is_finished(), "the open went through a dead line");
        assert!(old.mark_lost(old.generation(), raw_text("the line froze")));
        // Cut off, a direct or proxied connection fails the open at once; a
        // proxy command is ended at once (ADR 0024).
        let abort = pending.abort_handle();
        match tokio::time::timeout(Duration::from_secs(2), pending).await {
            Ok(r) => assert!(r.unwrap().is_err(), "the open of a given-up connection failed"),
            Err(_) => abort.abort(),
        }
        drop(old_fs);
        old
    }
}

/// The new connection ended the old server session.
fn ended(link: &Link, way: Way) {
    assert!(matches!(link.last_session_end(), Some(rolid_ssh::SessionEnd::Ended { .. })), "{way:?}: {:?}", link.last_session_end());
    assert_eq!(link.unsafe_resumes(), 0, "{way:?}");
}

fn data(len: usize) -> Vec<u8> {
    let mut x: u32 = 0x9e37_79b9;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            (x as u8) | 1
        })
        .collect()
}

/// The new connection writes the part file; the line of the old one comes
/// back halfway. The finished file must be the source, byte for byte.
async fn a_late_truncate_damages_nothing(name: &str, way: Way) {
    let Some(e) = env(name, way).await else { return };
    let dir = e.srv.data_dir("up");
    let part = dir.join("big.bin.filepart").to_string_lossy().into_owned();
    let target = dir.join("big.bin").to_string_lossy().into_owned();
    let src = data(4 << 20);
    let link = e.late_open(&part).await;

    let fs = e.reconnect(&link).await;
    ended(&link, way);
    let mut w = fs.open_write_at(&part, 0).await.expect("open on the new connection");
    w.write_all(&src[..2 << 20]).await.unwrap();
    w.flush().await.unwrap();
    // The new connection waits for its writes; then the old line is back.
    tokio::time::sleep(Duration::from_millis(500)).await;
    e.line.back();
    tokio::time::sleep(SETTLE).await;
    w.write_all(&src[2 << 20..]).await.unwrap();
    w.shutdown().await.unwrap();
    drop(w);
    fs.rename(&part, &target).await.expect("rename");
    tokio::time::sleep(SETTLE).await;

    let got = std::fs::read(&target).unwrap();
    assert_eq!(got.len(), src.len(), "{way:?}: size");
    let zeros = got.iter().take_while(|b| **b == 0).count();
    assert!(got == src, "{way:?}: the finished file differs from the source ({zeros} zero bytes at its start): a request of the given-up connection was carried out late");
}

/// The new connection finishes the file; then the old line comes back. Only
/// the finished file may be in the folder.
async fn a_late_open_leaves_no_stray_part_file(name: &str, way: Way) {
    let Some(e) = env(name, way).await else { return };
    let dir = e.srv.data_dir("up");
    let part = dir.join("a.txt.filepart").to_string_lossy().into_owned();
    let target = dir.join("a.txt").to_string_lossy().into_owned();
    let link = e.late_open(&part).await;

    let fs = e.reconnect(&link).await;
    ended(&link, way);
    let mut w = fs.open_write_at(&part, 0).await.expect("open on the new connection");
    w.write_all(b"new content\n").await.unwrap();
    w.shutdown().await.unwrap();
    drop(w);
    fs.rename(&part, &target).await.expect("rename");
    e.line.back();
    tokio::time::sleep(SETTLE).await;

    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|d| d.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["a.txt"], "{way:?}: a request of the given-up connection was carried out late");
    assert_eq!(std::fs::read(&target).unwrap(), b"new content\n");
}

// The control: directly, the reset reaches the line (ADR 0023).

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn directly_a_late_truncate_damages_nothing() {
    a_late_truncate_damages_nothing("late-direct-trunc", Way::Direct).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn directly_a_late_open_leaves_no_stray_part_file() {
    a_late_open_leaves_no_stray_part_file("late-direct-stray", Way::Direct).await;
}

// Through a proxy or a proxy command: the faults of 0.9.2's known problem.

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn through_socks5_a_late_truncate_damages_nothing() {
    a_late_truncate_damages_nothing("late-socks5-trunc", Way::Socks5).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn through_socks5_a_late_open_leaves_no_stray_part_file() {
    a_late_open_leaves_no_stray_part_file("late-socks5-stray", Way::Socks5).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn through_http_connect_a_late_truncate_damages_nothing() {
    a_late_truncate_damages_nothing("late-http-trunc", Way::Http).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn through_http_connect_a_late_open_leaves_no_stray_part_file() {
    a_late_open_leaves_no_stray_part_file("late-http-stray", Way::Http).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn through_a_proxy_command_a_late_truncate_damages_nothing() {
    a_late_truncate_damages_nothing("late-cmd-trunc", Way::Command).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn through_a_proxy_command_a_late_open_leaves_no_stray_part_file() {
    a_late_open_leaves_no_stray_part_file("late-cmd-stray", Way::Command).await;
}

// Requests that already reached the server and wait in its SFTP process are
// not carried out: the session's children are ended too (ADR 0024).

/// An SFTP server that holds every open of a name with "held" in it for 3 s
/// before passing it on to the real one.
const SLOW_SFTP: &str = r#"
import os, struct, subprocess, sys, threading, time
p = subprocess.Popen([sys.argv[1]], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
def down():
    while True:
        d = os.read(p.stdout.fileno(), 65536)
        if not d:
            os._exit(0)
        os.write(1, d)
threading.Thread(target=down, daemon=True).start()
def readn(n):
    b = b""
    while len(b) < n:
        d = os.read(0, n - len(b))
        if not d:
            return None
        b += d
    return b
while True:
    h = readn(4)
    if h is None:
        break
    body = readn(struct.unpack(">I", h)[0])
    if body is None:
        break
    if body[0] == 3:
        n = struct.unpack(">I", body[5:9])[0]
        if b"held" in body[9:9 + n]:
            time.sleep(3)
    p.stdin.write(h + body)
    p.stdin.flush()
p.stdin.close()
p.wait()
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_request_waiting_in_the_sftp_process_is_not_carried_out() {
    let Some(server) = ["/usr/lib/openssh/sftp-server", "/usr/libexec/openssh/sftp-server", "/usr/libexec/sftp-server"]
        .into_iter()
        .find(|p| std::path::Path::new(p).exists())
    else {
        eprintln!("SKIP: no sftp-server");
        return;
    };
    let extra = format!("Subsystem sftp python3 {{dir}}/slow.py {server}");
    let Some(e) = env_with("late-pipe", Way::Direct, &extra).await else { return };
    std::fs::write(e.srv.dir.join("slow.py"), SLOW_SFTP).unwrap();
    let dir = e.srv.data_dir("up");
    let held = dir.join("held.txt").to_string_lossy().into_owned();
    let (old, old_fs) = e.connect().await;
    let (_, conn) = old.current().unwrap();
    assert!(matches!(conn.server_session_within(Duration::from_secs(10)).await, rolid_ssh::SessionInfo::Known(_)));
    drop(conn);
    old_fs.stat(&dir.to_string_lossy()).await.expect("stat");
    let old_fs = Arc::new(old_fs);
    let (fs2, h2) = (old_fs.clone(), held.clone());
    let pending = tokio::spawn(async move { fs2.open_write_at(&h2, 0).await.map(|_| ()) });
    // The open reached the server and waits in its SFTP process; then the line dies.
    tokio::time::sleep(Duration::from_millis(500)).await;
    e.line.freeze_open();
    assert!(old.mark_lost(old.generation(), raw_text("the line froze")));
    let _ = tokio::time::timeout(Duration::from_secs(2), pending).await;
    let _fs = e.reconnect(&old).await;
    ended(&old, Way::Direct);
    tokio::time::sleep(Duration::from_secs(4)).await;
    assert!(!std::path::Path::new(&held).exists(), "the open waiting in the SFTP process of the old session was carried out");
    e.line.back();
}

// The fallback (ADR 0024): a server without a shell, so the old session
// cannot be ended. Through a proxy the interrupted file is written again from
// the start into a part file of its own; what the old connection delivers
// late goes to the old part file, which the job's cleanup deletes (it was
// recorded); the finished file is the source.

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "tests first (0.9.3): the fallback of ADR 0024"]
async fn through_socks5_without_a_shell_the_file_starts_over_and_nothing_is_left() {
    use rolid_core::copy::{Conflict, CopyJob, Progress};
    let Some(e) = env_with("late-job", Way::Socks5, "ForceCommand internal-sftp").await else { return };
    let local = e.srv.data_dir("local");
    let src = data(12 << 20);
    std::fs::write(local.join("big.bin"), &src).unwrap();
    let up = e.srv.data_dir("up");
    let recs = rolid_core::partrec::PartRecords::new(e.srv.dir.join("records"));
    let (link, fs) = e.connect().await;
    let (_, conn) = link.current().unwrap();
    assert!(matches!(conn.server_session_within(Duration::from_secs(10)).await, rolid_ssh::SessionInfo::Unknown(_)));
    drop(conn);
    let cut = Arc::new(AtomicBool::new(false));
    let (l2, c2) = (link.clone(), cut.clone());
    let freeze = {
        let conns = e.line.conns.clone();
        move || {
            for f in conns.lock().unwrap().iter() {
                f.store(true, Ordering::SeqCst);
            }
        }
    };
    let cb = move |p: &Progress| {
        // Halfway the line dies; the program gives the connection up.
        if p.bytes_done >= 4 << 20 && !c2.swap(true, Ordering::SeqCst) {
            freeze();
            l2.mark_lost(l2.generation(), raw_text("the line froze"));
        }
    };
    let lfs = rolid_local::LocalFs;
    let mut job = CopyJob::new(&lfs, &fs, Arc::new(AtomicBool::new(false)), &cb)
        .with_conflict(Conflict::Overwrite)
        .with_part_records(recs.clone());
    let items = vec![(local.to_string_lossy().into_owned(), "big.bin".to_string())];
    let dst = up.to_string_lossy().into_owned();
    let r = job
        .copy_items_retrying(&items, &dst, 3, |_| async {
            e.reconnect(&link).await;
            // The old line comes back: what it held arrives now.
            e.line.back();
            tokio::time::sleep(SETTLE).await;
            true
        })
        .await;
    r.expect("copied");
    assert!(cut.load(Ordering::SeqCst), "the line was cut during the copy");
    assert_eq!(link.unsafe_resumes(), 1, "the old session could not be ended");
    assert_eq!(job.restarted().len(), 1);
    tokio::time::sleep(SETTLE).await;
    let mut names: Vec<String> = std::fs::read_dir(&up).unwrap().map(|d| d.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["big.bin"], "only the finished file is left");
    assert!(std::fs::read(up.join("big.bin")).unwrap() == src, "the finished file is the source");
    assert!(recs.of_server(&fs.journal_key().unwrap()).is_empty(), "no records left");
}
