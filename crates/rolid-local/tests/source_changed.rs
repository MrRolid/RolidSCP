//! ADR 0037: a local original that changed while it was copied or moved is
//! known by its size, inode and the exact times of its last change (mtime and
//! ctime in nanoseconds), also when the change fell into the same second or
//! somebody put the old time back. At any difference the original stays, and
//! an unfinished copy of it is not continued.

use std::io::{Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::SystemTime;

use rolid_core::copy::{Conflict, CopyJob, MoveCleanup, Phase, Progress};
use rolid_core::vfs::{FileId, Reader, Writer};
use rolid_core::{Entry, Vfs, VfsResult};
use rolid_local::LocalFs;

const SIZE: usize = 2_000_000;

struct Dirs {
    _d: tempfile::TempDir,
    src: PathBuf,
    dst: PathBuf,
}

fn dirs() -> Dirs {
    let d = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (src, dst) = (d.path().join("src"), d.path().join("dst"));
    std::fs::create_dir(&src).unwrap();
    std::fs::create_dir(&dst).unwrap();
    std::fs::write(src.join("big.bin"), vec![1u8; SIZE]).unwrap();
    std::fs::write(src.join("small.bin"), vec![1u8; 5000]).unwrap();
    Dirs { _d: d, src, dst }
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn mtime(p: &Path) -> SystemTime {
    std::fs::metadata(p).unwrap().modified().unwrap()
}

/// Another byte at the start, the size and the modification time as before:
/// only the ctime tells.
fn change_in_place(p: &Path) {
    let t = mtime(p);
    let mut f = std::fs::File::options().write(true).open(p).unwrap();
    f.rewind().unwrap();
    f.write_all(&[9]).unwrap();
    f.set_modified(t).unwrap();
}

/// Another file under the same name, with the same size and modification time.
fn replace(p: &Path) {
    let (t, len) = (mtime(p), std::fs::metadata(p).unwrap().len() as usize);
    let new = p.with_extension("new");
    std::fs::write(&new, vec![9u8; len]).unwrap();
    std::fs::File::options().write(true).open(&new).unwrap().set_modified(t).unwrap();
    std::fs::rename(&new, p).unwrap();
}

type Tell<'a> = &'a (dyn Fn(&Progress) + Send + Sync);

async fn run(d: &Dirs, items: &[&str], conflict: Conflict, moving: Option<bool>, cancel: Arc<AtomicBool>, cb: Tell<'_>) -> (Result<(), String>, MoveCleanup, Vec<String>) {
    let mut job = CopyJob::new(&LocalFs, &LocalFs, cancel, cb).with_conflict(conflict);
    if let Some(verify) = moving {
        job = job.moving().verify_moved(verify);
    }
    let items: Vec<(String, String)> = items.iter().map(|n| (s(&d.src), n.to_string())).collect();
    let r = job.copy_items_retrying(&items, &s(&d.dst), 0, |_| async { false }).await.map_err(|e| e.text().to_string());
    let c = if moving.is_some() && r.is_ok() { job.delete_moved_sources().await } else { MoveCleanup::default() };
    (r, c, job.not_resumed().to_vec())
}

/// `change` once, when `when` says so.
fn once<'a>(p: &'a Path, change: fn(&Path), when: impl Fn(&Progress) -> bool + Send + Sync + 'a) -> impl Fn(&Progress) + Send + Sync + 'a {
    let done = AtomicBool::new(false);
    move |x| {
        if when(x) && !done.swap(true, Ordering::Relaxed) {
            change(p);
        }
    }
}

#[tokio::test]
async fn a_change_at_any_moment_of_a_move_keeps_the_original() {
    for name in ["big.bin", "small.bin"] {
        for change in [change_in_place as fn(&Path), replace] {
            for verify in [true, false] {
                for (at, middle) in [(Phase::Copying, true), (Phase::Writing, false), (Phase::Verifying, false), (Phase::Verifying, true), (Phase::Deleting, false)] {
                    if at == Phase::Verifying && !verify {
                        continue;
                    }
                    let d = dirs();
                    let p = d.src.join(name);
                    let cb = once(&p, change, |x| x.phase == at && (!middle || x.bytes_done > 0 && (at == Phase::Copying || x.phase_done > 0)));
                    let (r, c, _) = run(&d, &[name], Conflict::Overwrite, Some(verify), Default::default(), &cb).await;
                    let what = format!("{name}, verify {verify}, {at:?}, in the middle {middle}: {c:?}");
                    assert_eq!(r, Ok(()), "{what}");
                    assert_eq!(c.deleted, 0, "{what}");
                    assert_eq!(c.changed, [s(&p)], "{what}");
                    assert_eq!(std::fs::read(&p).unwrap()[0], 9, "the changed original is there: {what}");
                }
            }
        }
    }
}

/// The same file finished by an earlier run (Resume): its checksum is made
/// only now, and a change after that is found too.
#[tokio::test]
async fn a_change_after_the_original_was_read_for_the_check_keeps_it() {
    let d = dirs();
    run(&d, &["big.bin"], Conflict::Overwrite, None, Default::default(), &|_| {}).await.0.unwrap();
    let p = d.src.join("big.bin");
    let cb = once(&p, change_in_place, |x| x.phase == Phase::Verifying && x.phase_done > SIZE as u64);
    let (_, c, _) = run(&d, &["big.bin"], Conflict::Resume, Some(true), Default::default(), &cb).await;
    assert_eq!((c.deleted, c.changed), (0, vec![s(&p)]));
}

/// Two names of one file: deleting the first changes the ctime of the second,
/// which is no change by somebody else.
#[tokio::test]
async fn hard_links_are_moved_whole() {
    for verify in [true, false] {
        let d = dirs();
        std::fs::create_dir(d.src.join("folder")).unwrap();
        for n in ["a", "b", "c"] {
            std::fs::hard_link(d.src.join("big.bin"), d.src.join("folder").join(n)).unwrap();
            std::fs::hard_link(d.src.join("small.bin"), d.src.join("folder").join(format!("small {n}"))).unwrap();
        }
        let (_, c, _) = run(&d, &["folder"], Conflict::Overwrite, Some(verify), Default::default(), &|_| {}).await;
        assert_eq!((c.deleted, c.changed.len(), c.kept_dirs), (6, 0, 0), "{c:?}");
        assert!(!d.src.join("folder").exists());
    }
}

/// Stops the copy of `big.bin` in its middle.
async fn interrupted(d: &Dirs) {
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    let cb = move |p: &Progress| {
        if p.bytes_done > 1_000_000 {
            stop.store(true, Ordering::Relaxed);
        }
    };
    run(d, &["big.bin"], Conflict::Overwrite, None, cancel, &cb).await.0.unwrap_err();
    assert!(d.dst.join("big.bin.filepart").exists() && d.dst.join("big.bin.filepart-info").exists());
}

/// A part file of the original before the change is not continued: its end
/// would come from another content.
#[tokio::test]
async fn an_unfinished_copy_of_a_changed_original_is_not_continued() {
    for change in [change_in_place as fn(&Path), replace] {
        let d = dirs();
        interrupted(&d).await;
        change(&d.src.join("big.bin"));
        let (r, _, not_resumed) = run(&d, &["big.bin"], Conflict::Resume, None, Default::default(), &|_| {}).await;
        assert_eq!((r, not_resumed), (Ok(()), vec![s(&d.dst.join("big.bin"))]));
        assert!(d.dst.join("big.bin.filepart").exists() && !d.dst.join("big.bin").exists(), "left alone");
    }
}

/// The program continues its own transfer after a lost connection: also there
/// the original may have changed meanwhile, then the file starts over.
#[tokio::test]
async fn a_transfer_going_on_after_a_break_starts_over_when_the_original_changed() {
    let d = dirs();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    let cb = move |p: &Progress| {
        if p.bytes_done > 1_000_000 {
            stop.store(true, Ordering::Relaxed);
        }
    };
    let items = [(s(&d.src), "big.bin".to_string())];
    let mut job = CopyJob::new(&LocalFs, &LocalFs, cancel, &cb);
    job.copy_items_retrying(&items, &s(&d.dst), 0, |_| async { false }).await.unwrap_err();
    let state = job.state().clone();
    drop(job);
    change_in_place(&d.src.join("big.bin"));
    let mut job = CopyJob::new(&LocalFs, &LocalFs, Default::default(), &|_| {}).with_state(state);
    job.copy_items_retrying(&items, &s(&d.dst), 0, |_| async { false }).await.unwrap();
    assert!(std::fs::read(d.dst.join("big.bin")).unwrap() == std::fs::read(d.src.join("big.bin")).unwrap(), "the start of the old content with the end of the new one");
}

/// The local disk as one that keeps every other second only (FAT): a change
/// right after the first one has the same times, so the program waits before
/// it reads such a file.
struct TwoSeconds;

fn even(t: (i64, u32)) -> (i64, u32) {
    (t.0 & !1, 0)
}

#[async_trait::async_trait]
impl Vfs for TwoSeconds {
    fn label(&self) -> String {
        "FAT".into()
    }
    fn is_remote(&self) -> bool {
        false
    }
    fn join(&self, d: &str, n: &str) -> String {
        LocalFs.join(d, n)
    }
    fn parent(&self, p: &str) -> Option<String> {
        LocalFs.parent(p)
    }
    async fn home(&self) -> VfsResult<String> {
        LocalFs.home().await
    }
    async fn canonicalize(&self, p: &str) -> VfsResult<String> {
        LocalFs.canonicalize(p).await
    }
    async fn list(&self, p: &str) -> VfsResult<Vec<Entry>> {
        LocalFs.list(p).await
    }
    async fn stat(&self, p: &str) -> VfsResult<Entry> {
        let mut e = LocalFs.stat(p).await?;
        let t = e.modified.unwrap().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs() & !1;
        e.modified = Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(t));
        Ok(e)
    }
    async fn file_id(&self, p: &str) -> VfsResult<Option<FileId>> {
        Ok(LocalFs.file_id(p).await?.map(|i| FileId { inode: 0, mtime: even(i.mtime), ctime: even(i.ctime), ..i }))
    }
    async fn mkdir(&self, p: &str) -> VfsResult<()> {
        LocalFs.mkdir(p).await
    }
    async fn remove_file(&self, p: &str) -> VfsResult<()> {
        LocalFs.remove_file(p).await
    }
    async fn remove_dir(&self, p: &str) -> VfsResult<()> {
        LocalFs.remove_dir(p).await
    }
    async fn rename(&self, f: &str, t: &str) -> VfsResult<()> {
        LocalFs.rename(f, t).await
    }
    async fn open_read_at(&self, p: &str, o: u64) -> VfsResult<Reader> {
        LocalFs.open_read_at(p, o).await
    }
    async fn open_write_at(&self, p: &str, o: u64) -> VfsResult<Writer> {
        LocalFs.open_write_at(p, o).await
    }
    async fn set_attrs(&self, p: &str, m: Option<u32>, t: Option<SystemTime>) -> VfsResult<()> {
        LocalFs.set_attrs(p, m, t).await
    }
}

#[tokio::test]
async fn a_second_change_with_the_same_times_is_found() {
    for name in ["big.bin", "small.bin"] {
        // At the start of a pair of seconds, so that both changes fall into it.
        while SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() % 2000 > 300 {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        let d = dirs();
        let p = d.src.join(name);
        let cb = once(&p, change_in_place, |x| x.phase == Phase::Copying && x.bytes_done > 0);
        let mut job = CopyJob::new(&TwoSeconds, &LocalFs, Default::default(), &cb).moving().verify_moved(true);
        job.copy_items_retrying(&[(s(&d.src), name.to_string())], &s(&d.dst), 0, |_| async { false }).await.unwrap();
        let c = job.delete_moved_sources().await;
        assert_eq!((c.deleted, c.changed), (0, vec![s(&p)]), "{name}");
    }
}

/// What the Copy and Move dialogs ask: a part file of the same source only,
/// also deep in a folder, and whether something is there to replace.
#[tokio::test]
async fn an_unfinished_transfer_is_found() {
    use rolid_core::copy::{find_unfinished, Unfinished};
    async fn find(d: &Dirs, name: &str, new: Option<&str>) -> Option<Unfinished> {
        find_unfinished(&LocalFs, &LocalFs, &[(s(&d.src), name.into())], &s(&d.dst), new, &AtomicBool::new(false)).await
    }
    let d = dirs();
    assert_eq!(find(&d, "big.bin", None).await, None);
    interrupted(&d).await;
    let path = s(&d.dst.join("big.bin"));
    assert_eq!(find(&d, "big.bin", None).await, Some(Unfinished { path: path.clone(), existing: false }));
    assert_eq!(find(&d, "small.bin", None).await, None);
    assert_eq!(find(&d, "big.bin", Some("other.bin")).await, None);
    std::fs::write(&path, "older").unwrap();
    assert_eq!(find(&d, "big.bin", None).await, Some(Unfinished { path, existing: true }));
    change_in_place(&d.src.join("big.bin"));
    assert_eq!(find(&d, "big.bin", None).await, None, "another content");

    // The name is longer with the suffix than a name can be.
    let d = dirs();
    let long = "x".repeat(250);
    std::fs::create_dir_all(d.src.join("folder/deep")).unwrap();
    std::fs::rename(d.src.join("big.bin"), d.src.join("folder/deep").join(&long)).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    let cb = move |p: &Progress| stop.store(p.bytes_done > 1_000_000, Ordering::Relaxed);
    run(&d, &["folder"], Conflict::Overwrite, None, cancel, &cb).await.0.unwrap_err();
    let path = s(&d.dst.join("folder/deep").join(&long));
    assert_eq!(find(&d, "folder", None).await, Some(Unfinished { path, existing: true }));
}
