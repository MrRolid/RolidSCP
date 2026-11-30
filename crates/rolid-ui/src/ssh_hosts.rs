//! The hosts of `~/.ssh/config` as a read-only group of the server manager
//! (ADR 0010). The file is read again when the manager opens and on every
//! connection to such a host; it is never written.

// Tests first: the stubs are not used yet; removed with the implementation.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use rolid_config::{Profile, RemoteTarget};
use rolid_ssh::ssh_config::{Config, Env, Note};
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
    let _ = (path, env);
    Group::default()
}

/// Where `alias` connects, with the jump hosts of `ProxyJump` (each
/// resolved through the file too, as `ssh -J` does).
pub fn target(cfg: &Config, alias: &str, env: &Env) -> Result<RemoteTarget, String> {
    let _ = (cfg, alias, env);
    Err(String::new())
}

/// The settings of the file that are not in the target: key files, the
/// name of the key, the time limit and the lists of known servers (read
/// only).
pub fn apply(p: &mut ConnectParams, cfg: &Config, alias: &str, env: &Env) {
    let _ = (p, cfg, alias, env);
}

/// A note in words, with the file and line.
pub fn note_text(n: &Note) -> String {
    let _ = n;
    String::new()
}

/// "Save as server": a saved server with the address, port, user and the
/// first key file of the host. Its jump hosts are saved too, or the saved
/// servers already going to the same place are used. From then on the file
/// does not change it. Returns the new servers, the host's own last.
pub fn to_profiles(t: &RemoteTarget, name: &str, saved: &[Profile]) -> Vec<Profile> {
    let _ = (t, name, saved);
    Vec::new()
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
    #[ignore = "tests first (0.9.2): ~/.ssh/config in the server manager, ADR 0010"]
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
    #[ignore = "tests first (0.9.2): ~/.ssh/config in the server manager, ADR 0010"]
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
    #[ignore = "tests first (0.9.2): ~/.ssh/config in the server manager, ADR 0010"]
    fn a_loop_of_jump_hosts_is_an_error_not_a_hang() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let cfg = Config::read(&write(d.path(), FILE), &e);
        let err = target(&cfg, "loop1", &e).unwrap_err();
        assert!(err.contains("loop1") || err.contains("loop2"), "{err}");
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config in the server manager, ADR 0010"]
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
    #[ignore = "tests first (0.9.2): ~/.ssh/config in the server manager, ADR 0010"]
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
    #[ignore = "tests first (0.9.2): ~/.ssh/config in the server manager, ADR 0010"]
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
        apply(&mut p, &cfg, "k", &e);
        assert_eq!(p.identity_files, [d.path().join(".ssh/id_k")]);
        assert!(p.skip_agent, "IdentitiesOnly");
        assert_eq!(p.host_key_alias.as_deref(), Some("k-alias"));
        assert_eq!(p.connect_timeout, Some(std::time::Duration::from_secs(4)));
        assert_eq!(p.known_hosts, Some(own), "accepted keys still go to the program's own list");
        assert_eq!(p.known_hosts_read, [d.path().join(".ssh/k_hosts")], "UserKnownHostsFile replaces ~/.ssh/known_hosts, read only");
        assert_eq!(p.known_hosts_system, [PathBuf::from("/etc/ssh/k_global")]);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config in the server manager, ADR 0010"]
    fn save_as_server_copies_the_host_and_its_jump_hosts_once() {
        let d = tempfile::tempdir().unwrap();
        let e = env(d.path());
        let cfg = Config::read(&write(d.path(), FILE), &e);
        let t = target(&cfg, "web", &e).unwrap();
        let new = to_profiles(&t, "web", &[]);
        assert_eq!(new.len(), 2);
        let (jump, web) = (&new[0], &new[1]);
        assert_eq!((jump.host.as_str(), jump.port, jump.user.as_str()), ("bastion.example.net", 2222, "jump"));
        assert_eq!(jump.key_path.as_deref(), Some(d.path().join(".ssh/id_bastion").to_str().unwrap()));
        assert_eq!((web.name.as_str(), web.host.as_str(), web.user.as_str()), ("web", "web.example.com", "deploy"));
        assert_eq!(web.jump.as_deref(), Some(jump.id.as_str()));
        // A saved server going to the jump host already: used, not copied.
        let existing = new[0].clone();
        let again = to_profiles(&t, "web 2", std::slice::from_ref(&existing));
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].jump.as_deref(), Some(existing.id.as_str()));
    }
}
