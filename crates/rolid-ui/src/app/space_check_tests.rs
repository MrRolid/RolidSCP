//! ADR 0027: a copy or a move to another disk that does not fit asks first;
//! Cancel is the default and Enter does not start it, the marks stay; a
//! transfer that fits starts at once; a move on one disk is a rename and is
//! not checked; a dialog opened meanwhile is not replaced.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use rolid_core::copy::Conflict;
use rolid_local::LocalFs;

use super::space_tests::{TestDisk, TestFs};
use super::{App, Dialog, PaneRef};
use crate::pane::{Pane, Target};

struct Env {
    app: App,
    ctx: egui::Context,
    src: tempfile::TempDir,
    dst: tempfile::TempDir,
    /// Left: the target on the test disk; right: the sources on this computer.
    refs: [PaneRef; 2],
    _rt: tokio::runtime::Runtime,
}

/// The target disk has `avail` bytes; the source is one file of 1000 bytes.
fn env(avail: u64, remote: bool) -> Env {
    let rt = crate::runtime();
    let ctx = egui::Context::default();
    let mut app = App::blank(&ctx, rt.handle().clone());
    let (src, dst) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::write(src.path().join("big.bin"), vec![7u8; 1000]).unwrap();
    let disk = Arc::new(TestDisk { avail: Mutex::new(avail), remote, ..Default::default() });
    let d = dst.path().to_string_lossy().into_owned();
    let mut left = Pane::new(Arc::new(TestFs(disk)), d.clone());
    left.set_listing(d, vec![], None);
    let s = src.path().to_string_lossy().into_owned();
    let mut right = Pane::new(Arc::new(LocalFs), s.clone());
    right.set_listing(s, vec![], None);
    let refs = [app.push_tab(0, left, None, None), app.push_tab(1, right, None, None)];
    app.active_side = 1;
    let mut e = Env { app, ctx, src, dst, refs, _rt: rt };
    assert!(e.wait(|a| a.all_panes().all(|(_, p)| !p.loading)), "listed");
    e.app.pane_mut(refs[1]).unwrap().mark_name("big.bin");
    e
}

impl Env {
    fn wait(&mut self, ok: impl Fn(&App) -> bool) -> bool {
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

    fn item(&self) -> Target {
        Target { dir: self.src.path().to_string_lossy().into_owned(), name: "big.bin".into(), label: "big.bin".into(), size: 1000 }
    }

    fn dest(&self) -> String {
        self.dst.path().to_string_lossy().into_owned()
    }

    fn frame(&mut self, key: Option<egui::Key>) {
        let events = key
            .map(|key| vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }])
            .unwrap_or_default();
        let app = &mut self.app;
        let mut o = self.ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| app.dialogs(ui.ctx()));
        o.textures_delta.clear();
    }

    fn short(&self) -> bool {
        matches!(self.app.dialog, Dialog::SpaceShort(_))
    }

    fn marked(&self) -> bool {
        self.app.pane(self.refs[1]).is_some_and(|p| p.is_marked_name("big.bin"))
    }

    fn copied(&self) -> bool {
        self.dst.path().join("big.bin").exists()
    }
}

#[test]
fn a_copy_that_does_not_fit_asks_first_and_enter_cancels_it() {
    let mut e = env(500, false);
    let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
    e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
    assert!(e.wait(|a| matches!(a.dialog, Dialog::SpaceShort(_))), "the warning");
    assert!(e.app.jobs.is_empty(), "nothing started before the answer");
    assert!(e.marked(), "the marks stay while the warning is open");
    e.frame(None);
    for _ in 0..3 {
        e.frame(Some(egui::Key::Enter));
    }
    assert!(!e.short(), "Enter presses Cancel, the default");
    e.app.handle_msgs();
    std::thread::sleep(Duration::from_millis(300));
    e.app.handle_msgs();
    assert!(e.app.jobs.is_empty() && !e.copied(), "Enter did not copy");
    assert!(e.marked(), "Cancel keeps the marks");
}

#[test]
fn escape_cancels_the_warning_too() {
    let mut e = env(500, false);
    let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
    e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
    assert!(e.wait(|a| matches!(a.dialog, Dialog::SpaceShort(_))), "the warning");
    e.frame(Some(egui::Key::Escape));
    assert!(!e.short());
    std::thread::sleep(Duration::from_millis(300));
    e.app.handle_msgs();
    assert!(!e.copied());
}

#[test]
fn copy_anyway_starts_the_transfer() {
    let mut e = env(500, false);
    let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
    e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
    assert!(e.wait(|a| matches!(a.dialog, Dialog::SpaceShort(_))), "the warning");
    e.app.space_short_anyway();
    let end = Instant::now() + Duration::from_secs(5);
    while !e.copied() && Instant::now() < end {
        e.app.handle_msgs();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(e.copied(), "copied after Copy anyway");
    assert!(!e.marked(), "the marks go when the transfer starts");
}

#[test]
fn a_copy_that_fits_starts_without_a_question() {
    let mut e = env(1 << 30, false);
    let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
    e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
    let end = Instant::now() + Duration::from_secs(5);
    while !e.copied() && Instant::now() < end {
        e.app.handle_msgs();
        assert!(!e.short(), "no warning");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(e.copied());
}

#[test]
fn a_move_to_another_disk_is_checked_a_move_on_one_disk_is_not() {
    // Another disk (a server): the warning, with "Move anyway".
    let mut e = env(500, true);
    let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
    e.app.start_move(from, to, vec![item], dest, None, Conflict::Skip, false);
    assert!(e.wait(|a| matches!(a.dialog, Dialog::SpaceShort(_))), "the warning for a move to another disk");
    assert!(e.src.path().join("big.bin").exists() && e.marked());
    // One disk: a rename, no check, even with no space left.
    let mut e = env(0, false);
    let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
    e.app.start_move(from, to, vec![item], dest, None, Conflict::Skip, false);
    let end = Instant::now() + Duration::from_secs(5);
    while !e.copied() && Instant::now() < end {
        e.app.handle_msgs();
        assert!(!e.short(), "a rename is not checked");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(e.copied() && !e.src.path().join("big.bin").exists(), "moved by a rename");
}

#[test]
fn a_dialog_opened_meanwhile_is_not_replaced() {
    let mut e = env(500, false);
    let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
    e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
    e.app.dialog = Dialog::Mkdir { at: to, name: String::new(), focus: false, production: false };
    std::thread::sleep(Duration::from_millis(500));
    e.app.handle_msgs();
    assert!(matches!(e.app.dialog, Dialog::Mkdir { .. }), "the dialog the user opened stays");
    e.app.dialog = Dialog::None;
    e.frame(None);
    assert!(e.short(), "the warning comes when the other dialog is closed");
    assert!(e.app.jobs.is_empty() && !e.copied());
}

#[test]
fn a_target_folder_that_does_not_exist_yet_is_checked_on_its_disk() {
    let mut e = env(500, false);
    let (from, to, item) = (e.refs[1], e.refs[0], e.item());
    let dest = e.dst.path().join("new").join("deeper").to_string_lossy().into_owned();
    e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
    assert!(e.wait(|a| matches!(a.dialog, Dialog::SpaceShort(_))), "the warning");
    let Dialog::SpaceShort(s) = &e.app.dialog else { unreachable!() };
    assert_eq!(s.checked.need, 1000);
    assert!(s.checked.complete);
    assert_eq!(s.checked.space.map(|s| s.avail), Some(500));
}

#[test]
fn while_checking_the_window_says_so() {
    let mut e = env(500, false);
    let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
    e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
    assert_eq!(e.app.space_checks.len(), 1, "shown as checking at once");
    assert!(e.wait(|a| a.space_checks.is_empty()), "until the answer");
}

/// A line that stalls: the size of the source is not known within the limit,
/// so the copy starts without the question (ADR 0027).
#[test]
fn a_source_that_cannot_be_counted_in_time_is_copied_without_the_question() {
    for (ms, asks) in [(0, true), (3500, false)] {
        let mut e = env(500, false);
        let disk = Arc::new(TestDisk { stat_ms: ms.into(), ..Default::default() });
        e.app.pane_mut(e.refs[1]).unwrap().fs = Arc::new(TestFs(disk));
        let (from, to, item, dest) = (e.refs[1], e.refs[0], e.item(), e.dest());
        let t = Instant::now();
        e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
        assert!(e.wait(|a| a.space_checks.is_empty()));
        assert_eq!(e.short(), asks, "{ms} ms for each question");
        assert_eq!(t.elapsed() >= super::space_check::COUNT_LIMIT, !asks);
    }
}
