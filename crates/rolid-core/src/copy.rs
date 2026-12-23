//! Recursive copy between any two `Vfs` backends, with progress reporting,
//! conflict policies and safe partial files (`name.filepart`, like WinSCP).
//!
//! A file is first written to `name.filepart` and put in place of the target
//! only when complete ([`crate::replace::safe_replace`]: atomically where the
//! backend can), so an interrupted transfer never leaves a truncated file under
//! the real name.
//!
//! With [`Conflict::Resume`] a `.filepart` is continued only when it is known to
//! belong to the same source: a big file gets `name.filepart-info` next to it
//! (source path, size and modification time; for a local source also its
//! [`FileId`]). A part file that does not match,
//! or cannot be checked, is not continued; it is left alone and reported (the
//! user can start over with "Overwrite").

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use rolid_text::{txt, txtn, Text};

use crate::rate::RateLimit;
use crate::vfs::{validate_name, Entry, EntryKind, FileId, Vfs, VfsError, VfsResult};

const BUF_SIZE: usize = 256 * 1024;

/// Files smaller than this whose name is free in the target go several at a
/// time: each one costs a few round trips to a server, not bandwidth.
const SMALL_FILE: u64 = RESUME_INFO_MIN;
/// How many small files are transferred at the same time.
const SMALL_AT_ONCE: usize = 16;
pub const PARTIAL_SUFFIX: &str = ".filepart";
/// Next to a `.filepart`: which source it belongs to (see the module docs).
pub const PARTIAL_INFO_SUFFIX: &str = ".filepart-info";
/// Files from this size get a [`PARTIAL_INFO_SUFFIX`] file and can be resumed
/// after the program was restarted. A smaller part file without one is simply
/// written again from the start.
pub const RESUME_INFO_MIN: u64 = 1024 * 1024;
/// Reading for a checksum: bigger pieces, each one costs a change of threads.
const HASH_BUF: usize = 2 * 1024 * 1024;
/// A move has the system write what it copied to the disk every so many bytes.
const SYNC_EVERY: u64 = 64 * 1024 * 1024;
const INFO_HEADER: &str = "rolidscp-filepart 1";

/// When continuing a `.filepart` on a remote destination, start this much before
/// its end. Writes are pipelined (many in flight); a server that does not apply
/// them strictly in order could leave a hole just before the end when the
/// connection breaks. Rewriting the tail makes the result correct either way.
/// It is what an SFTP upload keeps on the way (64 writes of 32 kB). Used only
/// when the destination does not know how far the server confirmed the file
/// ([`Vfs::write_confirmed`]: after a restart of the program); otherwise just
/// the unconfirmed rest is written again.
pub const RESUME_MARGIN: u64 = 2 * 1024 * 1024;

/// A file on a server may grow while it is copied (a log being written), but
/// not without end: from a server that sends more than its size plus this
/// much (or twice its size), the file is not taken (a broken or hostile server
/// would fill the disk).
pub const MAX_GROWTH: u64 = 64 * 1024 * 1024;

/// Less free space than this after a failed write: the target disk is full
/// (writes go in pieces of up to a few MiB, the last ones did not fit).
const LOW_SPACE: u64 = 4 * 1024 * 1024;

/// How many times one transfer is continued automatically after the connection
/// was lost (then it fails and can be retried by hand).
pub const MAX_AUTO_RETRIES: u32 = 5;

/// What a copy job already did – kept across retries, so a repeated run skips
/// finished files and continues the interrupted one from its `.filepart`.
#[derive(Debug, Clone, Default)]
pub struct CopyState {
    completed: std::collections::HashSet<String>,
    in_flight: Option<String>,
    /// The next run continues after an interruption.
    retrying: bool,
    /// Moving: files really written to the target.
    moved_files: Vec<Moved>,
    /// Moving: source folders whose contents were copied (children first).
    moved_dirs: Vec<String>,
    /// [`Vfs::resume_epoch`] of the target when the job started: while it is
    /// the same, part files are continued (ADR 0024).
    epoch: Option<u64>,
    /// The part file of the file in flight.
    in_flight_part: Option<String>,
    /// The source of the file in flight as it was when its copy began.
    in_flight_src: Option<SourceState>,
    /// Part files a lost connection left behind (part file, the largest size
    /// it can have, the epoch it was written in): after an unsafe
    /// reconnection they are recorded for cleanup.
    left: Vec<(String, u64, u64)>,
}

/// A file a move wrote to the target, with the source as it was when read.
#[derive(Debug, Clone)]
struct Moved {
    src: String,
    dst: String,
    size: u64,
    modified: Option<std::time::SystemTime>,
    /// The file and its exact times right before it was opened (a local source).
    id: Option<FileId>,
    /// BLAKE3 of the source as it was read for the copy; `None` when it was not
    /// read whole in this run (a continued part file, a file copied before).
    hash: Option<[u8; 32]>,
}

/// A source as it was: size, modification time, and what a local disk knows.
type SourceState = (u64, Option<std::time::SystemTime>, Option<FileId>);

/// What deleting the sources after a move left behind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MoveCleanup {
    /// Source files deleted.
    pub deleted: usize,
    /// Source files kept: skipped by the conflict choice, or not found in the
    /// target with the same size.
    pub kept: Vec<String>,
    /// Source files kept because they changed while they were being moved
    /// (another size or modification time than when they were read; a local
    /// file also another inode or ctime).
    pub changed: Vec<String>,
    /// Source files kept because the checksum of the copy differs from the source.
    pub mismatch: Vec<String>,
    /// Files whose copy was compared by checksum before the source was deleted.
    pub verified: usize,
    /// Source folders kept because something stayed in them.
    pub kept_dirs: usize,
    /// Canceled in this phase. Before [`Phase::Deleting`] no original was
    /// deleted; the finished copies stay in the target too.
    pub canceled: Option<Phase>,
    /// Then: finished copies whose original is still there.
    pub both: usize,
    /// The copies could not be written to the disk: no original was deleted.
    pub not_written: Option<Text>,
}

impl CopyState {
    /// Destination paths finished (or skipped) so far.
    pub fn completed(&self) -> usize {
        self.completed.len()
    }
}

/// What to do when the destination file already exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Conflict {
    #[default]
    Overwrite,
    Skip,
    /// Overwrite only if the source is newer (by modification time).
    Newer,
    /// Continue interrupted transfers (`.filepart`, or a shorter target);
    /// identical-size targets are skipped, anything else is overwritten.
    Resume,
}

/// A file or folder the job could not copy (in [`CopyJob::keep_going`] mode the
/// job continues without it and reports it at the end).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub path: String,
    pub error: Text,
}

#[derive(Debug, Clone, Default)]
pub struct Progress {
    pub current: String,
    pub files_done: u64,
    pub files_skipped: u64,
    pub bytes_done: u64,
    /// Bytes not transferred because they were already present (resume).
    pub bytes_resumed: u64,
    pub started: Option<Instant>,
    /// Files written again from the start because continuing them through a
    /// proxy was not safe (ADR 0024).
    pub restarted: u64,
    /// Extracting / testing an archive: bytes of the archive read and its size
    /// (the progress, speed and remaining time go by these).
    pub read: Option<(u64, u64)>,
    /// What the job does now; a move goes through all of them.
    pub phase: Phase,
    /// Progress in the phases after copying: bytes read of all
    /// ([`Phase::Verifying`]) or originals deleted of all ([`Phase::Deleting`]).
    pub phase_done: u64,
    pub phase_total: u64,
    pub phase_started: Option<Instant>,
    /// A move that will be verified: everything copied is read once more
    /// afterwards, and the remaining time counts with it.
    pub verifies: bool,
    /// Bytes of continued files, whose sources are read again for the check.
    pub reread: u64,
}

/// The steps of a move between disks or servers, in this order. Up to the
/// last one every original is still in its place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Phase {
    #[default]
    Copying,
    /// Waiting until the copies are on the disk, not only in memory.
    Writing,
    /// Comparing the copies with the originals by checksum.
    Verifying,
    /// Deleting the originals.
    Deleting,
}

/// How much a copy job has in all (counted in the background while it runs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub files: u64,
    pub bytes: u64,
    /// Counting finished (otherwise the numbers are "at least").
    pub done: bool,
}

impl Totals {
    /// "file 3 of 120" for the status line. While counting: "file 3 of 120+".
    pub fn file_text(&self, p: &Progress) -> Text {
        let seen = p.files_done + p.files_skipped;
        if self.files == 0 {
            return if self.done { txtn!("{n} file", "{n} files", seen) } else { txt!("file {num}", num = seen + 1) };
        }
        let n = (seen + 1).min(self.files.max(seen));
        let total = self.files.max(seen);
        if self.done {
            txt!("file {num} of {total}", num = n, total = total)
        } else {
            txt!("file {num} of {total}+", num = n, total = total)
        }
    }
}

/// Count files and bytes of `items` (`(dir, name)`) like the copy walks them:
/// directory symlinks are not followed, special files are skipped, unreadable
/// folders count as empty. `update` gets the running totals.
pub async fn measure(
    fs: &dyn Vfs,
    items: &[(String, String)],
    stop: &AtomicBool,
    update: &(dyn Fn(Totals) + Send + Sync),
) -> Totals {
    let mut t = Totals::default();
    for (dir, name) in items {
        let path = fs.join(dir, name);
        let Ok(e) = fs.stat(&path).await else { continue };
        if e.is_dir_like() {
            if measure_dir(fs, &path, stop, &mut t, update).await.is_err() {
                return t;
            }
        } else {
            t.files += 1;
            t.bytes = t.bytes.saturating_add(e.size);
        }
        update(t);
    }
    t.done = !stop.load(Ordering::Relaxed);
    update(t);
    t
}

fn measure_dir<'a>(
    fs: &'a dyn Vfs,
    dir: &'a str,
    stop: &'a AtomicBool,
    t: &'a mut Totals,
    update: &'a (dyn Fn(Totals) + Send + Sync),
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), ()>> + Send + 'a>> {
    Box::pin(async move {
        if stop.load(Ordering::Relaxed) {
            return Err(());
        }
        let Ok(entries) = fs.list(dir).await else { return Ok(()) };
        for e in entries {
            match e.kind {
                EntryKind::Dir => measure_dir(fs, &fs.join(dir, &e.name), stop, t, update).await?,
                EntryKind::Symlink if e.link_to_dir => {}
                EntryKind::Other => {}
                _ => {
                    t.files += 1;
                    t.bytes = t.bytes.saturating_add(e.size);
                }
            }
        }
        update(*t);
        Ok(())
    })
}

impl Progress {
    /// Transfer rate in bytes per second (excluding resumed bytes).
    pub fn rate(&self) -> f64 {
        match self.started {
            Some(t) if t.elapsed().as_secs_f64() > 0.2 => {
                self.bytes_done as f64 / t.elapsed().as_secs_f64()
            }
            _ => 0.0,
        }
    }
}

/// One step of a copy, in a box.
type Step<'b> = std::pin::Pin<Box<dyn std::future::Future<Output = VfsResult<()>> + Send + 'b>>;

pub struct CopyJob<'a> {
    pub src: &'a dyn Vfs,
    pub dst: &'a dyn Vfs,
    pub cancel: Arc<AtomicBool>,
    pub on_progress: &'a (dyn Fn(&Progress) + Send + Sync),
    pub conflict: Conflict,
    /// Shared bandwidth limit (all transfers together).
    pub limit: Option<Arc<RateLimit>>,
    progress: Progress,
    state: CopyState,
    keep_going: bool,
    failures: Vec<Failure>,
    /// Moving (F6 between disks): remember what was written, for deleting the sources.
    moving: bool,
    /// Name of the (single) item in the target, when it differs.
    target_name: Option<String>,
    /// Moving: compare source and copy by checksum before deleting the source.
    verify: bool,
    /// Part files not continued because they could not be matched to their source.
    not_resumed: Vec<String>,
    /// Files started over in a part file of their own (ADR 0024).
    restarted: Vec<String>,
    /// Where the records of such part files go.
    records: Option<crate::partrec::PartRecords>,
    /// Names this job's part files of its own.
    job_n: u64,
    /// The records this job made and still holds (part file → record).
    own_records: std::sync::Mutex<HashMap<String, crate::partrec::RecordId>>,
    /// Bytes of the file being written that `progress.bytes_done` counts.
    in_flight_counted: u64,
    /// Bytes of the file being written that `progress.bytes_resumed` counts.
    in_flight_resumed: u64,
    /// Targets counted in [`Progress::reread`].
    reread: Vec<String>,
}

enum Plan {
    Skip,
    /// Already copied by an earlier run of this job.
    Done,
    /// Write `.filepart` from this offset, then put it in place of the target.
    Write {
        offset: u64,
    },
    /// Resume was asked for, but the `.filepart` cannot be matched to this
    /// source: leave it alone and report it.
    NotResumed,
}

impl<'a> CopyJob<'a> {
    pub fn new(
        src: &'a dyn Vfs,
        dst: &'a dyn Vfs,
        cancel: Arc<AtomicBool>,
        on_progress: &'a (dyn Fn(&Progress) + Send + Sync),
    ) -> Self {
        static JOBS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let state = CopyState { epoch: Some(dst.resume_epoch()), ..Default::default() };
        Self {
            src,
            dst,
            cancel,
            on_progress,
            job_n: JOBS.fetch_add(1, Ordering::Relaxed),
            own_records: std::sync::Mutex::new(HashMap::new()),
            conflict: Conflict::default(),
            limit: None,
            progress: Progress {
                started: Some(Instant::now()),
                ..Default::default()
            },
            state,
            keep_going: false,
            failures: Vec::new(),
            moving: false,
            target_name: None,
            verify: false,
            not_resumed: Vec::new(),
            restarted: Vec::new(),
            records: None,
            in_flight_counted: 0,
            in_flight_resumed: 0,
            reread: Vec::new(),
        }
    }

    /// Moving: compare each copy with its source by checksum before the source
    /// is deleted. The source's is made while it is copied.
    pub fn verify_moved(mut self, on: bool) -> Self {
        self.verify = on;
        self.progress.verifies = on;
        self
    }

    /// Keep a record of each part file a transfer starts over in after an
    /// unsafe reconnection (ADR 0024), so cleanup can delete it.
    pub fn with_part_records(mut self, records: crate::partrec::PartRecords) -> Self {
        self.records = Some(records);
        self
    }

    /// Files written again from the start in a part file of their own, because
    /// continuing through a proxy was not safe (ADR 0024).
    pub fn restarted(&self) -> &[String] {
        &self.restarted
    }

    /// Delete the recorded part files of the target's server that are left
    /// (ADR 0024); done by [`CopyJob::copy_items_retrying`] at its end.
    pub async fn clean_parts(&self) -> crate::partrec::Cleaned {
        match &self.records {
            Some(r) => crate::partrec::clean(r, self.dst).await,
            None => crate::partrec::Cleaned::default(),
        }
    }

    /// The part file for `dst_path`: `name.filepart`, or after an unsafe
    /// reconnection since the job started (ADR 0024) a name of its own,
    /// `name.r<pid>-<job>-<epoch>.filepart`, which no request of a given-up
    /// connection can know.
    fn part_path(&self, dst_path: &str) -> String {
        let now = self.dst.resume_epoch();
        if Some(now) == self.state.epoch {
            crate::vfs::with_suffix(dst_path, PARTIAL_SUFFIX)
        } else {
            crate::vfs::with_suffix(dst_path, &format!(".r{}-{}-{now}{PARTIAL_SUFFIX}", std::process::id(), self.job_n))
        }
    }

    /// `part_path` is a part file of its own (see [`CopyJob::part_path`]).
    fn own_part(dst_path: &str, part_path: &str) -> bool {
        part_path != crate::vfs::with_suffix(dst_path, PARTIAL_SUFFIX)
    }

    /// Record `part_path` (ADR 0024) before it is opened, or before it is
    /// left behind; held while the job runs, so no cleanup takes it.
    fn record_part(&self, part_path: &str, max_size: u64) {
        let (Some(recs), Some(server)) = (&self.records, self.dst.journal_key()) else { return };
        let mut own = self.own_records.lock().unwrap();
        if own.contains_key(part_path) {
            return;
        }
        if let Ok(id) = recs.add(&server, part_path, max_size) {
            crate::partrec::hold(&id);
            own.insert(part_path.to_owned(), id);
        }
    }

    /// `part_path` is gone (put in place or deleted): its record goes too.
    fn part_done(&self, part_path: &str) {
        if let (Some(recs), Some(id)) = (&self.records, self.own_records.lock().unwrap().remove(part_path)) {
            recs.remove(&id);
        }
    }

    /// After a reconnection: the part files a lost connection left behind are
    /// recorded for cleanup when the reconnection was not safe (requests of
    /// the given-up connection can still reach them).
    fn after_reconnect(&mut self) {
        let now = self.dst.resume_epoch();
        for (part, max, epoch) in std::mem::take(&mut self.state.left) {
            if epoch != now {
                self.record_part(&part, max);
            }
        }
    }

    /// At the end of the job: delete this job's recorded part files that are
    /// left and still look as recorded (ADR 0024).
    async fn finish_parts(&mut self) {
        let ids: Vec<_> = self.own_records.lock().unwrap().drain().map(|(_, id)| id).collect();
        for id in &ids {
            crate::partrec::let_go(id);
        }
        if let (Some(recs), false) = (&self.records, ids.is_empty()) {
            crate::partrec::clean_only(recs, self.dst, &ids).await;
        }
    }

    /// Part files (`.filepart`) that were not continued because they could not
    /// be matched to their source (target paths).
    pub fn not_resumed(&self) -> &[String] {
        &self.not_resumed
    }

    /// A move: the job remembers what it really wrote, so that
    /// [`CopyJob::delete_moved_sources`] deletes only those sources afterwards.
    /// Symbolic links are not moved (they stay in the source).
    pub fn moving(mut self) -> Self {
        self.moving = true;
        self
    }

    /// The copied item gets this name in the target (only for a single item).
    pub fn with_target_name(mut self, name: Option<String>) -> Self {
        self.target_name = name;
        self
    }

    fn phase(&mut self, phase: Phase, total: u64) {
        let p = &mut self.progress;
        (p.phase, p.phase_done, p.phase_total, p.phase_started) = (phase, 0, total, Some(Instant::now()));
        (self.on_progress)(&self.progress);
    }

    /// The [`FileId`] of a source about to be read (`None` for a server). A
    /// file changed a moment ago is waited for, until a further change must
    /// show; one that keeps changing gets an id that will not match later.
    async fn settled_id(&self, path: &str) -> VfsResult<Option<FileId>> {
        let mut id = self.src.file_id(path).await?;
        for _ in 0..3 {
            let Some(i) = id else { return Ok(None) };
            let wait = i.settles_in(std::time::SystemTime::now());
            if wait.is_zero() {
                return Ok(id);
            }
            self.check_cancel()?;
            tokio::time::sleep(wait).await;
            id = self.src.file_id(path).await?;
        }
        Ok(id.map(|i| if i.settles_in(std::time::SystemTime::now()).is_zero() { i } else { FileId { ctime: (0, 0), ..i } }))
    }

    /// The source is still what was read, and (`copy`) the copy is there with
    /// its size. `relinked`: files whose ctime this move itself changed by
    /// deleting another name of them (what they were, what they are now).
    async fn unchanged(&self, m: &Moved, copy: bool, relinked: &HashMap<u64, (FileId, FileId)>, out: &mut MoveCleanup) -> bool {
        let same_dst = !copy || self.dst.stat(&m.dst).await.is_ok_and(|e| e.size == m.size);
        let same_id = |now: Option<FileId>| {
            now == m.id || m.id.is_some_and(|id| relinked.get(&id.inode).is_some_and(|(was, is)| *was == id && now == Some(*is)))
        };
        // The id last: it is the more exact one, so nothing comes between it and the deleting.
        match (self.src.stat(&m.src).await, self.src.file_id(&m.src).await) {
            (Ok(now), Ok(id)) if now.size != m.size || now.modified != m.modified || !same_id(id) => out.changed.push(m.src.clone()),
            (Ok(_), Ok(_)) if same_dst => return true,
            _ => out.kept.push(m.src.clone()),
        }
        false
    }

    /// After a successful move: delete each source file that is in the target
    /// with its size and still has the size and modification time (a local one
    /// also the inode and the exact times) it had when it was read (and, with [`CopyJob::verify_moved`], the same checksum as
    /// the copy); then the source folders that became empty. Nothing else is
    /// deleted. The copies are on the disk first, and all of them are compared
    /// before the first source goes: until then canceling loses nothing.
    pub async fn delete_moved_sources(&mut self) -> MoveCleanup {
        let mut out = MoveCleanup::default();
        let moved = std::mem::take(&mut self.state.moved_files);
        out.both = moved.len();
        if self.cancel.load(Ordering::Relaxed) {
            out.canceled = Some(Phase::Writing);
            return out;
        }
        if !moved.is_empty() {
            self.phase(Phase::Writing, 0);
            let paths: Vec<String> = moved.iter().map(|m| m.dst.clone()).collect();
            match or_canceled(self.dst.sync_files(&paths), &self.cancel).await {
                Ok(_) => {}
                Err(e) if e.is_canceled() => {
                    out.canceled = Some(Phase::Writing);
                    return out;
                }
                Err(e) => {
                    out.not_written = Some(e.text());
                    return out;
                }
            }
        }
        let mut good = Vec::new();
        if self.verify {
            // A source whose checksum is not known yet is read too.
            let total = moved.iter().map(|m| m.size.saturating_mul(if m.hash.is_some() { 1 } else { 2 })).fold(0, u64::saturating_add);
            self.phase(Phase::Verifying, total);
            for m in moved {
                self.progress.current = m.src.clone();
                (self.on_progress)(&self.progress);
                if !self.unchanged(&m, true, &HashMap::new(), &mut out).await {
                    continue;
                }
                let src = match m.hash {
                    Some(h) => Ok(h),
                    None => self.phase_checksum(false, &m.src).await,
                };
                let copy = if src.is_ok() { self.phase_checksum(true, &m.dst).await } else { Err(VfsError::canceled()) };
                if self.cancel.load(Ordering::Relaxed) {
                    out.canceled = Some(Phase::Verifying);
                    return out;
                }
                match (src, copy) {
                    (Ok(a), Ok(b)) if a == b => {
                        out.verified += 1;
                        good.push(m);
                    }
                    (Ok(_), Ok(_)) => out.mismatch.push(m.src),
                    _ => out.kept.push(m.src),
                }
            }
        } else {
            good = moved;
        }
        self.phase(Phase::Deleting, good.len() as u64);
        // For a file with more names (hard links) moved here: the next one.
        let mut next_name: HashMap<usize, String> = HashMap::new();
        let mut last: HashMap<u64, usize> = HashMap::new();
        for (i, m) in good.iter().enumerate().rev() {
            if let Some(id) = m.id.filter(|id| id.links > 1 && id.inode != 0) {
                if let Some(next) = last.insert(id.inode, i) {
                    next_name.insert(i, good[next].src.clone());
                }
            }
        }
        let mut relinked: HashMap<u64, (FileId, FileId)> = HashMap::new();
        for (i, m) in good.into_iter().enumerate() {
            if self.cancel.load(Ordering::Relaxed) {
                out.canceled = Some(Phase::Deleting);
                return out;
            }
            self.progress.current = m.src.clone();
            // The copy was looked at when it was compared.
            if self.unchanged(&m, !self.verify, &relinked, &mut out).await {
                if self.src.remove_file(&m.src).await.is_ok() {
                    out.deleted += 1;
                    out.both -= 1;
                    // Its other names are the same file with a new ctime; the
                    // content did not change when the size and mtime are the same.
                    if let (Some(was), Some(other)) = (m.id, next_name.get(&i)) {
                        if let Ok(Some(is)) = self.src.file_id(other).await {
                            if (is.inode, is.size, is.mtime) == (was.inode, was.size, was.mtime) {
                                relinked.insert(was.inode, (was, is));
                            }
                        }
                    }
                } else {
                    out.kept.push(m.src);
                }
            }
            self.progress.phase_done += 1;
            (self.on_progress)(&self.progress);
        }
        for dir in std::mem::take(&mut self.state.moved_dirs) {
            if self.src.remove_dir(&dir).await.is_err() {
                out.kept_dirs += 1;
            }
        }
        out
    }

    /// The checksum of a source, or of a copy as it is on its disk, counted in
    /// the progress of the phase.
    async fn phase_checksum(&mut self, copy: bool, path: &str) -> VfsResult<[u8; 32]> {
        let r = if copy { self.dst.open_read_from_disk(path).await? } else { self.src.open_read(path).await? };
        let (progress, tell) = (&mut self.progress, self.on_progress);
        hash_reader(r, &self.cancel, |n| {
            progress.phase_done += n;
            tell(progress);
        })
        .await
    }

    /// Do not stop at a file that cannot be copied (no permission to read it, an
    /// invalid name…): record it in [`CopyJob::failures`] and go on. A lost
    /// connection and canceling still stop the job.
    pub fn keep_going(mut self) -> Self {
        self.keep_going = true;
        self
    }

    /// What could not be copied (only in [`CopyJob::keep_going`] mode).
    pub fn failures(&self) -> &[Failure] {
        &self.failures
    }

    /// In keep-going mode a per-item error is recorded and swallowed; anything
    /// else (normal mode, lost connection, cancel) is passed on.
    fn tolerate(&mut self, path: &str, r: VfsResult<()>) -> VfsResult<()> {
        // A pipe, socket or device is skipped and reported, also in a job that
        // stops at the first error (it is not a failure of the transfer).
        let special = matches!(&r, Err(e) if e.is_not_regular() || e.is_broken_link());
        match r {
            Err(e) if (self.keep_going || special) && !e.is_connection_lost() && !self.cancel.load(Ordering::Relaxed) => {
                if special {
                    self.progress.files_skipped += 1;
                    (self.on_progress)(&self.progress);
                }
                if !self.failures.iter().any(|f| f.path == path) {
                    let mut error = e.text();
                    if path.contains('\u{FFFD}') {
                        error = txt!("{error} (the name is not valid UTF-8, it cannot be transferred)", error = error);
                    }
                    self.failures.push(Failure { path: path.to_owned(), error });
                }
                Ok(())
            }
            r => r,
        }
    }

    /// Continue an interrupted job: finished files are skipped, the file that was
    /// being written continues from its `.filepart`.
    pub fn with_state(mut self, mut state: CopyState) -> Self {
        state.retrying = true;
        if state.epoch.is_none() {
            state.epoch = self.state.epoch;
        }
        self.state = state;
        self
    }

    pub fn state(&self) -> &CopyState {
        &self.state
    }

    /// Prepare the next run after an interruption (connection lost).
    pub fn prepare_retry(&mut self) {
        self.state.retrying = true;
    }

    /// Copy `items` (`(source dir, name)`) into `dst_dir`. When the connection is
    /// lost, `wait_reconnect(n)` is awaited (n = 1, 2, … up to `max_retries`); if it
    /// returns true the job continues where it stopped, otherwise it fails.
    pub async fn copy_items_retrying<F, Fut>(
        &mut self,
        items: &[(String, String)],
        dst_dir: &str,
        max_retries: u32,
        wait_reconnect: F,
    ) -> VfsResult<()>
    where
        F: FnMut(u32) -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        let r = self.copy_items_retrying_inner(items, dst_dir, max_retries, wait_reconnect).await;
        self.after_reconnect();
        self.finish_parts().await;
        r
    }

    async fn copy_items_retrying_inner<F, Fut>(
        &mut self,
        items: &[(String, String)],
        dst_dir: &str,
        max_retries: u32,
        mut wait_reconnect: F,
    ) -> VfsResult<()>
    where
        F: FnMut(u32) -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        let mut retries = 0;
        // Where the last break happened: a break after progress (a file
        // finished or more bytes written) starts the count again, so a long
        // transfer over a line that keeps breaking goes on as long as it moves.
        let mut last_break: Option<(u64, u64)> = None;
        let mut i = 0;
        while i < items.len() {
            let (dir, name) = &items[i];
            let r = self.copy_entry(dir, name, dst_dir).await;
            let r = self.tolerate(&self.src.join(dir, name), r);
            match r {
                Ok(()) => i += 1,
                Err(e) if e.is_connection_lost() && !self.cancel.load(Ordering::Relaxed) && max_retries > 0 => {
                    let p = &self.progress;
                    let here = (p.files_done + p.files_skipped, p.bytes_done + p.bytes_resumed);
                    if last_break.is_some_and(|b| here.0 > b.0 || here.1 > b.1) {
                        retries = 0;
                    }
                    last_break = Some(here);
                    if retries >= max_retries {
                        return Err(VfsError::ConnectionLost(txtn!(
                            "{error} (the transfer gave up after {n} attempt – try it again manually)",
                            "{error} (the transfer gave up after {n} attempts – try it again manually)",
                            max_retries,
                            error = e.text()
                        )));
                    }
                    retries += 1;
                    if !wait_reconnect(retries).await {
                        return Err(e);
                    }
                    self.after_reconnect();
                    self.prepare_retry();
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    pub fn with_conflict(mut self, c: Conflict) -> Self {
        self.conflict = c;
        self
    }

    pub fn with_limit(mut self, limit: Arc<RateLimit>) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    /// A name with bytes that are not valid UTF-8 (see [`crate::names`]) can
    /// be written only to the local disk: a server gets names as text.
    fn can_name(&self, name: &str) -> VfsResult<()> {
        if !self.dst.is_local_disk() && crate::names::has_escapes(name) {
            return Err(VfsError::Backend(txt!(
                "“{name}”: the name is not valid UTF-8, it cannot be transferred to the server",
                name = crate::names::visible(name).as_ref()
            )));
        }
        Ok(())
    }

    fn check_cancel(&self) -> VfsResult<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err(VfsError::canceled())
        } else {
            Ok(())
        }
    }

    /// Copy entry `name` from directory `src_dir` into directory `dst_dir`.
    pub async fn copy_entry(&mut self, src_dir: &str, name: &str, dst_dir: &str) -> VfsResult<()> {
        validate_name(name)?;
        let src_path = self.src.join(src_dir, name);
        let dst_name = self.target_name.clone().unwrap_or_else(|| name.to_owned());
        validate_name(&dst_name)?;
        self.can_name(&dst_name)?;
        let dst_path = self.dst.join(dst_dir, &dst_name);
        let entry = self.src.stat(&src_path).await?;
        if self.moving && entry.kind == EntryKind::Symlink {
            return Err(VfsError::Backend(txt!(
                "“{name}” is a symbolic link: it cannot be moved between disks (copy it and delete it manually)",
                name = name
            )));
        }
        if entry.is_dir_like() {
            self.copy_dir(&src_path, &dst_path, &entry).await
        } else if entry.kind == EntryKind::Other {
            Err(VfsError::not_regular())
        } else {
            self.copy_file(&src_path, &dst_path, &entry, false).await
        }
    }

    // The steps of `copy_dir`, boxed in functions of their own: each level of a
    // deep tree then takes little stack while it waits for the one below. (A
    // `Box::pin` in `copy_dir` itself builds the future on its stack first.)

    fn boxed_file<'b>(&'b mut self, src_path: &'b str, dst_path: &'b str, src: &'b Entry, free: bool) -> Step<'b>
    where
        'a: 'b,
    {
        Box::pin(self.copy_file(src_path, dst_path, src, free))
    }

    fn boxed_small<'b>(&'b mut self, files: Vec<(String, String, Entry)>) -> Step<'b>
    where
        'a: 'b,
    {
        Box::pin(self.copy_small(files))
    }

    fn boxed_skip<'b>(&'b mut self, src_path: &'b str, dst_path: &'b str, src: &'b Entry) -> Step<'b>
    where
        'a: 'b,
    {
        Box::pin(self.skip_existing(src_path, dst_path, src))
    }

    fn copy_dir<'b>(
        &'b mut self,
        src_path: &'b str,
        dst_path: &'b str,
        entry: &'b Entry,
    ) -> Step<'b>
    where
        'a: 'b,
    {
        Box::pin(async move {
            self.check_cancel()?;
            // Read the source first: an unreadable folder leaves nothing behind
            // (no empty copy with its permissions).
            let entries = match self.src.list(src_path).await {
                Ok(v) => v,
                Err(e) => return self.tolerate(src_path, Err(e)),
            };
            let created = self.dst.stat(dst_path).await.is_err();
            if created {
                if let Err(e) = self.dst.mkdir(dst_path).await {
                    // Without the folder its contents cannot be copied either.
                    return self.tolerate(src_path, Err(e));
                }
                if let Some(m) = entry.mode {
                    let _ = self.dst.set_attrs(dst_path, Some(m & 0o777), None).await;
                }
            }
            // What is in the target folder now (one listing instead of checking
            // every file: a server answers each question after a round trip).
            // `None` = unknown: each file is checked.
            let present: Option<HashMap<String, Entry>> = if created {
                Some(HashMap::new())
            } else {
                self.dst.list(dst_path).await.ok().map(|v| v.into_iter().map(|e| (e.name.clone(), e)).collect())
            };
            let mut small: Vec<(String, String, Entry)> = Vec::new();
            for e in entries {
                let s = self.src.join(src_path, &e.name);
                if let Err(err) = validate_name(&e.name).and_then(|_| self.can_name(&e.name)) {
                    self.tolerate(&s, Err(err))?;
                    continue;
                }
                let d = self.dst.join(dst_path, &e.name);
                let free = present.as_ref().is_some_and(|p| name_is_free(p, &e.name));
                // The target is there (and nothing half-done next to it): the
                // conflict choice decides from the listing; skipping costs nothing.
                if let Some(t) = present.as_ref().filter(|p| e.kind == EntryKind::File && only_target(p, &e.name)).and_then(|p| p.get(&e.name)) {
                    if !self.state.completed.contains(&d) && !self.overwrites(&e, t) {
                        let r = self.boxed_skip(&s, &d, &e).await;
                        self.tolerate(&s, r)?;
                        continue;
                    }
                }
                if free && e.kind == EntryKind::File && e.size < SMALL_FILE && self.limit.is_none() && !self.state.completed.contains(&d) {
                    small.push((s, d, e));
                    if small.len() == SMALL_AT_ONCE {
                        self.boxed_small(std::mem::take(&mut small)).await?;
                    }
                    continue;
                }
                let r = match e.kind {
                    EntryKind::Dir => self.copy_dir(&s, &d, &e).await,
                    // A move leaves links where they are (the folder stays too).
                    EntryKind::Symlink if self.moving => continue,
                    // Do not follow directory symlinks recursively (loops, escaping the tree).
                    EntryKind::Symlink if e.link_to_dir => continue,
                    EntryKind::Other => Err(VfsError::not_regular()),
                    _ => self.boxed_file(&s, &d, &e, free).await,
                };
                self.tolerate(&s, r)?;
            }
            if !small.is_empty() {
                self.boxed_small(small).await?;
            }
            if self.moving && !self.state.moved_dirs.iter().any(|d| d == src_path) {
                self.state.moved_dirs.push(src_path.to_owned());
            }
            Ok(())
        })
    }

    async fn plan(&self, src_path: &str, src: &Entry, id: Option<FileId>, dst_path: &str, part_path: &str) -> Plan {
        if self.state.completed.contains(dst_path) {
            return Plan::Done;
        }
        let target = self.dst.stat(dst_path).await.ok();
        let partial = self.dst.stat(part_path).await.ok();
        // Our own interrupted file (this job, this run of the program): continue
        // it, whatever the conflict policy.
        if self.state.retrying && self.state.in_flight.as_deref() == Some(dst_path) {
            // Unless the source changed since: then from the start.
            if self.state.in_flight_src.is_some_and(|was| was != (src.size, src.modified, id)) {
                return Plan::Write { offset: 0 };
            }
            if let Some(p) = partial.as_ref().filter(|p| p.size <= src.size) {
                return Plan::Write { offset: self.resume_offset(part_path, p.size) };
            }
        }
        if let (Conflict::Resume, Some(p)) = (self.conflict, partial.as_ref()) {
            let info = read_info(self.dst, &info_path(dst_path)).await;
            return match info {
                Some(i) if i.matches(src_path, src, id) && p.size <= src.size => Plan::Write { offset: self.resume_offset(part_path, p.size) },
                None if src.size < RESUME_INFO_MIN => Plan::Write { offset: 0 },
                _ => Plan::NotResumed,
            };
        }
        match target {
            None => Plan::Write { offset: 0 },
            Some(t) if self.overwrites(src, &t) => Plan::Write { offset: 0 },
            Some(_) => Plan::Skip,
        }
    }

    /// The target exists: is it replaced by the source (by the conflict choice)?
    fn overwrites(&self, src: &Entry, target: &Entry) -> bool {
        match self.conflict {
            Conflict::Overwrite => true,
            Conflict::Skip => false,
            Conflict::Newer => match (src.modified, target.modified) {
                // Filesystems differ in timestamp precision: compare whole seconds.
                (Some(s), Some(d)) => secs(s) > secs(d),
                _ => true,
            },
            // Never written into under the real name: a different (also a
            // shorter) target is replaced through a new .filepart.
            Conflict::Resume => !(target.kind == EntryKind::File && target.size == src.size),
        }
    }

    /// A file written to `.filepart` was not in the target folder when it was
    /// listed: put it in place only if the name is still free. If a file got
    /// there meanwhile, the conflict choice decides. Returns false when skipped.
    async fn put_new(&self, part_path: &str, dst_path: &str, src: &Entry) -> VfsResult<bool> {
        match self.dst.rename_noreplace(part_path, dst_path).await {
            Ok(true) => Ok(true),
            Ok(false) => crate::replace::safe_replace(self.dst, part_path, dst_path).await.map(|()| true),
            Err(e) => match self.dst.stat(dst_path).await {
                Ok(t) if self.overwrites(src, &t) => crate::replace::safe_replace(self.dst, part_path, dst_path).await.map(|()| true),
                Ok(_) => {
                    let _ = self.dst.remove_file(part_path).await;
                    Ok(false)
                }
                Err(_) => Err(e),
            },
        }
    }

    /// Copy small files (`(source, target, source entry)`) whose names are free
    /// in the target, all at the same time; then record what each did, in order.
    async fn copy_small(&mut self, files: Vec<(String, String, Entry)>) -> VfsResult<()> {
        self.check_cancel()?;
        self.progress.current = files[0].0.clone();
        (self.on_progress)(&self.progress);
        let this = &*self;
        let epoch = this.dst.resume_epoch();
        let parts: Vec<String> = files.iter().map(|(_, d, _)| this.part_path(d)).collect();
        let results =
            futures_util::future::join_all(files.iter().zip(&parts).map(|((s, d, e), part)| this.small_file(s, d, e, part))).await;
        let mut first_err = None;
        for (((s, d, e), r), part) in files.into_iter().zip(results).zip(parts) {
            if r.as_ref().is_err_and(|e| e.is_connection_lost()) {
                let cap = self.read_cap(e.size);
                self.state.left.push((part, cap, epoch));
            }
            match r {
                Ok(Some((id, hash))) => {
                    self.progress.files_done += 1;
                    self.progress.bytes_done = self.progress.bytes_done.saturating_add(e.size);
                    if self.moving {
                        self.state.moved_files.push(Moved { src: s, dst: d.clone(), size: e.size, modified: e.modified, id, hash });
                    }
                    self.state.completed.insert(d);
                }
                Ok(None) => {
                    self.progress.files_skipped += 1;
                    self.state.completed.insert(d);
                }
                Err(err) => {
                    if let Err(err) = self.tolerate(&s, Err(err)) {
                        first_err.get_or_insert(err);
                    }
                }
            }
        }
        (self.on_progress)(&self.progress);
        first_err.map_or(Ok(()), Err)
    }

    /// One small file of [`CopyJob::copy_small`]: through `.filepart`, put in
    /// place only if the name is still free (or the conflict choice says so).
    /// `None` when skipped, else (for a move) which file the source was and its
    /// checksum.
    async fn small_file(&self, src_path: &str, dst_path: &str, src: &Entry, part_path: &str) -> VfsResult<Option<(Option<FileId>, Option<[u8; 32]>)>> {
        self.check_cancel()?;
        let part_path = part_path.to_owned();
        let id = if self.moving { self.settled_id(src_path).await? } else { None };
        let mut r = self.src.open_read(src_path).await?;
        if Self::own_part(dst_path, &part_path) {
            self.record_part(&part_path, self.read_cap(src.size));
        }
        let mut w = self.dst.open_write(&part_path).await?;
        let mut buf = vec![0u8; (src.size.saturating_add(1)).clamp(4096, BUF_SIZE as u64) as usize];
        let mut write_failed = false;
        let cap = self.read_cap(src.size);
        let mut got = 0u64;
        let mut hasher = (self.moving && self.verify).then(|| Box::new(blake3::Hasher::new()));
        let copied: VfsResult<()> = async {
            loop {
                self.check_cancel()?;
                let n = r.read(&mut buf).await?;
                if n == 0 {
                    return Ok(());
                }
                got += n as u64;
                if got > cap {
                    return Err(too_much(src_path, src.size));
                }
                if let Err(e) = w.write_all(&buf[..n]).await {
                    write_failed = true;
                    return Err(e.into());
                }
                if let Some(h) = &mut hasher {
                    h.update(&buf[..n]);
                }
            }
        }
        .await;
        if let Err(e) = copied {
            let _ = w.flush().await;
            if got > cap {
                drop(w);
                if self.dst.remove_file(&part_path).await.is_ok() {
                    self.part_done(&part_path);
                }
            }
            return Err(if write_failed { self.write_error(e, dst_path).await } else { e });
        }
        if let Err(e) = w.shutdown().await {
            return Err(self.write_error(e.into(), dst_path).await);
        }
        drop(w);
        drop(r);
        let placed = self.put_new(&part_path, dst_path, src).await?;
        self.part_done(&part_path);
        if placed {
            // Keep permission bits (without setuid/setgid/sticky) and modification time.
            let _ = self.dst.set_attrs(dst_path, src.mode.map(|m| m & 0o777), src.modified).await;
        }
        Ok(placed.then(|| (id, hasher.map(|h| *h.finalize().as_bytes()))))
    }

    /// Copy one file. `free`: the target folder's listing has neither the
    /// name nor its `.filepart`, `.filepart-info` or a file left aside by an
    /// interrupted replacement – no checks of the target are needed.
    async fn copy_file(&mut self, src_path: &str, dst_path: &str, src: &Entry, free: bool) -> VfsResult<()> {
        self.check_cancel()?;
        self.progress.current = src_path.to_owned();
        (self.on_progress)(&self.progress);
        // A link to a pipe would make the server (or this computer) wait for a
        // writer forever when the file is opened: look at what it points to.
        // A link that leads nowhere is skipped too (the rest of the copy goes on).
        if src.kind == EntryKind::Symlink {
            match self.src.canonicalize(src_path).await {
                Ok(real) => {
                    if self.src.stat(&real).await.is_ok_and(|t| t.kind == EntryKind::Other) {
                        return Err(VfsError::not_regular());
                    }
                }
                Err(e) if e.is_not_found() || e.is_link_loop() => return Err(VfsError::broken_link()),
                Err(_) => {}
            }
        }

        // Which file it is, before anything of it is read. Without a check of
        // the state it would cost a question for each small file.
        let id = if self.moving || src.size >= RESUME_INFO_MIN { self.settled_id(src_path).await? } else { None };
        let part_path = self.part_path(dst_path);
        let own = Self::own_part(dst_path, &part_path);
        // The file in flight was written to another part file before an
        // unsafe reconnection (ADR 0024): it starts over in a part file of its
        // own; the old one is recorded for cleanup.
        let restart = self.state.in_flight.as_deref() == Some(dst_path)
            && self.state.in_flight_part.as_ref().is_some_and(|old| *old != part_path);
        if restart {
            let old = self.state.in_flight_part.take().unwrap_or_default();
            self.record_part(&old, self.read_cap(src.size));
            if !Self::own_part(dst_path, &old) {
                // It describes the old part file only.
                let _ = self.dst.remove_file(&info_path(dst_path)).await;
            }
            if !self.restarted.iter().any(|r| r == dst_path) {
                self.restarted.push(dst_path.to_owned());
            }
            self.progress.restarted = self.restarted.len() as u64;
        }
        let plan = if restart || (free && !self.state.completed.contains(dst_path)) {
            Plan::Write { offset: 0 }
        } else {
            self.plan(src_path, src, id, dst_path, &part_path).await
        };
        let offset = match plan {
            Plan::Done => return Ok(()),
            Plan::Skip => {
                if !free {
                    // An info file without its part file: the program was
                    // stopped after the file was put in place, before the
                    // info file was deleted. Nothing refers to it any more.
                    let info = info_path(dst_path);
                    if self.dst.stat(&part_path).await.is_err() && self.dst.stat(&info).await.is_ok() {
                        let _ = self.dst.remove_file(&info).await;
                    }
                }
                return self.skip_existing(src_path, dst_path, src).await;
            }
            Plan::NotResumed => {
                self.not_resumed.push(dst_path.to_owned());
                self.progress.files_skipped += 1;
                self.state.completed.insert(dst_path.to_owned());
                (self.on_progress)(&self.progress);
                return Ok(());
            }
            Plan::Write { offset } => offset,
        };

        // Continuing the file this job was writing when the connection broke:
        // what was counted for it is counted again as resumed from the part
        // file (the window showed 140 MB of a 100 MB file) – also what an
        // earlier continuation counted as resumed.
        if self.state.in_flight.as_deref() == Some(dst_path) {
            self.progress.bytes_done = self.progress.bytes_done.saturating_sub(self.in_flight_counted);
            self.progress.bytes_resumed = self.progress.bytes_resumed.saturating_sub(self.in_flight_resumed);
        }
        if self.moving && self.verify && offset > 0 && !self.reread.iter().any(|r| r == dst_path) {
            self.reread.push(dst_path.to_owned());
            self.progress.reread = self.progress.reread.saturating_add(src.size);
        }
        self.in_flight_counted = 0;
        self.in_flight_resumed = offset;
        self.state.in_flight = Some(dst_path.to_owned());
        self.state.in_flight_part = Some(part_path.clone());
        self.state.in_flight_src = Some((src.size, src.modified, id));
        let info = info_path(dst_path);
        // A part file of its own is never continued after the program ends:
        // cleanup deletes it.
        let with_info = offset == 0 && src.size >= RESUME_INFO_MIN && !own;
        if with_info {
            // Which source this part file belongs to (for resuming it later).
            // Best effort: without it the file is just not resumable.
            let _ = write_info(self.dst, &info, &PartInfo::of(src_path, src, id)).await;
        }
        let mut r = self.src.open_read_at(src_path, offset).await?;
        if own {
            self.record_part(&part_path, self.read_cap(src.size));
        }
        let epoch = self.dst.resume_epoch();
        let mut w = match self.dst.open_write_at(&part_path, offset).await {
            Ok(w) => w,
            Err(e) => {
                if e.is_connection_lost() {
                    self.state.left.push((part_path.clone(), self.read_cap(src.size), epoch));
                }
                return Err(e);
            }
        };
        self.progress.bytes_resumed = self.progress.bytes_resumed.saturating_add(offset);
        let mut buf = vec![0u8; BUF_SIZE];
        let mut write_failed = false;
        let cap = self.read_cap(src.size).saturating_sub(offset);
        let mut got = 0u64;
        // The checksum of the source as it is read (ADR 0037); a continued file
        // is read whole when it is verified. Boxed: every level of a deep tree
        // has room for this function on the stack (the hasher takes 2 kB).
        let mut hasher = (self.moving && self.verify && offset == 0).then(|| Box::new(blake3::Hasher::new()));
        // A move waits for the disk before it deletes: a big file is written
        // there piece by piece on the way, not all at its end.
        let mut unsynced = 0u64;
        let mut syncing: Option<std::pin::Pin<Box<dyn std::future::Future<Output = VfsResult<bool>> + Send + '_>>> = None;
        let copied: VfsResult<()> = async {
            loop {
                self.check_cancel()?;
                let chunk = self.limit.as_ref().map_or(BUF_SIZE, |l| l.chunk(BUF_SIZE));
                let n = r.read(&mut buf[..chunk]).await?;
                if n == 0 {
                    return Ok(());
                }
                got += n as u64;
                if got > cap {
                    return Err(too_much(src_path, src.size));
                }
                if let Err(e) = w.write_all(&buf[..n]).await {
                    write_failed = true;
                    return Err(e.into());
                }
                if let Some(h) = &mut hasher {
                    h.update(&buf[..n]);
                }
                unsynced += n as u64;
                if self.moving && unsynced >= SYNC_EVERY {
                    unsynced = 0;
                    // One piece may be on its way while the next is copied.
                    if let Some(f) = syncing.take() {
                        if let Err(e) = or_canceled(f, &self.cancel).await {
                            write_failed = true;
                            return Err(e);
                        }
                    }
                    if let Err(e) = w.flush().await {
                        write_failed = true;
                        return Err(e.into());
                    }
                    let mut f = self.dst.sync_file(&part_path);
                    // Started here; it goes on by itself.
                    let started = std::future::poll_fn(|cx| std::task::Poll::Ready(f.as_mut().poll(cx))).await;
                    match started {
                        std::task::Poll::Pending => syncing = Some(f),
                        std::task::Poll::Ready(Ok(_)) => {}
                        std::task::Poll::Ready(Err(e)) => {
                            write_failed = true;
                            return Err(e);
                        }
                    }
                }
                self.progress.bytes_done += n as u64;
                self.in_flight_counted += n as u64;
                (self.on_progress)(&self.progress);
                if let Some(l) = &self.limit {
                    l.consume(n as u64).await;
                }
            }
        }
        .await;
        if let Err(e) = copied {
            // Let writes still in flight land (tokio::fs::File writes in the
            // background): a retry measures the .filepart to resume from it.
            let _ = w.flush().await;
            if got > cap {
                // Nothing to continue: the file is not taken.
                drop(w);
                if self.dst.remove_file(&part_path).await.is_ok() {
                    self.part_done(&part_path);
                }
                let _ = self.dst.remove_file(&info).await;
                self.state.in_flight = None;
                self.state.in_flight_part = None;
            } else if e.is_connection_lost() {
                self.state.left.push((part_path.clone(), self.read_cap(src.size), epoch));
            }
            return Err(if write_failed { self.write_error(e, dst_path).await } else { e });
        }
        if let Err(e) = w.shutdown().await {
            return Err(self.write_error(e.into(), dst_path).await);
        }
        // The last piece on its way: the system may tell its error only once.
        if let Some(f) = syncing.take() {
            if let Err(e) = or_canceled(f, &self.cancel).await {
                return Err(self.write_error(e, dst_path).await);
            }
        }
        drop(w);
        drop(r);

        // In place of the target: atomically where possible, never deleting
        // the old target before the new one is there.
        if free {
            let placed = self.put_new(&part_path, dst_path, src).await?;
            self.part_done(&part_path);
            if !placed {
                if with_info {
                    let _ = self.dst.remove_file(&info).await;
                }
                self.state.in_flight = None;
                self.state.in_flight_part = None;
                self.progress.files_skipped += 1;
                self.state.completed.insert(dst_path.to_owned());
                (self.on_progress)(&self.progress);
                return Ok(());
            }
        } else {
            crate::replace::safe_replace(self.dst, &part_path, dst_path).await?;
            self.part_done(&part_path);
        }
        if (with_info || !free) && self.dst.stat(&info).await.is_ok() {
            let _ = self.dst.remove_file(&info).await;
        }
        self.state.completed.insert(dst_path.to_owned());
        self.state.in_flight = None;
        self.state.in_flight_part = None;
        if self.moving {
            self.state.moved_files.push(Moved {
                src: src_path.to_owned(),
                dst: dst_path.to_owned(),
                size: src.size,
                modified: src.modified,
                id,
                hash: hasher.map(|h| *h.finalize().as_bytes()),
            });
        }
        // Keep permission bits (without setuid/setgid/sticky) and modification time.
        let _ = self
            .dst
            .set_attrs(dst_path, src.mode.map(|m| m & 0o777), src.modified)
            .await;
        self.progress.files_done += 1;
        (self.on_progress)(&self.progress);
        Ok(())
    }
}

impl CopyJob<'_> {
    /// The target is there and the conflict choice keeps it. A move continued
    /// with "Resume" after an interruption moves such a file too (it is the
    /// one copied before the interruption): its source is deleted only when
    /// the checksums match, never without comparing them.
    async fn skip_existing(&mut self, src_path: &str, dst_path: &str, src: &Entry) -> VfsResult<()> {
        if self.moving && self.verify && self.conflict == Conflict::Resume {
            let id = self.settled_id(src_path).await?;
            self.state.moved_files.push(Moved {
                src: src_path.to_owned(),
                dst: dst_path.to_owned(),
                size: src.size,
                modified: src.modified,
                id,
                hash: None,
            });
        }
        self.progress.files_skipped += 1;
        self.state.completed.insert(dst_path.to_owned());
        (self.on_progress)(&self.progress);
        Ok(())
    }

    /// A write to the target failed. When its disk is full or the quota is
    /// used up, say so and that "Try again" continues once there is room (the
    /// written part is kept). A server often answers only "Failure": then its
    /// free space tells. Anything else is passed on as it is.
    async fn write_error(&self, e: VfsError, dst_path: &str) -> VfsError {
        if e.is_connection_lost() || e.is_canceled() {
            return e;
        }
        let kind = match &e {
            VfsError::Io(io) => Some(io.kind()),
            _ => None,
        };
        let quota = kind == Some(std::io::ErrorKind::QuotaExceeded);
        let full = quota
            || kind == Some(std::io::ErrorKind::StorageFull)
            || match self.dst.parent(dst_path) {
                Some(dir) => matches!(
                    tokio::time::timeout(std::time::Duration::from_secs(5), self.dst.space(&dir)).await,
                    Ok(Ok(Some(s))) if s.avail < LOW_SPACE
                ),
                None => false,
            };
        if quota {
            VfsError::Backend(txt!(
                "The disk quota on the target is used up ({error}). Free some space there or ask for a bigger quota, then press “Try again”: the transfer continues where it stopped.",
                error = e.text()
            ))
        } else if full {
            VfsError::Backend(txt!(
                "The target disk is full ({error}). Free some space there, then press “Try again”: the transfer continues where it stopped.",
                error = e.text()
            ))
        } else if self.dst.is_remote() && e.text().to_string().starts_with("Failure") {
            // SFTP has no code for a full disk or a quota: a server says only
            // "Failure", and its free space does not show a quota.
            VfsError::Backend(txt!(
                "The server refused to write ({error}). Its disk may be full or your disk quota used up: free some space there, then press “Try again”: the transfer continues where it stopped.",
                error = e.text()
            ))
        } else {
            e
        }
    }

    /// How much of a file of `size` bytes is read at most (see [`MAX_GROWTH`]).
    fn read_cap(&self, size: u64) -> u64 {
        if self.src.is_remote() {
            size.saturating_add(size.max(MAX_GROWTH))
        } else {
            u64::MAX
        }
    }

    /// Where to continue the partial file `part_path` of `size` bytes: after
    /// what the server confirmed, or [`RESUME_MARGIN`] before its end.
    fn resume_offset(&self, part_path: &str, size: u64) -> u64 {
        if !self.dst.is_remote() {
            return size;
        }
        match self.dst.write_confirmed(part_path) {
            Some(c) if c <= size => c,
            _ => size.saturating_sub(RESUME_MARGIN),
        }
    }
}

/// The error of a file that a server sends far more of than its size.
fn too_much(src_path: &str, size: u64) -> VfsError {
    VfsError::Backend(txt!(
        "“{name}”: the server sends much more than the size of the file ({size} B); the file was not taken",
        name = src_path,
        size = size.to_string()
    ))
}

/// Nothing in the listing `present` of the target folder is in the way of
/// writing `name` there: not the name itself, its part files, or an original
/// left aside by an interrupted replacement.
fn name_is_free(present: &HashMap<String, Entry>, name: &str) -> bool {
    !present.contains_key(name) && nothing_half_done(present, name)
}

/// `name` is in the listing as it is: no part files and nothing left aside
/// next to it.
fn only_target(present: &HashMap<String, Entry>, name: &str) -> bool {
    present.contains_key(name) && nothing_half_done(present, name)
}

fn nothing_half_done(present: &HashMap<String, Entry>, name: &str) -> bool {
    !present.contains_key(&crate::vfs::with_suffix(name, PARTIAL_SUFFIX))
        && !present.contains_key(&crate::vfs::with_suffix(name, PARTIAL_INFO_SUFFIX))
        && !crate::replace::aside_names(name).iter().any(|a| present.contains_key(a))
}

/// `name.filepart-info` for the target `dst_path`.
pub fn info_path(dst_path: &str) -> String {
    crate::vfs::with_suffix(dst_path, PARTIAL_INFO_SUFFIX)
}

/// Which source a `.filepart` belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PartInfo {
    src: String,
    size: u64,
    mtime: Option<u64>,
    /// A local source since 0.9.5: its [`FileId`] (without the size). Older
    /// versions leave out this line when they read it.
    id: Option<String>,
}

impl PartInfo {
    fn of(src_path: &str, e: &Entry, id: Option<FileId>) -> PartInfo {
        let id = id.map(|i| format!("{} {}.{:09} {}.{:09}", i.inode, i.mtime.0, i.mtime.1, i.ctime.0, i.ctime.1));
        PartInfo { src: src_path.to_owned(), size: e.size, mtime: e.modified.map(secs), id }
    }
    /// The info of an older version has no id: then path, size and time decide.
    fn matches(&self, src_path: &str, e: &Entry, id: Option<FileId>) -> bool {
        let now = PartInfo::of(src_path, e, id);
        let same_id = self.id.is_none() || self.id == now.id;
        same_id && (&self.src, self.size, self.mtime) == (&now.src, now.size, now.mtime)
    }
    fn encode(&self) -> String {
        let path: String = self.src.bytes().map(|b| format!("{b:02x}")).collect();
        let mtime = self.mtime.map_or("-".to_string(), |t| t.to_string());
        let id = self.id.as_ref().map_or(String::new(), |i| format!("file {i}\n"));
        format!("{INFO_HEADER}\n{path}\n{}\n{mtime}\n{id}", self.size)
    }
    fn decode(text: &str) -> Option<PartInfo> {
        let mut l = text.lines();
        if l.next()? != INFO_HEADER {
            return None;
        }
        let hex = l.next()?;
        if hex.len() % 2 != 0 {
            return None;
        }
        let bytes: Option<Vec<u8>> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok()).collect();
        let src = String::from_utf8(bytes?).ok()?;
        let size = l.next()?.parse().ok()?;
        let mtime = match l.next()? {
            "-" => None,
            t => Some(t.parse().ok()?),
        };
        let id = l.find_map(|l| l.strip_prefix("file ")).map(str::to_owned);
        Some(PartInfo { src, size, mtime, id })
    }
}

/// An interrupted transfer that can go on, see [`find_unfinished`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unfinished {
    /// The target file whose part file is there.
    pub path: String,
    /// One of the items is in the target under its real name (or that is not
    /// known): there is something to replace.
    pub existing: bool,
}

/// Folders of the target listed at most by [`find_unfinished`].
const FIND_FOLDERS: usize = 300;

/// Is there a part file in `dst_dir` that belongs to one of `items`
/// (`(folder, name)`; a single one may get `name` there), or to a file in
/// them? One that [`Conflict::Resume`] would go on with; the first one found.
pub async fn find_unfinished(src: &dyn Vfs, dst: &dyn Vfs, items: &[(String, String)], dst_dir: &str, name: Option<&str>, stop: &AtomicBool) -> Option<Unfinished> {
    let mut found = None;
    let mut existing = false;
    let mut folders = 0;
    for (dir, item) in items {
        if stop.load(Ordering::Relaxed) || (found.is_some() && existing) {
            break;
        }
        let (s, d) = (src.join(dir, item), dst.join(dst_dir, name.unwrap_or(item)));
        let there = dst.stat(&d).await;
        existing |= !matches!(&there, Err(e) if e.is_not_found());
        if found.is_some() {
            continue;
        }
        if unfinished(src, dst, &s, &d).await {
            found = Some(d);
        } else if there.is_ok_and(|e| e.kind == EntryKind::Dir) {
            // The info files say which source they belong to.
            let mut todo = vec![(s, d)];
            while let Some((s, d)) = todo.pop().filter(|_| found.is_none() && folders < FIND_FOLDERS && !stop.load(Ordering::Relaxed)) {
                folders += 1;
                for e in dst.list(&d).await.unwrap_or_default() {
                    if e.kind == EntryKind::Dir {
                        todo.push((src.join(&s, &e.name), dst.join(&d, &e.name)));
                    } else if e.name.ends_with(PARTIAL_INFO_SUFFIX) {
                        let Some(i) = read_info(dst, &dst.join(&d, &e.name)).await else { continue };
                        // The name comes from a file somebody else may have written.
                        let file = i.src.rsplit('/').next().unwrap_or_default();
                        let target = dst.join(&d, file);
                        if validate_name(file).is_ok() && src.join(&s, file) == i.src && unfinished(src, dst, &i.src, &target).await {
                            found = Some(target);
                            break;
                        }
                    }
                }
            }
        }
    }
    found.map(|path| Unfinished { path, existing })
}

/// Would Resume go on with the part file of `dst_path`?
async fn unfinished(src: &dyn Vfs, dst: &dyn Vfs, src_path: &str, dst_path: &str) -> bool {
    let Some(info) = read_info(dst, &info_path(dst_path)).await else { return false };
    let Ok(part) = dst.stat(&crate::vfs::with_suffix(dst_path, PARTIAL_SUFFIX)).await else { return false };
    let (Ok(now), Ok(id)) = (src.stat(src_path).await, src.file_id(src_path).await) else { return false };
    info.matches(src_path, &now, id) && part.size <= now.size
}

async fn write_info(fs: &dyn Vfs, path: &str, info: &PartInfo) -> VfsResult<()> {
    let mut w = fs.open_write(path).await?;
    w.write_all(info.encode().as_bytes()).await?;
    w.shutdown().await?;
    Ok(())
}

async fn read_info(fs: &dyn Vfs, path: &str) -> Option<PartInfo> {
    let mut r = fs.open_read(path).await.ok()?;
    let mut buf = Vec::new();
    (&mut r).take(64 * 1024).read_to_end(&mut buf).await.ok()?;
    PartInfo::decode(std::str::from_utf8(&buf).ok()?)
}

/// BLAKE3 of a whole file, read through `fs`.
pub async fn checksum(fs: &dyn Vfs, path: &str, cancel: &AtomicBool) -> VfsResult<[u8; 32]> {
    hash_reader(fs.open_read(path).await?, cancel, |_| {}).await
}

async fn hash_reader(mut r: crate::vfs::Reader, cancel: &AtomicBool, mut read: impl FnMut(u64)) -> VfsResult<[u8; 32]> {
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0u8; HASH_BUF];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(VfsError::canceled());
        }
        let n = r.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        read(n as u64);
    }
    Ok(*h.finalize().as_bytes())
}

/// `f`, or "canceled" as soon as the user cancels: writing gigabytes to a slow
/// disk cannot be stopped, but nobody has to wait for it.
async fn or_canceled<T>(f: impl std::future::Future<Output = VfsResult<T>>, cancel: &AtomicBool) -> VfsResult<T> {
    let mut f = std::pin::pin!(f);
    loop {
        if let Ok(r) = tokio::time::timeout(std::time::Duration::from_millis(100), &mut f).await {
            return r;
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(VfsError::canceled());
        }
    }
}

fn secs(t: std::time::SystemTime) -> u64 {
    t.duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_info_round_trip() {
        let i = PartInfo { src: "/srv/a b/ž\n.bin".into(), size: 5_000_000, mtime: Some(1_700_000_000), id: None };
        assert_eq!(PartInfo::decode(&i.encode()), Some(i.clone()));
        let j = PartInfo { mtime: None, id: Some("12 1.000000002 3.000000004".into()), ..i };
        assert_eq!(PartInfo::decode(&j.encode()), Some(j.clone()));
        // A version before 0.9.5 reads the first four lines: nothing else comes before the new one.
        assert_eq!(j.encode().lines().count(), 5);
        assert!(j.encode().ends_with("\nfile 12 1.000000002 3.000000004\n"));
        assert_eq!(PartInfo::decode("something else"), None);
    }

    #[test]
    fn a_part_file_belongs_to_one_state_of_a_local_file() {
        let e = Entry { name: "a".into(), kind: EntryKind::File, link_to_dir: false, size: 7, modified: None, mode: None };
        let id = FileId { inode: 5, size: 7, mtime: (10, 20), ctime: (30, 40), links: 1 };
        let info = PartInfo::of("/a", &e, Some(id));
        assert!(info.matches("/a", &e, Some(id)) && info.matches("/a", &e, Some(FileId { links: 2, ..id })));
        for other in [FileId { inode: 6, ..id }, FileId { mtime: (10, 21), ..id }, FileId { ctime: (30, 41), ..id }] {
            assert!(!info.matches("/a", &e, Some(other)) && other != id, "{other:?}");
        }
        assert!(FileId { size: 8, ..id } != id);
        assert!(!info.matches("/a", &e, None) && !info.matches("/b", &e, Some(id)));
        // Written by 0.9.4, or for a source on a server.
        assert!(PartInfo::of("/a", &e, None).matches("/a", &e, Some(id)));
    }

    /// Files changed a moment ago are waited for, others not.
    #[test]
    fn a_file_changed_just_now_settles() {
        use std::time::{Duration, UNIX_EPOCH};
        let id = FileId { inode: 5, size: 7, mtime: (0, 0), ctime: (1000, 500_000_000), links: 1 };
        let at = |ms: u64| UNIX_EPOCH + Duration::from_millis(ms);
        assert_eq!(id.settles_in(at(1_000_500)), Duration::from_millis(20));
        assert_eq!(id.settles_in(at(1_000_515)), Duration::from_millis(5));
        assert_eq!(id.settles_in(at(1_000_520)), Duration::ZERO);
        // Whole seconds only: the step may be two seconds.
        let fat = FileId { ctime: (1000, 0), ..id };
        assert_eq!(fat.settles_in(at(1_001_900)), Duration::from_millis(200));
        assert_eq!(fat.settles_in(at(1_002_100)), Duration::ZERO);
        // From the future, and before 1970.
        assert_eq!(id.settles_in(at(900_000)), Duration::ZERO);
        assert_eq!(FileId { ctime: (-5, 0), ..id }.settles_in(at(0)), Duration::ZERO);
    }

    #[test]
    fn file_counter_text() {
        let mut p = Progress::default();
        let mut t = Totals { files: 120, bytes: 0, done: true };
        // The first file is being copied: "1 of 120", not "0 files".
        assert_eq!(t.file_text(&p).to_string(), "file 1 of 120");
        p.files_done = 2;
        assert_eq!(t.file_text(&p).to_string(), "file 3 of 120");
        p.files_skipped = 1;
        assert_eq!(t.file_text(&p).to_string(), "file 4 of 120");
        p.files_done = 119;
        assert_eq!(t.file_text(&p).to_string(), "file 120 of 120");
        t.done = false;
        p = Progress { files_done: 4, ..Default::default() };
        assert_eq!(t.file_text(&p).to_string(), "file 5 of 120+");
        let empty = Totals { files: 0, bytes: 0, done: false };
        assert_eq!(empty.file_text(&p).to_string(), "file 5");
        let done_empty = Totals { files: 0, bytes: 0, done: true };
        assert_eq!(done_empty.file_text(&Progress::default()).to_string(), "0 files");
    }
}
