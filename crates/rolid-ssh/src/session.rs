//! The server session of a connection (ADR 0024): the process of sshd that
//! serves it, learned right after the connection is made, so that after a
//! reconnection the new connection can end it and late requests of the
//! given-up connection are refused by the server.

use std::time::Duration;

/// The process of sshd serving one connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerSession {
    pub pid: u32,
    /// The process's start time as the server gives it (Linux: field 22 of
    /// `/proc/<pid>/stat`; elsewhere `ps -o lstart=`).
    pub start: String,
    /// The boot id of the server (Linux), so a start time of another boot
    /// never matches.
    pub boot: Option<String>,
}

/// What is known about the server session of a connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionInfo {
    /// Still being learned.
    Pending,
    Known(ServerSession),
    /// Not known, and why (for the log).
    Unknown(String),
}

/// How long learning the session may take; after it the session is unknown.
pub const LEARN_LIMIT: Duration = Duration::from_secs(10);

/// How long ending an old session may take (the processes get 5 s to go).
pub const END_LIMIT: Duration = Duration::from_secs(10);

/// The first word of the answer line.
const TAG: &str = "RSID1";

/// A token that only this check's answer carries (a login script or a
/// forced command printing something alike is not taken for it).
pub(crate) fn nonce() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
    h.write_u32(std::process::id());
    format!("{:016x}", h.finish())
}

/// The command that tells the session: run by `sh` whatever the login shell
/// is (`exec` keeps the shell's PID, so `$PPID` is the process of sshd that
/// started it). Linux: the start time from `/proc` (field 22, counted after
/// the name in parentheses) and the boot id; elsewhere `ps -o lstart=`.
pub(crate) fn learn_command(nonce: &str) -> String {
    let script = format!(
        "b=$(cat /proc/sys/kernel/random/boot_id 2>/dev/null); s=$(cat /proc/$PPID/stat 2>/dev/null); \
         if [ -n \"$s\" ]; then s=${{s##*)}}; set -- $s; echo \"{TAG} {nonce} pid=$PPID boot=$b start=${{20}}\"; \
         else l=$(ps -o lstart= -p $PPID 2>/dev/null); echo \"{TAG} {nonce} pid=$PPID lstart=$l\"; fi"
    );
    format!("exec /bin/sh -c '{script}'")
}

/// The session from the output of [`learn_command`].
pub(crate) fn parse(out: &str, nonce: &str) -> Result<ServerSession, String> {
    let head = format!("{TAG} {nonce} ");
    let Some(line) = out.lines().rev().find_map(|l| l.trim().strip_prefix(&head)) else {
        return Err("the server gave no answer to the check".into());
    };
    let mut pid = None;
    let mut start = None;
    let mut boot = None;
    let mut rest = line;
    while let Some(word) = rest.split_whitespace().next() {
        let at = rest.find(word).unwrap_or(0) + word.len();
        if let Some(v) = word.strip_prefix("pid=") {
            pid = v.parse::<u32>().ok();
        } else if let Some(v) = word.strip_prefix("boot=") {
            boot = Some(v.to_string()).filter(|b| !b.is_empty());
        } else if let Some(v) = word.strip_prefix("start=") {
            start = Some(v.to_string()).filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
        } else if let Some(v) = word.strip_prefix("lstart=") {
            // The rest of the line, spaces made single.
            let all = format!("{v}{}", &rest[at..]);
            start = Some(all.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|s| !s.is_empty());
            break;
        }
        rest = &rest[at..];
    }
    match (pid, start) {
        (Some(pid), Some(start)) if pid > 1 => Ok(ServerSession { pid, start, boot }),
        (Some(_), None) => Err("the server did not give the start time of its process".into()),
        _ => Err(format!("the server gave an answer that makes no sense: {line}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        let n = "abc";
        let s = parse("motd\nRSID1 abc pid=4242 boot=1234-ab start=987654\n", n).unwrap();
        assert_eq!(s, ServerSession { pid: 4242, start: "987654".into(), boot: Some("1234-ab".into()) });
        let s = parse("RSID1 abc pid=77 lstart=Tue  Dec 15 10:00:01 2026", n).unwrap();
        assert_eq!(s.start, "Tue Dec 15 10:00:01 2026");
        assert_eq!(s.boot, None);
        assert!(parse("RSID1 other pid=77 boot= start=5", n).is_err());
        assert!(parse("RSID1 abc pid=1 boot= start=5", n).is_err());
        assert!(parse("RSID1 abc pid=77 boot= start=", n).is_err());
        assert!(parse("RSID1 abc pid=77 boot= start=x1", n).is_err());
        assert!(parse("RSID1 abc pid=77 lstart=", n).is_err());
        assert!(parse("", n).is_err());
    }

    #[test]
    fn the_command_has_no_single_quote_inside() {
        let c = learn_command("n");
        let inner = &c["exec /bin/sh -c '".len()..c.len() - 1];
        assert!(!inner.contains('\'') && !inner.contains('!'), "{inner}");
    }
}

/// What ending the server session of a given-up connection did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEnd {
    /// The session process and its children are gone.
    Ended { pid: u32, children: u32 },
    /// Nothing was ended, and why (ADR 0024: when not sure, nothing).
    Unsure(String),
}

/// The first word of the answer to [`end_command`].
const END_TAG: &str = "RSEND1";

/// How long the server waits for the ended processes to be gone (in tenths
/// of a second).
const GONE_TENTHS: u32 = 50;

/// The command that ends the session `old` (ADR 0024), run by `sh` through
/// the new connection. Nothing is ended by name and nothing whose start time
/// differs from the one learned:
/// 1. the boot id (Linux) and the start time of the PID must still be those
///    learned, else nothing is done;
/// 2. the process is stopped (so it starts nothing and reaps nothing, and the
///    PIDs of its children cannot be given to other processes), then checked
///    again (it is let go on when it is another process now);
/// 3. its children, and theirs, are stopped as they are found, each with its
///    start time;
/// 4. each child is killed when its start time is still the one found, then
///    the process itself;
/// 5. it waits until they are gone.
///
/// `Err` when the record holds values that cannot be a PID or a start time.
pub(crate) fn end_command(nonce: &str, old: &ServerSession) -> Result<String, String> {
    let linux = old.boot.is_some();
    let start = if linux { old.start.clone() } else { old.start.replace(' ', "_") };
    let ok_start = !start.is_empty() && start.bytes().all(|b| b.is_ascii_alphanumeric() || b == b':' || b == b'_');
    let boot = old.boot.clone().unwrap_or_default();
    let ok_boot = boot.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
    if old.pid <= 1 || !ok_start || !ok_boot || (linux && !start.bytes().all(|b| b.is_ascii_digit())) {
        return Err(format!("the record of the session makes no sense (pid {}, start {:?})", old.pid, old.start));
    }
    let say = |what: &str| format!("echo \"{END_TAG} {nonce} {what}\"");
    let script = format!(
        "p={pid}; w={start}; wb={boot}; L={l}; \
         if [ $L = 1 ]; then [ \"$(cat /proc/sys/kernel/random/boot_id 2>/dev/null)\" = \"$wb\" ] || {{ {reboot}; exit 0; }}; fi; \
         st() {{ if [ $L = 1 ]; then s=$(cat /proc/$1/stat 2>/dev/null) || return 1; s=${{s##*)}}; set -- $s; [ \"$1\" = Z ] && return 1; echo \"${{20}}\"; \
         else case \"$(ps -o stat= -p $1 2>/dev/null)\" in \"\"|Z*) return 1;; esac; set -- $(ps -o lstart= -p $1 2>/dev/null); [ $# -gt 0 ] || return 1; echo \"$*\" | tr \" \" _; fi; }}; \
         kids() {{ if [ $L = 1 ]; then cat /proc/$1/task/*/children 2>/dev/null; \
         else ps -A -o pid= -o ppid= 2>/dev/null | while read a b; do [ \"$b\" = \"$1\" ] && echo $a; done; fi; }}; \
         [ \"$(st $p)\" = \"$w\" ] || {{ {changed}; exit 0; }}; \
         kill -STOP $p 2>/dev/null || {{ {refused}; exit 0; }}; \
         [ \"$(st $p)\" = \"$w\" ] || {{ kill -CONT $p 2>/dev/null; {changed}; exit 0; }}; \
         all=; todo=$p; \
         while [ -n \"$todo\" ]; do next=; for q in $todo; do for c in $(kids $q); do s=$(st $c) || continue; \
         kill -STOP $c 2>/dev/null; all=\"$all $c:$s\"; next=\"$next $c\"; done; done; todo=$next; done; \
         n=0; for e in $all; do c=${{e%%:*}}; [ \"$(st $c)\" = \"${{e#*:}}\" ] && kill -KILL $c 2>/dev/null && n=$((n+1)); done; \
         [ \"$(st $p)\" = \"$w\" ] && kill -KILL $p 2>/dev/null; \
         i=0; while [ $i -lt {tenths} ]; do left=0; [ \"$(st $p)\" = \"$w\" ] && left=1; \
         for e in $all; do [ \"$(st ${{e%%:*}})\" = \"${{e#*:}}\" ] && left=1; done; \
         [ $left = 0 ] && {{ {ended}; exit 0; }}; sleep 0.1; i=$((i+1)); done; {late}",
        pid = old.pid,
        l = u8::from(linux),
        tenths = GONE_TENTHS,
        reboot = say("unsure reboot"),
        changed = say("unsure changed"),
        refused = say("unsure refused"),
        ended = say("ended $n"),
        late = say("unsure late"),
    );
    Ok(format!("exec /bin/sh -c '{script}'"))
}

/// What the answer to [`end_command`] says.
pub(crate) fn parse_end(out: &str, nonce: &str, pid: u32) -> SessionEnd {
    let head = format!("{END_TAG} {nonce} ");
    let Some(line) = out.lines().rev().find_map(|l| l.trim().strip_prefix(&head)) else {
        return SessionEnd::Unsure("the server gave no answer to the end of the old session".into());
    };
    let mut w = line.split_whitespace();
    match (w.next(), w.next()) {
        (Some("ended"), Some(n)) => SessionEnd::Ended { pid, children: n.parse().unwrap_or(0) },
        (Some("unsure"), Some("reboot")) => SessionEnd::Unsure("the server was started again since".into()),
        (Some("unsure"), Some("changed")) => {
            SessionEnd::Unsure(format!("process {pid} has ended or belongs to another process now"))
        }
        (Some("unsure"), Some("refused")) => SessionEnd::Unsure(format!("process {pid} cannot be stopped")),
        (Some("unsure"), Some("late")) => SessionEnd::Unsure(format!("process {pid} did not end in time")),
        _ => SessionEnd::Unsure(format!("the server gave an answer that makes no sense: {line}")),
    }
}

#[cfg(test)]
mod end_tests {
    use super::*;

    fn s(pid: u32, start: &str, boot: Option<&str>) -> ServerSession {
        ServerSession { pid, start: start.into(), boot: boot.map(str::to_string) }
    }

    #[test]
    fn only_records_that_make_sense_give_a_command() {
        assert!(end_command("n", &s(4242, "1234", Some("ab-12"))).is_ok());
        assert!(end_command("n", &s(4242, "Tue Dec 15 10:00:01 2026", None)).is_ok());
        assert!(end_command("n", &s(1, "1234", Some("ab"))).is_err());
        assert!(end_command("n", &s(4242, "", Some("ab"))).is_err());
        assert!(end_command("n", &s(4242, "12;kill -9 1", Some("ab"))).is_err());
        assert!(end_command("n", &s(4242, "Tue 10:00", Some("ab"))).is_err());
        assert!(end_command("n", &s(4242, "1234", Some("ab;rm"))).is_err());
        assert!(end_command("n", &s(4242, "Tue $(x)", None)).is_err());
    }

    #[test]
    fn the_command_never_ends_anything_by_name() {
        let c = end_command("n", &s(4242, "1234", Some("ab-12"))).unwrap();
        for word in ["pkill", "killall", "pgrep", "kill -9 -", "kill -KILL -", "kill -KILL 0", "kill -1"] {
            assert!(!c.contains(word), "{word} in {c}");
        }
        let inner = &c["exec /bin/sh -c '".len()..c.len() - 1];
        assert!(!inner.contains('\'') && !inner.contains('!'), "{inner}");
    }

    #[test]
    fn answers() {
        assert_eq!(parse_end("RSEND1 n ended 3\n", "n", 7), SessionEnd::Ended { pid: 7, children: 3 });
        assert!(matches!(parse_end("RSEND1 n unsure changed", "n", 7), SessionEnd::Unsure(_)));
        assert!(matches!(parse_end("RSEND1 x ended 3", "n", 7), SessionEnd::Unsure(_)));
        assert!(matches!(parse_end("", "n", 7), SessionEnd::Unsure(_)));
    }
}
