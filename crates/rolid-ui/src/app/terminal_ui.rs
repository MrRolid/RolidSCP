//! Ctrl+P: a terminal in the active panel's folder; on a server `ssh` into
//! the folder, with the saved password passed by the SSH_ASKPASS helper
//! (see `crate::terminal`).

use rolid_config::PasswordStore;

use super::{App, Dialog};
use crate::dialog;
use crate::look::Role;
use crate::terminal::{self, SshHop, SshTarget};

/// A terminal to open on a server.
#[derive(Clone)]
pub struct TermRequest {
    target: SshTarget,
    /// The lists of known servers ssh checks against (the same as the panel).
    known_hosts: Vec<std::path::PathBuf>,
    /// Saved profiles of the server and its jump hosts, in the order of
    /// `target` then `target.jumps` (their passwords may be in the vault).
    profiles: Vec<Option<String>>,
    /// For the dialogs.
    name: String,
    /// The proxy of the first connection and the vault entry of its password (ADR 0013).
    proxy: Option<(rolid_config::ProxyConfig, String)>,
}

/// The production server question before the terminal opens.
pub struct TermConfirm {
    req: TermRequest,
}

/// How the terminal reaches `t` and the lists of known servers it checks:
/// a saved server without `~/.ssh/config`, a host of the file by its name,
/// with the lists the file names as the panel uses them (ADR 0011).
fn ssh_target(t: &rolid_config::RemoteTarget, path: String) -> Result<(SshTarget, Vec<std::path::PathBuf>), String> {
    let file = rolid_config::approved_commands_path();
    ssh_target_in(t, path, &crate::ssh_hosts::read(), &crate::ssh_hosts::env(), &|c| rolid_config::command_approved(&file, c))
}

/// [`ssh_target`] with the file and the confirmed commands given. A
/// `ProxyCommand` of the file must be confirmed in its exact text (ADR 0012).
fn ssh_target_in(
    t: &rolid_config::RemoteTarget,
    path: String,
    cfg: &rolid_ssh::ssh_config::Config,
    env: &rolid_ssh::ssh_config::Env,
    approved: &dyn Fn(&str) -> bool,
) -> Result<(SshTarget, Vec<std::path::PathBuf>), String> {
    // The command ssh is given: a saved server's as typed (ssh expands its
    // % tokens), the file's only in the confirmed text, its % doubled.
    let command = |t: &rolid_config::RemoteTarget| -> Result<Option<String>, String> {
        let Some(alias) = &t.ssh_config else {
            return Ok(t.proxy_command.clone().filter(|c| !c.trim().is_empty() && !c.trim().eq_ignore_ascii_case("none")));
        };
        match cfg.resolve(alias, env).proxy_command {
            None => Ok(None),
            Some(c) if approved(&c) => Ok(Some(c.replace('%', "%%"))),
            Some(_) => Err(tr!(
                "The ProxyCommand of {host} in ~/.ssh/config has not been confirmed yet: connect to it in a panel first and confirm the command.",
                host = alias.clone()
            )),
        }
    };
    let mut user_lists: Option<Vec<std::path::PathBuf>> = None;
    let mut global: Option<Vec<std::path::PathBuf>> = None;
    if let Some(alias) = &t.ssh_config {
        let h = cfg.resolve(alias, env);
        user_lists = h.user_known_hosts;
        global = h.global_known_hosts;
    }
    let mut jumps = Vec::new();
    for j in t.jumps() {
        jumps.push(SshHop {
            host: j.host.clone(),
            port: j.port,
            user: j.user.clone(),
            key: j.key_path.clone(),
            alias: j.ssh_config.clone(),
            proxy_command: command(j)?,
        });
    }
    let known_hosts = match user_lists {
        Some(l) => std::iter::once(terminal::own_known_hosts()).chain(l).collect(),
        None => terminal::known_hosts(),
    };
    let target = SshTarget {
        host: t.host.clone(),
        port: t.port,
        user: t.user.clone(),
        key: t.key_path.clone(),
        path,
        jumps,
        alias: t.ssh_config.clone(),
        global_known_hosts: global,
        proxy_command: command(t)?,
        proxy_relay: None,
        host_key_alias: None,
    };
    Ok((target, known_hosts))
}

/// Way `way` of `t` (0: the first) as a target of one way, for ssh.
pub(super) fn way_target(t: &rolid_config::RemoteTarget, way: usize) -> rolid_config::RemoteTarget {
    let chosen = match way {
        0 => t,
        n => t.ways.get(n - 1).unwrap_or(t),
    };
    rolid_config::RemoteTarget { ways: Vec::new(), ..chosen.clone() }
}

/// The name the terminal checks the server key under: the first way's, for
/// a saved server with several ways (ADR 0025).
pub(super) fn key_alias(t: &rolid_config::RemoteTarget) -> Option<String> {
    (!t.ways.is_empty() && t.ssh_config.is_none()).then(|| rolid_ssh::hostkeys::host_port(&t.host, t.port))
}

/// Where the short TCP check of a way connects: the first connection that
/// leaves this computer (the farthest jump host, or the proxy); `None` for a
/// proxy command, which cannot be checked and counts as answering.
pub(super) fn check_address(t: &rolid_config::RemoteTarget, default_proxy: Option<&rolid_config::ProxyConfig>) -> Option<(String, u16)> {
    let has_command = |t: &rolid_config::RemoteTarget| t.proxy_command.as_deref().is_some_and(|c| !c.trim().is_empty() && !c.trim().eq_ignore_ascii_case("none"));
    let first = t.jumps().last().copied().unwrap_or(t);
    if has_command(t) || has_command(first) {
        return None;
    }
    if let Some((p, _)) = super::link_ui::effective_proxy(t, default_proxy) {
        return Some((p.host, p.port));
    }
    Some((first.host.clone(), first.port))
}

/// The first way whose check answers, every way but the last within
/// [`rolid_ssh::WAY_LIMIT`]; the last is taken without a check.
pub(super) async fn choose_way(checks: Vec<Option<(String, u16)>>) -> usize {
    let last = checks.len().saturating_sub(1);
    for (i, c) in checks.into_iter().enumerate() {
        let Some((host, port)) = c.filter(|_| i < last) else { return i };
        if let Ok(Ok(_)) = tokio::time::timeout(rolid_ssh::WAY_LIMIT, tokio::net::TcpStream::connect((host.as_str(), port))).await {
            return i;
        }
        tracing::info!("terminal: the way {} ({host}:{port}) does not answer, the next way is tried", i + 1);
    }
    last
}

impl App {
    /// Ctrl+P.
    pub(super) fn open_terminal(&mut self) {
        let at = self.active_ref();
        let Some(p) = self.pane(at) else { return };
        // Inside an archive: the folder the archive is in.
        let mut outer = p.archive.as_deref();
        while let Some(b) = outer.and_then(|a| a.back_archive.as_deref()) {
            outer = Some(b);
        }
        let (remote, path) = match outer {
            Some(a) => (a.back_remote.clone(), a.back_path.clone()),
            None => (p.remote.clone(), p.path.clone()),
        };
        let Some(r) = remote else {
            let dir = if std::path::Path::new(&path).is_dir() { path } else { dirs::home_dir().map(|h| h.to_string_lossy().into_owned()).unwrap_or_else(|| "/".into()) };
            self.launch_terminal(Vec::new(), Some(dir));
            return;
        };
        // Several ways (ADR 0025): the panel's way, or the first that answers.
        if !r.target.ways.is_empty() {
            if let Some(w) = self.pane_link(at).filter(|l| l.state().is_up()).and_then(|l| l.way()) {
                return self.terminal_by_way(r, path, w);
            }
            let default = self.settings.default_proxy.clone();
            let checks: Vec<_> = (0..=r.target.ways.len()).map(|i| check_address(&way_target(&r.target, i), default.as_ref())).collect();
            self.last_error = Some(tr!("Opening the terminal: looking for a way to the server…"));
            self.spawn(async move {
                let way = choose_way(checks).await;
                super::Msg::TermWay { remote: Box::new(r), path, way }
            });
            return;
        }
        self.terminal_by_way(r, path, 0);
    }

    /// Ctrl+P on a server, by way `way` of it (0: the first).
    pub(super) fn terminal_by_way(&mut self, r: crate::pane::RemoteInfo, path: String, way: usize) {
        if self.last_error.as_deref() == Some(tr!("Opening the terminal: looking for a way to the server…").as_str()) {
            self.last_error = None;
        }
        let alias = key_alias(&r.target);
        let r = crate::pane::RemoteInfo { target: way_target(&r.target, way), ..r };
        let name = r.name.clone().unwrap_or_else(|| format!("{}@{}", r.target.user, r.target.host));
        let (target, known_hosts) = match ssh_target(&r.target, path) {
            Ok(x) => x,
            Err(e) => {
                self.last_error = Some(e);
                return;
            }
        };
        let mut target = target;
        target.host_key_alias = alias;
        // The first connection through a SOCKS5 or HTTP proxy: this program
        // as the relay, as in the panel (ADR 0013).
        let proxy = super::link_ui::effective_proxy(&r.target, self.settings.default_proxy.as_ref());
        let first = r.target.jumps().last().copied().unwrap_or(&r.target);
        let proxy = proxy.filter(|_| first.ssh_config.is_none() && first.proxy_command.as_deref().is_none_or(|c| c.trim().is_empty()));
        if let Some((c, _)) = &proxy {
            match std::env::current_exe() {
                Ok(exe) => target.proxy_relay = Some(terminal::relay_command(&exe, c)),
                Err(e) => {
                    self.last_error = Some(tr!("Cannot open a terminal: {error}", error = e.to_string()));
                    return;
                }
            }
        }
        let req = TermRequest {
            target,
            known_hosts,
            profiles: std::iter::once(r.target.profile.clone()).chain(r.target.jumps().iter().map(|j| j.profile.clone())).collect(),
            name,
            proxy,
        };
        if r.production {
            self.dialog = Dialog::TermConfirm(Box::new(TermConfirm { req }));
        } else {
            self.terminal_with_password(req);
        }
    }

    /// The saved passwords (of the server and its jump hosts) from the vault,
    /// unlocking it first; without them ssh asks itself.
    fn terminal_with_password(&mut self, req: TermRequest) {
        let saved = |a: &App, id: &Option<String>| {
            id.as_deref().and_then(|id| a.profiles.get(id)).is_some_and(|p| p.save_password && p.password_store == PasswordStore::Vault)
        };
        let proxy_saved = req.proxy.as_ref().is_some_and(|(c, id)| c.user.is_some() && c.save_password && !id.is_empty());
        if !req.profiles.iter().any(|id| saved(self, id)) && !proxy_saved {
            self.launch_ssh(req, Vec::new());
            return;
        }
        let (ok_req, cancel_req) = (req.clone(), req.clone());
        let reason = tr!("The saved password for “{name}” will be passed to the terminal.", name = req.name.as_str());
        self.with_vault(
            reason,
            Box::new(move |a: &mut App| {
                let hosts = std::iter::once((ok_req.target.user.clone(), ok_req.target.host.clone()))
                    .chain(ok_req.target.jumps.iter().map(|j| (j.user.clone(), j.host.clone())));
                let mut answers: Vec<terminal::Answer> = ok_req
                    .profiles
                    .iter()
                    .zip(hosts)
                    .filter(|(id, _)| saved(a, id))
                    .filter_map(|(id, (user, host))| {
                        a.vault_password(id.as_deref()?).map(|password| terminal::Answer { user, host, password })
                    })
                    .collect();
                if let Some((c, id)) = ok_req.proxy.as_ref().filter(|_| proxy_saved) {
                    if let (Some(user), Some(pw)) = (&c.user, a.vault_password(id)) {
                        answers.push(terminal::relay_answer(user, &c.host.to_lowercase(), c.port, pw));
                    }
                }
                a.launch_ssh(ok_req, answers);
            }),
            Some(Box::new(move |a: &mut App| a.launch_ssh(cancel_req, Vec::new()))),
        );
    }

    fn launch_ssh(&mut self, req: TermRequest, answers: Vec<terminal::Answer>) {
        if terminal::find_program("ssh").is_none() {
            self.last_error = Some(tr!("Cannot open a terminal on the server: the ssh program is not installed."));
            return;
        }
        let kh = req.known_hosts.clone();
        let offer = if answers.is_empty() {
            None
        } else {
            match terminal::offer(answers) {
                Ok(o) => Some(o),
                Err(e) => {
                    // The terminal still opens; ssh asks for the password itself.
                    tracing::warn!("askpass: {e}");
                    None
                }
            }
        };
        let exe = std::env::current_exe().ok();
        let askpass = match (&offer, &exe) {
            (Some(o), Some(exe)) => Some((exe.as_path(), o.socket.as_path(), o.token.as_str())),
            _ => None,
        };
        let cmd = terminal::ssh_command(&req.target, &kh, askpass);
        self.launch_terminal(cmd, None);
    }

    fn launch_ssh_failed(&mut self, why: String) {
        self.last_error = Some(tr!("Cannot open a terminal: {error}", error = why));
    }

    /// Start the system terminal (with `cmd`, or a shell in `dir`).
    fn launch_terminal(&mut self, cmd: Vec<String>, dir: Option<String>) {
        let Some(term) = terminal::find_terminal() else {
            self.last_error = Some(tr!("No terminal program found. Set the TERMINAL environment variable or install one (e.g. xterm)."));
            return;
        };
        let mut c = std::process::Command::new(&term);
        c.args(terminal::terminal_args(&term.to_string_lossy(), &cmd));
        if let Some(d) = &dir {
            c.current_dir(d);
        }
        c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        match c.spawn() {
            Ok(mut child) => {
                // Collect the exit status (no zombie process).
                std::thread::spawn(move || child.wait());
            }
            Err(e) => self.launch_ssh_failed(format!("{}: {e}", term.display())),
        }
    }

    pub(super) fn term_confirm_ui(&mut self, ctx: &eframe::egui::Context) {
        let Dialog::TermConfirm(d) = &self.dialog else { return };
        let name = d.req.name.clone();
        let mut choice = None;
        dialog::window("term-production", tr!("Terminal on a production server")).icon(Role::Open).danger(true).show(ctx, |ui| {
            dialog::warn(ui, tr!("“{name}” is a production server. Commands typed in the terminal take effect immediately.", name = name.as_str()), true);
            dialog::warn(ui, tr!("⚠ PRODUCTION SERVER: Enter is disabled, confirm with the button."), true);
            let b = dialog::buttons(ui, [dialog::confirm(Role::Open, tr!("Open terminal"), true), dialog::cancel()]);
            if b[0] {
                choice = Some(true);
            } else if b[1] {
                choice = Some(false);
            }
        });
        if let Some(open) = choice {
            let Dialog::TermConfirm(d) = std::mem::replace(&mut self.dialog, Dialog::None) else { return };
            if open {
                self.terminal_with_password(d.req);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rolid_config::RemoteTarget;

    #[test]
    fn a_saved_server_and_a_host_of_the_file_reach_the_terminal_as_they_are() {
        let jump = RemoteTarget { profile: Some("j".into()), host: "jump.example.com".into(), port: 22, user: "alex".into(), key_path: None, jump: None, ssh_config: None, proxy_command: None, proxy: Default::default(), ways: Vec::new() };
        let saved = RemoteTarget { profile: Some("s".into()), host: "srv.example.com".into(), jump: Some(Box::new(jump.clone())), ..jump.clone() };
        let (t, kh) = ssh_target(&saved, "/".into()).unwrap();
        assert_eq!((t.alias.as_deref(), t.jumps[0].alias.as_deref()), (None, None));
        assert_eq!(kh, terminal::known_hosts());
        let hop = RemoteTarget { ssh_config: Some("bastion".into()), profile: None, ..jump };
        let file = RemoteTarget { ssh_config: Some("web".into()), profile: None, jump: Some(Box::new(hop)), ..saved };
        let (t, _) = ssh_target(&file, "/".into()).unwrap();
        assert_eq!((t.alias.as_deref(), t.jumps[0].alias.as_deref()), (Some("web"), Some("bastion")));
    }

    fn server_with_ways() -> RemoteTarget {
        let base = RemoteTarget { profile: Some("s".into()), host: "10.0.0.5".into(), port: 2222, user: "alex".into(), key_path: None, jump: None, ssh_config: None, proxy_command: None, proxy: Default::default(), ways: Vec::new() };
        let jump = RemoteTarget { profile: Some("j".into()), host: "jump.example.com".into(), port: 22, ..base.clone() };
        let px = rolid_config::ProxyConfig { kind: rolid_config::ProxyKind::Socks5, host: "proxy.example.net".into(), port: 1080, ..Default::default() };
        RemoteTarget {
            ways: vec![
                RemoteTarget { jump: Some(Box::new(jump)), ..base.clone() },
                RemoteTarget { host: "srv.example.com".into(), port: 443, proxy: rolid_config::ProxyChoice::Own(Box::new(px)), ..base.clone() },
                RemoteTarget { host: "srv.example.com".into(), port: 22, proxy_command: Some("nc %h %p".into()), ..base.clone() },
            ],
            ..base
        }
    }

    #[test]
    fn the_terminal_goes_the_chosen_way_and_checks_the_key_under_the_servers_name() {
        let t = server_with_ways();
        assert_eq!(key_alias(&t).as_deref(), Some("[10.0.0.5]:2222"));
        let first = way_target(&t, 0);
        assert!((first.host.as_str(), first.ways.is_empty(), first.jump.is_none()) == ("10.0.0.5", true, true));
        let through_jump = way_target(&t, 1);
        let (st, _) = ssh_target(&through_jump, "/".into()).unwrap();
        assert_eq!((st.host.as_str(), st.port, st.jumps[0].host.as_str()), ("10.0.0.5", 2222, "jump.example.com"));
        let cmd = way_target(&t, 3);
        assert_eq!((cmd.host.as_str(), cmd.proxy_command.as_deref()), ("srv.example.com", Some("nc %h %p")));
        // One way: no alias, as in 0.9.2.
        assert_eq!(key_alias(&RemoteTarget { ways: Vec::new(), ..t }), None);
    }

    #[test]
    fn the_check_of_a_way_goes_to_its_first_connection() {
        let t = server_with_ways();
        let def = rolid_config::ProxyConfig { kind: rolid_config::ProxyKind::Http, host: "default.example.net".into(), port: 3128, ..Default::default() };
        assert_eq!(check_address(&way_target(&t, 0), Some(&def)), Some(("default.example.net".into(), 3128)), "the default proxy");
        assert_eq!(check_address(&way_target(&t, 0), None), Some(("10.0.0.5".into(), 2222)));
        assert_eq!(check_address(&way_target(&t, 1), None), Some(("jump.example.com".into(), 22)));
        assert_eq!(check_address(&way_target(&t, 2), Some(&def)), Some(("proxy.example.net".into(), 1080)));
        assert_eq!(check_address(&way_target(&t, 3), Some(&def)), None, "a proxy command is not checked");
    }

    #[tokio::test]
    async fn without_a_connection_the_first_way_that_answers_is_taken() {
        let listening = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let open = ("127.0.0.1".to_string(), listening.local_addr().unwrap().port());
        let refused = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            ("127.0.0.1".to_string(), l.local_addr().unwrap().port())
        };
        // Dropped packets: a listening socket with a full queue.
        let sock = tokio::net::TcpSocket::new_v4().unwrap();
        sock.bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let hole_l = sock.listen(0).unwrap();
        let hole_addr = hole_l.local_addr().unwrap();
        let mut held = Vec::new();
        while let Ok(Ok(s)) = tokio::time::timeout(std::time::Duration::from_millis(300), tokio::net::TcpStream::connect(hole_addr)).await {
            held.push(s);
        }
        let hole = ("127.0.0.1".to_string(), hole_addr.port());
        let t = std::time::Instant::now();
        assert_eq!(choose_way(vec![Some(refused.clone()), Some(open.clone())]).await, 1);
        assert!(t.elapsed() < std::time::Duration::from_secs(1));
        let t = std::time::Instant::now();
        assert_eq!(choose_way(vec![Some(hole.clone()), Some(open.clone()), Some(refused.clone())]).await, 1);
        let took = t.elapsed();
        assert!(took >= std::time::Duration::from_millis(2800) && took < std::time::Duration::from_secs(5), "{took:?}");
        assert_eq!(choose_way(vec![Some(open.clone()), Some(refused.clone())]).await, 0);
        assert_eq!(choose_way(vec![Some(refused.clone()), None, Some(open.clone())]).await, 1, "a proxy command counts as answering");
        assert_eq!(choose_way(vec![Some(refused.clone()), Some(refused.clone())]).await, 1, "the last is taken without a check");
        drop((held, hole_l, listening));
    }

    #[test]
    fn the_terminal_runs_a_command_of_the_file_only_when_confirmed() {
        use rolid_ssh::ssh_config::{Config, Env};
        let env = Env { home: "/home/alex".into(), local_user: "alex".into() };
        let cfg = Config::parse("Host p\n  HostName p.example.com\n  ProxyCommand nc %h %p # 100%%\n", std::path::Path::new("/home/alex/.ssh/config"), &env);
        let t = RemoteTarget { profile: None, host: "p.example.com".into(), port: 22, user: "alex".into(), key_path: None, jump: None, ssh_config: Some("p".into()), proxy_command: None, proxy: Default::default(), ways: Vec::new() };
        let expanded = "nc p.example.com 22 # 100%";
        assert!(ssh_target_in(&t, "/".into(), &cfg, &env, &|_| false).is_err(), "not confirmed: no terminal");
        let (st, _) = ssh_target_in(&t, "/".into(), &cfg, &env, &|c| c == expanded).unwrap();
        // ssh expands % once more: the confirmed text goes with % doubled.
        assert_eq!(st.proxy_command.as_deref(), Some("nc p.example.com 22 # 100%%"));
        // A saved server: its command as typed.
        let saved = RemoteTarget { ssh_config: None, profile: Some("s".into()), proxy_command: Some("nc %h %p".into()), ..t };
        let (st, _) = ssh_target_in(&saved, "/".into(), &cfg, &env, &|_| false).unwrap();
        assert_eq!(st.proxy_command.as_deref(), Some("nc %h %p"));
    }
}
