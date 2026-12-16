//! Ctrl+P: a terminal in the panel's folder; on a server `ssh` into it.
//!
//! The saved password is passed by an `SSH_ASKPASS` helper, which is this
//! same program started by ssh:
//! - the application listens on a Unix socket in a private folder (0700)
//!   of `$XDG_RUNTIME_DIR`, only for a while and only for one answer;
//! - the helper sends the one-time token and ssh's question; the
//!   application answers only the password question of that user@server,
//!   once; anything else (a key passphrase, a second try) the helper asks
//!   the user on the terminal itself;
//! - ssh runs with `StrictHostKeyChecking=yes` and the known_hosts file of
//!   the application, so an unknown or changed host key ends the connection
//!   instead of asking;
//! - the password never goes into a command line, an environment variable,
//!   a file or a log (only the socket path and the token do).

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use zeroize::Zeroizing;

/// Environment variables of the helper (no secrets in them).
pub const ENV_SOCKET: &str = "ROLIDSCP_ASKPASS";
pub const ENV_TOKEN: &str = "ROLIDSCP_ASKPASS_TOKEN";
/// How long the password is offered after the terminal opens.
pub const OFFER_FOR: Duration = Duration::from_secs(120);

// ------------------------------------------------------------ the terminal

/// How a terminal program takes the command to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    /// `-e cmd args…` (x-terminal-emulator, xterm, konsole, alacritty…).
    DashE,
    /// `-x cmd args…` (xfce4-terminal, mate-terminal, terminator).
    DashX,
    /// `-- cmd args…` (gnome-terminal, GNOME Console).
    DoubleDash,
    /// `cmd args…` (kitty, foot).
    Plain,
    /// `start -- cmd args…` (wezterm).
    WezTerm,
}

fn style(program: &str) -> Style {
    let base = Path::new(program).file_name().and_then(|n| n.to_str()).unwrap_or(program);
    match base {
        "gnome-terminal" | "kgx" | "ptyxis" => Style::DoubleDash,
        "xfce4-terminal" | "mate-terminal" | "terminator" => Style::DashX,
        "kitty" | "foot" => Style::Plain,
        "wezterm" => Style::WezTerm,
        _ => Style::DashE,
    }
}

/// Terminals tried after `$TERMINAL` and `x-terminal-emulator`.
const KNOWN: &[&str] = &[
    "gnome-terminal",
    "konsole",
    "xfce4-terminal",
    "mate-terminal",
    "kgx",
    "ptyxis",
    "kitty",
    "alacritty",
    "foot",
    "wezterm",
    "terminator",
    "xterm",
];

/// A program by name in `$PATH` (or a path as it is).
pub fn find_program(name: &str) -> Option<PathBuf> {
    if name.contains('/') {
        let p = PathBuf::from(name);
        return p.is_file().then_some(p);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(name)).find(|p| p.is_file())
}

/// The system terminal: `$TERMINAL`, `x-terminal-emulator`, then known ones.
pub fn find_terminal() -> Option<PathBuf> {
    let env = std::env::var("TERMINAL").ok().filter(|t| !t.trim().is_empty());
    env.iter().map(|s| s.as_str()).chain(std::iter::once("x-terminal-emulator")).chain(KNOWN.iter().copied()).find_map(find_program)
}

/// Arguments for `terminal` to run `cmd` (empty: just a shell).
pub fn terminal_args(terminal: &str, cmd: &[String]) -> Vec<String> {
    if cmd.is_empty() {
        return Vec::new();
    }
    let mut a: Vec<String> = match style(terminal) {
        Style::DashE => vec!["-e".into()],
        Style::DashX => vec!["-x".into()],
        Style::DoubleDash => vec!["--".into()],
        Style::Plain => vec![],
        Style::WezTerm => vec!["start".into(), "--".into()],
    };
    a.extend(cmd.iter().cloned());
    a
}

/// What ssh connects to.
#[derive(Clone, Debug)]
pub struct SshTarget {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key: Option<String>,
    /// The folder to start in.
    pub path: String,
    /// The jump hosts, the nearest to the server first.
    pub jumps: Vec<SshHop>,
    /// A host of `~/.ssh/config`: `ssh <alias>` with the file (ADR 0011);
    /// `None`: a saved server, `ssh -F /dev/null` with every option given.
    pub alias: Option<String>,
    /// The system-wide lists of known servers, when the file names others
    /// (`GlobalKnownHostsFile`); `None`: [`rolid_ssh::hostkeys::SYSTEM_KNOWN_HOSTS`].
    pub global_known_hosts: Option<Vec<PathBuf>>,
    /// `ProxyCommand` as ssh takes it (its `%` tokens expanded by ssh; ADR
    /// 0012): of a saved server as typed, of the file the confirmed text.
    pub proxy_command: Option<String>,
    /// The program's own relay through a SOCKS5 or HTTP proxy for the
    /// first connection (ADR 0013), see [`relay_command`].
    pub proxy_relay: Option<String>,
    /// The name the server key is checked under: the first way of a saved
    /// server with several ways (ADR 0025), whichever way ssh goes.
    pub host_key_alias: Option<String>,
}

/// A jump host on the way to the server.
#[derive(Clone, Debug)]
pub struct SshHop {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key: Option<String>,
    /// A host of `~/.ssh/config` (see [`SshTarget::alias`]).
    pub alias: Option<String>,
    /// Its `ProxyCommand` (see [`SshTarget::proxy_command`]).
    pub proxy_command: Option<String>,
}

/// `host:port` for `ssh -W` (an IPv6 address in brackets).
fn host_port(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// The `ProxyCommand` that reaches `dest` through `hops[0]` (which is itself
/// reached through `hops[1..]`): `ssh -W` with the same strict key check.
/// ssh runs it with `sh -c` and expands `%` in it first, so the words are
/// quoted for sh and every `%` is doubled (once more for each level).
/// A hop of `~/.ssh/config` is reached by its name with the file read (its
/// keys, `HostKeyAlias`), a saved one with `-F /dev/null` (ADR 0011); the
/// key check of the command line wins either way.
fn proxy_command(hops: &[SshHop], dest: (&str, u16), known_hosts: &[PathBuf], global: Option<&[PathBuf]>, relay: Option<&str>) -> String {
    let j = &hops[0];
    let mut argv: Vec<String> = vec!["ssh".into()];
    if j.alias.is_none() {
        argv.extend(["-F".into(), "/dev/null".into()]);
    }
    argv.extend(["-p".into(), j.port.to_string(), "-l".into(), j.user.clone()]);
    argv.extend(["-o".into(), "StrictHostKeyChecking=yes".into()]);
    argv.extend(["-o".into(), known_hosts_option(known_hosts)]);
    argv.extend(["-o".into(), global_known_hosts_option(global)]);
    if let Some(k) = &j.key {
        argv.extend(["-i".into(), k.clone()]);
    }
    // Also when this hop has none: a ProxyJump of the file must not be used
    // (its ssh would not get the key check of the command line).
    let inner = match (hops.len() > 1, &j.proxy_command, relay) {
        (true, _, _) => proxy_command(&hops[1..], (&j.host, j.port), known_hosts, global, relay),
        (false, Some(c), _) => c.clone(),
        // The first connection: through the proxy (a saved server only).
        (false, None, Some(r)) if j.alias.is_none() => r.to_owned(),
        (false, None, _) => "none".into(),
    };
    argv.extend(["-o".into(), format!("ProxyCommand={inner}")]);
    let name = j.alias.clone().unwrap_or_else(|| j.host.clone());
    argv.extend(["-W".into(), host_port(dest.0, dest.1), "--".into(), name]);
    let line: Vec<String> = argv.iter().map(|a| rolid_search::remote::sh_quote(a)).collect();
    line.join(" ").replace('%', "%%")
}

/// OpenSSH's list of known servers: read, never written by the program.
pub fn ssh_known_hosts() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".ssh").join("known_hosts"))
}

/// The program's own list of known servers, where the keys you accept go
/// (since 0.9.1; before, they went to `~/.ssh/known_hosts`).
pub fn own_known_hosts() -> PathBuf {
    rolid_config::config_dir().join("known_hosts")
}

/// The lists the application checks servers against, its own first.
pub fn known_hosts() -> Vec<PathBuf> {
    std::iter::once(own_known_hosts()).chain(ssh_known_hosts()).collect()
}

/// `UserKnownHostsFile=…` for ssh: the files quoted, as its configuration
/// parser splits the value at spaces and expands `%` and `~`.
fn known_hosts_option(files: &[PathBuf]) -> String {
    let quoted: Vec<String> = files
        .iter()
        .map(|f| {
            let s = f.display().to_string().replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%");
            format!("\"{s}\"")
        })
        .collect();
    format!("UserKnownHostsFile={}", quoted.join(" "))
}

/// `GlobalKnownHostsFile=…`: the system-wide lists, read as OpenSSH reads
/// them (ADR 0019).
fn global_known_hosts_option(files: Option<&[PathBuf]>) -> String {
    let system: Vec<PathBuf> = rolid_ssh::hostkeys::SYSTEM_KNOWN_HOSTS.iter().map(PathBuf::from).collect();
    format!("Global{}", known_hosts_option(files.unwrap_or(&system)).trim_start_matches("User"))
}

/// `ssh` with the application's host key checking, into `t.path` with a login shell.
/// `askpass`: (helper program, socket, token) when a password is offered.
pub fn ssh_command(t: &SshTarget, known_hosts: &[PathBuf], askpass: Option<(&Path, &Path, &str)>) -> Vec<String> {
    let mut c: Vec<String> = Vec::new();
    if let Some((helper, sock, token)) = askpass {
        c.push("env".into());
        c.push(format!("SSH_ASKPASS={}", helper.display()));
        c.push("SSH_ASKPASS_REQUIRE=force".into());
        c.push(format!("{ENV_SOCKET}={}", sock.display()));
        c.push(format!("{ENV_TOKEN}={token}"));
    }
    c.push("ssh".into());
    let global = t.global_known_hosts.as_deref();
    match &t.alias {
        // A saved server: nothing from ~/.ssh/config (ADR 0011).
        None => {
            c.extend(["-F".into(), "/dev/null".into(), "-t".into()]);
            c.extend(["-p".into(), t.port.to_string(), "-l".into(), t.user.clone()]);
        }
        // A host of the file: it says where and how; the options below come
        // first on the command line and so win over it.
        Some(_) => c.push("-t".into()),
    }
    c.extend(["-o".into(), "StrictHostKeyChecking=yes".into()]);
    c.extend(["-o".into(), known_hosts_option(known_hosts)]);
    c.extend(["-o".into(), global_known_hosts_option(global)]);
    if let Some(a) = t.host_key_alias.as_ref().filter(|_| t.alias.is_none()) {
        c.extend(["-o".into(), format!("HostKeyAlias={a}")]);
    }
    if let Some(k) = t.key.as_ref().filter(|_| t.alias.is_none()) {
        c.extend(["-i".into(), k.clone()]);
    }
    if let Some(pc) = &t.proxy_command {
        c.extend(["-o".into(), format!("ProxyCommand={pc}")]);
    } else if !t.jumps.is_empty() {
        let relay = t.proxy_relay.as_deref();
        c.extend(["-o".into(), format!("ProxyCommand={}", proxy_command(&t.jumps, (&t.host, t.port), known_hosts, global, relay))]);
    } else if let Some(r) = t.proxy_relay.as_deref().filter(|_| t.alias.is_none()) {
        c.extend(["-o".into(), format!("ProxyCommand={r}")]);
    }
    c.push("--".into());
    c.push(t.alias.clone().unwrap_or_else(|| t.host.clone()));
    // Run by the user's login shell (sh, bash, fish, csh…): only plain quoting.
    let q = rolid_search::remote::sh_quote(&t.path);
    c.push(format!("exec sh -c 'cd \"$1\" 2>/dev/null; exec \"${{SHELL:-/bin/sh}}\" -l' sh {q}"));
    c
}

#[cfg(test)]
#[path = "../../rolid-ssh/tests/sshd/mod.rs"]
mod sshd_for_tests;

// ------------------------------------------------------------ the password question

/// Is this ssh's question for the password of `user`@`host` (and nothing else)?
/// OpenSSH asks "user@host's password: " (password) or "(user@host) Password: "
/// (keyboard-interactive); it writes the host name in lower case.
pub fn is_password_prompt(prompt: &str, user: &str, host: &str) -> bool {
    let p = prompt.trim();
    let who = format!("{user}@{}", host.to_lowercase());
    if let Some(rest) = p.strip_prefix(&who) {
        return rest == "'s password:";
    }
    if let Some(rest) = p.strip_prefix(&format!("({who})")) {
        let r = rest.trim().to_lowercase();
        return r == "password:";
    }
    false
}

/// The one-time answer offered to the helper.
pub struct Offer {
    pub socket: PathBuf,
    pub token: String,
}

fn random_hex(bytes: usize) -> std::io::Result<String> {
    let mut b = vec![0u8; bytes];
    getrandom::fill(&mut b).map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// A password offered for the password question of `user`@`host`.
pub struct Answer {
    pub user: String,
    pub host: String,
    pub password: Zeroizing<String>,
}

/// Offer passwords for the password questions of their servers (the server
/// and its jump hosts): each once, for [`OFFER_FOR`]; then the socket and its
/// folder are removed. A question the program has no password for is asked
/// in the terminal by the helper itself.
pub fn offer(answers: Vec<Answer>) -> std::io::Result<Offer> {
    use std::os::unix::fs::DirBuilderExt;
    // A socket path has at most 107 bytes: a long $XDG_RUNTIME_DIR falls back
    // to the temporary folder (the private folder is 0700 there too).
    let fits = |p: &PathBuf| p.as_os_str().len() + 40 < 100;
    let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_dir() && fits(p)).unwrap_or_else(std::env::temp_dir);
    let dir = base.join(format!("rolidscp-askpass-{}", random_hex(8)?));
    std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
    let socket = dir.join("s");
    let listener = match UnixListener::bind(&socket) {
        Ok(l) => l,
        Err(e) => {
            let _ = std::fs::remove_dir(&dir);
            return Err(e);
        }
    };
    listener.set_nonblocking(true)?;
    let token = random_hex(32)?;
    let tok = token.clone();
    std::thread::Builder::new().name("rolid-askpass".into()).spawn(move || {
        serve(&listener, &tok, answers, Instant::now() + OFFER_FOR);
        drop(listener);
        let _ = std::fs::remove_file(dir.join("s"));
        let _ = std::fs::remove_dir(&dir);
    })?;
    Ok(Offer { socket, token })
}

fn serve(listener: &UnixListener, token: &str, mut answers: Vec<Answer>, until: Instant) {
    while Instant::now() < until && !answers.is_empty() {
        match listener.accept() {
            Ok((s, _)) => {
                if let Some(i) = answer(s, token, &answers) {
                    answers.remove(i); // answered once: no more
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return,
        }
    }
}

/// One question from the helper; which answer was given.
fn answer(mut s: UnixStream, token: &str, answers: &[Answer]) -> Option<usize> {
    let _ = s.set_nonblocking(false);
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    // Only a process of this user.
    let same_user = rustix::net::sockopt::socket_peercred(&s).is_ok_and(|c| c.uid == rustix::process::getuid());
    let mut buf = Vec::new();
    let _ = (&mut s).take(8192).read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf);
    let (got_token, prompt) = text.split_once('\n').unwrap_or((&text, ""));
    let ok = same_user && constant_eq(got_token.as_bytes(), token.as_bytes());
    let found = answers.iter().position(|a| ok && is_password_prompt(prompt, &a.user, &a.host));
    match found {
        Some(i) => {
            let password = &answers[i].password;
            let mut reply = Zeroizing::new(Vec::with_capacity(password.len() + 1));
            reply.push(b'P');
            reply.extend_from_slice(password.as_bytes());
            let _ = s.write_all(&reply);
        }
        None => {
            let _ = s.write_all(b"N");
        }
    }
    found
}

fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

// ------------------------------------------------------------ the proxy relay

/// The option that starts the relay (not in `--help`: only ssh runs it).
pub const RELAY_ARG: &str = "--proxy-relay";

/// The `ProxyCommand` of the terminal through a SOCKS5 or HTTP proxy (ADR
/// 0013): this program as a relay, `%h %p` filled in by ssh. Its password
/// comes from the one-time offer of the application, as an ssh password.
pub fn relay_command(exe: &Path, p: &rolid_config::ProxyConfig) -> String {
    let kind = match p.kind {
        rolid_config::ProxyKind::Socks5 => "socks5",
        rolid_config::ProxyKind::Http => "http",
    };
    let user = p.user.clone().unwrap_or_else(|| "-".into());
    let q = |a: &str| rolid_search::remote::sh_quote(a).replace('%', "%%");
    format!("{} {RELAY_ARG} {kind} {} {} {} %h %p", q(&exe.to_string_lossy()), q(&p.host), p.port, q(&user))
}

/// The answer for the relay's password question of the proxy `host:port`.
pub fn relay_answer(user: &str, host: &str, port: u16, password: Zeroizing<String>) -> Answer {
    Answer { user: user.to_owned(), host: format!("proxy:{host}:{port}"), password }
}

/// Run as the relay when ssh started this program so; returns the exit code.
pub fn relay_if_asked() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) != Some(RELAY_ARG) {
        return None;
    }
    Some(match relay(&args[2..]) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("rolidscp proxy: {e}");
            1
        }
    })
}

fn relay(args: &[String]) -> Result<(), String> {
    let [kind, host, port, user, to_host, to_port] = args else {
        return Err("usage: --proxy-relay socks5|http HOST PORT USER|- TO_HOST TO_PORT".into());
    };
    let kind = match kind.as_str() {
        "socks5" => rolid_ssh::ProxyKind::Socks5,
        "http" => rolid_ssh::ProxyKind::HttpConnect,
        k => return Err(format!("unknown kind {k}")),
    };
    let port: u16 = port.parse().map_err(|_| format!("bad port {port}"))?;
    let to_port: u16 = to_port.parse().map_err(|_| format!("bad port {to_port}"))?;
    let user = Some(user.clone()).filter(|u| u != "-" && !u.is_empty());
    let password = match &user {
        None => None,
        Some(u) => {
            let prompt = format!("{u}@proxy:{}:{port}'s password: ", host.to_lowercase());
            let from_app = std::env::var_os(ENV_SOCKET).and_then(|s| ask_application(Path::new(&s), &std::env::var(ENV_TOKEN).unwrap_or_default(), &prompt));
            Some(match from_app {
                Some(p) => p,
                None => ask_tty_hidden(&prompt).ok_or("no password for the proxy")?,
            })
        }
    };
    let mut proxy = rolid_ssh::Proxy { kind, host: host.clone(), port, user, password: password.as_ref().map(|p| p.to_string()) };
    drop(password);
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    let s = rt.block_on(rolid_ssh::connect_through_proxy(&proxy, to_host, to_port, rolid_ssh::CONNECT_TIMEOUT));
    if let Some(p) = proxy.password.as_mut() {
        zeroize::Zeroize::zeroize(p);
    }
    let s = s.map_err(|e| e.to_string())?.into_std().map_err(|e| e.to_string())?;
    s.set_nonblocking(false).map_err(|e| e.to_string())?;
    drop(rt);
    // Plain copying both ways; the end of either side ends the relay.
    let mut up = s.try_clone().map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut up);
        let _ = up.shutdown(std::net::Shutdown::Write);
    });
    // Standard output is line buffered: every block is flushed at once.
    let mut down = s;
    let mut out = std::io::stdout().lock();
    let mut buf = vec![0u8; 64 * 1024];
    let r: std::io::Result<()> = loop {
        match down.read(&mut buf) {
            Ok(0) => break Ok(()),
            Ok(n) => {
                if let Err(e) = out.write_all(&buf[..n]).and_then(|()| out.flush()) {
                    break Err(e);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => break Err(e),
        }
    };
    // stdin may still be read by the other thread: leave at once.
    std::process::exit(if r.is_ok() { 0 } else { 1 });
}

/// Ask on the terminal without echo (the relay has no askpass offer).
fn ask_tty_hidden(prompt: &str) -> Option<Zeroizing<String>> {
    use rustix::termios::{tcgetattr, tcsetattr, LocalModes, OptionalActions};
    let mut tty = std::fs::OpenOptions::new().read(true).write(true).open("/dev/tty").ok()?;
    let _ = tty.write_all(prompt.as_bytes());
    let old = tcgetattr(&tty).ok()?;
    let mut quiet = old.clone();
    quiet.local_modes.remove(LocalModes::ECHO);
    let _ = tcsetattr(&tty, OptionalActions::Now, &quiet);
    let mut line = Zeroizing::new(Vec::new());
    let mut b = [0u8; 1];
    while let Ok(1) = tty.read(&mut b) {
        if b[0] == b'\n' {
            break;
        }
        line.push(b[0]);
    }
    let _ = tcsetattr(&tty, OptionalActions::Now, &old);
    let _ = tty.write_all(b"\n");
    Some(Zeroizing::new(String::from_utf8_lossy(&line).into_owned()))
}

// ------------------------------------------------------------ the helper

/// Run as the `SSH_ASKPASS` helper when ssh started this program so;
/// returns the exit code. Nothing is logged here.
pub fn helper_if_asked() -> Option<i32> {
    let sock = std::env::var_os(ENV_SOCKET)?;
    let token = std::env::var(ENV_TOKEN).unwrap_or_default();
    let prompt = std::env::args().nth(1).unwrap_or_default();
    let kind = std::env::var("SSH_ASKPASS_PROMPT").unwrap_or_default();
    Some(helper(Path::new(&sock), &token, &prompt, &kind))
}

fn helper(sock: &Path, token: &str, prompt: &str, kind: &str) -> i32 {
    // Confirmations and notices are never answered by the application.
    if kind.is_empty() {
        if let Some(pw) = ask_application(sock, token, prompt) {
            let mut out = std::io::stdout().lock();
            let ok = out.write_all(pw.as_bytes()).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush());
            return if ok.is_ok() { 0 } else { 1 };
        }
    }
    ask_terminal(prompt, kind)
}

fn ask_application(sock: &Path, token: &str, prompt: &str) -> Option<Zeroizing<String>> {
    let mut s = UnixStream::connect(sock).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    s.write_all(token.as_bytes()).ok()?;
    s.write_all(b"\n").ok()?;
    s.write_all(prompt.as_bytes()).ok()?;
    s.shutdown(std::net::Shutdown::Write).ok()?;
    let mut buf = Zeroizing::new(Vec::new());
    s.take(64 * 1024).read_to_end(&mut buf).ok()?;
    let pw = buf.strip_prefix(b"P")?;
    Some(Zeroizing::new(String::from_utf8_lossy(pw).into_owned()))
}

/// Ask the user on the terminal itself (as ssh would without the helper).
fn ask_terminal(prompt: &str, kind: &str) -> i32 {
    let Ok(mut tty) = std::fs::OpenOptions::new().read(true).write(true).open("/dev/tty") else { return 1 };
    let _ = tty.write_all(prompt.as_bytes());
    let _ = tty.flush();
    if kind == "none" {
        let _ = tty.write_all(b"\n");
        return 0;
    }
    let secret = kind != "confirm";
    let old = rustix::termios::tcgetattr(&tty).ok();
    if secret {
        if let Some(o) = &old {
            let mut t = o.clone();
            t.local_modes.remove(rustix::termios::LocalModes::ECHO);
            let _ = rustix::termios::tcsetattr(&tty, rustix::termios::OptionalActions::Flush, &t);
        }
    }
    let mut line = Zeroizing::new(Vec::new());
    let mut b = [0u8; 1];
    while let Ok(1) = tty.read(&mut b) {
        if b[0] == b'\n' {
            break;
        }
        line.push(b[0]);
    }
    if secret {
        if let Some(o) = &old {
            let _ = rustix::termios::tcsetattr(&tty, rustix::termios::OptionalActions::Flush, o);
        }
        let _ = tty.write_all(b"\n");
    }
    if line.last() == Some(&b'\r') {
        line.pop();
    }
    let mut out = std::io::stdout().lock();
    let ok = out.write_all(&line).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush());
    if ok.is_ok() { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_password_question_of_that_server() {
        let ok = |p: &str| is_password_prompt(p, "user", "Server.Example");
        assert!(ok("user@server.example's password: "));
        assert!(ok("(user@server.example) Password: "));
        assert!(!ok("root@server.example's password: "));
        assert!(!ok("user@other.example's password: "));
        assert!(!ok("user@server.example.evil's password: "));
        assert!(!ok("Are you sure you want to continue connecting (yes/no/[fingerprint])? "));
        assert!(!ok("Enter passphrase for key '/home/user/.ssh/id_ed25519': "));
        assert!(!ok("(user@server.example) Verification code: "));
        assert!(!ok(""));
    }

    #[test]
    fn the_proxy_command_quotes_for_sh_and_doubles_percent() {
        let hop = |h: &str, p: u16, k: Option<&str>| SshHop { host: h.into(), port: p, user: "it's me".into(), key: k.map(Into::into), alias: None, proxy_command: None };
        let kh = [PathBuf::from("/c/50%/kh")];
        let one = proxy_command(&[hop("jump.example", 2200, Some("/k/my key"))], ("10.0.0.5", 22), &kh, None, None);
        assert_eq!(
            one,
            r#"'ssh' '-F' '/dev/null' '-p' '2200' '-l' 'it'\''s me' '-o' 'StrictHostKeyChecking=yes' '-o' 'UserKnownHostsFile="/c/50%%%%/kh"' '-o' 'GlobalKnownHostsFile="/etc/ssh/ssh_known_hosts" "/etc/ssh/ssh_known_hosts2"' '-i' '/k/my key' '-o' 'ProxyCommand=none' '-W' '10.0.0.5:22' '--' 'jump.example'"#
        );
        let two = proxy_command(&[hop("inner", 22, None), hop("outer", 22, None)], ("fe80::1", 2222), &kh, None, None);
        assert!(two.contains("'-W' '[fe80::1]:2222' '--' 'inner'"), "{two}");
        // The inner command is quoted inside the outer one, its % doubled twice.
        assert!(two.contains("ProxyCommand="), "{two}");
        assert!(two.contains("%%%%%%%%"), "{two}");
    }

    /// The command is run for real: two and three OpenSSH servers on this
    /// computer, the server reached through one and two jump hosts, with the
    /// lists of known servers in a folder whose name has a space and a `%`.
    #[test]
    fn ssh_goes_through_the_jump_hosts() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let _g = rt.enter();
        let (Some(a), Some(b), Some(c)) = (
            sshd_for_tests::Sshd::start("term-a"),
            sshd_for_tests::Sshd::start("term-b"),
            sshd_for_tests::Sshd::start("term-c"),
        ) else {
            return;
        };
        if find_program("ssh").is_none() {
            eprintln!("SKIP: no ssh");
            return;
        }
        let dir = b.dir.join("lists 50%");
        std::fs::create_dir_all(&dir).unwrap();
        let kh = dir.join("known_hosts");
        let text: String = [&a, &b, &c].iter().map(|s| std::fs::read_to_string(&s.known_hosts).unwrap()).collect();
        std::fs::write(&kh, text).unwrap();
        let hop = |s: &sshd_for_tests::Sshd| SshHop {
            host: "127.0.0.1".into(),
            port: s.port,
            user: s.user.clone(),
            key: Some(s.client_key.display().to_string()),
            alias: None,
            proxy_command: None,
        };
        for jumps in [vec![hop(&b)], vec![hop(&b), hop(&c)]] {
            let t = SshTarget {
                host: "127.0.0.1".into(),
                port: a.port,
                user: a.user.clone(),
                key: Some(a.client_key.display().to_string()),
                path: "/".into(),
                jumps,
                alias: None,
                global_known_hosts: None,
                proxy_command: None,
                proxy_relay: None,
                host_key_alias: None,
            };
            let mut cmd = ssh_command(&t, std::slice::from_ref(&kh), None);
            // Instead of the login shell: say where we are.
            *cmd.last_mut().unwrap() = "echo arrived-$((40+2))".into();
            cmd.retain(|x| x != "-t");
            let out = std::process::Command::new(&cmd[0])
                .args(&cmd[1..])
                .env("SSH_AUTH_SOCK", "")
                .stdin(std::process::Stdio::null())
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert!(stdout.contains("arrived-42"), "{} hops: {stdout} {}", t.jumps.len(), String::from_utf8_lossy(&out.stderr));
        }
        // A jump host whose key is not known: refused, never asked.
        std::fs::write(&kh, std::fs::read_to_string(&a.known_hosts).unwrap()).unwrap();
        let t = SshTarget { host: "127.0.0.1".into(), port: a.port, user: a.user.clone(), key: Some(a.client_key.display().to_string()), path: "/".into(), jumps: vec![hop(&b)], alias: None, global_known_hosts: None, proxy_command: None, proxy_relay: None, host_key_alias: None };
        let mut cmd = ssh_command(&t, std::slice::from_ref(&kh), None);
        *cmd.last_mut().unwrap() = "echo arrived".into();
        cmd.retain(|x| x != "-t");
        let out = std::process::Command::new(&cmd[0]).args(&cmd[1..]).stdin(std::process::Stdio::null()).output().unwrap();
        assert!(!String::from_utf8_lossy(&out.stdout).contains("arrived"));
        assert!(String::from_utf8_lossy(&out.stderr).contains("verification failed"), "{}", String::from_utf8_lossy(&out.stderr));
    }

    #[test]
    fn the_terminal_reads_the_system_lists_too() {
        let t = SshTarget { host: "srv".into(), port: 22, user: "u".into(), key: None, path: "/".into(), jumps: Vec::new(), alias: None, global_known_hosts: None, proxy_command: None, proxy_relay: None, host_key_alias: None };
        let joined = ssh_command(&t, &[PathBuf::from("/c/kh")], None).join(" ");
        assert!(joined.contains(r#"GlobalKnownHostsFile="/etc/ssh/ssh_known_hosts" "/etc/ssh/ssh_known_hosts2""#), "{joined}");
        assert!(!joined.contains("KnownHostsFile=/dev/null"), "{joined}");
        let hop = SshHop { host: "jump".into(), port: 22, user: "u".into(), key: None, alias: None, proxy_command: None };
        let proxy = proxy_command(&[hop], ("srv", 22), &[PathBuf::from("/c/kh")], None, None);
        assert!(proxy.contains("/etc/ssh/ssh_known_hosts2") && !proxy.contains("KnownHostsFile=/dev/null"), "{proxy}");
    }

    #[test]
    fn a_saved_server_does_not_read_ssh_config() {
        let hop = SshHop { host: "jump.example.com".into(), port: 22, user: "u".into(), key: None, alias: None, proxy_command: None };
        let t = SshTarget { host: "srv.example.com".into(), port: 22, user: "u".into(), key: None, path: "/".into(), jumps: vec![hop], alias: None, global_known_hosts: None, proxy_command: None, proxy_relay: None, host_key_alias: None };
        let c = ssh_command(&t, &[PathBuf::from("/c/kh")], None);
        assert_eq!(&c[..4], ["ssh", "-F", "/dev/null", "-t"], "{c:?}");
        let proxy = c.iter().find(|a| a.starts_with("ProxyCommand=")).unwrap();
        assert!(proxy.starts_with("ProxyCommand='ssh' '-F' '/dev/null' "), "{proxy}");
    }

    #[test]
    fn a_host_of_ssh_config_goes_by_its_alias_with_the_strict_check() {
        let t = SshTarget {
            host: "web.example.com".into(),
            port: 2222,
            user: "deploy".into(),
            key: None,
            path: "/".into(),
            jumps: Vec::new(),
            alias: Some("web".into()),
            global_known_hosts: Some(vec![PathBuf::from("/etc/ssh/web_hosts")]),
            proxy_command: None,
            proxy_relay: None,
            host_key_alias: None,
        };
        let c = ssh_command(&t, &[PathBuf::from("/c/kh")], None);
        let joined = c.join(" ");
        assert!(!c.iter().any(|a| a == "-F" || a == "-p" || a == "-l" || a == "-i"), "the file says these: {c:?}");
        assert_eq!(c[c.len() - 2], "web");
        assert!(joined.contains("StrictHostKeyChecking=yes"), "{joined}");
        assert!(joined.contains(r#"UserKnownHostsFile="/c/kh""#), "{joined}");
        assert!(joined.contains(r#"GlobalKnownHostsFile="/etc/ssh/web_hosts""#), "{joined}");
    }

    /// OpenSSH itself resolves the command (`ssh -G`, nothing is connected):
    /// the options of the command line win over the file, and the jump hosts
    /// of the file are replaced by the program's own `ssh -W` chain, so a
    /// `StrictHostKeyChecking no` of the file cannot reach them either.
    #[test]
    fn openssh_takes_the_programs_options_over_the_file() {
        if find_program("ssh").is_none() {
            eprintln!("SKIP: no ssh");
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let cfg = d.path().join("config");
        std::fs::write(
            &cfg,
            "Host web\n  HostName web.example.com\n  ProxyJump bastion\n  StrictHostKeyChecking no\n  UserKnownHostsFile /dev/null\n\
             Host bastion\n  HostName bastion.example.net\n  StrictHostKeyChecking no\n",
        )
        .unwrap();
        let hop = SshHop { host: "bastion.example.net".into(), port: 22, user: "alex".into(), key: None, alias: Some("bastion".into()), proxy_command: None };
        let t = SshTarget {
            host: "web.example.com".into(),
            port: 22,
            user: "alex".into(),
            key: None,
            path: "/".into(),
            jumps: vec![hop],
            alias: Some("web".into()),
            global_known_hosts: None,
            proxy_command: None,
            proxy_relay: None,
            host_key_alias: None,
        };
        let kh = d.path().join("kh");
        let mut c = ssh_command(&t, std::slice::from_ref(&kh), None);
        c.pop();
        c.retain(|a| a != "-t");
        // Only for the test: this file instead of ~/.ssh/config, and print.
        c.splice(1..1, ["-G".to_string(), "-F".to_string(), cfg.display().to_string()]);
        let out = std::process::Command::new(&c[0]).args(&c[1..]).stdin(std::process::Stdio::null()).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
        let value = |k: &str| text.lines().find_map(|l| l.strip_prefix(&format!("{k} "))).unwrap_or("").to_string();
        assert_eq!(value("hostname"), "web.example.com", "{text}");
        assert_eq!(value("stricthostkeychecking"), "true");
        assert_eq!(value("userknownhostsfile"), kh.display().to_string().to_lowercase());
        assert_eq!(value("proxyjump"), "", "the file's ProxyJump is not used");
        let proxy = value("proxycommand");
        assert!(proxy.contains("stricthostkeychecking=yes") && proxy.contains("'bastion'") && proxy.contains("web.example.com:22"), "{proxy}");
    }

    /// Another way of a saved server (ADR 0025): ssh goes to that way's
    /// address and checks the key under the name of the first way.
    #[test]
    fn another_way_is_checked_under_the_servers_name() {
        if find_program("ssh").is_none() {
            eprintln!("SKIP: no ssh");
            return;
        }
        let t = SshTarget {
            host: "srv.example.com".into(),
            port: 443,
            user: "alex".into(),
            key: None,
            path: "/".into(),
            jumps: Vec::new(),
            alias: None,
            global_known_hosts: None,
            proxy_command: None,
            proxy_relay: None,
            host_key_alias: Some("[10.0.0.5]:2222".into()),
        };
        let mut c = ssh_command(&t, &[PathBuf::from("/c/kh")], None);
        c.pop();
        c.retain(|a| a != "-t");
        c.insert(1, "-G".into());
        let out = std::process::Command::new(&c[0]).args(&c[1..]).stdin(std::process::Stdio::null()).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
        let value = |k: &str| text.lines().find_map(|l| l.strip_prefix(&format!("{k} "))).unwrap_or("").to_string();
        assert_eq!((value("hostname").as_str(), value("port").as_str()), ("srv.example.com", "443"), "{text}");
        assert_eq!(value("hostkeyalias"), "[10.0.0.5]:2222");
        assert_eq!(value("stricthostkeychecking"), "true");
        // One way: no alias, as in 0.9.2.
        let one = ssh_command(&SshTarget { host_key_alias: None, ..t }, &[PathBuf::from("/c/kh")], None);
        assert!(!one.iter().any(|a| a.starts_with("HostKeyAlias")), "{one:?}");
    }

    #[test]
    fn the_terminal_uses_the_proxy_command_given() {
        let t = SshTarget {
            host: "srv.example.com".into(),
            port: 22,
            user: "u".into(),
            key: None,
            path: "/".into(),
            jumps: Vec::new(),
            alias: None,
            global_known_hosts: None,
            proxy_command: Some("nc %h %p".into()),
            proxy_relay: None,
            host_key_alias: None,
        };
        let c = ssh_command(&t, &[PathBuf::from("/c/kh")], None);
        assert!(c.iter().any(|a| a == "ProxyCommand=nc %h %p"), "{c:?}");
    }

    #[test]
    fn the_terminal_reaches_the_first_connection_through_the_relay() {
        let px = rolid_config::ProxyConfig { kind: rolid_config::ProxyKind::Http, host: "proxy.example.net".into(), port: 3128, user: Some("alex".into()), save_password: true, plain_http_ok: true };
        let relay = relay_command(Path::new("/opt/rolid 100%/rolidscp"), &px);
        assert_eq!(relay, "'/opt/rolid 100%%/rolidscp' --proxy-relay http 'proxy.example.net' 3128 'alex' %h %p");
        let mut t = SshTarget {
            host: "srv.example.com".into(),
            port: 22,
            user: "u".into(),
            key: None,
            path: "/".into(),
            jumps: Vec::new(),
            alias: None,
            global_known_hosts: None,
            proxy_command: None,
            proxy_relay: Some(relay.clone()),
            host_key_alias: None,
        };
        let c = ssh_command(&t, &[PathBuf::from("/c/kh")], None);
        assert!(c.contains(&format!("ProxyCommand={relay}")), "{c:?}");
        // With a jump host: the relay is the jump host's way, % doubled once more.
        t.jumps = vec![SshHop { host: "jump.example.com".into(), port: 22, user: "j".into(), key: None, alias: None, proxy_command: None }];
        let c = ssh_command(&t, &[PathBuf::from("/c/kh")], None);
        let pc = c.iter().find(|a| a.starts_with("ProxyCommand=")).unwrap();
        assert!(pc.contains("--proxy-relay http '\\''proxy.example.net'\\'' 3128 '\\''alex'\\'' %%h %%p"), "{pc}");
        assert!(pc.contains("'-W' 'srv.example.com:22'"), "{pc}");
        // A host of ~/.ssh/config as the first connection decides its own way.
        t.jumps[0].alias = Some("bastion".into());
        let c = ssh_command(&t, &[PathBuf::from("/c/kh")], None);
        assert!(!c.join(" ").contains("--proxy-relay"), "{c:?}");
        assert_eq!(relay_answer("alex", "proxy.example.net", 3128, Zeroizing::new("pw".into())).host, "proxy:proxy.example.net:3128");
        assert!(is_password_prompt("alex@proxy:proxy.example.net:3128's password: ", "alex", "proxy:proxy.example.net:3128"));
    }

    #[test]
    fn ssh_command_has_no_password() {
        let t = SshTarget { host: "srv".into(), port: 2222, user: "u".into(), key: Some("/k/id".into()), path: "/var/www/it's".into(), jumps: Vec::new(), alias: None, global_known_hosts: None, proxy_command: None, proxy_relay: None, host_key_alias: None };
        let kh = [PathBuf::from("/c/rolid scp/known_hosts"), PathBuf::from("/h/.ssh/known_hosts")];
        let c = ssh_command(&t, &kh, Some((Path::new("/usr/bin/rolidscp"), Path::new("/run/x/s"), "tok")));
        let joined = c.join(" ");
        assert!(joined.contains("StrictHostKeyChecking=yes"));
        assert!(joined.contains(r#"UserKnownHostsFile="/c/rolid scp/known_hosts" "/h/.ssh/known_hosts""#));
        assert!(joined.contains("SSH_ASKPASS=/usr/bin/rolidscp"));
        assert!(joined.contains("-i /k/id"));
        assert_eq!(c[c.len() - 2], "srv");
        assert!(c.last().unwrap().ends_with(r"sh '/var/www/it'\''s'"));
        let plain = ssh_command(&t, &[PathBuf::from("/kh")], None);
        assert_eq!(known_hosts_option(&[PathBuf::from(r#"/a"b\c%d"#)]), r#"UserKnownHostsFile="/a\"b\\c%%d""#);
        assert_eq!(plain[0], "ssh");
        assert!(!plain.join(" ").contains("SSH_ASKPASS"));
    }

    #[test]
    fn terminal_arguments() {
        let cmd = vec!["ssh".to_string(), "x".to_string()];
        assert_eq!(terminal_args("/usr/bin/x-terminal-emulator", &cmd), ["-e", "ssh", "x"]);
        assert_eq!(terminal_args("gnome-terminal", &cmd), ["--", "ssh", "x"]);
        assert_eq!(terminal_args("xfce4-terminal", &cmd), ["-x", "ssh", "x"]);
        assert_eq!(terminal_args("kitty", &cmd), ["ssh", "x"]);
        assert_eq!(terminal_args("wezterm", &cmd), ["start", "--", "ssh", "x"]);
        assert!(terminal_args("xterm", &[]).is_empty());
    }

    #[test]
    fn answers_once_and_only_the_right_question() {
        let a = |user: &str, host: &str, pw: &str| Answer { user: user.into(), host: host.into(), password: Zeroizing::new(pw.into()) };
        let o = offer(vec![a("user", "127.0.0.1", "secret password"), a("hop", "jump.example", "jump password")]).unwrap();
        let sock = o.socket.clone();
        // A wrong token, another question: nothing.
        assert!(ask_application(&sock, "bad", "user@127.0.0.1's password: ").is_none());
        assert!(ask_application(&sock, &o.token, "Enter passphrase for key 'x': ").is_none());
        assert!(ask_application(&sock, &o.token, "other@jump.example's password: ").is_none());
        // The password questions: each password, once.
        assert_eq!(ask_application(&sock, &o.token, "hop@jump.example's password: ").as_deref().map(|s| s.as_str()), Some("jump password"));
        assert!(ask_application(&sock, &o.token, "hop@jump.example's password: ").is_none());
        assert_eq!(ask_application(&sock, &o.token, "user@127.0.0.1's password: ").as_deref().map(|s| s.as_str()), Some("secret password"));
        assert!(ask_application(&sock, &o.token, "user@127.0.0.1's password: ").is_none());
        // The socket and its folder are gone.
        for _ in 0..50 {
            if !sock.parent().unwrap().exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!sock.parent().unwrap().exists());
    }
}
