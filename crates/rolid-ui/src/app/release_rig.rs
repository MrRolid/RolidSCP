//! The running program for the tests before a release (0.9.4): the real
//! [`App`] without a window on the screen, a local panel on the left and a
//! panel of a real SSH server on the right, connected, listed, copied and
//! reconnected by the program's own code. Used by the kill test
//! (`bench_kill`), the bad-line test (`bench_net`) and the test of two copies
//! below.
//!
//! During a transfer it does what 0.9.4 added: the question before a copy
//! that does not fit ([`Plan::short`]), the free space kept up to date
//! (ADR 0027, faster than in the program: [`Plan::clock`]) and the color
//! scheme switched ([`Plan::scheme_every`], ADR 0028). Every frame draws the
//! whole window.
//!
//! Settings and state must be in folders of the test (`ROLIDSCP_CONFIG_DIR`,
//! `ROLIDSCP_STATE_DIR`): the rig refuses to start without them.

use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use async_trait::async_trait;
use eframe::egui;
use rolid_config::ColorScheme;
use rolid_core::copy::Conflict;
use rolid_core::vfs::{RandomFile, Reader, Space, Writer};
use rolid_core::{Entry, Vfs, VfsResult};
use rolid_local::LocalFs;

use super::{App, Dialog, PaneRef, SETTINGS_FILE};
use crate::pane::{Pane, RemoteInfo, Target};

/// What the queries of the free space of one panel did.
#[derive(Default)]
pub(crate) struct Watch {
    /// The available space the test pretends (`None` = what the disk says).
    pub avail: Mutex<Option<u64>>,
    pub asked: AtomicU64,
    pub answered: AtomicU64,
    now: AtomicU32,
    /// The most queries under way at once.
    pub most: AtomicU32,
}

/// Counts a query as under way until it ends or is given up.
struct UnderWay<'a>(&'a Watch);

impl Drop for UnderWay<'_> {
    fn drop(&mut self) {
        self.0.now.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The real backend of a panel; only the free space is watched.
struct Watched {
    inner: Arc<dyn Vfs>,
    watch: Arc<Watch>,
}

#[async_trait]
impl Vfs for Watched {
    fn label(&self) -> String {
        self.inner.label()
    }
    fn is_remote(&self) -> bool {
        self.inner.is_remote()
    }
    fn is_local_disk(&self) -> bool {
        self.inner.is_local_disk()
    }
    fn read_only(&self) -> bool {
        self.inner.read_only()
    }
    fn journal_key(&self) -> Option<String> {
        self.inner.journal_key()
    }
    fn join(&self, dir: &str, name: &str) -> String {
        self.inner.join(dir, name)
    }
    fn parent(&self, path: &str) -> Option<String> {
        self.inner.parent(path)
    }
    async fn home(&self) -> VfsResult<String> {
        self.inner.home().await
    }
    async fn canonicalize(&self, path: &str) -> VfsResult<String> {
        self.inner.canonicalize(path).await
    }
    async fn list(&self, path: &str) -> VfsResult<Vec<Entry>> {
        self.inner.list(path).await
    }
    async fn stat(&self, path: &str) -> VfsResult<Entry> {
        self.inner.stat(path).await
    }
    async fn file_id(&self, path: &str) -> VfsResult<Option<rolid_core::vfs::FileId>> {
        self.inner.file_id(path).await
    }
    async fn sync_file(&self, path: &str) -> VfsResult<bool> {
        self.inner.sync_file(path).await
    }
    async fn sync_files(&self, paths: &[String]) -> VfsResult<bool> {
        self.inner.sync_files(paths).await
    }
    async fn open_read_from_disk(&self, path: &str) -> VfsResult<Reader> {
        self.inner.open_read_from_disk(path).await
    }
    async fn mkdir(&self, path: &str) -> VfsResult<()> {
        self.inner.mkdir(path).await
    }
    async fn remove_file(&self, path: &str) -> VfsResult<()> {
        self.inner.remove_file(path).await
    }
    async fn remove_dir(&self, path: &str) -> VfsResult<()> {
        self.inner.remove_dir(path).await
    }
    async fn remove_files(&self, dir: &str, names: &[String]) -> Vec<VfsResult<()>> {
        self.inner.remove_files(dir, names).await
    }
    async fn rename(&self, from: &str, to: &str) -> VfsResult<()> {
        self.inner.rename(from, to).await
    }
    async fn rename_replace(&self, from: &str, to: &str) -> VfsResult<bool> {
        self.inner.rename_replace(from, to).await
    }
    async fn rename_noreplace(&self, from: &str, to: &str) -> VfsResult<bool> {
        self.inner.rename_noreplace(from, to).await
    }
    async fn open_read_at(&self, path: &str, offset: u64) -> VfsResult<Reader> {
        self.inner.open_read_at(path, offset).await
    }
    async fn open_write_at(&self, path: &str, offset: u64) -> VfsResult<Writer> {
        self.inner.open_write_at(path, offset).await
    }
    fn write_confirmed(&self, path: &str) -> Option<u64> {
        self.inner.write_confirmed(path)
    }
    fn resume_epoch(&self) -> u64 {
        self.inner.resume_epoch()
    }
    async fn set_attrs(&self, path: &str, mode: Option<u32>, mtime: Option<SystemTime>) -> VfsResult<()> {
        self.inner.set_attrs(path, mode, mtime).await
    }
    async fn space(&self, path: &str) -> VfsResult<Option<Space>> {
        let w = &self.watch;
        w.asked.fetch_add(1, Ordering::SeqCst);
        let now = w.now.fetch_add(1, Ordering::SeqCst) + 1;
        w.most.fetch_max(now, Ordering::SeqCst);
        let _under_way = UnderWay(w);
        let r = self.inner.space(path).await;
        if matches!(r, Ok(Some(_))) {
            w.answered.fetch_add(1, Ordering::SeqCst);
        }
        let pretend = *w.avail.lock().unwrap();
        match (r, pretend) {
            (Ok(Some(s)), Some(avail)) => Ok(Some(Space { avail, ..s })),
            (r, _) => r,
        }
    }
    async fn open_random_native(&self, path: &str) -> VfsResult<Option<Box<dyn RandomFile>>> {
        self.inner.open_random_native(path).await
    }
}

/// How long this thread worked and how long it waited for a processor
/// (`/proc/thread-self/schedstat`); the rest of its time it slept or waited
/// for something (a lock, the disk).
fn thread_time() -> [Duration; 2] {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    let mut f = s.split_whitespace().map(|n| Duration::from_nanos(n.parse().unwrap_or(0)));
    [f.next().unwrap_or_default(), f.next().unwrap_or_default()]
}

/// What happens during a transfer.
#[derive(Clone, Copy)]
pub(crate) struct Plan {
    /// The target says it has only this many bytes: the program must ask, and
    /// the answer "Copy anyway" comes after this time.
    pub short: Option<(u64, Duration)>,
    /// The color scheme changes this often (saved every time).
    pub scheme_every: Option<Duration>,
    /// How many times faster the clock of the free space runs.
    pub clock: u32,
}

/// What a transfer showed.
#[derive(Debug, Default, Clone)]
pub(crate) struct Seen {
    pub took: Duration,
    /// From the start of the copy to its question or its job.
    pub check: Duration,
    /// The longest single frame (the thread of the window must never wait).
    pub longest_frame: Duration,
    /// The longest time a frame neither worked nor waited for a processor.
    pub longest_blocked: Duration,
    pub frames: u64,
    pub scheme_changes: u64,
    /// Queries of the space of the target's panel during the transfer: asked,
    /// answered, the most at once.
    pub asked: u64,
    pub answered: u64,
    pub most: u32,
    /// Answers after the last reconnection.
    pub answered_after_reconnection: u64,
    /// The space of the target was shown as unknown for a while.
    pub unknown_shown: bool,
    /// How long the longest loss lasted from the last progress to the moment
    /// the program noticed it.
    pub noticed_after: Option<Duration>,
}

pub(crate) struct Rig {
    pub app: App,
    ctx: egui::Context,
    /// The local panel and the server's.
    pub local: PaneRef,
    pub server: PaneRef,
    start: Instant,
    clock: u32,
    watches: [Arc<Watch>; 2],
    longest_frame: Duration,
    longest_blocked: Duration,
    frames: u64,
    generation0: u64,
    _rt: tokio::runtime::Runtime,
}

impl Rig {
    /// Two local panels.
    pub(crate) fn two_local(left: &Path, right: &Path) -> Rig {
        for v in ["ROLIDSCP_CONFIG_DIR", "ROLIDSCP_STATE_DIR"] {
            assert!(std::env::var_os(v).is_some(), "{v} is not set: the rig would write into the home folder");
        }
        let rt = crate::runtime();
        let ctx = egui::Context::default();
        // As App::new does.
        ctx.set_theme(egui::Theme::Light);
        crate::look::apply(&ctx);
        let mut app = App::blank(&ctx, rt.handle().clone());
        app.settings = rolid_config::load_file(SETTINGS_FILE).unwrap_or_default();
        app.apply_scheme(&ctx);
        app.apply_font();
        let pane = |d: &Path| Pane::new(Arc::new(LocalFs), d.to_string_lossy().into_owned());
        let (l, r) = (app.push_tab(0, pane(left), None, None), app.push_tab(1, pane(right), None, None));
        app.active_side = 0;
        let mut rig = Rig {
            app,
            ctx,
            local: l,
            server: r,
            start: Instant::now(),
            clock: 1,
            watches: Default::default(),
            longest_frame: Duration::ZERO,
            longest_blocked: Duration::ZERO,
            frames: 0,
            generation0: 0,
            _rt: rt,
        };
        for at in [l, r] {
            rig.app.refresh(at);
        }
        rig.listed();
        rig.watch();
        rig
    }

    /// The left panel in `dir`, the right one on the server `spec`
    /// (`ROLIDSCP_BIG_SSH`) in `remote_dir`, connected as a remembered tab is.
    pub(crate) fn connect(dir: &Path, spec: &str, remote_dir: &Path) -> Rig {
        let mut rig = Rig::two_local(dir, dir);
        let p: Vec<&str> = spec.split('|').collect();
        // The program's own list of server keys.
        std::fs::create_dir_all(rolid_config::config_dir()).unwrap();
        std::fs::copy(p[3], rolid_config::config_dir().join("known_hosts")).unwrap();
        let target = rolid_config::RemoteTarget {
            profile: None,
            host: "127.0.0.1".into(),
            port: p[0].parse().unwrap(),
            user: p[1].into(),
            key_path: Some(p[2].into()),
            jump: None,
            ssh_config: None,
            proxy_command: None,
            proxy: Default::default(),
            ways: Vec::new(),
        };
        let at = rig.server;
        let pane = rig.app.pane_mut(at).unwrap();
        pane.path = remote_dir.to_string_lossy().into_owned();
        pane.offline = true;
        pane.remote = Some(RemoteInfo { target, name: None, production: false });
        rig.app.connect_pane(at);
        let end = Instant::now() + Duration::from_secs(60);
        while rig.app.pane(at).is_none_or(|p| p.offline || !p.fs.is_remote()) {
            assert!(Instant::now() < end, "not connected: {:?}", rig.app.last_error);
            rig.frame();
        }
        rig.listed();
        rig.watch();
        rig.generation0 = rig.link().map_or(0, |l| l.generation());
        rig
    }

    pub(crate) fn link(&self) -> Option<Arc<rolid_ssh::Link>> {
        self.app.pane_link(self.server)
    }

    /// Connections made after the first one.
    pub(crate) fn reconnections(&self) -> u64 {
        self.link().map_or(0, |l| l.generation() - self.generation0)
    }

    /// Watch the free space of both panels from now on.
    fn watch(&mut self) {
        for (i, at) in [self.local, self.server].into_iter().enumerate() {
            let watch = Arc::new(Watch::default());
            let pane = self.app.pane_mut(at).unwrap();
            pane.fs = Arc::new(Watched { inner: pane.fs.clone(), watch: watch.clone() });
            self.watches[i] = watch;
        }
    }

    pub(crate) fn listed(&mut self) {
        let end = Instant::now() + Duration::from_secs(60);
        while self.app.all_panes().any(|(_, p)| p.loading) {
            assert!(Instant::now() < end, "a panel is not listed");
            self.frame();
        }
    }

    /// One frame, in the order of `App::ui`.
    pub(crate) fn frame(&mut self) {
        let t = Instant::now();
        let ctx = self.ctx.clone();
        let before = thread_time();
        // When each part ended, for the log of a slow frame.
        let mut parts: Vec<(&str, Duration)> = Vec::new();
        self.app.handle_msgs();
        parts.push(("messages", t.elapsed()));
        self.app.links_frame(&ctx);
        parts.push(("links", t.elapsed()));
        let app = &mut self.app;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))),
            ..Default::default()
        };
        let mut o = ctx.run_ui(input, |ui| app.draw_window(ui));
        o.textures_delta.clear();
        parts.push(("drawing", t.elapsed()));
        let now = self.start + self.start.elapsed() * self.clock;
        self.app.space_frame_at(now, true, false);
        parts.push(("free space", t.elapsed()));
        self.app.check_shared_files();
        parts.push(("settings of another copy", t.elapsed()));
        // Waiting for a processor of a busy computer is not the program's.
        let [work, queued] = std::array::from_fn(|i| thread_time()[i] - before[i]);
        let blocked = t.elapsed().saturating_sub(work + queued);
        if t.elapsed() > Duration::from_millis(500) {
            eprintln!("slow frame: {:?} (work {work:?}, waited for a processor {queued:?}, blocked {blocked:?}); until the end of each part: {parts:?}", t.elapsed());
        }
        self.longest_blocked = self.longest_blocked.max(blocked);
        self.longest_frame = self.longest_frame.max(t.elapsed());
        self.frames += 1;
        std::thread::sleep(Duration::from_millis(5));
    }

    /// Move `name` into `dest` on another disk (copied, checked, deleted), the
    /// way F6 does it. `job` gets the progress of the move when it starts.
    pub(crate) fn move_item(&mut self, name: &str, dest: &Path, job: impl FnOnce(Arc<Mutex<rolid_core::copy::Progress>>)) -> Result<(), String> {
        let (from, to) = (self.local, self.server);
        let dir = self.app.pane(from).unwrap().path.clone();
        let item = Target { dir, name: name.into(), label: name.into(), size: 0 };
        self.app.move_by_copy(from, to, vec![item], dest.to_string_lossy().into_owned(), None, Conflict::Overwrite, true, None);
        while self.app.jobs.is_empty() && !self.app.space_checks.is_empty() {
            self.frame();
        }
        job(self.app.jobs.first().expect("the move is in the queue").progress.clone());
        while !self.app.jobs.is_empty() {
            self.frame();
        }
        match (self.app.failed_jobs.pop(), self.app.last_error.take()) {
            (Some(f), _) => Err(f.error),
            (None, Some(e)) => Err(e),
            _ => Ok(()),
        }
    }

    /// Copy `name` of the folder `from_dir` shown in panel `from` to `dest` on
    /// the panel `to`, the way F5 does it, until the queue is empty.
    /// `before_answer` runs right before "Copy anyway" is pressed.
    pub(crate) fn copy(&mut self, from: PaneRef, to: PaneRef, name: &str, dest: &Path, plan: Plan, before_answer: impl FnOnce()) -> Result<Seen, String> {
        self.app.active_side = from.side;
        let dir = self.app.pane(from).unwrap().path.clone();
        let w = self.watches[usize::from(to == self.server)].clone();
        *w.avail.lock().unwrap() = plan.short.map(|s| s.0);
        // The clock starts again: the first query of the panels is due at once.
        (self.start, self.clock) = (Instant::now(), plan.clock.max(1));
        self.app.space_poll.clear();
        (self.longest_frame, self.longest_blocked) = (Duration::ZERO, Duration::ZERO);
        let frames0 = self.frames;
        let mut seen = Seen::default();
        let t = Instant::now();
        let item = Target { dir, name: name.into(), label: name.into(), size: 0 };
        self.app.start_copy(from, to, dest.to_string_lossy().into_owned(), vec![item], Conflict::Overwrite);
        while !self.app.space_checks.is_empty() {
            assert!(self.app.jobs.is_empty(), "the copy started before its check ended");
            self.frame();
        }
        seen.check = t.elapsed();
        match plan.short {
            // The line stalled while the source was counted: as documented, the
            // copy starts without the question.
            Some(_) if seen.check >= super::space_check::COUNT_LIMIT && !matches!(self.app.dialog, Dialog::SpaceShort(_)) => {
                eprintln!("the source was not counted in {:?}: copied without the question", seen.check);
            }
            Some((_, hold)) => {
                let end = Instant::now() + hold;
                loop {
                    assert!(matches!(self.app.dialog, Dialog::SpaceShort(_)), "a copy that does not fit must ask first");
                    assert!(self.app.jobs.is_empty(), "the copy started without an answer");
                    if Instant::now() >= end {
                        break;
                    }
                    self.frame();
                }
                before_answer();
                self.app.space_short_anyway();
            }
            None => assert!(matches!(self.app.dialog, Dialog::None), "a copy that fits must not ask"),
        }
        assert_eq!(self.app.jobs.len(), 1, "the copy is in the queue");
        // From here only the panel itself asks for its space.
        w.most.store(w.now.load(Ordering::SeqCst), Ordering::SeqCst);
        let (asked0, answered0) = (w.asked.load(Ordering::SeqCst), w.answered.load(Ordering::SeqCst));
        let key = self.app.pane(self.server).and_then(|p| p.remote.as_ref()).map(|r| r.target.key());
        let mut generation = 0;
        let mut at_reconnection = answered0;
        let (mut bytes, mut moved, mut up) = (0, Instant::now(), true);
        let mut next_scheme = Instant::now();
        while !self.app.jobs.is_empty() {
            if let Some(every) = plan.scheme_every {
                if Instant::now() >= next_scheme {
                    next_scheme = Instant::now() + every;
                    let c = ColorScheme::ALL[seen.scheme_changes as usize % ColorScheme::ALL.len()];
                    self.app.set_color_scheme(c);
                    assert_eq!(self.app.settings.color_scheme, Some(c));
                    seen.scheme_changes += 1;
                }
            }
            self.frame();
            let done = self.app.jobs.first().map(|j| j.progress.lock().unwrap().bytes_done);
            if done.is_some_and(|d| d != bytes) {
                (bytes, moved) = (done.unwrap(), Instant::now());
            }
            if let Some(l) = key.as_deref().and_then(|k| self.app.link(k)) {
                if up && !l.state().is_up() {
                    seen.noticed_after = seen.noticed_after.max(Some(moved.elapsed()));
                }
                up = l.state().is_up();
                if l.generation() != generation {
                    generation = l.generation();
                    at_reconnection = w.answered.load(Ordering::SeqCst);
                }
            }
            if self.app.pane(to).is_some_and(|p| p.space.is_none()) {
                seen.unknown_shown = true;
            }
        }
        seen.took = t.elapsed();
        seen.asked = w.asked.load(Ordering::SeqCst) - asked0;
        seen.answered = w.answered.load(Ordering::SeqCst) - answered0;
        seen.answered_after_reconnection = w.answered.load(Ordering::SeqCst) - at_reconnection;
        seen.most = w.most.load(Ordering::SeqCst);
        (seen.longest_frame, seen.longest_blocked) = (self.longest_frame, self.longest_blocked);
        seen.frames = self.frames - frames0;
        *w.avail.lock().unwrap() = None;
        match self.app.failed_jobs.pop() {
            Some(f) => Err(f.error),
            None => Ok(seen),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: usize = 40;
    const SETS: u32 = 20;

    fn file(who: &str, i: usize) -> Vec<u8> {
        (0..60_000u32).map(|x| (x.wrapping_mul(i as u32 + 7) >> 3) as u8 ^ who.as_bytes()[0]).collect()
    }

    /// The test of two copies before a release (0.9.4): two running copies at
    /// once, each copying its own files into one folder on a disk that says it
    /// is too small (the question first, then "Copy anyway") with the free
    /// space read all the time. Meanwhile one copy switches the color scheme
    /// and the other the speed limit and the holiday look, and both take what
    /// the other saved. Every file is whole and nothing either of them changed
    /// is lost.
    #[test]
    fn two_copies_switching_the_scheme_during_transfers_lose_nothing() {
        const NAME: &str = "app::release_rig::tests::two_copies_switching_the_scheme_during_transfers_lose_nothing";
        let dir = std::env::var_os("ROLIDSCP_TEST_RIG_DIR").map(std::path::PathBuf::from);
        if let (Some(who), Some(d)) = (std::env::var("ROLIDSCP_TEST_RIG_COPY").ok(), dir) {
            if who == "check" {
                let s: rolid_config::Settings = rolid_config::load_file(SETTINGS_FILE).expect("the settings");
                assert_eq!(s.color_scheme, Some(ColorScheme::ALL[SETS as usize % 4]), "the scheme of copy a");
                assert_eq!(s.speed_limit_kib, Some(1_000_000 + u64::from(SETS)), "the speed limit of copy b");
                assert!(s.holiday_look_off, "the holiday look of copy b");
                assert_eq!(s.editor_command.as_deref(), Some("true"), "what was there before");
                return;
            }
            let from = d.join(&who);
            let mut rig = Rig::two_local(&from, &d.join("to"));
            // Both start together.
            std::fs::write(d.join(format!("ready-{who}")), "").unwrap();
            let end = Instant::now() + Duration::from_secs(60);
            while !(d.join("ready-a").exists() && d.join("ready-b").exists()) {
                assert!(Instant::now() < end, "the other copy did not start");
                std::thread::sleep(Duration::from_millis(5));
            }
            let (l, r) = (rig.local, rig.server);
            let plan = Plan { short: Some((1000, Duration::from_millis(50))), scheme_every: None, clock: 100 };
            for i in 1..=SETS {
                if who == "a" {
                    rig.app.set_color_scheme(ColorScheme::ALL[i as usize % 4]);
                } else {
                    rig.app.set_speed_limit(Some(1_000_000 + u64::from(i)));
                    rig.app.settings.holiday_look_off = i % 2 == 0;
                    rig.app.save_settings();
                }
                // The other copy's settings are taken in the frames of the
                // copy (in the program every 3 s, here every time).
                rig.app.last_shared_check = Instant::now() - Duration::from_secs(4);
                let name = format!("{who}{}", (i as usize - 1) % FILES);
                let seen = rig.copy(l, r, &name, &d.join("to"), plan, || ()).expect("the copy");
                assert!(seen.most <= 1, "one query of the space at a time: {seen:?}");
            }
            assert!(rig.app.last_error.is_none(), "{:?}", rig.app.last_error);
            return;
        }
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("to")).unwrap();
        for who in ["a", "b"] {
            std::fs::create_dir(d.path().join(who)).unwrap();
            for i in 0..FILES {
                std::fs::write(d.path().join(who).join(format!("{who}{i}")), file(who, i)).unwrap();
            }
        }
        std::fs::create_dir(d.path().join("config")).unwrap();
        std::fs::write(d.path().join("config").join(SETTINGS_FILE), "editor_command = \"true\"\n").unwrap();
        let exe = std::env::current_exe().unwrap();
        let start = |who: &str| {
            std::process::Command::new(&exe)
                .args(["--exact", NAME, "--test-threads=1"])
                .env("ROLIDSCP_TEST_RIG_COPY", who)
                .env("ROLIDSCP_TEST_RIG_DIR", d.path())
                .env("ROLIDSCP_CONFIG_DIR", d.path().join("config"))
                .env("ROLIDSCP_STATE_DIR", d.path().join(format!("state-{who}")))
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let (mut a, mut b) = (start("a"), start("b"));
        let (a, b) = (a.wait().unwrap(), b.wait().unwrap());
        assert!(a.success() && b.success(), "{a} {b}");
        let mut names: Vec<String> = std::fs::read_dir(d.path().join("to")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        let mut want: Vec<String> = ["a", "b"].iter().flat_map(|w| (0..SETS as usize).map(move |i| format!("{w}{i}"))).collect();
        want.sort();
        assert_eq!(names, want, "every file and nothing else");
        for n in &names {
            assert!(std::fs::read(d.path().join("to").join(n)).unwrap() == file(&n[..1], n[1..].parse().unwrap()), "{n} is damaged");
        }
        assert!(start("check").wait().unwrap().success(), "something one of the copies changed was lost");
    }
}
