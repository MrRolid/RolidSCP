//! ADR 0027: the free space of the panels on screen keeps up by itself,
//! never in the thread of the window, one query at a time, and apart from
//! reading the disks and SMART. A disk whose space is set by the test stands
//! in for the real one.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use eframe::egui;
use rolid_core::vfs::{Reader, Space, Writer};
use rolid_core::{Entry, Vfs, VfsResult};
use rolid_local::LocalFs;

use super::{App, PaneRef};
use crate::pane::Pane;

/// A local disk whose space the test sets, and which counts the queries;
/// `hang` makes a query never end (a dead network disk).
#[derive(Default)]
pub(super) struct TestDisk {
    pub avail: Mutex<u64>,
    pub queries: AtomicU64,
    pub hang: AtomicBool,
    /// How long each question about a file takes (a line that stalls).
    pub stat_ms: AtomicU64,
    pub remote: bool,
}

pub(super) struct TestFs(pub Arc<TestDisk>);

#[async_trait]
impl Vfs for TestFs {
    fn label(&self) -> String {
        if self.0.remote { "alex@files.example.com".into() } else { LocalFs.label() }
    }
    fn is_remote(&self) -> bool {
        self.0.remote
    }
    fn is_local_disk(&self) -> bool {
        !self.0.remote
    }
    fn join(&self, dir: &str, name: &str) -> String {
        LocalFs.join(dir, name)
    }
    fn parent(&self, path: &str) -> Option<String> {
        LocalFs.parent(path)
    }
    async fn home(&self) -> VfsResult<String> {
        LocalFs.home().await
    }
    async fn canonicalize(&self, path: &str) -> VfsResult<String> {
        LocalFs.canonicalize(path).await
    }
    async fn list(&self, path: &str) -> VfsResult<Vec<Entry>> {
        LocalFs.list(path).await
    }
    async fn stat(&self, path: &str) -> VfsResult<Entry> {
        tokio::time::sleep(Duration::from_millis(self.0.stat_ms.load(Ordering::SeqCst))).await;
        LocalFs.stat(path).await
    }
    async fn mkdir(&self, path: &str) -> VfsResult<()> {
        LocalFs.mkdir(path).await
    }
    async fn remove_file(&self, path: &str) -> VfsResult<()> {
        LocalFs.remove_file(path).await
    }
    async fn remove_dir(&self, path: &str) -> VfsResult<()> {
        LocalFs.remove_dir(path).await
    }
    async fn rename(&self, from: &str, to: &str) -> VfsResult<()> {
        LocalFs.rename(from, to).await
    }
    async fn rename_noreplace(&self, from: &str, to: &str) -> VfsResult<bool> {
        LocalFs.rename_noreplace(from, to).await
    }
    async fn open_read_at(&self, path: &str, offset: u64) -> VfsResult<Reader> {
        LocalFs.open_read_at(path, offset).await
    }
    async fn open_write_at(&self, path: &str, offset: u64) -> VfsResult<Writer> {
        LocalFs.open_write_at(path, offset).await
    }
    async fn set_attrs(&self, path: &str, mode: Option<u32>, mtime: Option<std::time::SystemTime>) -> VfsResult<()> {
        LocalFs.set_attrs(path, mode, mtime).await
    }
    async fn space(&self, _path: &str) -> VfsResult<Option<Space>> {
        self.0.queries.fetch_add(1, Ordering::SeqCst);
        if self.0.hang.load(Ordering::SeqCst) {
            std::future::pending::<()>().await;
        }
        let avail = *self.0.avail.lock().unwrap();
        Ok(Some(Space { avail, free: avail + (5 << 30), total: 100 << 30 }))
    }
}

pub(super) struct Env {
    pub app: App,
    pub disk: Arc<TestDisk>,
    pub at: PaneRef,
    _dir: tempfile::TempDir,
    _rt: tokio::runtime::Runtime,
}

/// The left panel on the test disk, the right one on this computer.
pub(super) fn env(remote: bool) -> Env {
    let rt = crate::runtime();
    let ctx = egui::Context::default();
    let mut app = App::blank(&ctx, rt.handle().clone());
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.txt"), "x").unwrap();
    let disk = Arc::new(TestDisk { avail: Mutex::new(40 << 30), remote, ..Default::default() });
    let path = dir.path().to_string_lossy().into_owned();
    let mut p = Pane::new(Arc::new(TestFs(disk.clone())), path.clone());
    p.set_listing(path, vec![], None);
    let at = app.push_tab(0, p, None, None);
    let other = Pane::new(Arc::new(LocalFs), dir.path().to_string_lossy().into_owned());
    app.push_tab(1, other, None, None);
    app.active_side = 0;
    let mut e = Env { app, disk, at, _dir: dir, _rt: rt };
    // The listing of the new tab (and its query of the space) first.
    assert!(e.wait(|a| a.pane(self_at(a)).is_some_and(|p| p.space.is_some() && !p.loading)), "the first listing");
    // And the other panel's (it reads its disks too).
    assert!(e.wait(|a| a.all_panes().all(|(_, p)| !p.loading)), "the other listing");
    e
}

impl Env {
    /// Handle the messages until `ok` or 5 s.
    pub fn wait(&mut self, ok: impl Fn(&App) -> bool) -> bool {
        let end = Instant::now() + Duration::from_secs(5);
        while Instant::now() < end {
            self.app.handle_msgs();
            if ok(&self.app) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    fn shown_avail(&self) -> Option<u64> {
        self.app.pane(self.at).and_then(|p| p.space).map(|s| s.avail)
    }
}

fn self_at(a: &App) -> PaneRef {
    PaneRef { tab: a.sides[0].current().id, side: 0 }
}

#[test]
fn a_change_elsewhere_on_the_disk_shows_within_3_s() {
    let mut e = env(false);
    let t0 = Instant::now();
    e.app.space_frame_at(t0, true, false);
    assert!(e.wait(|a| a.pane(self_at(a)).is_some_and(|p| p.space.is_some())), "the first query");
    assert_eq!(e.shown_avail(), Some(40 << 30));
    // The trash is emptied: nothing changes in the shown folder.
    *e.disk.avail.lock().unwrap() = 60 << 30;
    e.app.space_frame_at(t0 + Duration::from_millis(2900), true, false);
    e.app.handle_msgs();
    assert_eq!(e.shown_avail(), Some(40 << 30), "not before 3 s");
    e.app.space_frame_at(t0 + Duration::from_millis(3100), true, false);
    assert!(e.wait(|a| a.pane(self_at(a)).and_then(|p| p.space).is_some_and(|s| s.avail == 60 << 30)), "the new number after 3 s");
}

#[test]
fn nothing_is_read_while_the_window_is_minimized() {
    let mut e = env(false);
    let before = e.disk.queries.load(Ordering::SeqCst);
    let t0 = Instant::now();
    for s in 0..60 {
        e.app.space_frame_at(t0 + Duration::from_secs(s), false, true);
    }
    assert_eq!(e.disk.queries.load(Ordering::SeqCst), before);
}

#[test]
fn a_dead_disk_does_not_stop_the_window_and_gets_one_query() {
    let mut e = env(false);
    e.app.pane_mut(e.at).unwrap().space = Some(Space { avail: 1 << 30, free: 1 << 30, total: 2 << 30 });
    e.disk.hang.store(true, Ordering::SeqCst);
    let before = e.disk.queries.load(Ordering::SeqCst);
    let t0 = Instant::now();
    let started = Instant::now();
    for s in 0..40 {
        e.app.space_frame_at(t0 + Duration::from_secs(s), true, false);
        e.app.handle_msgs();
    }
    assert!(started.elapsed() < Duration::from_secs(2), "the frames waited for the disk: {:?}", started.elapsed());
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(e.disk.queries.load(Ordering::SeqCst), before + 1, "one query under way, no more");
    assert_eq!(e.shown_avail(), None, "after 10 s without an answer the space is unknown");
}

#[test]
fn reading_the_space_never_reads_the_disks_or_smart() {
    let mut e = env(false);
    let answered = |a: &App| a.space_poll.get(&self_at(a).tab).is_some_and(|p| !p.in_flight);
    // A listing reads the space and, once, the disks.
    let before_listing = e.app.disk_info_asked;
    e.app.refresh(e.at);
    assert!(e.wait(|a| a.disk_info_asked > before_listing && answered(a)), "listed");
    std::thread::sleep(Duration::from_millis(100));
    e.app.handle_msgs();
    assert_eq!(e.app.disk_info_asked, before_listing + 1, "a listing reads the disks once");
    let t0 = Instant::now() + Duration::from_secs(60);
    let disk_info = e.app.disk_info_asked;
    let before = e.disk.queries.load(Ordering::SeqCst);
    for s in 0..10u64 {
        e.app.space_frame_at(t0 + Duration::from_secs(3 * s + 3), true, false);
        let n = before + s + 1;
        assert!(wait_count(&e.disk, n) && e.wait(answered), "query {n}");
    }
    assert!(e.disk.queries.load(Ordering::SeqCst) >= before + 10);
    assert_eq!(e.app.disk_info_asked, disk_info, "the disks, the file system and SMART are not read again");
}

fn wait_count(d: &TestDisk, n: u64) -> bool {
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if d.queries.load(Ordering::SeqCst) >= n {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

#[test]
fn after_an_own_operation_a_local_disk_is_read_at_once_a_server_not_twice_in_5_s() {
    for remote in [false, true] {
        let mut e = env(remote);
        let start = e.disk.queries.load(Ordering::SeqCst);
        let t0 = Instant::now() + Duration::from_secs(60);
        e.app.space_frame_at(t0, true, false);
        assert!(wait_count(&e.disk, start + 1));
        let answered = |a: &App| a.space_poll.get(&self_at(a).tab).is_some_and(|p| !p.in_flight);
        assert!(e.wait(answered));
        let n = e.disk.queries.load(Ordering::SeqCst);
        e.app.space_after_op();
        e.app.space_frame_at(t0 + Duration::from_secs(1), true, false);
        std::thread::sleep(Duration::from_millis(200));
        let after = e.disk.queries.load(Ordering::SeqCst);
        if remote {
            assert_eq!(after, n, "a server: not again within 5 s");
            e.app.space_frame_at(t0 + Duration::from_secs(5), true, false);
            assert!(wait_count(&e.disk, n + 1), "a server after 5 s");
        } else {
            assert_eq!(after, n + 1, "a local disk at once");
        }
    }
}
