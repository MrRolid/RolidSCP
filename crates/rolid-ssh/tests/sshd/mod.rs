//! A real OpenSSH server (`/usr/sbin/sshd`, internal-sftp) for integration tests,
//! listening on 127.0.0.1 only, with a throwaway host key and client key, plus a
//! TCP proxy in front of it that can cut connections (network failure) on demand.
//!
//! Tests that need it are skipped (with a note) when sshd is not installed.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rolid_ssh::ConnectParams;

pub const SSHD: &str = "/usr/sbin/sshd";

pub struct Sshd {
    pub dir: PathBuf,
    pub port: u16,
    pub user: String,
    pub client_key: PathBuf,
    pub known_hosts: PathBuf,
    host_pub: String,
    child: Option<Child>,
    /// Extra lines of sshd_config.
    extra: String,
}

/// A port of 127.0.0.1 where every connection is refused for as long as the
/// value lives: bound, never listening, without `SO_REUSEADDR`, so that no
/// other socket can listen there meanwhile. A port bound and let go at once
/// (0.9.4) was sometimes taken by the listening socket of a test running
/// alongside (`black_hole`), which took the connection: the "refused" test
/// then failed at the key exchange.
pub struct RefusedPort {
    pub port: u16,
    _held: tokio::net::TcpSocket,
}

pub fn refused_port() -> RefusedPort {
    let sock = tokio::net::TcpSocket::new_v4().expect("a socket");
    sock.set_reuseaddr(false).expect("SO_REUSEADDR off");
    sock.bind("127.0.0.1:0".parse().unwrap()).expect("bound");
    let port = sock.local_addr().expect("its port").port();
    RefusedPort { port, _held: sock }
}

/// A free port below the range the system hands out for outgoing connections
/// and for binding to port 0 (`ip_local_port_range`). A port from that range,
/// free when checked, can be taken by any other socket before sshd binds it
/// (tests run at the same time open many); the server is then not ours.
fn free_port() -> u16 {
    use std::hash::{BuildHasher, Hasher};
    let low: u16 = std::fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range")
        .ok()
        .and_then(|r| r.split_whitespace().next()?.parse().ok())
        .unwrap_or(32768);
    let (from, to) = if low > 12_000 { (low - 10_000, low) } else { (49_152, 65_535) };
    loop {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos());
        let port = from + (h.finish() % u64::from(to - from)) as u16;
        if std::net::TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
}

fn keygen(path: &Path) {
    let ok = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-f"])
        .arg(path)
        .stdout(Stdio::null())
        .status()
        .unwrap()
        .success();
    assert!(ok, "ssh-keygen failed");
}

impl Sshd {
    /// `None` when OpenSSH is not available (the test should return early).
    pub fn start(name: &str) -> Option<Sshd> {
        Self::start_with(name, "")
    }

    /// [`Sshd::start`] with extra lines of sshd_config (`{dir}` = the server's folder).
    pub fn start_with(name: &str, extra: &str) -> Option<Sshd> {
        if !Path::new(SSHD).exists() || Command::new("ssh-keygen").arg("-?").output().is_err() {
            eprintln!("SKIP: {SSHD} / ssh-keygen not available");
            return None;
        }
        let dir = std::env::temp_dir().join(format!("rolid-sshd-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let host_key = dir.join("host_key");
        let client_key = dir.join("client_key");
        keygen(&host_key);
        keygen(&client_key);
        std::fs::copy(dir.join("client_key.pub"), dir.join("authorized_keys")).unwrap();
        let user = std::env::var("USER").ok().filter(|u| !u.is_empty()).unwrap_or_else(|| {
            String::from_utf8(Command::new("id").arg("-un").output().unwrap().stdout).unwrap().trim().to_string()
        });
        let host_pub = std::fs::read_to_string(dir.join("host_key.pub")).unwrap();
        let host_pub = host_pub.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
        let mut s = Sshd {
            port: 0,
            user,
            client_key,
            known_hosts: dir.join("known_hosts"),
            host_pub,
            child: None,
            extra: extra.replace("{dir}", &dir.display().to_string()),
            dir,
        };
        s.port = free_port();
        s.add_known_port(s.port);
        s.spawn_or_move(true);
        Some(s)
    }

    /// Start sshd; when its port was taken meanwhile, on another port (when
    /// `move_ok`, else it panics). Returns whether the port changed.
    fn spawn_or_move(&mut self, move_ok: bool) -> bool {
        let mut moved = false;
        for _ in 0..20 {
            match self.try_spawn() {
                Ok(()) => return moved,
                // sshd's own words (not the system's error text, which may be translated).
                Err(log) if move_ok && log.contains("Cannot bind any address") => {
                    self.port = free_port();
                    self.add_known_port(self.port);
                    moved = true;
                }
                Err(log) => panic!("sshd did not start: {log}"),
            }
        }
        panic!("sshd did not start: no free port");
    }

    /// Start sshd and wait until it says it listens. Not by connecting to the
    /// port: something else listening there would answer just the same.
    fn try_spawn(&mut self) -> Result<(), String> {
        let d = &self.dir;
        let cfg = format!(
            "Port {port}\nListenAddress 127.0.0.1\nHostKey {d}/host_key\n\
             AuthorizedKeysFile {d}/authorized_keys\nPasswordAuthentication no\n\
             KbdInteractiveAuthentication no\nUsePAM no\nStrictModes no\n\
             PidFile {d}/sshd.pid\n{subsystem}AllowUsers {user}\n\
             MaxSessions 50\nMaxStartups 50\nLogLevel INFO\n{extra}\n",
            port = self.port,
            d = d.display(),
            user = self.user,
            // Extra lines may give their own SFTP server.
            subsystem = if self.extra.contains("Subsystem sftp") { "" } else { "Subsystem sftp internal-sftp\n" },
            extra = self.extra,
        );
        std::fs::write(d.join("sshd_config"), cfg).unwrap();
        let child = Command::new(SSHD)
            .args(["-D", "-e", "-f"])
            .arg(d.join("sshd_config"))
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(d.join("sshd.log")).unwrap())
            .spawn()
            .expect("sshd start");
        let mut child = child;
        let ready = format!("Server listening on 127.0.0.1 port {}.", self.port);
        let log = || std::fs::read_to_string(d.join("sshd.log")).unwrap_or_default();
        let until = std::time::Instant::now() + Duration::from_secs(20);
        while std::time::Instant::now() < until {
            if log().contains(&ready) {
                self.child = Some(child);
                return Ok(());
            }
            if let Ok(Some(_)) = child.try_wait() {
                return Err(log());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = child.kill();
        let _ = child.wait();
        Err(format!("not listening after 20 s: {}", log()))
    }

    /// The processes that serve the SFTP channels of this server's connections
    /// (found from the per-connection processes by the server port of their
    /// sockets, then their children that have no children of their own).
    #[allow(dead_code)]
    pub fn sftp_workers(&self) -> Vec<u32> {
        let out = Command::new("ss")
            .args(["-tnpH", "state", "established", &format!("sport = :{}", self.port)])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        let children = |pid: u32| -> Vec<u32> {
            let mut v = Vec::new();
            for t in std::fs::read_dir(format!("/proc/{pid}/task")).into_iter().flatten().flatten() {
                let c = std::fs::read_to_string(t.path().join("children")).unwrap_or_default();
                v.extend(c.split_whitespace().filter_map(|x| x.parse::<u32>().ok()));
            }
            v
        };
        let mut todo: Vec<u32> =
            out.split("pid=").skip(1).filter_map(|t| t.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()).collect();
        todo.sort_unstable();
        todo.dedup();
        let mut leaves = Vec::new();
        while let Some(p) = todo.pop() {
            let c = children(p);
            if c.is_empty() {
                leaves.push(p);
            }
            todo.extend(c);
        }
        leaves
    }

    /// Stop the listening server and every connection it serves (server restart / crash).
    pub fn kill(&mut self) {
        if let Some(mut c) = self.child.take() {
            // Per-connection processes detach from the listener: find them by
            // the server port of their sockets (only this server's).
            let out = Command::new("ss")
                .args(["-tnpH", "state", "established", &format!("sport = :{}", self.port)])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                .unwrap_or_default();
            for pid in out.split("pid=").skip(1).filter_map(|t| t.split(|c: char| !c.is_ascii_digit()).next()) {
                let _ = Command::new("kill").args(["-KILL", pid]).status();
            }
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    /// Start again (after [`Sshd::kill`]) on the same port, or on another
    /// one when the old one was taken meanwhile. Returns the port.
    pub fn restart(&mut self) -> u16 {
        self.kill();
        self.spawn_or_move(true);
        self.port
    }

    /// [`Sshd::start`] on a given port (`None` = sshd did not start there).
    pub fn start_on(name: &str, port: u16) -> Option<Result<Sshd, String>> {
        let mut s = Self::start(name)?;
        s.kill();
        s.port = port;
        s.add_known_port(port);
        Some(s.try_spawn().map(|()| s))
    }

    /// Trust the host key also under `port` (connections through a proxy).
    pub fn add_known_port(&self, port: u16) {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&self.known_hosts).unwrap();
        writeln!(f, "[127.0.0.1]:{port} {}", self.host_pub).unwrap();
    }

    /// Connection parameters (key auth, no agent) for `port` (the server or a proxy).
    pub fn params(&self, port: u16) -> ConnectParams {
        ConnectParams {
            host: "127.0.0.1".into(),
            port,
            user: self.user.clone(),
            key_path: Some(self.client_key.clone()),
            known_hosts: Some(self.known_hosts.clone()),
            skip_agent: true,
            skip_default_keys: true,
            ..Default::default()
        }
    }

    /// A fresh directory for test files (inside the test dir).
    pub fn data_dir(&self, name: &str) -> PathBuf {
        let d = self.dir.join(name);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
}

impl Drop for Sshd {
    fn drop(&mut self) {
        self.kill();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// TCP proxy 127.0.0.1:port → upstream that can drop all its connections
/// (like a network failure), drop them after N more bytes from the server,
/// refuse new ones (server unreachable) or silently stop forwarding (black hole).
#[derive(Clone)]
pub struct Proxy {
    pub port: u16,
    /// Where it forwards to (the server may move to another port on restart).
    upstream: Arc<std::sync::atomic::AtomicU16>,
    conns: Arc<Mutex<Vec<tokio::task::AbortHandle>>>,
    /// Bytes forwarded server → client so far.
    pub down: Arc<AtomicU64>,
    cut_at: Arc<AtomicU64>,
    pub refuse: Arc<AtomicBool>,
    pub frozen: Arc<AtomicBool>,
    /// Connections accepted so far.
    pub accepted: Arc<AtomicU64>,
}

impl Proxy {
    pub async fn start(upstream: u16) -> Proxy {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let p = Proxy {
            port: listener.local_addr().unwrap().port(),
            upstream: Arc::new(std::sync::atomic::AtomicU16::new(upstream)),
            conns: Arc::default(),
            down: Arc::default(),
            cut_at: Arc::new(AtomicU64::new(u64::MAX)),
            refuse: Arc::default(),
            frozen: Arc::default(),
            accepted: Arc::default(),
        };
        let me = p.clone();
        tokio::spawn(async move {
            loop {
                let Ok((client, _)) = listener.accept().await else { return };
                if me.refuse.load(Ordering::SeqCst) {
                    drop(client);
                    continue;
                }
                me.accepted.fetch_add(1, Ordering::SeqCst);
                let Ok(server) = tokio::net::TcpStream::connect(("127.0.0.1", me.upstream.load(Ordering::SeqCst))).await else {
                    continue;
                };
                let m = me.clone();
                let h = tokio::spawn(async move { m.pipe(client, server).await });
                me.conns.lock().unwrap().push(h.abort_handle());
            }
        });
        p
    }

    async fn pipe(&self, client: tokio::net::TcpStream, server: tokio::net::TcpStream) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let (mut cr, mut cw) = client.into_split();
        let (mut sr, mut sw) = server.into_split();
        let frozen = self.frozen.clone();
        let up = async move {
            let mut buf = vec![0u8; 32 * 1024];
            loop {
                while frozen.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                let n = match cr.read(&mut buf).await {
                    Ok(n) if n > 0 => n,
                    // A frozen line carries no end of the connection either:
                    // the server does not learn the client closed it.
                    _ => {
                        while frozen.load(Ordering::SeqCst) {
                            tokio::time::sleep(Duration::from_millis(20)).await;
                        }
                        return;
                    }
                };
                // Data read just before the line froze is held too.
                while frozen.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                if sw.write_all(&buf[..n]).await.is_err() {
                    return;
                }
            }
        };
        let (down, cut_at, frozen) = (self.down.clone(), self.cut_at.clone(), self.frozen.clone());
        let dn = async move {
            let mut buf = vec![0u8; 32 * 1024];
            loop {
                while frozen.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                let n = match sr.read(&mut buf).await {
                    Ok(n) if n > 0 => n,
                    _ => {
                        while frozen.load(Ordering::SeqCst) {
                            tokio::time::sleep(Duration::from_millis(20)).await;
                        }
                        return;
                    }
                };
                while frozen.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                if cw.write_all(&buf[..n]).await.is_err() {
                    return;
                }
                if down.fetch_add(n as u64, Ordering::SeqCst) + n as u64 >= cut_at.load(Ordering::SeqCst) {
                    cut_at.store(u64::MAX, Ordering::SeqCst);
                    return; // dropping both halves closes both sockets
                }
            }
        };
        tokio::select! { _ = up => {}, _ = dn => {} }
    }

    /// Forward new connections to `port` (the server was restarted there).
    pub fn set_upstream(&self, port: u16) {
        self.upstream.store(port, Ordering::SeqCst);
    }

    /// Drop every open connection now.
    pub fn cut(&self) {
        for h in self.conns.lock().unwrap().drain(..) {
            h.abort();
        }
    }

    /// Drop the connection once `n` more bytes came from the server.
    pub fn cut_after(&self, n: u64) {
        self.cut_at.store(self.down.load(Ordering::SeqCst) + n, Ordering::SeqCst);
    }
}
