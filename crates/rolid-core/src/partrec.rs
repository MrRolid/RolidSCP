//! Part records (ADR 0024): when a transfer cannot safely continue its part
//! file after a reconnection through a proxy, it starts over in a part file
//! of its own (`name.<tag>.filepart`). Each such part file, and the part file
//! it leaves behind, is first written in a record in the state folder. Cleanup
//! (at the end of the job, and at the next connection to the server) deletes
//! only files that have a record and still look as the record says; never
//! anything by its name alone.
//!
//! A record is one small file `<pid>-<n>.part-record` (written to a temporary
//! name and renamed, so it is whole or missing):
//!
//! ```text
//! rolidscp-part-record 1
//! <server>
//! <path on the server>
//! <largest size the file can have>
//! <when the record was made, seconds since 1970>
//! ```

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::vfs::{EntryKind, Vfs};

const EXT: &str = "part-record";
const HEADER: &str = "rolidscp-part-record 1";

/// How far the server's clock may be off from this computer's: a file whose
/// modification time is further than this from when the record was made is
/// not the file the record speaks of.
pub const CLOCK_SLACK: Duration = Duration::from_secs(24 * 3600);

/// One record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartRecord {
    /// `user@host:port` ([`Vfs::journal_key`]).
    pub server: String,
    pub path: String,
    /// The part file never gets bigger than this (the size of the source).
    pub max_size: u64,
    /// When the record was made (before the file was opened).
    pub made: u64,
}

impl PartRecord {
    fn encode(&self) -> String {
        format!("{HEADER}\n{}\n{}\n{}\n{}\n", self.server, self.path, self.max_size, self.made)
    }

    fn decode(text: &str) -> Option<PartRecord> {
        let mut l = text.lines();
        if l.next()? != HEADER {
            return None;
        }
        let server = l.next()?.to_string();
        let path = l.next()?.to_string();
        let max_size = l.next()?.parse().ok()?;
        let made = l.next()?.parse().ok()?;
        (!server.is_empty() && !path.is_empty()).then_some(PartRecord { server, path, max_size, made })
    }

    /// The file `size` bytes big, last changed at `modified`, is the one this
    /// record speaks of.
    pub fn matches(&self, kind: EntryKind, size: u64, modified: Option<SystemTime>) -> bool {
        let Some(m) = modified.and_then(|m| m.duration_since(UNIX_EPOCH).ok()) else { return false };
        let m = m.as_secs();
        kind == EntryKind::File
            && size <= self.max_size
            && m + CLOCK_SLACK.as_secs() >= self.made
            && m <= now().saturating_add(CLOCK_SLACK.as_secs())
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The folder of the records.
#[derive(Clone, Debug)]
pub struct PartRecords {
    dir: PathBuf,
}

/// A record written by [`PartRecords::add`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordId(PathBuf);

impl PartRecords {
    pub fn new(dir: impl Into<PathBuf>) -> PartRecords {
        PartRecords { dir: dir.into() }
    }

    /// Write a record for `path` on `server`; it is on the disk when this
    /// returns (before the file is opened).
    pub fn add(&self, server: &str, path: &str, max_size: u64) -> std::io::Result<RecordId> {
        static N: AtomicU64 = AtomicU64::new(0);
        if server.contains('\n') || path.contains('\n') {
            return Err(std::io::Error::other("a line break in the name"));
        }
        std::fs::create_dir_all(&self.dir)?;
        let n = N.fetch_add(1, Ordering::Relaxed);
        let name = format!("{}-{n}.{EXT}", std::process::id());
        let tmp = self.dir.join(format!(".{name}.tmp"));
        let rec = PartRecord { server: server.into(), path: path.into(), max_size, made: now() };
        std::fs::write(&tmp, rec.encode())?;
        let path = self.dir.join(name);
        std::fs::rename(&tmp, &path)?;
        Ok(RecordId(path))
    }

    /// The file of the record is gone (put in place, or deleted).
    pub fn remove(&self, id: &RecordId) {
        let_go(id);
        let _ = std::fs::remove_file(&id.0);
    }

    /// The records of `server`.
    pub fn of_server(&self, server: &str) -> Vec<(RecordId, PartRecord)> {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return Vec::new() };
        let mut v: Vec<_> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|x| x.to_str()) == Some(EXT))
            .filter_map(|p| {
                let r = PartRecord::decode(&std::fs::read_to_string(&p).ok()?)?;
                (r.server == server).then_some((RecordId(p), r))
            })
            .collect();
        v.sort_by(|a, b| a.1.path.cmp(&b.1.path));
        v
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

/// The records held by running jobs of this program: no cleanup takes them.
static HELD: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// A running job uses the file of record `id` ([`clean`] leaves it alone).
pub fn hold(id: &RecordId) {
    HELD.lock().unwrap_or_else(|e| e.into_inner()).push(id.0.clone());
}

/// The job is done with the file of record `id`.
pub fn let_go(id: &RecordId) {
    HELD.lock().unwrap_or_else(|e| e.into_inner()).retain(|p| *p != id.0);
}

fn held(id: &RecordId) -> bool {
    HELD.lock().unwrap_or_else(|e| e.into_inner()).contains(&id.0)
}

/// The record was made by another running copy of the program (its name
/// starts with that process's PID): its jobs may still use the file.
fn of_another_running_copy(id: &RecordId) -> bool {
    let Some(pid) = id.0.file_name().and_then(|n| n.to_str()).and_then(|n| n.split('-').next()).and_then(|p| p.parse::<u32>().ok())
    else {
        return false;
    };
    pid != std::process::id() && Path::new("/proc").join(pid.to_string()).exists()
}

/// What [`clean`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cleaned {
    /// Deleted part files.
    pub deleted: Vec<String>,
    /// Files with a record that no longer look as it says: left alone, the
    /// record dropped.
    pub kept: Vec<String>,
}

/// Delete the part files of `fs`'s server that have a record and still look
/// as it says; drop the records of files that are gone or changed. Records
/// whose file cannot be checked now (the connection is down) stay for later,
/// and so do the records running jobs hold, here or in another running copy.
pub async fn clean(records: &PartRecords, fs: &dyn Vfs) -> Cleaned {
    clean_where(records, fs, |id| !held(id) && !of_another_running_copy(id)).await
}

/// [`clean`] for the records `ids` only (a job's own, at its end).
pub async fn clean_only(records: &PartRecords, fs: &dyn Vfs, ids: &[RecordId]) -> Cleaned {
    clean_where(records, fs, |id| ids.contains(id) && !held(id)).await
}

async fn clean_where(records: &PartRecords, fs: &dyn Vfs, take: impl Fn(&RecordId) -> bool) -> Cleaned {
    let mut out = Cleaned::default();
    let Some(server) = fs.journal_key() else { return out };
    for (id, r) in records.of_server(&server).into_iter().filter(|(id, _)| take(id)) {
        match fs.stat(&r.path).await {
            Ok(e) if r.matches(e.kind, e.size, e.modified) => match fs.remove_file(&r.path).await {
                Ok(()) => {
                    records.remove(&id);
                    out.deleted.push(r.path);
                }
                Err(e) if e.is_not_found() => records.remove(&id),
                Err(_) => {}
            },
            Ok(_) => {
                records.remove(&id);
                out.kept.push(r.path);
            }
            Err(e) if e.is_not_found() => records.remove(&id),
            Err(_) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_round_trips() {
        let r = PartRecord { server: "alex@example.com:22".into(), path: "/a b/c.r1.filepart".into(), max_size: 7, made: 1_700_000_000 };
        assert_eq!(PartRecord::decode(&r.encode()), Some(r));
        assert_eq!(PartRecord::decode("rolidscp-part-record 2\nx\ny\n1\n2\n"), None);
        assert_eq!(PartRecord::decode("rolidscp-part-record 1\nx\ny\n1\n"), None);
    }

    #[test]
    fn a_file_matches_only_as_the_record_says() {
        let made = now();
        let r = PartRecord { server: "s".into(), path: "p".into(), max_size: 100, made };
        let t = |secs: u64| Some(UNIX_EPOCH + Duration::from_secs(secs));
        assert!(r.matches(EntryKind::File, 100, t(made)));
        assert!(r.matches(EntryKind::File, 0, t(made - 3600)));
        assert!(!r.matches(EntryKind::File, 101, t(made)));
        assert!(!r.matches(EntryKind::Dir, 0, t(made)));
        assert!(!r.matches(EntryKind::Symlink, 0, t(made)));
        assert!(!r.matches(EntryKind::File, 0, t(made - 3 * 24 * 3600)));
        assert!(!r.matches(EntryKind::File, 0, t(made + 3 * 24 * 3600)));
        assert!(!r.matches(EntryKind::File, 0, None));
    }

    #[test]
    fn records_are_kept_per_server() {
        let d = std::env::temp_dir().join(format!("rolid-partrec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let recs = PartRecords::new(&d);
        let a = recs.add("a@h:22", "/x.t.filepart", 5).unwrap();
        recs.add("b@h:22", "/y.t.filepart", 5).unwrap();
        assert!(recs.add("a@h:22", "/bad\nname", 5).is_err());
        assert_eq!(recs.of_server("a@h:22").len(), 1);
        recs.remove(&a);
        assert!(recs.of_server("a@h:22").is_empty());
        assert_eq!(recs.of_server("b@h:22").len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }
}
