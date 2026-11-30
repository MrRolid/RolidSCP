//! `~/.ssh/config`, read the way OpenSSH reads it, but only the keywords of
//! ADR 0010: the hosts in it are a read-only group in the server manager, and
//! a connection to one of them takes its settings from here. Nothing here
//! runs a command (`Match exec` blocks are skipped) and nothing that weakens
//! the check of server keys is taken (it is ignored with a note).

use std::path::{Path, PathBuf};
use std::time::Duration;

/// Where the files are and who the user is (for `~` and `%d %u`).
#[derive(Debug, Clone)]
pub struct Env {
    pub home: PathBuf,
    pub local_user: String,
}

/// Something the user should know about the file: shown in the server
/// manager (skipped blocks, ignored settings) or written to the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub file: PathBuf,
    pub line: usize,
    pub kind: NoteKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteKind {
    /// A `Match exec` block: skipped as a whole (it would run a command).
    MatchExecSkipped,
    /// A `Match` with a criterion the program does not evaluate: skipped.
    MatchUnsupported(String),
    /// A setting that would weaken the check of server keys: ignored.
    Weakening { keyword: String, value: String },
    /// A keyword the program does not take (only for the log).
    Unknown(String),
    /// A line that cannot be understood.
    BadLine(String),
    /// A file that exists but cannot be read.
    Unreadable(String),
    /// `Include` nested too deep (a loop).
    IncludeTooDeep,
}

/// One hop of `ProxyJump`: `[user@]host[:port]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hop {
    pub user: Option<String>,
    pub host: String,
    pub port: Option<u16>,
}

/// The settings of one host after the whole file was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    /// The name in the file (what `ssh <alias>` takes).
    pub alias: String,
    pub host_name: String,
    pub port: u16,
    pub user: String,
    pub identity_files: Vec<PathBuf>,
    pub identities_only: bool,
    /// Empty: no jump host.
    pub proxy_jump: Vec<Hop>,
    /// Expanded (`%h %p %r %%`); `None` also for `ProxyCommand none`.
    pub proxy_command: Option<String>,
    pub host_key_alias: Option<String>,
    pub connect_timeout: Option<Duration>,
    /// `None`: the defaults (0005, 0019).
    pub user_known_hosts: Option<Vec<PathBuf>>,
    pub global_known_hosts: Option<Vec<PathBuf>>,
    /// What was skipped or ignored for this host.
    pub notes: Vec<Note>,
}

/// A read configuration file with its `Include` files.
#[derive(Debug, Clone, Default)]
pub struct Config {
    /// Problems of the files themselves (not of one host).
    pub notes: Vec<Note>,
}

impl Config {
    /// Reads `path` (normally `~/.ssh/config`). Never fails: a missing file
    /// is an empty configuration, an unreadable one gives a note.
    pub fn read(path: &Path, env: &Env) -> Config {
        let _ = (path, env);
        Config::default()
    }

    /// The configuration in `text`, as if read from `path`.
    pub fn parse(text: &str, path: &Path, env: &Env) -> Config {
        let _ = (text, path, env);
        Config::default()
    }

    /// The hosts to offer: the `Host` names without wildcards or negation,
    /// in the order of the file, each once.
    pub fn hosts(&self) -> Vec<String> {
        Vec::new()
    }

    /// The settings for `alias`, as `ssh alias` would use them.
    pub fn resolve(&self, alias: &str, env: &Env) -> Host {
        Host {
            alias: alias.into(),
            host_name: alias.into(),
            port: 22,
            user: env.local_user.clone(),
            identity_files: Vec::new(),
            identities_only: false,
            proxy_jump: Vec::new(),
            proxy_command: None,
            host_key_alias: None,
            connect_timeout: None,
            user_known_hosts: None,
            global_known_hosts: None,
            notes: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Env {
        Env { home: PathBuf::from("/home/alex"), local_user: "alex".into() }
    }

    fn cfg(text: &str) -> Config {
        Config::parse(text, Path::new("/home/alex/.ssh/config"), &env())
    }

    fn kinds(notes: &[Note]) -> Vec<NoteKind> {
        notes.iter().map(|n| n.kind.clone()).collect()
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn a_host_block_and_the_defaults_after_it() {
        let c = cfg("# my servers\n\
                     Host web\n  HostName web.example.com\n  Port 2222\n  User deploy\n  IdentityFile ~/.ssh/id_web\n\
                     Host *\n  User nobody\n  Port 22\n  IdentityFile %d/.ssh/id_%u\n");
        let h = c.resolve("web", &env());
        assert_eq!((h.host_name.as_str(), h.port, h.user.as_str()), ("web.example.com", 2222, "deploy"), "first value wins");
        assert_eq!(h.identity_files, [PathBuf::from("/home/alex/.ssh/id_web"), PathBuf::from("/home/alex/.ssh/id_alex")], "identity files add up");
        let other = c.resolve("db.example.org", &env());
        assert_eq!((other.host_name.as_str(), other.port, other.user.as_str()), ("db.example.org", 22, "nobody"));
        assert_eq!(c.hosts(), ["web"]);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn the_syntax_of_openssh() {
        // `keyword=value`, any case, quotes, tabs, comments, several names on a Host line.
        let c = cfg("HOST a b \"c d\"\n\tHostname=one.example.com\n  port = 2200 # the port\n  IDENTITYFILE \"~/my keys/id\"\n");
        for alias in ["a", "b", "c d"] {
            let h = c.resolve(alias, &env());
            assert_eq!((h.host_name.as_str(), h.port), ("one.example.com", 2200), "{alias}");
            assert_eq!(h.identity_files, [PathBuf::from("/home/alex/my keys/id")]);
        }
        assert_eq!(c.hosts(), ["a", "b", "c d"]);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn wildcards_and_negation_are_not_offered_but_apply() {
        let c = cfg("Host *.example.com !bastion.example.com\n  User staff\nHost bastion.example.com\n  Port 2022\nHost web? web\n  Port 8022\nHost !x\n  Port 1\n");
        assert_eq!(c.hosts(), ["bastion.example.com", "web"]);
        assert_eq!(c.resolve("a.example.com", &env()).user, "staff");
        let b = c.resolve("bastion.example.com", &env());
        assert_eq!((b.user.as_str(), b.port), ("alex", 2022), "negated");
        assert_eq!(c.resolve("web1", &env()).port, 8022);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn include_reads_other_files_where_it_stands() {
        let d = tempfile::tempdir().unwrap();
        let home = d.path().to_path_buf();
        std::fs::create_dir_all(home.join(".ssh/config.d")).unwrap();
        std::fs::write(home.join(".ssh/config.d/10-work"), "Host work\n  HostName work.example.net\n").unwrap();
        std::fs::write(home.join(".ssh/config.d/20-home"), "Host nas\n  Port 2200\n").unwrap();
        std::fs::write(home.join(".ssh/inner"), "Port 4444\n").unwrap();
        // A file including itself: stopped, with a note.
        std::fs::write(home.join(".ssh/loop"), "Include loop\n").unwrap();
        std::fs::write(home.join(".ssh/config"), "Include config.d/*\nHost inner\n  Include ~/.ssh/inner\nHost other\n  Include loop\n").unwrap();
        let env = Env { home: home.clone(), local_user: "alex".into() };
        let c = Config::read(&home.join(".ssh/config"), &env);
        assert_eq!(c.hosts(), ["work", "nas", "inner", "other"]);
        assert_eq!(c.resolve("work", &env).host_name, "work.example.net");
        assert_eq!(c.resolve("nas", &env).port, 2200);
        assert_eq!(c.resolve("inner", &env).port, 4444, "an Include inside a Host block applies to that host");
        assert_eq!(c.resolve("nas", &env).port, 2200);
        assert!(kinds(&c.notes).contains(&NoteKind::IncludeTooDeep), "{:?}", c.notes);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn match_exec_is_skipped_as_a_whole_and_said() {
        let c = cfg("Match exec \"nc -z vpn 22\" host web\n  HostName internal.example.com\nHost web\n  HostName web.example.com\n");
        let h = c.resolve("web", &env());
        assert_eq!(h.host_name, "web.example.com");
        assert_eq!(kinds(&h.notes), [NoteKind::MatchExecSkipped]);
        assert_eq!(h.notes[0].line, 1);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn match_host_user_originalhost_localuser_all() {
        let c = cfg("Host web\n  HostName web.example.com\n  User deploy\n\
                     Match host web.example.com user deploy\n  Port 2201\n\
                     Match originalhost web localuser alex\n  IdentityFile ~/.ssh/id_web\n\
                     Match localuser nobody\n  ConnectTimeout 3\n\
                     Match canonical\n  Port 1\n\
                     Match all\n  ConnectTimeout 7\n");
        let h = c.resolve("web", &env());
        assert_eq!(h.port, 2201);
        assert_eq!(h.identity_files, [PathBuf::from("/home/alex/.ssh/id_web")]);
        assert_eq!(h.connect_timeout, Some(Duration::from_secs(7)));
        assert_eq!(kinds(&h.notes), [NoteKind::MatchUnsupported("canonical".into())]);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn settings_that_weaken_the_key_check_are_ignored_visibly() {
        let c = cfg("Host lab\n  StrictHostKeyChecking no\n  UserKnownHostsFile /dev/null\n  Ciphers +aes128-cbc\n\
                     \x20 KexAlgorithms +diffie-hellman-group1-sha1\n  HostKeyAlgorithms +ssh-rsa\n  PubkeyAcceptedAlgorithms +ssh-rsa\n\
                     \x20 MACs +hmac-md5\n  StrictHostKeyChecking accept-new\n");
        let h = c.resolve("lab", &env());
        assert_eq!(h.user_known_hosts, None, "/dev/null is not taken");
        let weak: Vec<(String, String)> = h
            .notes
            .iter()
            .filter_map(|n| match &n.kind {
                NoteKind::Weakening { keyword, value } => Some((keyword.clone(), value.clone())),
                _ => None,
            })
            .collect();
        let keywords: Vec<&str> = weak.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            keywords,
            ["StrictHostKeyChecking", "UserKnownHostsFile", "Ciphers", "KexAlgorithms", "HostKeyAlgorithms", "PubkeyAcceptedAlgorithms", "MACs"],
            "{weak:?}"
        );
        // Strict checking and own lists are fine.
        let c = cfg("Host lab\n  StrictHostKeyChecking yes\n  UserKnownHostsFile ~/.ssh/lab_hosts ~/.ssh/more\n  GlobalKnownHostsFile /etc/ssh/lab\n");
        let h = c.resolve("lab", &env());
        assert!(h.notes.is_empty(), "{:?}", h.notes);
        assert_eq!(h.user_known_hosts, Some(vec![PathBuf::from("/home/alex/.ssh/lab_hosts"), PathBuf::from("/home/alex/.ssh/more")]));
        assert_eq!(h.global_known_hosts, Some(vec![PathBuf::from("/etc/ssh/lab")]));
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn unknown_keywords_are_noted_for_the_log_and_change_nothing() {
        let c = cfg("Host a\n  ControlMaster auto\n  LocalForward 8080 localhost:80\n  Port 2200\n");
        let h = c.resolve("a", &env());
        assert_eq!(h.port, 2200);
        assert_eq!(kinds(&h.notes), [NoteKind::Unknown("ControlMaster".into()), NoteKind::Unknown("LocalForward".into())]);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn proxy_jump_and_proxy_command() {
        let c = cfg("Host inner\n  HostName 10.0.0.5\n  User root\n  ProxyJump alex@bastion.example.com:2222,gw\n\
                     Host cmd\n  HostName cmd.example.com\n  Port 2200\n  ProxyCommand ssh -W %h:%p -l %r gw.example.com # 100%%\n\
                     Host plain\n  ProxyJump none\n  ProxyCommand none\n");
        let h = c.resolve("inner", &env());
        assert_eq!(
            h.proxy_jump,
            [Hop { user: Some("alex".into()), host: "bastion.example.com".into(), port: Some(2222) }, Hop { user: None, host: "gw".into(), port: None }]
        );
        let h = c.resolve("cmd", &env());
        assert_eq!(h.proxy_command.as_deref(), Some("ssh -W cmd.example.com:2200 -l alex gw.example.com"));
        let h = c.resolve("plain", &env());
        assert!(h.proxy_jump.is_empty() && h.proxy_command.is_none());
        // %% stays one %.
        let c = cfg("Host p\n  ProxyCommand nc -X 5 -x proxy:1080 %h %p 100%%\n");
        assert_eq!(c.resolve("p", &env()).proxy_command.as_deref(), Some("nc -X 5 -x proxy:1080 p 22 100%"));
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn other_taken_keywords() {
        let c = cfg("Host k\n  HostKeyAlias k.example.com\n  ConnectTimeout 5\n  IdentitiesOnly yes\n  HostName %h.example.com\n");
        let h = c.resolve("k", &env());
        assert_eq!(h.host_key_alias.as_deref(), Some("k.example.com"));
        assert_eq!(h.connect_timeout, Some(Duration::from_secs(5)));
        assert!(h.identities_only);
        assert_eq!(h.host_name, "k.example.com", "%h in HostName is the name given");
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn a_bad_line_is_noted_and_the_rest_still_read() {
        let c = cfg("Host a\n  Port\n  Port seventy\n  User u\n\"unclosed\n");
        let h = c.resolve("a", &env());
        assert_eq!(h.user, "u");
        assert_eq!(h.port, 22);
        let bad: Vec<usize> = c.notes.iter().chain(&h.notes).filter(|n| matches!(n.kind, NoteKind::BadLine(_))).map(|n| n.line).collect();
        assert_eq!(bad, [2, 3, 5]);
    }

    #[test]
    #[ignore = "tests first (0.9.2): ~/.ssh/config, ADR 0010"]
    fn a_missing_or_unreadable_file_is_no_error() {
        let d = tempfile::tempdir().unwrap();
        let env = Env { home: d.path().to_path_buf(), local_user: "alex".into() };
        let c = Config::read(&d.path().join("none"), &env);
        assert!(c.hosts().is_empty() && c.notes.is_empty());
        // A folder in place of the file.
        std::fs::create_dir(d.path().join("dir")).unwrap();
        let c = Config::read(&d.path().join("dir"), &env);
        assert!(matches!(c.notes.as_slice(), [Note { kind: NoteKind::Unreadable(_), .. }]), "{:?}", c.notes);
    }
}
