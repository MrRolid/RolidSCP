//! Before a transfer: do the files fit on the target (ADR 0027)?
//!
//! A copy, a move that copies (to another disk or server) and a drop into a
//! panel first count the size of the sources (at most [`COUNT_LIMIT`]) and
//! read the available space of the target (at most [`SPACE_LIMIT`]), in the
//! background. When the files do not fit, a warning asks first: **Cancel** is
//! the default and Enter does not start the transfer. When the space is not
//! known, or the count is not finished and what was counted fits, the
//! transfer starts as before. "Try again", remote edits and copies out of an
//! archive are not checked.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui::{self, RichText};
use rolid_core::copy::Totals;
use rolid_core::vfs::Space;
use rolid_core::Vfs;
use rolid_i18n::tr;

use super::{App, CopySpec, Dialog, Msg, PaneRef};
use crate::dialog;
use crate::look::Role;
use crate::pane::human_size;

/// Counting the sources stops here; what was counted counts.
pub const COUNT_LIMIT: Duration = Duration::from_secs(3);
/// No answer about the space of the target: start without the check.
pub const SPACE_LIMIT: Duration = Duration::from_secs(5);

/// A transfer waiting for the check, or for the user after the warning.
pub struct Pending {
    pub spec: Box<CopySpec>,
    /// The panel whose marks go when the transfer really starts.
    pub clear_marks: Option<PaneRef>,
}

/// The result of a check.
pub struct Checked {
    pub pending: Pending,
    /// Bytes of the sources (at least this many when the count was not finished).
    pub need: u64,
    pub complete: bool,
    pub space: Option<Space>,
    /// The transfer's title (also in the list of checks under way).
    pub title: String,
}

/// The warning: the files do not fit.
pub struct Short {
    pub checked: Checked,
}

impl App {
    /// Start a transfer the user asked for, after checking the space.
    pub(super) fn start_checked(&mut self, spec: CopySpec, clear_marks: Option<PaneRef>) {
        let title = spec.title.clone();
        self.space_checks.push(title.clone());
        let (sfs, dfs, dpath) = (spec.sfs.clone(), spec.dfs.clone(), spec.dpath.clone());
        let items: Vec<(String, String)> = spec.items.iter().map(|t| (t.dir.clone(), t.name.clone())).collect();
        let pending = Pending { spec: Box::new(spec), clear_marks };
        self.spawn(async move {
            // The size of the sources: what was counted in time counts.
            let counted = Arc::new(Mutex::new(Totals::default()));
            let stop = AtomicBool::new(false);
            let upd = {
                let counted = counted.clone();
                move |t: Totals| *counted.lock().unwrap() = t
            };
            let totals = match tokio::time::timeout(COUNT_LIMIT, rolid_core::copy::measure(sfs.as_ref(), &items, &stop, &upd)).await {
                Ok(t) => t,
                Err(_) => Totals { done: false, ..*counted.lock().unwrap() },
            };
            let space = match tokio::time::timeout(SPACE_LIMIT, target_space(dfs.as_ref(), &dpath)).await {
                Ok(s) => s,
                Err(_) => {
                    tracing::info!("free space of the target not known within {} s: the transfer starts unchecked", SPACE_LIMIT.as_secs());
                    None
                }
            };
            Msg::SpaceChecked(Box::new(Checked { pending, need: totals.bytes, complete: totals.done, space, title }))
        });
    }

    /// Start the transfer now.
    fn start_unchecked(&mut self, p: Pending) {
        if let Some(at) = p.clear_marks {
            if let Some(pane) = self.pane_mut(at) {
                pane.marked.clear();
            }
        }
        self.spawn_copy(*p.spec);
    }

    /// The answer of a check.
    pub(super) fn on_space_checked(&mut self, c: Checked) {
        if let Some(i) = self.space_checks.iter().position(|t| *t == c.title) {
            self.space_checks.remove(i);
        }
        let short = c.space.and_then(|s| s.shortfall(c.need)).is_some();
        if !short {
            return self.start_unchecked(c.pending);
        }
        tracing::info!(need = c.need, complete = c.complete, avail = c.space.map(|s| s.avail), "the files do not fit on the target: asking");
        // A dialog the user opened meanwhile stays; the warning waits for it.
        self.space_short.push(c);
        self.show_space_short();
    }

    /// Show the next waiting warning when no other dialog is open.
    pub(super) fn show_space_short(&mut self) {
        if matches!(self.dialog, Dialog::None) && !self.space_short.is_empty() {
            let checked = self.space_short.remove(0);
            self.dialog = Dialog::SpaceShort(Box::new(Short { checked }));
        }
    }

    /// "Copy anyway" / "Move anyway" in the warning.
    pub(super) fn space_short_anyway(&mut self) {
        if let Dialog::SpaceShort(s) = std::mem::replace(&mut self.dialog, Dialog::None) {
            tracing::info!("the transfer starts although the files do not fit (the user's choice)");
            self.start_unchecked(s.checked.pending);
        }
    }

    /// The warning dialog.
    pub(super) fn space_short_ui(&mut self, ctx: &egui::Context) {
        let Dialog::SpaceShort(s) = &self.dialog else { return };
        let c = &s.checked;
        let moving = c.pending.spec.moving;
        let space = c.space.unwrap_or(Space { avail: 0, free: 0, total: 0 });
        let need = if c.complete {
            human_size(c.need)
        } else {
            tr!("at least {size}", size = human_size(c.need))
        };
        let title = c.title.clone();
        let mut anyway = false;
        let mut cancel = false;
        dialog::window("space-short", tr!("Not enough space")).icon(Role::Info).min_width(460.0).danger(true).show(ctx, |ui| {
            dialog::lead(ui, tr!("The files do not fit on the target disk."));
            ui.label(&title);
            egui::Grid::new("space-short-grid").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                ui.label(tr!("Needed:"));
                ui.label(RichText::new(need).strong());
                ui.end_row();
                ui.label(tr!("Available on the target:"));
                ui.label(RichText::new(human_size(space.avail)).strong());
                ui.end_row();
                if space.reserved() > 0 {
                    ui.label(tr!("Reserved for the system:"));
                    ui.label(human_size(space.reserved()));
                    ui.end_row();
                }
            });
            dialog::help(
                ui,
                tr!("The transfer would stop when the disk is full. Files it overwrites, or part files it resumes, can make it fit: then start it anyway. Space reserved for the system cannot be used."),
            );
            let label = if moving { tr!("Move anyway") } else { tr!("Copy anyway") };
            let role = if moving { Role::Move } else { Role::Copy };
            // Cancel is the default: Enter never starts a transfer that does not fit.
            let b = dialog::buttons(ui, [dialog::cancel().default(true), dialog::btn(role, label)]);
            cancel = b[0];
            anyway = b[1];
        });
        if anyway {
            self.space_short_anyway();
        } else if cancel {
            tracing::info!("the transfer that does not fit was canceled");
            self.dialog = Dialog::None;
            self.show_space_short();
        }
    }
}

/// The available space where `dir` is, or will be: the nearest folder that exists.
async fn target_space(fs: &dyn Vfs, dir: &str) -> Option<Space> {
    let mut at = dir.to_string();
    for _ in 0..64 {
        if fs.stat(&at).await.is_ok() {
            return fs.space(&at).await.ok().flatten();
        }
        at = fs.parent(&at)?;
    }
    None
}
