//! ADR 0037: what a move between disks does after the copy. The copies are
//! written to the disk, all of them compared, and only then the originals go;
//! each step is told with its progress, and canceling loses nothing.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use async_trait::async_trait;
use rolid_core::copy::{Conflict, CopyJob, MoveCleanup, Phase, Progress};
use rolid_core::vfs::{Reader, Writer};
use rolid_core::{Entry, Vfs, VfsError, VfsResult};
use rolid_local::LocalFs;

/// The local disk that can fail to write to the disk and notes what is opened
/// for reading.
#[derive(Default)]
struct Disk {
    files_fail: bool,
    piece_fails: bool,
    pieces: AtomicUsize,
    opened: Mutex<Vec<String>>,
}

#[async_trait]
impl Vfs for Disk {
    fn label(&self) -> String {
        "disk".into()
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
        LocalFs.stat(p).await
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
        self.opened.lock().unwrap().push(p.to_owned());
        LocalFs.open_read_at(p, o).await
    }
    async fn open_write_at(&self, p: &str, o: u64) -> VfsResult<Writer> {
        LocalFs.open_write_at(p, o).await
    }
    async fn set_attrs(&self, p: &str, m: Option<u32>, t: Option<SystemTime>) -> VfsResult<()> {
        LocalFs.set_attrs(p, m, t).await
    }
    async fn sync_file(&self, _: &str) -> VfsResult<bool> {
        self.pieces.fetch_add(1, Ordering::Relaxed);
        if self.piece_fails {
            // Told later, as a real disk does.
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            return Err(VfsError::raw("input/output error"));
        }
        Ok(true)
    }
    async fn sync_files(&self, _: &[String]) -> VfsResult<bool> {
        if self.files_fail {
            return Err(VfsError::raw("input/output error"));
        }
        Ok(true)
    }
}

struct Dirs {
    _d: tempfile::TempDir,
    src: PathBuf,
    dst: PathBuf,
}

const N: usize = 3;
const SIZE: usize = 700_000;

/// `src/folder` with three files, an empty `dst`.
fn dirs() -> Dirs {
    let d = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (src, dst) = (d.path().join("src"), d.path().join("dst"));
    std::fs::create_dir_all(src.join("folder")).unwrap();
    std::fs::create_dir(&dst).unwrap();
    for i in 0..N {
        std::fs::write(src.join(format!("folder/{i}.bin")), vec![i as u8 + 1; SIZE]).unwrap();
    }
    Dirs { _d: d, src, dst }
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn count(d: &Path) -> usize {
    std::fs::read_dir(d.join("folder")).map_or(0, |d| d.count())
}

async fn run(fs: &Disk, d: &Dirs, name: &str, conflict: Conflict, cancel: Arc<AtomicBool>, cb: &(dyn Fn(&Progress) + Send + Sync)) -> VfsResult<(MoveCleanup, Progress)> {
    let mut job = CopyJob::new(fs, fs, cancel, cb).with_conflict(conflict).moving().verify_moved(true);
    job.copy_items_retrying(&[(s(&d.src), name.to_string())], &s(&d.dst), 0, |_| async { false }).await?;
    let c = job.delete_moved_sources().await;
    Ok((c, job.progress().clone()))
}

#[tokio::test]
async fn every_phase_is_told_and_all_is_verified_before_the_first_original_goes() {
    let d = dirs();
    let seen: Mutex<Vec<(Phase, u64, u64)>> = Mutex::default();
    let left_when_verifying = AtomicUsize::new(usize::MAX);
    let src = d.src.clone();
    let cb = |p: &Progress| {
        seen.lock().unwrap().push((p.phase, p.phase_done, p.phase_total));
        if p.phase < Phase::Deleting {
            left_when_verifying.fetch_min(count(&src), Ordering::Relaxed);
        }
    };
    let (c, _) = run(&Disk::default(), &d, "folder", Conflict::Overwrite, Default::default(), &cb).await.unwrap();
    assert_eq!((c.verified, c.deleted, c.canceled), (N, N, None), "{c:?}");
    assert_eq!(left_when_verifying.into_inner(), N, "an original went before all were verified");
    let seen = seen.into_inner().unwrap();
    let mut order: Vec<Phase> = seen.iter().map(|s| s.0).collect();
    order.dedup();
    assert_eq!(order, [Phase::Copying, Phase::Writing, Phase::Verifying, Phase::Deleting]);
    let all = (N * SIZE) as u64;
    let verifying: Vec<u64> = seen.iter().filter(|s| s.0 == Phase::Verifying).map(|s| s.1).collect();
    assert!(verifying.is_sorted() && verifying.len() > N && verifying.first() == Some(&0) && verifying.last() == Some(&all), "{verifying:?}");
    assert!(seen.iter().filter(|s| s.0 == Phase::Verifying).all(|s| s.2 == all));
    assert_eq!(seen.last(), Some(&(Phase::Deleting, N as u64, N as u64)));
    assert!(!d.src.join("folder").exists());
}

#[tokio::test]
async fn canceling_keeps_the_originals_and_resume_finishes_the_move() {
    for at in [Phase::Writing, Phase::Verifying, Phase::Deleting] {
        let d = dirs();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let cb = move |p: &Progress| {
            // In the middle of the phase, where it has one.
            if p.phase == at && (at == Phase::Writing || p.phase_done > 0) {
                stop.store(true, Ordering::Relaxed);
            }
        };
        let (c, _) = run(&Disk::default(), &d, "folder", Conflict::Overwrite, cancel, &cb).await.unwrap();
        let gone = usize::from(at == Phase::Deleting);
        // A canceled wait for the disk may be over already: then the next step stops.
        assert!(c.canceled.is_some_and(|p| p == at || (at == Phase::Writing && p == Phase::Verifying)), "{at:?}: {c:?}");
        assert_eq!((c.deleted, c.both), (gone, N - gone), "{at:?}: {c:?}");
        assert_eq!((count(&d.src), count(&d.dst)), (N - gone, N), "{at:?}: the originals and the copies");
        // The same move again with Resume copies nothing.
        let (c, p) = run(&Disk::default(), &d, "folder", Conflict::Resume, Default::default(), &|_| {}).await.unwrap();
        assert_eq!((c.verified, c.deleted, p.bytes_done), (N - gone, N - gone, 0), "{at:?}: {c:?}");
        assert!(!d.src.join("folder").exists());
        for i in 0..N {
            assert_eq!(std::fs::read(d.dst.join(format!("folder/{i}.bin"))).unwrap(), vec![i as u8 + 1; SIZE]);
        }
    }
}

/// A damaged copy found before the user canceled is still reported.
#[tokio::test]
async fn canceling_does_not_hide_a_bad_copy() {
    let d = dirs();
    let cancel = Arc::new(AtomicBool::new(false));
    let (stop, dst) = (cancel.clone(), d.dst.clone());
    let cb = move |p: &Progress| match p.phase {
        Phase::Writing => {
            for i in 0..N {
                std::fs::write(dst.join(format!("folder/{i}.bin")), vec![9u8; SIZE]).unwrap();
            }
        }
        Phase::Verifying if p.phase_done > SIZE as u64 => stop.store(true, Ordering::Relaxed),
        _ => {}
    };
    let (c, _) = run(&Disk::default(), &d, "folder", Conflict::Overwrite, cancel, &cb).await.unwrap();
    assert_eq!((c.mismatch.len(), c.canceled, c.deleted), (1, Some(Phase::Verifying), 0), "{c:?}");
    assert_eq!(count(&d.src), N);
}

#[tokio::test]
async fn a_copy_that_cannot_be_written_to_the_disk_keeps_the_original() {
    let d = dirs();
    let fs = Disk { files_fail: true, ..Default::default() };
    let (c, _) = run(&fs, &d, "folder", Conflict::Overwrite, Default::default(), &|_| {}).await.unwrap();
    assert!(c.not_written.is_some(), "{c:?}");
    assert_eq!((c.deleted, count(&d.src)), (0, N));
}

/// The error of a piece written on the way ends the copy, also of the last
/// piece, which is still on its way when the file is read to its end.
#[tokio::test]
async fn an_error_of_a_piece_on_the_way_is_not_lost() {
    let d = dirs();
    std::fs::File::create(d.src.join("big.bin")).unwrap().set_len((64 << 20) + 1).unwrap();
    let fs = Disk { piece_fails: true, ..Default::default() };
    let r = run(&fs, &d, "big.bin", Conflict::Overwrite, Default::default(), &|_| {}).await;
    assert!(r.is_err(), "{r:?}");
    assert_eq!(fs.pieces.into_inner(), 1);
    assert!(d.src.join("big.bin").exists() && !d.dst.join("big.bin").exists());
}

/// After the program ended in the middle of the copy: the move again with
/// Resume continues the part file, and because its beginning was read by
/// another run, the source is read whole for the check.
#[tokio::test]
async fn a_continued_part_file_is_checked_with_its_whole_source() {
    for damaged in [false, true] {
        let d = dirs();
        let data: Vec<u8> = (0..3_000_000u32).map(|i| (i * 7) as u8).collect();
        std::fs::write(d.src.join("big.bin"), &data).unwrap();
        // The first run ends after a megabyte, its part file stays.
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        let cb = move |p: &Progress| {
            if p.bytes_done > 1_000_000 {
                stop.store(true, Ordering::Relaxed);
            }
        };
        run(&Disk::default(), &d, "big.bin", Conflict::Overwrite, cancel, &cb).await.unwrap_err();
        let part = d.dst.join("big.bin.filepart");
        let mut start = std::fs::read(&part).unwrap();
        assert!(start.len() > 1_000_000 && start.len() < data.len());
        if damaged {
            start[1000] ^= 1;
            std::fs::write(&part, &start).unwrap();
        }
        let fs = Disk::default();
        let (c, p) = run(&fs, &d, "big.bin", Conflict::Resume, Default::default(), &|_| {}).await.unwrap();
        assert_eq!(p.bytes_resumed, start.len() as u64, "it goes on where it stopped");
        let big = s(&d.src.join("big.bin"));
        assert_eq!(fs.opened.lock().unwrap().iter().filter(|o| **o == big).count(), 2, "the rest, then the whole");
        if damaged {
            assert_eq!((c.mismatch, c.deleted), (vec![big], 0));
        } else {
            assert_eq!((c.verified, c.deleted), (1, 1), "{c:?}");
            assert!(std::fs::read(d.dst.join("big.bin")).unwrap() == data);
        }
    }
}
