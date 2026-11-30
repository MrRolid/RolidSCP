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
    items: Vec<Item>,
    hosts: Vec<String>,
}

/// When a line applies.
#[derive(Debug, Clone)]
enum Cond {
    /// `Host` patterns, matched against the name given.
    Host(Vec<String>),
    /// `Match` criteria, all of which must hold.
    Match(Vec<Criterion>),
    /// A skipped `Match` block.
    Never,
}

#[derive(Debug, Clone)]
struct Criterion {
    negated: bool,
    kind: CritKind,
}

#[derive(Debug, Clone)]
enum CritKind {
    All,
    Host(String),
    OriginalHost(String),
    User(String),
    LocalUser(String),
}

#[derive(Debug, Clone)]
enum What {
    /// `keyword args…`; `rest` is the line after the keyword, as written.
    Setting { keyword: String, args: Vec<String>, rest: String },
    /// The header of a skipped block: said when its surroundings apply.
    Skipped(NoteKind),
}

#[derive(Debug, Clone)]
struct Item {
    conds: Vec<Cond>,
    file: PathBuf,
    line: usize,
    what: What,
}

/// `Include` deeper than this is a loop (as in OpenSSH).
const INCLUDE_DEPTH: usize = 16;

/// Keywords of algorithm lists: a value with `+` or `^` adds algorithms the
/// defaults leave out (old, weak ones).
const ALGORITHM_LISTS: [&str; 9] = [
    "ciphers",
    "kexalgorithms",
    "hostkeyalgorithms",
    "pubkeyacceptedalgorithms",
    "pubkeyacceptedkeytypes",
    "macs",
    "hostbasedacceptedalgorithms",
    "hostbasedkeytypes",
    "casignaturealgorithms",
];

impl Config {
    /// Reads `path` (normally `~/.ssh/config`). Never fails: a missing file
    /// is an empty configuration, an unreadable one gives a note.
    pub fn read(path: &Path, env: &Env) -> Config {
        let mut c = Config::default();
        c.include_file(path, &[], 0, env);
        c
    }

    /// The configuration in `text`, as if read from `path`.
    pub fn parse(text: &str, path: &Path, env: &Env) -> Config {
        let mut c = Config::default();
        c.parse_text(text, path, &[], 0, env);
        c
    }

    /// The hosts to offer: the `Host` names without wildcards or negation,
    /// in the order of the file, each once.
    pub fn hosts(&self) -> Vec<String> {
        self.hosts.clone()
    }

    fn note(&mut self, file: &Path, line: usize, kind: NoteKind) {
        if !self.notes.iter().any(|n| n.file == file && n.line == line && n.kind == kind) {
            self.notes.push(Note { file: file.to_path_buf(), line, kind });
        }
    }

    fn include_file(&mut self, path: &Path, outer: &[Cond], depth: usize, env: &Env) {
        match std::fs::read(path) {
            Ok(b) => self.parse_text(&String::from_utf8_lossy(&b), path, outer, depth, env),
            // A missing file is no error (also an Include of a missing file, as in OpenSSH).
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => self.note(path, 0, NoteKind::Unreadable(e.to_string())),
        }
    }

    fn parse_text(&mut self, text: &str, file: &Path, outer: &[Cond], depth: usize, env: &Env) {
        // The conditions of the lines that follow: the surroundings of an
        // Include, then the block this file is in.
        let mut conds: Vec<Cond> = outer.to_vec();
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let Some((keyword, args, rest)) = (match split_line(raw) {
                Ok(x) => x,
                Err(why) => {
                    self.note(file, line, NoteKind::BadLine(why));
                    continue;
                }
            }) else {
                continue;
            };
            let lower = keyword.to_ascii_lowercase();
            match lower.as_str() {
                "host" => {
                    if args.is_empty() {
                        self.note(file, line, NoteKind::BadLine("Host without a name".into()));
                        continue;
                    }
                    for a in &args {
                        if !a.contains(['*', '?', '!']) && !self.hosts.contains(a) {
                            self.hosts.push(a.clone());
                        }
                    }
                    conds = outer.to_vec();
                    conds.push(Cond::Host(args));
                }
                "match" => {
                    conds = outer.to_vec();
                    match parse_match(&args) {
                        Ok(c) => conds.push(Cond::Match(c)),
                        Err(kind) => {
                            self.items.push(Item { conds: outer.to_vec(), file: file.to_path_buf(), line, what: What::Skipped(kind) });
                            conds.push(Cond::Never);
                        }
                    }
                }
                "include" => {
                    if depth + 1 > INCLUDE_DEPTH {
                        self.note(file, line, NoteKind::IncludeTooDeep);
                        continue;
                    }
                    for a in &args {
                        for f in glob(&include_path(a, env)) {
                            self.include_file(&f, &conds, depth + 1, env);
                        }
                    }
                }
                _ => {
                    if args.is_empty() {
                        self.note(file, line, NoteKind::BadLine(format!("{keyword} without a value")));
                        continue;
                    }
                    self.items.push(Item { conds: conds.clone(), file: file.to_path_buf(), line, what: What::Setting { keyword, args, rest } });
                }
            }
        }
    }

    /// The settings for `alias`, as `ssh alias` would use them.
    pub fn resolve(&self, alias: &str, env: &Env) -> Host {
        let mut r = Resolving::default();
        for it in &self.items {
            if !it.conds.iter().all(|c| r.holds(c, alias, env)) {
                continue;
            }
            match &it.what {
                What::Skipped(kind) => r.note(it, kind.clone()),
                What::Setting { keyword, args, rest } => r.take(it, keyword, args, rest),
            }
        }
        r.finish(alias, env)
    }
}

/// The values found so far for one host (the first one of each counts).
#[derive(Default)]
struct Resolving {
    host_name: Option<String>,
    port: Option<u16>,
    user: Option<String>,
    identity_files: Vec<String>,
    identities_only: Option<bool>,
    /// `ProxyJump` and `ProxyCommand`: whichever comes first.
    proxy: Option<Proxy>,
    host_key_alias: Option<String>,
    connect_timeout: Option<Duration>,
    user_known_hosts: Option<Vec<String>>,
    global_known_hosts: Option<Vec<String>>,
    /// Keywords already decided (also those ignored), lower case.
    seen: Vec<String>,
    notes: Vec<Note>,
}

enum Proxy {
    Jump(Vec<Hop>),
    Command(String),
    None,
}

impl Resolving {
    fn note(&mut self, it: &Item, kind: NoteKind) {
        if !self.notes.iter().any(|n| n.file == it.file && n.line == it.line && n.kind == kind) {
            self.notes.push(Note { file: it.file.clone(), line: it.line, kind });
        }
    }

    fn holds(&self, c: &Cond, alias: &str, env: &Env) -> bool {
        match c {
            Cond::Never => false,
            Cond::Host(patterns) => match_list(alias, patterns.iter().map(String::as_str)),
            Cond::Match(crits) => crits.iter().all(|c| {
                let hit = match &c.kind {
                    CritKind::All => true,
                    CritKind::Host(l) => {
                        let h = self.host_name.as_deref().map(|h| expand_host_name(h, alias)).unwrap_or_else(|| alias.to_owned());
                        match_list(&h, l.split(','))
                    }
                    CritKind::OriginalHost(l) => match_list(alias, l.split(',')),
                    CritKind::User(l) => match_list(self.user.as_deref().unwrap_or(&env.local_user), l.split(',')),
                    CritKind::LocalUser(l) => match_list(&env.local_user, l.split(',')),
                };
                hit != c.negated
            }),
        }
    }

    fn first(&mut self, keyword: &str) -> bool {
        if self.seen.iter().any(|k| k == keyword) {
            return false;
        }
        self.seen.push(keyword.to_owned());
        true
    }

    fn take(&mut self, it: &Item, keyword: &str, args: &[String], rest: &str) {
        let lower = keyword.to_ascii_lowercase();
        let value = args[0].as_str();
        let bad = |s: &mut Self, why: String| s.note(it, NoteKind::BadLine(why));
        let weak = |s: &mut Self| s.note(it, NoteKind::Weakening { keyword: keyword.to_owned(), value: args.join(" ") });
        match lower.as_str() {
            "hostname" => {
                if self.first(&lower) {
                    self.host_name = Some(value.to_owned());
                }
            }
            "port" => match value.parse::<u16>() {
                Ok(p) if p > 0 => {
                    if self.first(&lower) {
                        self.port = Some(p);
                    }
                }
                _ => bad(self, format!("Port {value}")),
            },
            "user" => {
                if self.first(&lower) {
                    self.user = Some(value.to_owned());
                }
            }
            "identityfile" => {
                if !self.identity_files.iter().any(|f| f == value) {
                    self.identity_files.push(value.to_owned());
                }
            }
            "identitiesonly" => match yes_no(value) {
                Some(b) => {
                    if self.first(&lower) {
                        self.identities_only = Some(b);
                    }
                }
                None => bad(self, format!("IdentitiesOnly {value}")),
            },
            "proxyjump" | "proxycommand" => {
                if self.proxy.is_some() {
                    return;
                }
                if value.eq_ignore_ascii_case("none") && args.len() == 1 {
                    self.proxy = Some(Proxy::None);
                } else if lower == "proxyjump" {
                    match value.split(',').map(parse_hop).collect::<Option<Vec<Hop>>>() {
                        Some(hops) => self.proxy = Some(Proxy::Jump(hops)),
                        None => bad(self, format!("ProxyJump {value}")),
                    }
                } else {
                    self.proxy = Some(Proxy::Command(rest.to_owned()));
                }
            }
            "hostkeyalias" => {
                if self.first(&lower) {
                    self.host_key_alias = Some(value.to_owned());
                }
            }
            "connecttimeout" => match parse_time(value) {
                Some(t) => {
                    if self.first(&lower) {
                        self.connect_timeout = (t > Duration::ZERO).then_some(t);
                    }
                }
                None => bad(self, format!("ConnectTimeout {value}")),
            },
            "userknownhostsfile" | "globalknownhostsfile" => {
                let user = lower == "userknownhostsfile";
                let none = args.iter().any(|a| a == "/dev/null" || a.eq_ignore_ascii_case("none"));
                if !self.first(&lower) {
                    return;
                }
                if user && none {
                    // Every server would be unknown: the user learns to accept keys.
                    weak(self);
                } else if user {
                    self.user_known_hosts = Some(args.to_vec());
                } else {
                    self.global_known_hosts = Some(args.to_vec());
                }
            }
            "stricthostkeychecking" => {
                if self.first(&lower) && !matches!(value.to_ascii_lowercase().as_str(), "yes" | "ask") {
                    weak(self);
                }
            }
            k if ALGORITHM_LISTS.contains(&k) => {
                if self.first(&lower) && (value.starts_with('+') || value.starts_with('^')) {
                    weak(self);
                } else if !self.notes.iter().any(|n| n.kind == NoteKind::Unknown(keyword.to_owned())) {
                    self.note(it, NoteKind::Unknown(keyword.to_owned()));
                }
            }
            _ => {
                if !self.notes.iter().any(|n| n.kind == NoteKind::Unknown(keyword.to_owned())) {
                    self.note(it, NoteKind::Unknown(keyword.to_owned()));
                }
            }
        }
    }

    fn finish(self, alias: &str, env: &Env) -> Host {
        let host_name = self.host_name.as_deref().map(|h| expand_host_name(h, alias)).unwrap_or_else(|| alias.to_owned());
        let port = self.port.unwrap_or(22);
        let user = self.user.clone().unwrap_or_else(|| env.local_user.clone());
        let t = Tokens { home: &env.home, local_user: &env.local_user, host: &host_name, port, user: &user, alias };
        let paths = |l: &[String]| l.iter().map(|f| PathBuf::from(tilde(&t.expand(f), &env.home))).collect::<Vec<_>>();
        let (proxy_jump, proxy_command) = match self.proxy {
            Some(Proxy::Jump(h)) => (h, None),
            Some(Proxy::Command(c)) => (Vec::new(), Some(t.expand(&c))),
            Some(Proxy::None) | None => (Vec::new(), None),
        };
        Host {
            alias: alias.to_owned(),
            identity_files: paths(&self.identity_files),
            identities_only: self.identities_only.unwrap_or(false),
            proxy_jump,
            proxy_command,
            host_key_alias: self.host_key_alias,
            connect_timeout: self.connect_timeout,
            user_known_hosts: self.user_known_hosts.as_deref().map(paths),
            global_known_hosts: self.global_known_hosts.as_deref().map(paths),
            notes: self.notes,
            host_name,
            port,
            user,
        }
    }
}

/// The `%` tokens of OpenSSH that the taken keywords use.
struct Tokens<'a> {
    home: &'a Path,
    local_user: &'a str,
    host: &'a str,
    port: u16,
    user: &'a str,
    alias: &'a str,
}

impl Tokens<'_> {
    fn expand(&self, s: &str) -> String {
        let mut out = String::new();
        let mut it = s.chars();
        while let Some(c) = it.next() {
            if c != '%' {
                out.push(c);
                continue;
            }
            match it.next() {
                Some('%') => out.push('%'),
                Some('d') => out.push_str(&self.home.to_string_lossy()),
                Some('h') => out.push_str(self.host),
                Some('p') => out.push_str(&self.port.to_string()),
                Some('r') => out.push_str(self.user),
                Some('u') => out.push_str(self.local_user),
                Some('n') => out.push_str(self.alias),
                Some(o) => {
                    out.push('%');
                    out.push(o);
                }
                None => out.push('%'),
            }
        }
        out
    }
}

/// A `ProxyCommand` of a saved server with `%h %p %r %%` replaced, as
/// OpenSSH does (ADR 0012).
pub fn expand_proxy_command(command: &str, host: &str, port: u16, user: &str) -> String {
    let mut out = String::new();
    let mut it = command.chars().peekable();
    while let Some(c) = it.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match it.peek() {
            Some('%') => out.push('%'),
            Some('h') => out.push_str(host),
            Some('p') => out.push_str(&port.to_string()),
            Some('r') => out.push_str(user),
            _ => {
                out.push('%');
                continue;
            }
        }
        it.next();
    }
    out
}

/// `HostName` knows only `%h` (the name given) and `%%`.
fn expand_host_name(h: &str, alias: &str) -> String {
    h.replace("%%", "\u{0}").replace("%h", alias).replace('\u{0}', "%")
}

fn tilde(p: &str, home: &Path) -> String {
    match p.strip_prefix("~/") {
        Some(rest) => home.join(rest).to_string_lossy().into_owned(),
        None if p == "~" => home.to_string_lossy().into_owned(),
        None => p.to_owned(),
    }
}

/// An `Include` path: `~` expanded, a relative path under `~/.ssh`.
fn include_path(p: &str, env: &Env) -> PathBuf {
    let p = tilde(p, &env.home);
    let p = PathBuf::from(p);
    if p.is_absolute() { p } else { env.home.join(".ssh").join(p) }
}

/// The files `pattern` names (`*` and `?` in any part), sorted.
fn glob(pattern: &Path) -> Vec<PathBuf> {
    let mut found = vec![PathBuf::from("/")];
    for part in pattern.components().skip(1) {
        let part = part.as_os_str().to_string_lossy().into_owned();
        let mut next = Vec::new();
        for base in &found {
            if part.contains(['*', '?']) {
                let mut names: Vec<String> = std::fs::read_dir(base)
                    .map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
                    .unwrap_or_default();
                names.sort();
                next.extend(names.into_iter().filter(|n| !n.starts_with('.') && wildcard(&part, n)).map(|n| base.join(n)));
            } else {
                next.push(base.join(&part));
            }
        }
        found = next;
    }
    found.retain(|p| !p.is_dir());
    found
}

/// `*` and `?` as OpenSSH's `match_pattern` (no character classes).
fn wildcard(pattern: &str, s: &str) -> bool {
    let (p, t): (Vec<char>, Vec<char>) = (pattern.chars().collect(), s.chars().collect());
    let (mut pi, mut ti, mut star, mut mark) = (0, 0, None, 0);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(sp) = star {
            pi = sp + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

/// A list of patterns, some negated with `!`: no negated one may match, and
/// a plain one must (host names without regard to case).
fn match_list<'a>(name: &str, patterns: impl Iterator<Item = &'a str>) -> bool {
    let name = name.to_ascii_lowercase();
    let mut hit = false;
    for p in patterns {
        let p = p.to_ascii_lowercase();
        match p.strip_prefix('!') {
            Some(neg) => {
                if wildcard(neg, &name) {
                    return false;
                }
            }
            None => hit |= wildcard(&p, &name),
        }
    }
    hit
}

fn parse_match(args: &[String]) -> Result<Vec<Criterion>, NoteKind> {
    let mut out = Vec::new();
    let mut unsupported = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].to_ascii_lowercase();
        let (negated, name) = match a.strip_prefix('!') {
            Some(n) => (true, n.to_owned()),
            None => (false, a),
        };
        let arg = args.get(i + 1).cloned();
        let kind = match name.as_str() {
            "all" => {
                i += 1;
                out.push(Criterion { negated, kind: CritKind::All });
                continue;
            }
            "canonical" | "final" => {
                unsupported.get_or_insert(name);
                i += 1;
                continue;
            }
            "exec" => return Err(NoteKind::MatchExecSkipped),
            "host" => arg.map(CritKind::Host),
            "originalhost" => arg.map(CritKind::OriginalHost),
            "user" => arg.map(CritKind::User),
            "localuser" => arg.map(CritKind::LocalUser),
            _ => {
                unsupported.get_or_insert(name);
                i += 2;
                continue;
            }
        };
        let Some(kind) = kind else { return Err(NoteKind::BadLine(format!("Match {name} without a value"))) };
        out.push(Criterion { negated, kind });
        i += 2;
    }
    // A later `exec` wins over an unsupported criterion before it.
    if args.iter().any(|a| a.eq_ignore_ascii_case("exec") || a.eq_ignore_ascii_case("!exec")) {
        return Err(NoteKind::MatchExecSkipped);
    }
    match unsupported {
        Some(u) => Err(NoteKind::MatchUnsupported(u)),
        None if out.is_empty() => Err(NoteKind::BadLine("Match without criteria".into())),
        None => Ok(out),
    }
}

/// `[user@]host[:port]`, also `[v6]:port`.
fn parse_hop(s: &str) -> Option<Hop> {
    let s = s.trim();
    let (user, rest) = match s.rsplit_once('@') {
        Some((u, r)) => (Some(u.to_owned()), r),
        None => (None, s),
    };
    let (host, port) = if let Some(r) = rest.strip_prefix('[') {
        let (h, after) = r.split_once(']')?;
        (h.to_owned(), match after.strip_prefix(':') { Some(p) => Some(p.parse().ok()?), None if after.is_empty() => None, None => return None })
    } else {
        match rest.rsplit_once(':') {
            Some((h, p)) if !h.contains(':') => (h.to_owned(), Some(p.parse().ok()?)),
            _ => (rest.to_owned(), None),
        }
    };
    (!host.is_empty()).then_some(Hop { user, host, port })
}

fn yes_no(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "yes" | "true" => Some(true),
        "no" | "false" => Some(false),
        _ => None,
    }
}

/// OpenSSH's time format: `30`, `30s`, `5m`, `1h`, `1m30s`.
fn parse_time(v: &str) -> Option<Duration> {
    let mut total = 0u64;
    let mut num = String::new();
    for c in v.to_ascii_lowercase().chars() {
        if c.is_ascii_digit() {
            num.push(c);
            continue;
        }
        let n: u64 = num.parse().ok()?;
        num.clear();
        total += n * match c {
            's' => 1,
            'm' => 60,
            'h' => 3600,
            'd' => 86_400,
            'w' => 604_800,
            _ => return None,
        };
    }
    if !num.is_empty() {
        total += num.parse::<u64>().ok()?;
    }
    Some(Duration::from_secs(total))
}

/// One line: the keyword, its arguments (quotes removed) and the rest of the
/// line after the keyword as written (for `ProxyCommand`). `None` for an
/// empty line or a comment.
type Line = Option<(String, Vec<String>, String)>;

fn split_line(raw: &str) -> Result<Line, String> {
    let line = raw.trim_start();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    // The keyword ends at a space, a tab or `=`.
    let end = line.find([' ', '\t', '=']).unwrap_or(line.len());
    let keyword = line[..end].to_owned();
    let mut rest = line[end..].trim_start_matches([' ', '\t']);
    if let Some(r) = rest.strip_prefix('=') {
        rest = r.trim_start_matches([' ', '\t']);
    }
    let rest = rest.trim_end().to_owned();
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_word = false;
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_word = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') if matches!(chars.peek(), Some('"' | '\\')) => cur.push(chars.next().unwrap_or('\\')),
                        Some(x) => cur.push(x),
                        None => return Err("a quote is not closed".into()),
                    }
                }
            }
            ' ' | '\t' => {
                if in_word {
                    args.push(std::mem::take(&mut cur));
                    in_word = false;
                }
            }
            '#' if !in_word => break,
            _ => {
                in_word = true;
                cur.push(c);
            }
        }
    }
    if in_word {
        args.push(cur);
    }
    Ok(Some((keyword, args, rest)))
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
    fn wildcards_and_negation_are_not_offered_but_apply() {
        let c = cfg("Host *.example.com !bastion.example.com\n  User staff\nHost bastion.example.com\n  Port 2022\nHost web? web\n  Port 8022\nHost !x\n  Port 1\n");
        assert_eq!(c.hosts(), ["bastion.example.com", "web"]);
        assert_eq!(c.resolve("a.example.com", &env()).user, "staff");
        let b = c.resolve("bastion.example.com", &env());
        assert_eq!((b.user.as_str(), b.port), ("alex", 2022), "negated");
        assert_eq!(c.resolve("web1", &env()).port, 8022);
    }

    #[test]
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
    fn match_exec_is_skipped_as_a_whole_and_said() {
        let c = cfg("Match exec \"nc -z vpn 22\" host web\n  HostName internal.example.com\nHost web\n  HostName web.example.com\n");
        let h = c.resolve("web", &env());
        assert_eq!(h.host_name, "web.example.com");
        assert_eq!(kinds(&h.notes), [NoteKind::MatchExecSkipped]);
        assert_eq!(h.notes[0].line, 1);
    }

    #[test]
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
    fn unknown_keywords_are_noted_for_the_log_and_change_nothing() {
        let c = cfg("Host a\n  ControlMaster auto\n  LocalForward 8080 localhost:80\n  Port 2200\n");
        let h = c.resolve("a", &env());
        assert_eq!(h.port, 2200);
        assert_eq!(kinds(&h.notes), [NoteKind::Unknown("ControlMaster".into()), NoteKind::Unknown("LocalForward".into())]);
    }

    #[test]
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
        // As OpenSSH: the rest of the line as written (sh drops the comment).
        assert_eq!(h.proxy_command.as_deref(), Some("ssh -W cmd.example.com:2200 -l alex gw.example.com # 100%"));
        let h = c.resolve("plain", &env());
        assert!(h.proxy_jump.is_empty() && h.proxy_command.is_none());
        // %% stays one %.
        let c = cfg("Host p\n  ProxyCommand nc -X 5 -x proxy:1080 %h %p 100%%\n");
        assert_eq!(c.resolve("p", &env()).proxy_command.as_deref(), Some("nc -X 5 -x proxy:1080 p 22 100%"));
    }

    #[test]
    fn other_taken_keywords() {
        let c = cfg("Host k\n  HostKeyAlias k.example.com\n  ConnectTimeout 5\n  IdentitiesOnly yes\n  HostName %h.example.com\n");
        let h = c.resolve("k", &env());
        assert_eq!(h.host_key_alias.as_deref(), Some("k.example.com"));
        assert_eq!(h.connect_timeout, Some(Duration::from_secs(5)));
        assert!(h.identities_only);
        assert_eq!(h.host_name, "k.example.com", "%h in HostName is the name given");
    }

    #[test]
    fn a_bad_line_is_noted_and_the_rest_still_read() {
        let c = cfg("Host a\n  Port\n  Port seventy\n  User u\n\"unclosed\n");
        let h = c.resolve("a", &env());
        assert_eq!(h.user, "u");
        assert_eq!(h.port, 22);
        let mut bad: Vec<usize> = c.notes.iter().chain(&h.notes).filter(|n| matches!(n.kind, NoteKind::BadLine(_))).map(|n| n.line).collect();
        bad.sort_unstable();
        assert_eq!(bad, [2, 3, 5]);
    }

    #[test]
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

    #[test]
    fn a_proxy_command_of_a_saved_server_is_expanded_as_openssh_does() {
        assert_eq!(expand_proxy_command("nc -X 5 -x proxy:1080 %h %p # %r 100%%", "srv.example.com", 2200, "alex"), "nc -X 5 -x proxy:1080 srv.example.com 2200 # alex 100%");
        assert_eq!(expand_proxy_command("x %q %", "h", 22, "u"), "x %q %", "unknown tokens stay");
    }
}
