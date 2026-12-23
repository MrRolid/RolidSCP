//! An unfinished transfer in the target of the Copy or Move dialog (ADR 0037):
//! when a part file there belongs to one of the chosen files, Resume is
//! preselected. With the usual "Overwrite", F5 and Enter threw away hours of
//! work after a crash.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;
use rolid_core::copy::{find_unfinished, Conflict, Unfinished};
use rolid_core::rename;
use rolid_i18n::tr;

use super::{App, Dialog, PaneRef};
use crate::dialog;

/// The dialog does not wait longer for the answer of a slow server.
const LIMIT: Duration = Duration::from_secs(2);

/// Of more items only the first ones are looked at.
const LOOKED_AT: usize = 200;

/// Which dialog and target is looked at.
#[derive(PartialEq, Clone)]
struct Asked {
    from: PaneRef,
    to: PaneRef,
    /// The list of the dialog itself (it can have a million items).
    items: usize,
    dir: String,
    name: Option<String>,
}

/// The search for an unfinished transfer, made again for another target.
pub(super) struct Look {
    asked: Asked,
    answer: Arc<Mutex<Option<Option<Unfinished>>>>,
    stop: Arc<AtomicBool>,
    /// The answer was taken.
    done: bool,
    found: Option<Unfinished>,
    /// What was preselected without it.
    default: Option<Conflict>,
    preselected: bool,
    /// The user has chosen: nothing is preselected any more.
    chosen: bool,
    /// Confirmed before the answer came.
    go: bool,
}

impl Drop for Look {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Resume may replace files of another size: it is preselected where
/// "Overwrite" would be, or where nothing is there to replace. So a production
/// server and the settings "Skip existing" or "Ask" stay as safe as they are.
fn preselects(default: Option<Conflict>, found: &Unfinished) -> bool {
    default == Some(Conflict::Overwrite) || !found.existing
}

impl Look {
    /// The confirm button (or Enter) in this frame: whether the transfer
    /// starts now. Pressed before the answer came it waits for it, and when
    /// Resume gets preselected then, the user sees it first.
    pub(super) fn confirm(look: &mut Option<Look>, pressed: bool) -> bool {
        let Some(l) = look else { return pressed };
        if !l.done {
            l.go |= pressed;
            return false;
        }
        if std::mem::take(&mut l.go) {
            return !l.preselected;
        }
        pressed
    }

    pub(super) fn chosen(look: &mut Option<Look>) {
        if let Some(l) = look {
            (l.chosen, l.go) = (true, false);
        }
    }

    /// The note above the choice.
    pub(super) fn note(look: &Option<Look>, ui: &mut egui::Ui, conflict: Option<Conflict>) {
        let Some(u) = look.as_ref().and_then(|l| l.found.as_ref()) else { return };
        let name = u.path.rsplit('/').next().unwrap_or(&u.path);
        let text = if conflict == Some(Conflict::Resume) {
            tr!("“{name}” was not finished last time: it goes on where it stopped. Files that are in the target with the same size already are not copied again.", name = name)
        } else {
            tr!("“{name}” was not finished last time. With “Resume an interrupted transfer” it would go on where it stopped.", name = name)
        };
        dialog::warn(ui, text, false);
    }
}

impl App {
    /// In every frame before the dialog is drawn.
    pub(super) fn resume_frame(&mut self) {
        let dst_path = |to: &PaneRef| self.pane(*to).map(|p| p.path.clone()).unwrap_or_default();
        let asked = match &self.dialog {
            Dialog::Copy { from, to, dest, items, .. } => {
                Some(Asked { from: *from, to: *to, items: items.as_ptr() as usize, dir: dest.trim().to_string(), name: None })
            }
            Dialog::Move(f) => {
                let single = (f.items.len() == 1).then(|| f.items[0].name.as_str());
                let target = rename::split_target(&dst_path(&f.to), &f.target, single).ok();
                target.map(|(dir, name)| Asked { from: f.from, to: f.to, items: f.items.as_ptr() as usize, dir, name })
            }
            _ => None,
        };
        let Some(asked) = asked else {
            self.resume_look = None;
            return;
        };
        if self.resume_look.as_ref().is_none_or(|l| l.asked != asked) {
            self.look_for_unfinished(asked);
        }
        let conflict = match &mut self.dialog {
            Dialog::Copy { conflict, .. } => conflict,
            Dialog::Move(f) => &mut f.conflict,
            _ => return,
        };
        let Some(l) = &mut self.resume_look else { return };
        if l.done {
            return;
        }
        let Some(answer) = l.answer.lock().unwrap().take() else { return };
        l.done = true;
        l.preselected = !l.chosen && answer.as_ref().is_some_and(|u| preselects(l.default, u));
        l.found = answer;
        if l.preselected {
            *conflict = Some(Conflict::Resume);
        }
    }

    fn look_for_unfinished(&mut self, asked: Asked) {
        let (conflict, items) = match &mut self.dialog {
            Dialog::Copy { conflict, items, .. } => (conflict, &*items),
            Dialog::Move(f) => (&mut f.conflict, &f.items),
            _ => return,
        };
        // Another target of the same dialog: what was preselected for the old one goes.
        let (default, chosen) = match &self.resume_look {
            Some(l) if l.asked.items == asked.items => (l.default, l.chosen),
            _ => (*conflict, false),
        };
        if !chosen {
            *conflict = default;
        }
        // What is not looked at may be in the target too.
        let more = items.len() > LOOKED_AT;
        let items: Vec<(String, String)> = items.iter().take(LOOKED_AT).map(|t| (t.dir.clone(), t.name.clone())).collect();
        let (answer, stop) = (Arc::new(Mutex::new(None)), Arc::new(AtomicBool::new(false)));
        let all = if let (Some(src), Some(dst)) = (self.pane(asked.from), self.pane(asked.to)) {
            // What comes out of an archive has no part files to go on with.
            (src.archive.is_none() && !src.fs.read_only()).then(|| (src.fs.clone(), dst.fs.clone()))
        } else {
            None
        };
        match all {
            Some((src, dst)) => {
                let (dir, name, stop, answer, ctx) = (asked.dir.clone(), asked.name.clone(), stop.clone(), answer.clone(), self.ctx.clone());
                self.rt.spawn(async move {
                    let find = find_unfinished(src.as_ref(), dst.as_ref(), &items, &dir, name.as_deref(), &stop);
                    let found = tokio::time::timeout(LIMIT, find).await.unwrap_or(None);
                    *answer.lock().unwrap() = Some(found.map(|u| Unfinished { existing: u.existing || more, ..u }));
                    ctx.request_repaint();
                });
            }
            None => *answer.lock().unwrap() = Some(None),
        }
        self.resume_look = Some(Look { asked, answer, stop, done: false, found: None, default, preselected: false, chosen, go: false });
    }
}

#[cfg(test)]
impl Look {
    /// Draws frames until the answer for the open dialog was taken.
    pub(super) fn answered(e: &mut super::scheme_tests::Env) {
        let end = std::time::Instant::now() + Duration::from_secs(20);
        loop {
            e.run(Vec::new());
            if e.app.resume_look.as_ref().is_some_and(|l| l.done) {
                break;
            }
            assert!(std::time::Instant::now() < end, "no answer");
            std::thread::sleep(Duration::from_millis(2));
        }
        e.run(Vec::new());
    }

    /// As if the part file of `path` was found.
    pub(super) fn find(look: &mut Option<Look>, path: &str) {
        look.as_mut().unwrap().found = Some(Unfinished { path: path.into(), existing: false });
    }
}

#[cfg(test)]
mod tests {
    use rolid_config::ColorScheme;
    use rolid_core::copy::CopyJob;
    use rolid_local::LocalFs;

    use super::super::scheme_tests::{env, texts, Env};
    use super::*;
    use crate::pane::PaneCmd;

    /// `film.mkv` in the left panel, half of it in the right one as `.filepart`.
    fn unfinished(production: bool) -> Env {
        let mut e = env(ColorScheme::Light);
        let [l, r] = e.refs;
        let (from, to) = (e.dirs[0].path().to_path_buf(), e.dirs[1].path().to_path_buf());
        std::fs::write(from.join("film.mkv"), vec![5u8; 3_000_000]).unwrap();
        let (cancel, dir) = (Arc::new(AtomicBool::new(false)), to.to_string_lossy().into_owned());
        let stop = cancel.clone();
        let items = [(from.to_string_lossy().into_owned(), "film.mkv".to_string())];
        let r2 = e.app.rt.block_on(async {
            let cb = move |p: &rolid_core::copy::Progress| {
                if p.bytes_done > 1_000_000 {
                    stop.store(true, Ordering::Relaxed);
                }
            };
            CopyJob::new(&LocalFs, &LocalFs, cancel, &cb).copy_items_retrying(&items, &dir, 0, |_| async { false }).await
        });
        assert!(r2.is_err() && to.join("film.mkv.filepart").exists());
        if !production {
            e.app.pane_mut(r).unwrap().remote = None;
        }
        e.app.active_side = 0;
        for at in [l, r] {
            e.app.refresh(at);
        }
        e.wait(|a| a.all_panes().all(|(_, p)| !p.loading));
        if let Some(p) = e.app.pane_mut(l) {
            p.marked.clear();
            p.select_name("film.mkv");
        }
        e
    }

    fn conflict(a: &App) -> Option<Conflict> {
        match &a.dialog {
            Dialog::Copy { conflict, .. } => *conflict,
            Dialog::Move(f) => f.conflict,
            _ => panic!("no dialog"),
        }
    }

    fn open(e: &mut Env, c: PaneCmd) {
        e.app.pane_command(e.refs[0], c);
        e.run(Vec::new());
    }


    fn note(e: &mut Env) -> Option<String> {
        let shapes = e.run(Vec::new());
        texts(&shapes).into_iter().map(|t| t.0).find(|t| t.contains("was not finished last time"))
    }

    #[test]
    fn an_unfinished_transfer_preselects_resume_and_says_why() {
        for (cmd, production) in [(PaneCmd::Copy, false), (PaneCmd::Move, false), (PaneCmd::Copy, true), (PaneCmd::Move, true)] {
            let mut e = unfinished(production);
            open(&mut e, cmd);
            Look::answered(&mut e);
            assert_eq!(conflict(&e.app), Some(Conflict::Resume), "production {production}");
            assert!(note(&mut e).is_some_and(|t| t.contains("film.mkv") && t.contains("goes on where it stopped")));
        }
    }

    #[test]
    fn without_a_part_file_of_the_same_file_nothing_changes() {
        // Another content since.
        let mut e = unfinished(false);
        std::fs::write(e.dirs[0].path().join("film.mkv"), vec![6u8; 3_000_000]).unwrap();
        open(&mut e, PaneCmd::Copy);
        Look::answered(&mut e);
        assert_eq!((conflict(&e.app), note(&mut e)), (Some(Conflict::Overwrite), None));
        // Another file.
        let mut e = unfinished(false);
        e.app.pane_mut(e.refs[0]).unwrap().select_name("notes.txt");
        open(&mut e, PaneCmd::Move);
        Look::answered(&mut e);
        assert_eq!((conflict(&e.app), note(&mut e)), (Some(Conflict::Overwrite), None));
    }

    /// Resume could replace an existing file of another size: on a production
    /// server and with "Skip existing" it is only offered then.
    #[test]
    fn it_is_not_preselected_where_it_could_replace_more_than_the_default() {
        for production in [true, false] {
            let mut e = unfinished(production);
            std::fs::write(e.dirs[1].path().join("film.mkv"), "another film").unwrap();
            open(&mut e, PaneCmd::Copy);
            Look::answered(&mut e);
            let want = if production { Conflict::Skip } else { Conflict::Resume };
            assert_eq!(conflict(&e.app), Some(want));
            assert!(note(&mut e).is_some_and(|t| t.contains("With “Resume") == production));
        }
    }

    /// Items that were not looked at may be in the target: Resume could replace them.
    #[test]
    fn more_items_than_are_looked_at_count_as_existing() {
        for (more, want) in [(LOOKED_AT - 1, Conflict::Resume), (LOOKED_AT, Conflict::Skip)] {
            let mut e = unfinished(true);
            e.app.pane_command(e.refs[0], PaneCmd::Copy);
            let Dialog::Copy { items, .. } = &mut e.app.dialog else { panic!() };
            for i in 0..more {
                let mut t = items[0].clone();
                t.name = format!("missing-{i}");
                items.push(t);
            }
            Look::answered(&mut e);
            assert_eq!(conflict(&e.app), Some(want), "{more} more items");
            assert!(note(&mut e).is_some());
        }
    }

    #[test]
    fn a_choice_of_the_user_stays() {
        let mut e = unfinished(false);
        open(&mut e, PaneCmd::Copy);
        // Chosen before the answer came (if it is there already, it comes again).
        let Dialog::Copy { conflict: c, .. } = &mut e.app.dialog else { panic!() };
        *c = Some(Conflict::Newer);
        let l = e.app.resume_look.as_mut().unwrap();
        if std::mem::take(&mut l.done) {
            *l.answer.lock().unwrap() = Some(l.found.take());
        }
        Look::chosen(&mut e.app.resume_look);
        Look::answered(&mut e);
        assert_eq!(conflict(&e.app), Some(Conflict::Newer));
    }

    /// F5 and Enter at once: the transfer waits for the answer, and with an
    /// unfinished one the dialog stays with Resume; the next Enter starts.
    #[test]
    fn enter_before_the_answer_does_not_start_over() {
        let look = |found: bool| {
            let u = Unfinished { path: "/to/film.mkv".into(), existing: false };
            let asked = Asked { from: PaneRef { tab: 1, side: 0 }, to: PaneRef { tab: 2, side: 1 }, items: 1, dir: "/to".into(), name: None };
            Some(Look { asked, answer: Arc::default(), stop: Arc::default(), done: false, found: found.then_some(u), default: Some(Conflict::Overwrite), preselected: found, chosen: false, go: false })
        };
        for found in [true, false] {
            let mut l = look(found);
            assert!(!Look::confirm(&mut l, true), "the answer is not there yet");
            assert!(!Look::confirm(&mut l, false));
            l.as_mut().unwrap().done = true;
            assert_eq!(Look::confirm(&mut l, false), !found);
            assert!(!Look::confirm(&mut l, false), "only once");
            assert!(Look::confirm(&mut l, true));
        }
        assert!(Look::confirm(&mut None, true) && !Look::confirm(&mut None, false));
    }

    #[test]
    fn another_target_is_looked_at_again() {
        let mut e = unfinished(false);
        open(&mut e, PaneCmd::Move);
        Look::answered(&mut e);
        assert_eq!(conflict(&e.app), Some(Conflict::Resume));
        let elsewhere = tempfile::tempdir().unwrap();
        let Dialog::Move(f) = &mut e.app.dialog else { panic!() };
        let before = std::mem::replace(&mut f.target, elsewhere.path().join("film.mkv").to_string_lossy().into_owned());
        e.run(Vec::new());
        Look::answered(&mut e);
        assert_eq!(conflict(&e.app), Some(Conflict::Overwrite));
        let Dialog::Move(f) = &mut e.app.dialog else { panic!() };
        f.target = before;
        e.run(Vec::new());
        Look::answered(&mut e);
        assert_eq!(conflict(&e.app), Some(Conflict::Resume));
    }
}
