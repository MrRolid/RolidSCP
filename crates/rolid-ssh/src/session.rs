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
