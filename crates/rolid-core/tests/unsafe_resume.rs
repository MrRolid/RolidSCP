//! A transfer interrupted by a lost connection is continued from its part
//! file only when the reconnection was safe (ADR 0024). After a reconnection
//! through a proxy whose old server session could not be ended, requests of
//! the given-up connection can still arrive late at the old part file: the
//! file is written again from the start into a part file of its own, written
//! in a part record first, and cleanup deletes only recorded files.

use std::collections::HashMap;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::SystemTime;

use async_trait::async_trait;
use rolid_core::copy::{Conflict, CopyJob, Progress, PARTIAL_SUFFIX};
use rolid_core::partrec::{self, PartRecords};
use rolid_core::vfs::{Reader, Writer};
use rolid_core::{Entry, EntryKind, Vfs, VfsError, VfsResult};
use tokio::io::AsyncWrite;

#[derive(Default)]
struct Inner {
    files: Mutex<HashMap<String, (Vec<u8>, SystemTime)>>,
    dirs: Mutex<Vec<String>>,
    /// Writes fail as a lost connection once this many bytes were written in all.
    break_at: Mutex<Option<u64>>,
    written: AtomicU64,
    epoch: AtomicU64,
    /// Every open for writing: path and offset.
    opens: Mutex<Vec<(String, u64)>>,
    /// Checked at every open of a part file other than `name.filepart`.
    records: Mutex<Option<PartRecords>>,
    /// An open of such a part file found no record of it.
    unrecorded_open: AtomicBool,
}

#[derive(Clone)]
struct Mem {
    remote: bool,
    i: Arc<Inner>,
}

impl Mem {
    fn new(remote: bool) -> Mem {
        let m = Mem { remote, i: Arc::default() };
        m.i.dirs.lock().unwrap().push("/".into());
        m
    }
    fn put(&self, path: &str, data: Vec<u8>) {
        self.i.files.lock().unwrap().insert(path.into(), (data, SystemTime::now()));
    }
    fn mkdir_now(&self, path: &str) {
        self.i.dirs.lock().unwrap().push(path.into());
    }
    fn get(&self, path: &str) -> Option<Vec<u8>> {
        self.i.files.lock().unwrap().get(path).map(|f| f.0.clone())
    }
    fn names(&self, dir: &str) -> Vec<String> {
        let mut v: Vec<String> = self
            .i
            .files
            .lock()
            .unwrap()
            .keys()
            .filter_map(|p| p.strip_prefix(&format!("{dir}/")).filter(|n| !n.contains('/')).map(str::to_string))
            .collect();
        v.sort();
        v
    }
    fn opens(&self) -> Vec<(String, u64)> {
        self.i.opens.lock().unwrap().clone()
    }
}

fn lost() -> io::Error {
    io::Error::from(io::ErrorKind::ConnectionReset)
}

struct MemWriter {
    fs: Mem,
    path: String,
    pos: usize,
}

impl AsyncWrite for MemWriter {
    fn poll_write(self: Pin<&mut Self>, _cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        let me = self.get_mut();
        let i = &me.fs.i;
        let before = i.written.load(Ordering::SeqCst);
        let mut n = buf.len();
        if let Some(at) = *i.break_at.lock().unwrap() {
            if before >= at {
                return Poll::Ready(Err(lost()));
            }
            n = n.min((at - before) as usize);
        }
        i.written.fetch_add(n as u64, Ordering::SeqCst);
        let mut files = i.files.lock().unwrap();
        let f = files.entry(me.path.clone()).or_insert_with(|| (Vec::new(), SystemTime::now()));
        if f.0.len() < me.pos + n {
            f.0.resize(me.pos + n, 0);
        }
        f.0[me.pos..me.pos + n].copy_from_slice(&buf[..n]);
        f.1 = SystemTime::now();
        me.pos += n;
        Poll::Ready(Ok(n))
    }
    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
    fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

fn entry(name: &str, kind: EntryKind, size: u64, modified: SystemTime) -> Entry {
    Entry { name: name.into(), kind, link_to_dir: false, size, modified: Some(modified), mode: Some(0o644) }
}

#[async_trait]
impl Vfs for Mem {
    fn label(&self) -> String {
        "mem".into()
    }
    fn is_remote(&self) -> bool {
        self.remote
    }
    fn journal_key(&self) -> Option<String> {
        self.remote.then(|| "alex@example.com:22".to_string())
    }
    fn resume_epoch(&self) -> u64 {
        self.i.epoch.load(Ordering::SeqCst)
    }
    fn join(&self, dir: &str, name: &str) -> String {
        if dir.ends_with('/') { format!("{dir}{name}") } else { format!("{dir}/{name}") }
    }
    fn parent(&self, path: &str) -> Option<String> {
        let (p, _) = path.rsplit_once('/')?;
        Some(if p.is_empty() { "/".into() } else { p.into() })
    }
    async fn home(&self) -> VfsResult<String> {
        Ok("/".into())
    }
    async fn canonicalize(&self, path: &str) -> VfsResult<String> {
        Ok(path.into())
    }
    async fn list(&self, path: &str) -> VfsResult<Vec<Entry>> {
        let mut v = Vec::new();
        for (p, (d, t)) in self.i.files.lock().unwrap().iter() {
            if self.parent(p).as_deref() == Some(path) {
                v.push(entry(p.rsplit('/').next().unwrap(), EntryKind::File, d.len() as u64, *t));
            }
        }
        for d in self.i.dirs.lock().unwrap().iter() {
            if d != "/" && self.parent(d).as_deref() == Some(path) {
                v.push(entry(d.rsplit('/').next().unwrap(), EntryKind::Dir, 0, SystemTime::now()));
            }
        }
        Ok(v)
    }
    async fn stat(&self, path: &str) -> VfsResult<Entry> {
        let name = path.rsplit('/').next().unwrap_or("");
        if let Some((d, t)) = self.i.files.lock().unwrap().get(path) {
            return Ok(entry(name, EntryKind::File, d.len() as u64, *t));
        }
        if self.i.dirs.lock().unwrap().iter().any(|d| d == path) {
            return Ok(entry(name, EntryKind::Dir, 0, SystemTime::now()));
        }
        Err(VfsError::Io(io::Error::from(io::ErrorKind::NotFound)))
    }
    async fn mkdir(&self, path: &str) -> VfsResult<()> {
        self.mkdir_now(path);
        Ok(())
    }
    async fn remove_file(&self, path: &str) -> VfsResult<()> {
        match self.i.files.lock().unwrap().remove(path) {
            Some(_) => Ok(()),
            None => Err(VfsError::Io(io::Error::from(io::ErrorKind::NotFound))),
        }
    }
    async fn remove_dir(&self, _path: &str) -> VfsResult<()> {
        Ok(())
    }
    async fn rename(&self, from: &str, to: &str) -> VfsResult<()> {
        let mut f = self.i.files.lock().unwrap();
        let v = f.remove(from).ok_or_else(|| VfsError::Io(io::Error::from(io::ErrorKind::NotFound)))?;
        f.insert(to.into(), v);
        Ok(())
    }
    async fn rename_noreplace(&self, from: &str, to: &str) -> VfsResult<bool> {
        if self.i.files.lock().unwrap().contains_key(to) {
            return Err(VfsError::Io(io::Error::from(io::ErrorKind::AlreadyExists)));
        }
        self.rename(from, to).await.map(|()| true)
    }
    async fn rename_replace(&self, from: &str, to: &str) -> VfsResult<bool> {
        self.rename(from, to).await.map(|()| true)
    }
    async fn open_read_at(&self, path: &str, offset: u64) -> VfsResult<Reader> {
        let d = self.get(path).ok_or_else(|| VfsError::Io(io::Error::from(io::ErrorKind::NotFound)))?;
        Ok(Box::new(io::Cursor::new(d[offset as usize..].to_vec())))
    }
    async fn open_write_at(&self, path: &str, offset: u64) -> VfsResult<Writer> {
        if self.i.break_at.lock().unwrap().is_some_and(|at| self.i.written.load(Ordering::SeqCst) >= at) {
            return Err(VfsError::ConnectionLost(rolid_core::vfs::raw_text("lost")));
        }
        self.i.opens.lock().unwrap().push((path.into(), offset));
        let plain = ["/dst/big.bin.filepart", "/dst/small.txt.filepart"];
        if path.ends_with(PARTIAL_SUFFIX) && !plain.contains(&path) {
            let recorded = self.i.records.lock().unwrap().as_ref().is_some_and(|r| {
                r.of_server(&self.journal_key().unwrap()).iter().any(|(_, rec)| rec.path == path)
            });
            if !recorded {
                self.i.unrecorded_open.store(true, Ordering::SeqCst);
            }
        }
        let mut f = self.i.files.lock().unwrap();
        let e = f.entry(path.into()).or_insert_with(|| (Vec::new(), SystemTime::now()));
        e.0.truncate(offset as usize);
        Ok(Box::new(MemWriter { fs: self.clone(), path: path.into(), pos: offset as usize }))
    }
    async fn set_attrs(&self, _path: &str, _mode: Option<u32>, _mtime: Option<SystemTime>) -> VfsResult<()> {
        Ok(())
    }
}

fn data(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect()
}

fn records(name: &str) -> PartRecords {
    let d = std::env::temp_dir().join(format!("rolid-unsafe-resume-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    PartRecords::new(d)
}

/// Copies `/src/big.bin` (and `/src/small.txt`) to `/dst`; the connection is
/// lost after 5 MiB were written (a continuation starts 2 MiB before); at the reconnection the count of unsafe
/// reconnections goes up when `unsafe_reconnection`.
async fn interrupted(name: &str, unsafe_reconnection: bool) -> (Mem, Vec<u8>, Vec<String>, PartRecords) {
    let src = Mem::new(false);
    let dst = Mem::new(true);
    src.mkdir_now("/src");
    dst.mkdir_now("/dst");
    let body = data(8 << 20);
    src.put("/src/big.bin", body.clone());
    src.put("/src/small.txt", b"small".to_vec());
    let recs = records(name);
    *dst.i.records.lock().unwrap() = Some(recs.clone());
    *dst.i.break_at.lock().unwrap() = Some(5 << 20);
    let cb = |_: &Progress| {};
    let mut job = CopyJob::new(&src, &dst, Arc::new(AtomicBool::new(false)), &cb).with_conflict(Conflict::Overwrite).with_part_records(recs.clone());
    let items = vec![("/src".to_string(), "big.bin".to_string()), ("/src".to_string(), "small.txt".to_string())];
    let d2 = dst.clone();
    job.copy_items_retrying(&items, "/dst", 3, |_| {
        let d = d2.clone();
        async move {
            *d.i.break_at.lock().unwrap() = None;
            if unsafe_reconnection {
                d.i.epoch.fetch_add(1, Ordering::SeqCst);
            }
            true
        }
    })
    .await
    .expect("copied");
    let restarted = job.restarted().to_vec();
    (dst, body, restarted, recs)
}

#[tokio::test]
#[ignore = "tests first (0.9.3): the fallback of ADR 0024"]
async fn after_an_unsafe_reconnection_the_file_starts_over_in_a_part_file_of_its_own() {
    let (dst, body, restarted, recs) = interrupted("unsafe", true).await;
    assert_eq!(dst.get("/dst/big.bin").as_deref(), Some(&body[..]), "the finished file is the source");
    assert_eq!(restarted, ["/dst/big.bin"]);
    let opens: Vec<_> = dst.opens().into_iter().filter(|(p, _)| p.contains("big.bin") && p.ends_with(PARTIAL_SUFFIX)).collect();
    assert_eq!(opens.len(), 2, "{opens:?}");
    assert_eq!(opens[0], ("/dst/big.bin.filepart".to_string(), 0));
    let (second, at) = &opens[1];
    assert!(second.starts_with("/dst/big.bin.") && second.ends_with(PARTIAL_SUFFIX) && second != "/dst/big.bin.filepart", "{second}");
    assert_eq!(*at, 0, "not continued");
    assert!(!dst.i.unrecorded_open.load(Ordering::SeqCst), "a part file of its own was opened before it was recorded");
    // The job's cleanup: the left part file (recorded) is gone, so are the records.
    assert_eq!(dst.names("/dst"), ["big.bin", "small.txt"]);
    assert!(recs.of_server("alex@example.com:22").is_empty());
}

#[tokio::test]
#[ignore = "tests first (0.9.3): the fallback of ADR 0024"]
async fn after_a_safe_reconnection_the_file_continues() {
    let (dst, body, restarted, recs) = interrupted("safe", false).await;
    assert_eq!(dst.get("/dst/big.bin").as_deref(), Some(&body[..]));
    assert!(restarted.is_empty());
    let opens: Vec<_> = dst.opens().into_iter().filter(|(p, _)| p.contains("big.bin") && p.ends_with(PARTIAL_SUFFIX)).collect();
    assert_eq!(opens.len(), 2, "{opens:?}");
    assert_eq!(opens[1].0, "/dst/big.bin.filepart");
    assert!(opens[1].1 > 0, "continued from the part file");
    assert_eq!(dst.names("/dst"), ["big.bin", "small.txt"]);
    assert!(recs.of_server("alex@example.com:22").is_empty());
}

#[tokio::test]
async fn cleanup_deletes_only_recorded_files_that_look_as_recorded() {
    let dst = Mem::new(true);
    dst.mkdir_now("/d");
    let recs = records("clean");
    let server = "alex@example.com:22";
    dst.put("/d/a.t1.filepart", vec![0; 5]);
    recs.add(server, "/d/a.t1.filepart", 10).unwrap();
    // Bigger than any part file of the record's source: not that file.
    dst.put("/d/b.t2.filepart", vec![0; 20]);
    recs.add(server, "/d/b.t2.filepart", 10).unwrap();
    // A record whose file is gone.
    recs.add(server, "/d/gone.t3.filepart", 10).unwrap();
    // Files of others, without a record, also with names like ours.
    dst.put("/d/c.filepart", vec![0; 5]);
    dst.put("/d/c.t9.filepart", vec![0; 5]);
    // A record of another server.
    recs.add("alex@example.net:22", "/d/c.t9.filepart", 10).unwrap();
    let done = partrec::clean(&recs, &dst).await;
    assert_eq!(done.deleted, ["/d/a.t1.filepart"]);
    assert_eq!(done.kept, ["/d/b.t2.filepart"]);
    assert_eq!(dst.names("/d"), ["b.t2.filepart", "c.filepart", "c.t9.filepart"]);
    assert!(recs.of_server(server).is_empty(), "the records of this server are done with");
    assert_eq!(recs.of_server("alex@example.net:22").len(), 1, "another server's record stays");
}
