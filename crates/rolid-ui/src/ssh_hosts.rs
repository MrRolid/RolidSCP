//! The hosts of `~/.ssh/config` as a read-only group of the server manager
//! (ADR 0010). The file is read again when the manager opens and on every
//! connection to such a host; it is never written.

use std::path::{Path, PathBuf};

use rolid_config::{Profile, RemoteTarget};
use rolid_ssh::ssh_config::{Config, Env, Note, NoteKind};
use rolid_ssh::ConnectParams;


/// `ProxyJump` chains longer than this are a loop.
const MAX_DEPTH: usize = 8;

/// `~/.ssh/config` of the user running the program.
pub fn config_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".ssh").join("config"))
}

/// Home and local user, for `~` and `%d %u`.
pub fn env() -> Env {
    Env { home: dirs::home_dir().unwrap_or_default(), local_user: crate::app::default_user() }
}

/// The file as it is now (empty when there is none).
pub fn read() -> Config {
    match config_path() {
        Some(p) => Config::read(&p, &env()),
        None => Config::default(),
    }
}

/// The group of the user's own `~/.ssh/config`.
pub fn load_own() -> Group {
    match config_path() {
        Some(p) => load(&p, &env()),
        None => Group::default(),
    }
}

/// "user@host:port", with " via …" for each jump host, for the manager.
pub fn route_text(t: &RemoteTarget) -> String {
    let one = |t: &RemoteTarget| if t.port == 22 { format!("{}@{}", t.user, t.host) } else { format!("{}@{}:{}", t.user, t.host, t.port) };
    let mut s = one(t);
    for j in t.jumps() {
        s.push_str(" ← ");
        s.push_str(&one(j));
    }
    s
}

/// One host of the group.
#[derive(Debug, Clone)]
pub struct Entry {
    pub alias: String,
    /// Where it connects, or why it cannot be used.
    pub target: Result<RemoteTarget, String>,
    /// What was skipped or ignored for it, in words (shown under the host).
    pub notes: Vec<String>,
}

/// The group "From ~/.ssh/config".
#[derive(Debug, Clone, Default)]
pub struct Group {
    pub hosts: Vec<Entry>,
    /// Problems of the files (a line that cannot be read, a loop of Include).
    pub problems: Vec<String>,
}

/// Reads the group from `path`; keywords the program does not take go to
/// the log, once per read.
pub fn load(path: &Path, env: &Env) -> Group {
    let cfg = Config::read(path, env);
    let mut logged: Vec<String> = Vec::new();
    let hosts = cfg
        .hosts()
        .into_iter()
        .map(|alias| {
            let h = cfg.resolve(&alias, env);
            let mut notes = Vec::new();
            for n in &h.notes {
                match &n.kind {
                    NoteKind::Unknown(k) => {
                        if !logged.contains(k) {
                            tracing::info!(keyword = %k, file = %n.file.display(), line = n.line, "~/.ssh/config: keyword not used by RolidSCP");
                            logged.push(k.clone());
                        }
                    }
                    _ => notes.push(note_text(n)),
                }
            }
            Entry { target: target(&cfg, &alias, env), alias, notes }
        })
        .collect();
    let problems = cfg.notes.iter().map(note_text).collect();
    Group { hosts, problems }
}

/// Where `alias` connects, with the jump hosts of `ProxyJump` (each
/// resolved through the file too, as `ssh -J` does).
pub fn target(cfg: &Config, alias: &str, env: &Env) -> Result<RemoteTarget, String> {
    resolve(cfg, alias, env, true, &mut Vec::new())
}

/// `ProxyJump a,b` goes as `ssh -J a,b`: `a` with its own `ProxyJump` of the
/// file, `b` through `a` (its own `ProxyJump` does not count).
fn resolve(cfg: &Config, alias: &str, env: &Env, own_jump: bool, path: &mut Vec<String>) -> Result<RemoteTarget, String> {
    if path.iter().any(|a| a == alias) {
        return Err(tr!("The jump hosts of {host} in ~/.ssh/config go in a loop.", host = path[0].clone()));
    }
    if path.len() >= MAX_DEPTH {
        return Err(tr!("{host} in ~/.ssh/config has too many jump hosts.", host = path[0].clone()));
    }
    let h = cfg.resolve(alias, env);
    path.push(alias.to_owned());
    let mut prev: Option<Box<RemoteTarget>> = None;
    if own_jump {
        for (i, hop) in h.proxy_jump.iter().enumerate() {
            let mut t = resolve(cfg, &hop.host, env, i == 0, path)?;
            if let Some(u) = &hop.user {
                t.user = u.clone();
            }
            if let Some(p) = hop.port {
                t.port = p;
            }
            if i > 0 {
                t.jump = prev.take();
            }
            prev = Some(Box::new(t));
        }
    }
    path.pop();
    Ok(RemoteTarget {
        profile: None,
        host: h.host_name,
        port: h.port,
        user: h.user,
        key_path: None,
        jump: prev,
        ssh_config: Some(alias.to_owned()),
        proxy_command: None,
        // The file decides the way (ADR 0013): no default proxy of Settings.
        proxy: rolid_config::ProxyChoice::None,
        // A host of the file has the one way the file gives (ADR 0025).
        ways: Vec::new(),
    })
}

/// The settings of the file that are not in the target: key files, the
/// name of the key, the time limit and the lists of known servers (read
/// only).
/// A `ProxyCommand` of the file runs only when `approved` says the user
/// confirmed exactly its text (ADR 0012).
pub fn apply(p: &mut ConnectParams, cfg: &Config, alias: &str, env: &Env, approved: &dyn Fn(&str) -> bool) {
    let h = cfg.resolve(alias, env);
    p.proxy_command = h.proxy_command.as_ref().map(|c| rolid_ssh::ProxyCommand { command: c.clone(), approved: approved(c) });
    if !h.identity_files.is_empty() {
        p.identity_files = h.identity_files;
    }
    if h.identities_only {
        p.skip_agent = true;
    }
    p.host_key_alias = h.host_key_alias;
    p.connect_timeout = h.connect_timeout;
    if let Some(l) = h.user_known_hosts {
        p.known_hosts_read = l;
    }
    if let Some(l) = h.global_known_hosts {
        p.known_hosts_system = l;
    }
}

/// A note in words, with the file and line.
pub fn note_text(n: &Note) -> String {
    let what = match &n.kind {
        NoteKind::MatchExecSkipped => tr!("a “Match exec” block was skipped: it would run a command"),
        NoteKind::MatchUnsupported(c) => tr!("a “Match {criterion}” block was skipped: not supported", criterion = c.clone()),
        NoteKind::Weakening { keyword, value } => {
            tr!("“{setting}” ignored: it would weaken the check of server keys", setting = format!("{keyword} {value}"))
        }
        NoteKind::Unknown(k) => tr!("“{keyword}” is not used by RolidSCP", keyword = k.clone()),
        NoteKind::BadLine(why) => tr!("line not understood: {reason}", reason = why.clone()),
        NoteKind::Unreadable(e) => tr!("cannot read the file: {error}", error = e.clone()),
        NoteKind::IncludeTooDeep => tr!("Include nested too deep (a loop?)"),
    };
    let file = shown(&n.file, dirs::home_dir().as_deref());
    if n.line > 0 {
        format!("{file}:{}: {what}", n.line)
    } else {
        format!("{file}: {what}")
    }
}

/// A path under the home folder as `~/…`.
fn shown(p: &Path, home: Option<&Path>) -> String {
    match home.and_then(|h| p.strip_prefix(h).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => p.display().to_string(),
    }
}

/// "Save as server": a saved server with the address, port, user and the
/// first key file of the host. Its jump hosts are saved too, or the saved
/// servers already going to the same place are used. From then on the file
/// does not change it. Returns the new servers, the host's own last.
///
/// A saved server's command runs without a question, so a `ProxyCommand` of
/// the file is copied only when the user has confirmed exactly it (ADR 0012).
pub fn to_profiles(cfg: &Config, env: &Env, t: &RemoteTarget, name: &str, saved: &[Profile], approved: &dyn Fn(&str) -> bool) -> Result<Vec<Profile>, String> {
    let mut new = Vec::new();
    save_one(cfg, env, t, Some(name), saved, &mut new, approved)?;
    Ok(new)
}

fn save_one(
    cfg: &Config,
    env: &Env,
    t: &RemoteTarget,
    name: Option<&str>,
    saved: &[Profile],
    new: &mut Vec<Profile>,
    approved: &dyn Fn(&str) -> bool,
) -> Result<String, String> {
    let jump = match t.jump.as_deref() {
        Some(j) => Some(save_one(cfg, env, j, None, saved, new, approved)?),
        None => None,
    };
    let proxy_command = match t.ssh_config.as_deref().and_then(|a| cfg.resolve(a, env).proxy_command) {
        // Saved as typed text: its % would be read as tokens again.
        Some(c) if approved(&c) => Some(c.replace('%', "%%")),
        Some(_) => {
            return Err(tr!(
                "{host} uses a ProxyCommand that has not been confirmed yet: connect to it first and confirm the command, then save it.",
                host = t.ssh_config.clone().unwrap_or_default()
            ))
        }
        None => None,
    };
    if name.is_none() {
        let same = |p: &&Profile| p.host == t.host && p.port == t.port && p.user == t.user && p.jump == jump;
        if let Some(p) = saved.iter().chain(new.iter()).find(same) {
            return Ok(p.id.clone());
        }
    }
    let key_path = t
        .ssh_config
        .as_deref()
        .and_then(|a| cfg.resolve(a, env).identity_files.into_iter().next())
        .map(|p| p.to_string_lossy().into_owned())
        .or_else(|| t.key_path.clone());
    let p = Profile {
        id: rolid_config::new_id(),
        name: name.map(str::to_owned).or_else(|| t.ssh_config.clone()).unwrap_or_else(|| t.host.clone()),
        host: t.host.clone(),
        port: t.port,
        user: t.user.clone(),
        key_path,
        jump,
        proxy_command,
        ..Default::default()
    };
    let id = p.id.clone();
    new.push(p);
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(home: &Path) -> Env {
        Env { home: home.to_path_buf(), local_user: "alex".into() }
    }

    fn write(home: &Path, text: &str) -> PathBuf {
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        let p = home.join(".ssh/config");
        std::fs::write(&p, text).unwrap();
        p
    }

    const FILE: &str = "Host web\n  HostName web.example.com\n  User deploy\n  ProxyJump bastion\n\
                        Host bastion\n  HostName bastion.example.net\n  User jump\n  Port 2222\n  IdentityFile ~/.ssh/id_bastion\n\
                        Host chain\n  HostName chain.example.org\n  ProxyJump alex@bastion:2200,gw\n\
                        Host gw\n  HostName gw.example.org\n  ProxyJump web\n\
                        Host loop1\n  ProxyJump loop2\nHost loop2\n  ProxyJump loop1\n\
                        Host lab\n  HostName lab.example.com\n  StrictHostKeyChecking no\n  ControlMaster auto\n\
                        Match exec \"true\"\n  User other\n\
                        Host *\n  ServerAliveInterval 30\n";

    #[test]
    fn a_host_resolves_with_its_jump_hosts_through_the_file() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let cfg = Config::read(&write(d.path(), FILE), &e);
        let t = target(&cfg, "web", &e).unwrap();
        assert_eq!((t.host.as_str(), t.port, t.user.as_str(), t.ssh_config.as_deref()), ("web.example.com", 22, "deploy", Some("web")));
        assert_eq!(t.profile, None);
        let j = t.jump.as_deref().unwrap();
        assert_eq!((j.host.as_str(), j.port, j.user.as_str(), j.ssh_config.as_deref()), ("bastion.example.net", 2222, "jump", Some("bastion")));
        assert!(j.jump.is_none());
    }

    #[test]
    fn a_list_of_jump_hosts_goes_as_ssh_j_does() {
        // ProxyJump a,b: b is reached through a; a with its own ProxyJump of
        // the file, b without it; user and port of the list win.
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let cfg = Config::read(&write(d.path(), FILE), &e);
        let t = target(&cfg, "chain", &e).unwrap();
        let hops: Vec<(String, u16, String)> = t.jumps().iter().map(|j| (j.host.clone(), j.port, j.user.clone())).collect();
        assert_eq!(
            hops,
            [
                ("gw.example.org".to_string(), 22, "alex".to_string()),
                ("bastion.example.net".to_string(), 2200, "alex".to_string()),
            ]
        );
    }

    #[test]
    fn a_loop_of_jump_hosts_is_an_error_not_a_hang() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let cfg = Config::read(&write(d.path(), FILE), &e);
        let err = target(&cfg, "loop1", &e).unwrap_err();
        assert!(err.contains("loop1") || err.contains("loop2"), "{err}");
    }

    #[test]
    fn the_group_lists_the_hosts_with_what_was_skipped_or_ignored() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let g = load(&write(d.path(), &format!("{FILE}Host bad\n  Port x\n")), &e);
        let aliases: Vec<&str> = g.hosts.iter().map(|h| h.alias.as_str()).collect();
        assert_eq!(aliases, ["web", "bastion", "chain", "gw", "loop1", "loop2", "lab", "bad"]);
        let lab = g.hosts.iter().find(|h| h.alias == "lab").unwrap();
        let text = lab.notes.join("\n");
        assert!(text.contains("StrictHostKeyChecking no"), "{text}");
        assert!(text.contains("Match exec"), "{text}");
        assert!(!text.contains("ControlMaster"), "unknown keywords only go to the log: {text}");
        assert!(lab.target.is_ok());
        let bad = g.hosts.iter().find(|h| h.alias == "bad").unwrap();
        assert!(bad.notes.iter().any(|n| n.contains(":29")), "file and line: {:?}", bad.notes);
        assert!(g.hosts.iter().find(|h| h.alias == "loop1").unwrap().target.is_err());
    }

    #[test]
    fn no_file_is_an_empty_group_and_a_broken_one_says_where() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let g = load(&d.path().join(".ssh/config"), &e);
        assert!(g.hosts.is_empty() && g.problems.is_empty());
        let g = load(&write(d.path(), "Host a\n\"open\n"), &e);
        assert_eq!(g.hosts.len(), 1);
        assert!(g.problems.iter().any(|p| p.contains("config:2")), "{:?}", g.problems);
    }

    #[test]
    fn the_connection_takes_the_other_settings_of_the_file_read_only() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let cfg = Config::read(
            &write(
                d.path(),
                "Host k\n  HostName k.example.com\n  IdentityFile ~/.ssh/id_k\n  IdentitiesOnly yes\n  HostKeyAlias k-alias\n\
                 \x20 ConnectTimeout 4\n  UserKnownHostsFile ~/.ssh/k_hosts\n  GlobalKnownHostsFile /etc/ssh/k_global\n",
            ),
            &e,
        );
        let own = PathBuf::from("/own/known_hosts");
        let mut p = ConnectParams {
            known_hosts: Some(own.clone()),
            known_hosts_read: vec![PathBuf::from("/home/alex/.ssh/known_hosts")],
            known_hosts_system: vec![PathBuf::from("/etc/ssh/ssh_known_hosts")],
            ..Default::default()
        };
        apply(&mut p, &cfg, "k", &e, &|_| false);
        assert_eq!(p.identity_files, [d.path().join(".ssh/id_k")]);
        assert!(p.skip_agent, "IdentitiesOnly");
        assert_eq!(p.host_key_alias.as_deref(), Some("k-alias"));
        assert_eq!(p.connect_timeout, Some(std::time::Duration::from_secs(4)));
        assert_eq!(p.known_hosts, Some(own), "accepted keys still go to the program's own list");
        assert_eq!(p.known_hosts_read, [d.path().join(".ssh/k_hosts")], "UserKnownHostsFile replaces ~/.ssh/known_hosts, read only");
        assert_eq!(p.known_hosts_system, [PathBuf::from("/etc/ssh/k_global")]);
    }

    #[test]
    fn files_under_home_are_shown_with_a_tilde() {
        let home = Path::new("/home/alex");
        assert_eq!(shown(Path::new("/home/alex/.ssh/config"), Some(home)), "~/.ssh/config");
        assert_eq!(shown(Path::new("/etc/ssh/ssh_config"), Some(home)), "/etc/ssh/ssh_config");
        assert_eq!(shown(Path::new("/home/alexandra/x"), Some(home)), "/home/alexandra/x");
    }

    #[test]
    fn save_as_server_copies_the_host_and_its_jump_hosts_once() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let cfg = Config::read(&write(d.path(), FILE), &e);
        let t = target(&cfg, "web", &e).unwrap();
        let new = to_profiles(&cfg, &e, &t, "web", &[], &|_| false).unwrap();
        assert_eq!(new.len(), 2);
        let (jump, web) = (&new[0], &new[1]);
        assert_eq!((jump.host.as_str(), jump.port, jump.user.as_str()), ("bastion.example.net", 2222, "jump"));
        assert_eq!(jump.key_path.as_deref(), Some(d.path().join(".ssh/id_bastion").to_str().unwrap()));
        assert_eq!((web.name.as_str(), web.host.as_str(), web.user.as_str()), ("web", "web.example.com", "deploy"));
        assert_eq!(web.jump.as_deref(), Some(jump.id.as_str()));
        // A host of the file has one way, and so has the saved server made of it (ADR 0025).
        assert!(t.ways.is_empty());
        assert_eq!((web.all_ways().len(), jump.all_ways().len()), (1, 1));
        // A saved server going to the jump host already: used, not copied.
        let existing = new[0].clone();
        let again = to_profiles(&cfg, &e, &t, "web 2", std::slice::from_ref(&existing), &|_| false).unwrap();
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].jump.as_deref(), Some(existing.id.as_str()));
    }

    #[test]
    fn a_proxy_command_of_the_file_runs_only_in_its_confirmed_text() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let cfg = Config::read(&write(d.path(), "Host p\n  HostName p.example.com\n  ProxyCommand ssh -W %h:%p gw.example.org\n"), &e);
        let t = target(&cfg, "p", &e).expect("a host with a ProxyCommand can be used");
        assert!(t.jump.is_none());
        let expanded = "ssh -W p.example.com:22 gw.example.org";
        let mut p = ConnectParams::default();
        apply(&mut p, &cfg, "p", &e, &|_| false);
        assert_eq!(p.proxy_command, Some(rolid_ssh::ProxyCommand { command: expanded.into(), approved: false }));
        apply(&mut p, &cfg, "p", &e, &|c| c == expanded);
        assert_eq!(p.proxy_command, Some(rolid_ssh::ProxyCommand { command: expanded.into(), approved: true }));
        // Saved as a server (where it runs without a question) only once confirmed.
        assert!(to_profiles(&cfg, &e, &t, "p", &[], &|_| false).is_err());
        let saved = to_profiles(&cfg, &e, &t, "p", &[], &|c| c == expanded).unwrap();
        assert_eq!(saved[0].proxy_command.as_deref(), Some(expanded));
    }
}
