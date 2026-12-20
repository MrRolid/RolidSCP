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

use std::time::Duration;

use eframe::egui;
use rolid_core::vfs::Space;

use super::{App, CopySpec, PaneRef};

/// Counting the sources stops here; what was counted counts.
#[allow(dead_code)] // tests first (ADR 0027)
pub const COUNT_LIMIT: Duration = Duration::from_secs(3);
/// No answer about the space of the target: start without the check.
#[allow(dead_code)] // tests first (ADR 0027)
pub const SPACE_LIMIT: Duration = Duration::from_secs(5);

/// A transfer waiting for the check, or for the user after the warning.
pub struct Pending {
    pub spec: Box<CopySpec>,
    /// The panel whose marks go when the transfer really starts.
    pub clear_marks: Option<PaneRef>,
}

/// The result of a check.
#[allow(dead_code)] // tests first (ADR 0027)
pub struct Checked {
    pub pending: Pending,
    /// Bytes of the sources (at least this many when the count was not finished).
    pub need: u64,
    pub complete: bool,
    pub space: Option<Space>,
}

/// The warning: the files do not fit.
#[allow(dead_code)] // tests first (ADR 0027)
pub struct Short {
    pub checked: Checked,
}

impl App {
    /// Start a transfer the user asked for, after checking the space.
    pub(super) fn start_checked(&mut self, spec: CopySpec, clear_marks: Option<PaneRef>) {
        self.start_unchecked(Pending { spec: Box::new(spec), clear_marks });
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
    #[allow(dead_code)] // tests first (ADR 0027)
    pub(super) fn on_space_checked(&mut self, c: Checked) {
        self.start_unchecked(c.pending);
    }

    /// The warning dialog.
    pub(super) fn space_short_ui(&mut self, ctx: &egui::Context) {
        let _ = ctx;
    }

    /// "Copy anyway" / "Move anyway" in the warning.
    #[allow(dead_code)] // tests first (ADR 0027)
    pub(super) fn space_short_anyway(&mut self) {}
}

