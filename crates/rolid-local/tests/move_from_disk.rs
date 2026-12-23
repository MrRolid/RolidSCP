//! ADR 0037: a move between disks reads its source once and the copy from the
//! disk, not from the memory the system wrote it through. One test in this
//! file: it counts what the whole process reads from disks.
#![cfg(target_os = "linux")]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::SystemTime;

use async_trait::async_trait;
use rolid_core::copy::{CopyJob, Progress};
use rolid_core::vfs::{Reader, Writer};
use rolid_core::{Entry, Vfs, VfsResult};
use rolid_local::LocalFs;

/// The local disk that counts how often a file is opened for reading.
struct Counted(AtomicU64);

#[async_trait]
impl Vfs for Counted {
    fn label(&self) -> String {
        "counted".into()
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
        self.0.fetch_add(1, Ordering::Relaxed);
        LocalFs.open_read_at(p, o).await
    }
    async fn open_write_at(&self, p: &str, o: u64) -> VfsResult<Writer> {
        LocalFs.open_write_at(p, o).await
    }
    async fn set_attrs(&self, p: &str, m: Option<u32>, t: Option<SystemTime>) -> VfsResult<()> {
        LocalFs.set_attrs(p, m, t).await
    }
}

/// Bytes this process has read from block devices.
fn read_from_disks() -> u64 {
    let io = std::fs::read_to_string("/proc/self/io").unwrap();
    io.lines().find_map(|l| l.strip_prefix("read_bytes: ")).unwrap().parse().unwrap()
}

const SIZE: usize = 96 << 20;

#[tokio::test]
async fn the_source_is_read_once_and_the_copy_from_the_disk() {
    // Not in /tmp, which may be memory.
    let d = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (src, dst) = (d.path().join("src"), d.path().join("dst"));
    std::fs::create_dir(&src).unwrap();
    std::fs::create_dir(&dst).unwrap();
    let data: Vec<u8> = (0..SIZE as u32 / 4).flat_map(|i| i.wrapping_mul(0x9E37_79B1).to_le_bytes()).collect();
    std::fs::write(src.join("big.bin"), &data).unwrap();
    let fs = Counted(AtomicU64::new(0));
    let cb = |_: &Progress| {};
    let mut job = CopyJob::new(&fs, &LocalFs, Arc::new(AtomicBool::new(false)), &cb).moving().verify_moved(true);
    let (from, to) = (src.to_string_lossy().into_owned(), dst.to_string_lossy().into_owned());
    job.copy_items_retrying(&[(from, "big.bin".to_string())], &to, 0, |_| async { false }).await.unwrap();
    let before = read_from_disks();
    let c = job.delete_moved_sources().await;
    let read = read_from_disks() - before;
    assert_eq!((c.deleted, c.verified), (1, 1), "{c:?}");
    assert!(std::fs::read(dst.join("big.bin")).unwrap() == data);
    let opened = fs.0.load(Ordering::Relaxed);
    let disk = !matches!(rustix::fs::statfs(d.path()).unwrap().f_type, 0x0102_1994);
    eprintln!("the source was opened {opened} times, {} of {} MB of the copy came from the disk (a real disk: {disk})", read >> 20, SIZE >> 20);
    assert_eq!(opened, 1, "the source is read once");
    if disk {
        assert!(read >= SIZE as u64 * 95 / 100, "only {read} bytes were read from the disk");
    }
}
