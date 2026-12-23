//! What a move does after its copy, told in the transfer queue (ADR 0037): a
//! full bar with "0 B/s" looked as if the program hung.

use rolid_core::copy::{MoveCleanup, Phase, Progress};
use rolid_i18n::{tr, trn};

use crate::pane::human_size;

/// A phase after the copying: its name, the text of its own bar, how far it is.
pub(super) struct Phased {
    pub(super) name: String,
    pub(super) text: String,
    pub(super) frac: f32,
}

impl Phased {
    pub(super) fn of(p: &Progress, speed: Option<f64>, eta: Option<&rolid_i18n::rolid_text::Text>) -> Option<Phased> {
        let frac = if p.phase_total > 0 { (p.phase_done as f64 / p.phase_total as f64).min(1.0) as f32 } else { 0.0 };
        let (name, text) = match p.phase {
            Phase::Copying => return None,
            Phase::Writing => (tr!("Writing the copy to the disk"), tr!("waiting until the disk has written everything…")),
            Phase::Verifying => {
                let rate = match speed {
                    Some(s) => tr!("{size}/s", size = human_size(s as u64)),
                    None => tr!("speed: measuring"),
                };
                let mut t = tr!("{done} of {total}", done = human_size(p.phase_done), total = human_size(p.phase_total));
                t += &format!(" · {rate}");
                if let Some(e) = eta {
                    t += &format!(" · {}", rolid_i18n::t(e));
                }
                (tr!("Verifying before the original is deleted"), t)
            }
            Phase::Deleting => (tr!("Deleting the original"), trn!("{done} of {n} item", "{done} of {n} items", p.phase_total, done = p.phase_done)),
        };
        Some(Phased { name, text, frac })
    }
}

/// Why a moved file is in both places for a while.
pub(super) fn explanation() -> String {
    tr!(
        "The file is in both places for a while. The original is deleted only after the copy is written to the disk, read back from there and found to be the same. The remaining time counts with this check. Cancel before the deleting starts keeps every original."
    )
}

/// The move ended before all originals were deleted: what is where now.
pub(super) fn stopped(c: &MoveCleanup) -> Option<String> {
    if let Some(e) = &c.not_written {
        return Some(tr!(
            "⚠ The copy could not be written to the target disk ({error}). No original was deleted. Do not rely on the copy: check the disk, then move again with “Overwrite”.",
            error = rolid_i18n::t(e)
        ));
    }
    let mut m = match c.canceled? {
        Phase::Deleting => trn!(
            "The move was canceled while the originals were being deleted: {n} original was already deleted, its verified copy is in the target.",
            "The move was canceled while the originals were being deleted: {n} originals were already deleted, their verified copies are in the target.",
            c.deleted
        ),
        _ => tr!("The move was canceled before the originals were deleted: all of them are where they were."),
    };
    if c.both > 0 {
        m += " ";
        m += &trn!(
            "{n} finished copy stayed in the target too, so the file is in both places.",
            "{n} finished copies stayed in the target too, so the files are in both places.",
            c.both
        );
        m += " ";
        m += &tr!("To finish the move, move the same items again and choose “Resume an interrupted transfer”: nothing is copied again, the copies are only verified. If you do not want the move, delete the copies in the target.");
    }
    Some(m)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use eframe::egui;
    use rolid_config::ColorScheme;
    use rolid_core::copy::Totals;

    use super::super::scheme_tests::{audit_in, env, texts, Env};
    use super::super::Job;
    use super::*;

    const GB: u64 = 1 << 30;

    /// The window with a move of 8 GB in the phase of `p`.
    fn moving(choice: ColorScheme, p: Progress) -> Env {
        let mut e = env(choice);
        let totals = Totals { files: 1, bytes: 8 * GB, done: true };
        e.app.jobs = vec![Job {
            id: 1,
            title: "Moving film.mkv → Disk".into(),
            progress: Arc::new(Mutex::new(p)),
            total_bytes: 0,
            cancel: Arc::default(),
            note: Arc::default(),
            count: None,
            totals: Arc::new(Mutex::new(totals)),
        }];
        e
    }

    fn in_phase(phase: Phase, done: u64, total: u64) -> Progress {
        let ago = |s| Some(Instant::now() - Duration::from_secs(s));
        Progress {
            files_done: 1,
            bytes_done: 8 * GB,
            started: ago(100),
            phase,
            phase_done: done,
            phase_total: total,
            phase_started: ago(20),
            verifies: true,
            ..Default::default()
        }
    }

    #[test]
    fn each_phase_has_its_name_and_its_own_progress_in_every_scheme() {
        for choice in [ColorScheme::Light, ColorScheme::Dark, ColorScheme::Far] {
            for (phase, done, total, want) in [
                (Phase::Writing, 0, 0, ["Writing the copy to the disk", "waiting until the disk"]),
                (Phase::Verifying, 2 * GB, 8 * GB, ["Verifying before the original is deleted", "2.0 GB of 8.0 GB"]),
                (Phase::Deleting, 0, 1, ["Deleting the original", "0 of 1 item"]),
            ] {
                let mut e = moving(choice, in_phase(phase, done, total));
                e.run(Vec::new());
                let shapes = e.run(Vec::new());
                let all: Vec<String> = texts(&shapes).into_iter().map(|t| t.0).collect();
                for w in want {
                    assert!(all.iter().any(|t| t.starts_with(w)), "{choice:?} {phase:?}: no {w:?} in {all:#?}");
                }
                assert!(!all.iter().any(|t| t.starts_with("8.0 GB of 8.0 GB")), "{phase:?}: the finished copy is still shown as the progress");
                let fill = e.ctx.global_style().visuals.panel_fill;
                let bad: Vec<String> = audit_in(&shapes, fill, e.ctx.content_rect()).iter().map(|f| f.to_string()).collect();
                assert!(bad.is_empty(), "{choice:?} {phase:?}: {bad:#?}");
            }
        }
    }

    #[test]
    fn the_name_of_the_phase_explains_why_the_file_is_twice() {
        let mut e = moving(ColorScheme::Light, in_phase(Phase::Verifying, GB, 8 * GB));
        e.ctx.all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
        e.run(Vec::new());
        let at = texts(&e.run(Vec::new())).into_iter().find(|t| t.0.starts_with("Verifying before")).unwrap().1.center();
        e.run(vec![egui::Event::PointerMoved(at)]);
        let mut seen = Vec::new();
        for _ in 0..5 {
            seen = texts(&e.run(Vec::new()));
        }
        assert!(seen.iter().any(|t| t.0.starts_with("The file is in both places for a while")), "{seen:#?}");
    }

    #[test]
    fn a_canceled_move_says_what_is_where() {
        assert_eq!(super::super::move_report(&MoveCleanup { deleted: 3, verified: 3, ..Default::default() }), None);
        let c = MoveCleanup { canceled: Some(Phase::Verifying), both: 2, ..Default::default() };
        let m = super::super::move_report(&c).unwrap();
        assert!(m.contains("all of them are where they were") && m.contains("2 finished copies stayed in the target"), "{m}");
        let c = MoveCleanup { canceled: Some(Phase::Deleting), deleted: 1, both: 2, ..Default::default() };
        let m = super::super::move_report(&c).unwrap();
        assert!(m.contains("1 original was already deleted") && m.contains("2 finished copies"), "{m}");
        let c = MoveCleanup { not_written: Some(rolid_core::VfsError::raw("input/output error").text()), both: 1, ..Default::default() };
        let m = super::super::move_report(&c).unwrap();
        assert!(m.contains("No original was deleted") && m.contains("input/output error"), "{m}");
    }

    /// Up to 0.9.4 a long message ran out of the window, and its ✖ with it.
    #[test]
    fn a_long_message_and_its_close_button_stay_in_the_window() {
        let mut e = env(ColorScheme::Light);
        let c = MoveCleanup { canceled: Some(Phase::Verifying), both: 1, ..Default::default() };
        e.app.last_error = super::super::move_report(&c);
        e.run(Vec::new());
        let all = texts(&e.run(Vec::new()));
        let window = e.ctx.content_rect();
        let (text, at) = all.iter().find(|t| t.0.contains("The move was canceled")).expect("the message");
        assert!(text.contains("delete the copies in the target") && window.contains_rect(*at), "{at:?} in {window:?}");
        let close = all.iter().rfind(|t| t.0 == "✖").expect("✖").1;
        assert!(window.contains_rect(close) && close.intersects(at.expand2(egui::vec2(60.0, 0.0))), "{close:?} beside {at:?}");
    }
}
