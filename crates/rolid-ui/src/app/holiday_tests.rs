//! ADR 0029: the holiday look. The window icon, the pill at the bottom and
//! the About dialog show the star of Bethlehem from 20 December to 6 January
//! (the date is set here, never read from the clock), the switch turns it
//! off at once, and the icon changes over midnight without a restart.

use std::time::{Duration, Instant};

use chrono::NaiveDate;
use eframe::egui::{self, epaint, Pos2, Rect, Shape};
use rolid_config::ColorScheme;

use super::scheme_tests::{env, flatten, texts, Env};
use super::{menu, Dialog};
use crate::app_icon;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

/// One frame as the program draws it (the holiday check first).
fn frame(e: &mut Env) -> egui::FullOutput {
    let app = &mut e.app;
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1400.0, 900.0))),
        ..Default::default()
    };
    let mut o = e.ctx.run_ui(input, |ui| {
        app.holiday_frame(ui.ctx());
        app.draw_window(ui);
    });
    o.textures_delta.clear();
    o
}

/// The window icons sent in one frame (`Some(true)` = with the star).
fn icons(o: &egui::FullOutput) -> Vec<Option<bool>> {
    let star = app_icon::rgba(app_icon::WINDOW_ICON_PX, true);
    let plain = app_icon::rgba(app_icon::WINDOW_ICON_PX, false);
    o.viewport_output
        .get(&egui::ViewportId::ROOT)
        .map(|v| {
            v.commands
                .iter()
                .filter_map(|c| match c {
                    egui::ViewportCommand::Icon(Some(i)) => {
                        assert_eq!((i.width, i.height), (app_icon::WINDOW_ICON_PX, app_icon::WINDOW_ICON_PX));
                        Some(if i.rgba == star { Some(true) } else if i.rgba == plain { Some(false) } else { None })
                    }
                    egui::ViewportCommand::Icon(None) => Some(None),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn at(day: NaiveDate, on: bool) -> Env {
    let mut e = env(ColorScheme::Light);
    e.app.holiday.today = Some(day);
    e.app.settings.holiday_look_off = !on;
    e
}

/// The owner's boundaries on the window icon (title bar, task bar, Alt+Tab):
/// 19. 12. no, 20. 12. yes, 6. 1. yes, 7. 1. no; off = never.
#[test]
fn the_window_icon_has_the_star_in_the_season() {
    for (day, on, star) in [
        (date(2026, 12, 19), true, false),
        (date(2026, 12, 20), true, true),
        (date(2027, 1, 6), true, true),
        (date(2027, 1, 7), true, false),
        (date(2026, 12, 24), false, false),
    ] {
        let mut e = at(day, on);
        assert_eq!(icons(&frame(&mut e)), vec![Some(star)], "{day} on={on}");
        assert_eq!(icons(&frame(&mut e)), Vec::<Option<bool>>::new(), "{day}: sent once");
    }
}

/// A program running over midnight of 19/20 December gets the star within a
/// minute, without a restart; the date is not read in every frame, and the
/// window wakes up for the next check by itself.
#[test]
fn the_icon_changes_over_midnight() {
    let mut e = at(date(2026, 12, 19), true);
    let o = frame(&mut e);
    assert_eq!(icons(&o), vec![Some(false)]);
    let wake = o.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert!(wake <= Duration::from_secs(60), "wakes up for the next check: {wake:?}");
    e.app.holiday.today = Some(date(2026, 12, 20));
    assert!(icons(&frame(&mut e)).is_empty(), "the date is checked once a minute");
    e.app.holiday.last_check = Some(Instant::now() - Duration::from_secs(61));
    assert_eq!(icons(&frame(&mut e)), vec![Some(true)], "after midnight");
    // And away again on 7 January.
    e.app.holiday.today = Some(date(2027, 1, 7));
    e.app.holiday.last_check = Some(Instant::now() - Duration::from_secs(61));
    assert_eq!(icons(&frame(&mut e)), vec![Some(false)]);
}

/// View → Holiday look turns it off and on at once and remembers it.
#[test]
fn the_view_menu_switches_the_holiday_look() {
    let mut e = at(date(2026, 12, 24), true);
    assert_eq!(icons(&frame(&mut e)), vec![Some(true)]);
    let s = e.run(Vec::new());
    let s = e.click(&s, "View", true);
    e.click(&s, "Holiday look", true);
    assert!(e.app.settings.holiday_look_off, "switched off");
    assert_eq!(icons(&frame(&mut e)), vec![Some(false)], "at once");
    let s = e.run(Vec::new());
    let s = e.click(&s, "View", true);
    e.click(&s, "Holiday look", true);
    assert!(!e.app.settings.holiday_look_off, "switched on");
    assert_eq!(icons(&frame(&mut e)), vec![Some(true)]);
}

/// The holiday look is on by default (also in settings written before it existed).
#[test]
fn the_holiday_look_is_on_by_default() {
    assert!(!rolid_config::Settings::default().holiday_look_off);
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("settings.toml");
    std::fs::write(&p, "language = \"cs\"\n").unwrap();
    assert!(!rolid_config::load_settings(&p).unwrap().holiday_look_off);
}

/// The other windows of the program (settings, viewers) have the same icon.
#[test]
fn the_settings_window_has_the_icon_too() {
    for (day, star) in [(date(2026, 12, 24), true), (date(2026, 12, 19), false)] {
        let mut e = at(day, true);
        frame(&mut e);
        let icon = e.app.settings_viewport().icon.expect("the settings window has an icon");
        assert_eq!(icon.rgba, app_icon::rgba(app_icon::WINDOW_ICON_PX, star), "{day}");
    }
}

/// Settings → Color scheme has the switch "Holiday look".
#[test]
fn the_settings_have_the_switch() {
    let mut e = at(date(2026, 6, 15), true);
    e.app.open_settings_at(super::settings_ui::Sec::Scheme);
    frame(&mut e);
    let o = frame(&mut e);
    let t = texts(&o.shapes);
    assert!(t.iter().any(|(s, _)| s.trim() == "Holiday look"), "{:?}", t.iter().map(|x| &x.0).collect::<Vec<_>>());
}

/// Where a texture is painted (an image is a rectangle with a brush, or a mesh).
fn painted(shapes: &[epaint::ClippedShape], tex: egui::TextureId) -> Vec<Rect> {
    let mut flat = Vec::new();
    for c in shapes {
        flatten(&mut flat, c.clip_rect, &c.shape);
    }
    flat.iter()
        .filter_map(|(_, s)| match s {
            Shape::Rect(r) if r.brush.as_ref().is_some_and(|b| b.fill_texture_id == tex) => Some(r.rect),
            Shape::Mesh(m) if m.texture_id == tex => Some(m.calc_bounds()),
            _ => None,
        })
        .collect()
}

/// The pill at the bottom: in the season a small icon with the star instead
/// of ⓘ; the About dialog: the icon 64 px always, with the star in the season.
#[test]
fn the_pill_and_about_show_the_icon() {
    for (day, star) in [(date(2026, 12, 20), true), (date(2026, 12, 19), false)] {
        let mut e = at(day, true);
        frame(&mut e);
        let o = frame(&mut e);
        let t = texts(&o.shapes);
        let version = t.iter().find(|(s, _)| s.contains(&format!("RolidSCP {}", menu::VERSION))).expect("the version pill");
        assert_eq!(version.0.contains('ⓘ'), !star, "{day}: {}", version.0);
        let ctx = e.ctx.clone();
        let small = e.app.icon_texture(&ctx, 16.0, true);
        let on_pill = painted(&o.shapes, small.id());
        if star {
            assert_eq!(on_pill.len(), 1, "{day}: the icon with the star on the pill");
            let r = on_pill[0];
            assert!(r.right() <= version.1.left() + 1.0 && (r.center().y - version.1.center().y).abs() < 4.0, "{day}: before the text");
            assert!((r.width() - 16.0).abs() < 0.5, "{day}: 16 points");
        } else {
            assert!(on_pill.is_empty(), "{day}: no star outside the season");
        }
        e.app.dialog = Dialog::About;
        frame(&mut e);
        let o = frame(&mut e);
        let big = e.app.icon_texture(&ctx, 64.0, star);
        let in_about = painted(&o.shapes, big.id());
        assert_eq!(in_about.len(), 1, "{day}: the 64 px icon in About (star: {star})");
        assert!((in_about[0].width() - 64.0).abs() < 0.5);
        let other = e.app.icon_texture(&ctx, 64.0, !star);
        assert!(painted(&o.shapes, other.id()).is_empty(), "{day}: not the other one");
    }
}
