//! ADR 0028: every color scheme draws text that can be read. The window is
//! drawn the way the program draws it – both panels with files of every
//! kind, marked files and the cursor on a marked one, a production server,
//! free space under both thresholds, a transfer under way, a message in the
//! bar at the bottom – and then the dialogs and every section of the
//! settings window one after another. Every glyph that is painted is checked
//! against what is painted under it: text at least 4.5 : 1, icons (glyphs of
//! the icon font) at least 3 : 1.

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, epaint, Color32, Pos2, Rect, Shape};
use rolid_config::ColorScheme;
use rolid_core::color::Rgb;
use rolid_core::copy::Conflict;
use rolid_core::vfs::Space;
use rolid_core::{Entry, EntryKind};
use rolid_local::LocalFs;

use super::settings_ui::Sec;
use super::TAB_STRIPE;
use super::{App, Dialog, PaneRef};
use crate::look::{self, contrast, Scheme};
use crate::pane::{Pane, RemoteInfo, Target};

/// A glyph that cannot be read well enough.
#[derive(Debug)]
pub(crate) struct Finding {
    pub text: String,
    pub fg: Color32,
    pub bg: Color32,
    pub ratio: f32,
    pub need: f32,
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let hex = |c: Color32| format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
        // Icons of the icon font have no picture in a report: their code instead.
        let text: String = self
            .text
            .chars()
            .map(|c| if ('\u{E000}'..='\u{F8FF}').contains(&c) { format!("<U+{:04X}>", c as u32) } else { c.to_string() })
            .collect();
        write!(f, "{:5.2} : 1 (need {}) {} on {} \"{}\"", self.ratio, self.need, hex(self.fg), hex(self.bg), text)
    }
}

fn is_icon(c: char) -> bool {
    ('\u{e000}'..='\u{f8ff}').contains(&c) || ('\u{2190}'..='\u{2bff}').contains(&c) || c as u32 >= 0x1f000
}

/// `top` over `under`, by its alpha (colors of egui are premultiplied).
fn over(under: Color32, top: Color32) -> Color32 {
    let a = top.a() as f32 / 255.0;
    let m = |u: u8, t: u8| (t as f32 + u as f32 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(m(under.r(), top.r()), m(under.g(), top.g()), m(under.b(), top.b()))
}

fn in_triangle(p: Pos2, [a, b, c]: [Pos2; 3]) -> bool {
    let side = |a: Pos2, b: Pos2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
    let s = [side(a, b), side(b, c), side(c, a)];
    s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
}

/// Flat list of painted shapes with their clip rectangles, in paint order.
pub(super) fn flatten(out: &mut Vec<(Rect, Shape)>, clip: Rect, s: &Shape) {
    match s {
        Shape::Vec(v) => v.iter().for_each(|s| flatten(out, clip, s)),
        s => out.push((clip, s.clone())),
    }
}

/// The color at `at` after the filled rectangles of `flat` were painted over `window`.
fn fill_under(flat: &[(Rect, Shape)], at: Pos2, window: Color32) -> Color32 {
    let mut bg = window;
    for (clip, under) in flat {
        if let Shape::Rect(r) = under {
            // An image is a rectangle with a texture: its fill is only a tint.
            if r.fill.a() > 0 && r.brush.is_none() && r.rect.contains(at) && clip.contains(at) {
                bg = over(bg, r.fill);
            }
        }
    }
    bg
}

/// An inactive item has to be told from the surface, not read as easily: the
/// need of large text and icons (WCAG asks for nothing here).
const NEED_INACTIVE: f32 = 3.0;

/// Check every painted glyph against the fills painted under it before.
pub(crate) fn audit(shapes: &[epaint::ClippedShape], window: Color32) -> Vec<Finding> {
    audit_in(shapes, window, Rect::EVERYTHING)
}

/// The same for the glyphs inside `part`.
pub(super) fn audit_in(shapes: &[epaint::ClippedShape], window: Color32, part: Rect) -> Vec<Finding> {
    let mut flat = Vec::new();
    for c in shapes {
        flatten(&mut flat, c.clip_rect, &c.shape);
    }
    let mut found: Vec<Finding> = Vec::new();
    for (i, (clip, s)) in flat.iter().enumerate() {
        let Shape::Text(t) = s else { continue };
        if !part.intersects(t.visual_bounding_rect()) {
            continue;
        }
        for row in &t.galley.rows {
            let line: String = row.glyphs.iter().map(|g| g.chr).collect();
            for g in &row.glyphs {
                if g.chr.is_whitespace() || g.is_color {
                    continue;
                }
                let at = t.pos + row.pos.to_vec2() + g.pos.to_vec2() + egui::vec2(g.advance_width / 2.0, -g.font_ascent / 3.0);
                if !clip.contains(at) || !part.contains(at) {
                    continue;
                }
                let Some(v) = row.visuals.mesh.vertices.get(g.first_vertex as usize) else { continue };
                let mut fg = t.override_text_color.unwrap_or(v.color);
                if fg == Color32::PLACEHOLDER {
                    fg = t.fallback_color;
                }
                fg = fg.gamma_multiply(t.opacity_factor);
                let mut bg = fill_under(&flat[..i], at, window);
                // Selected text: its background is in the mesh of the row.
                let m = &row.visuals.mesh;
                for t3 in m.indices.as_chunks::<3>().0 {
                    let v = [0, 1, 2].map(|k| &m.vertices[t3[k] as usize]);
                    if v.iter().all(|v| v.uv == epaint::WHITE_UV) && in_triangle(at - t.pos.to_vec2() - row.pos.to_vec2(), v.map(|v| v.pos)) {
                        bg = over(bg, v[0].color);
                    }
                }
                // What is really seen of an inactive (see-through) text.
                let faded = fg.a() < 255;
                fg = over(bg, fg);
                let ratio = contrast(fg, bg);
                let need = if faded { NEED_INACTIVE } else if is_icon(g.chr) { 3.0 } else { 4.5 };
                if ratio < need && !found.iter().any(|f| f.fg == fg && f.bg == bg && f.text == line) {
                    found.push(Finding { text: line.clone(), fg, bg, ratio, need });
                }
            }
        }
    }
    found
}

fn entry(name: &str, kind: EntryKind, mode: u32) -> Entry {
    Entry { name: name.into(), kind, link_to_dir: false, size: 123_456, modified: None, mode: Some(mode) }
}

/// Files of every kind (names made up).
fn files() -> Vec<Entry> {
    let mut v = vec![entry("Documents", EntryKind::Dir, 0o755), entry("link-to-docs", EntryKind::Symlink, 0o777)];
    for (n, m) in [
        ("backup.tar.gz", 0o644),
        ("beach.jpg", 0o644),
        ("main.rs", 0o644),
        ("notes.txt", 0o644),
        ("contract.pdf", 0o644),
        ("song.flac", 0o644),
        ("holiday.mkv", 0o644),
        ("install.sh", 0o755),
        ("data.xyz", 0o644),
    ] {
        v.push(entry(n, EntryKind::File, m));
    }
    v
}

/// The active tab of each panel: Apricot (the cream the owner saw glow in
/// the dark scheme) and Lemon (the production server).
const MAIN_TABS: [(&str, Rgb); 2] = [("Home", Rgb(0xFF, 0xEB, 0xB3)), ("Production", Rgb(0xFF, 0xF7, 0xB8))];
/// Inactive tabs of other colors on both sides: presets and own colors.
const OTHER_TABS: [[(&str, Rgb); 2]; 2] = [
    [("Sky", Rgb(0xC9, 0xE2, 0xFF)), ("Strong", Rgb(0xE0, 0x10, 0x60))],
    [("Lavender", Rgb(0xDC, 0xD3, 0xFF)), ("Deep", Rgb(0x20, 0x30, 0x40))],
];

pub(super) struct Env {
    pub(super) app: App,
    pub(super) ctx: egui::Context,
    pub(super) dirs: [tempfile::TempDir; 2],
    pub(super) refs: [PaneRef; 2],
    _rt: tokio::runtime::Runtime,
}

/// Left: a local folder with every kind, two marked, the cursor on a marked
/// one, low space; right: a production server with critical space.
pub(super) fn env(choice: ColorScheme) -> Env {
    let rt = crate::runtime();
    let ctx = egui::Context::default();
    // As App::new does.
    ctx.set_theme(egui::Theme::Light);
    crate::look::apply(&ctx);
    // Nothing fades in: a half drawn text is not what the user reads.
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    let mut app = App::blank(&ctx, rt.handle().clone());
    app.settings.editor_command = Some("true".into());
    app.settings.color_scheme = Some(choice);
    app.apply_scheme(&ctx);
    app.apply_font();
    let dirs = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    let mut refs = Vec::new();
    for (side, d) in dirs.iter().enumerate() {
        let path = d.path().to_string_lossy().into_owned();
        for e in files() {
            let p = d.path().join(&e.name);
            match e.kind {
                EntryKind::Dir => std::fs::create_dir(&p).unwrap(),
                _ => std::fs::write(&p, vec![1u8; 2000]).unwrap(),
            }
        }
        // Inactive tabs of other colors first (a pastel and an own color each side).
        for (name, color) in &OTHER_TABS[side] {
            let mut o = Pane::new(Arc::new(LocalFs), path.clone());
            o.set_listing(path.clone(), files(), None);
            app.push_tab(side, o, Some(*color), Some(name.to_string()));
        }
        let mut p = Pane::new(Arc::new(LocalFs), path.clone());
        p.set_listing(path, files(), Some("beach.jpg"));
        p.mark_name("beach.jpg");
        p.mark_name("install.sh");
        if side == 0 {
            // 2 GB of 100 GB: under the warning threshold.
            p.space = Some(Space { avail: 2 << 30, free: 3 << 30, total: 100 << 30 });
        } else {
            // Nothing left: critical.
            p.space = Some(Space { avail: 0, free: 1 << 30, total: 100 << 30 });
            p.remote = Some(RemoteInfo {
                target: rolid_config::RemoteTarget {
                    profile: None,
                    host: "prod.example.com".into(),
                    port: 22,
                    user: "alex".into(),
                    key_path: None,
                    jump: None,
                    ssh_config: None,
                    proxy_command: None,
                    proxy: Default::default(),
                    ways: Vec::new(),
                },
                name: Some("production".into()),
                production: true,
            });
        }
        refs.push(app.push_tab(side, p, Some(MAIN_TABS[side].1), Some(MAIN_TABS[side].0.to_string())));
    }
    app.active_side = 0;
    app.last_error = Some("Could not read /home/alex/locked: permission denied".into());
    Env { app, ctx, dirs, refs: [refs[0], refs[1]], _rt: rt }
}

impl Env {
    /// Draw the whole window once more and check what was painted.
    fn frame(&mut self) -> Vec<Finding> {
        let app = &mut self.app;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1400.0, 900.0))),
            ..Default::default()
        };
        let mut out = Vec::new();
        for _ in 0..3 {
            let mut o = self.ctx.run_ui(input.clone(), |ui| app.draw_window(ui));
            o.textures_delta.clear();
            out = o.shapes;
        }
        let window = self.ctx.global_style().visuals.panel_fill;
        audit(&out, window)
    }

    pub(super) fn wait(&mut self, ok: impl Fn(&App) -> bool) -> bool {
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
}

/// Every view of one scheme, with what could not be read in each.
fn views(choice: ColorScheme) -> Vec<(String, Vec<Finding>)> {
    let mut e = env(choice);
    let mut out = Vec::new();
    out.push(("main window".to_string(), e.frame()));
    // The other panel active (the inactive path row, the cursor frame).
    e.app.active_side = 1;
    out.push(("main window, right panel active".into(), e.frame()));
    e.app.active_side = 0;
    // A filtered list (the footer says so in its own colors).
    if let Some(p) = e.app.pane_mut(e.refs[0]) {
        p.filter = "be".into();
        p.rebuild_view();
    }
    out.push(("a filtered list".into(), e.frame()));
    if let Some(p) = e.app.pane_mut(e.refs[0]) {
        p.filter.clear();
        p.rebuild_view();
    }
    // A transfer under way, slowly (a speed limit of 1 KiB/s).
    e.app.set_speed_limit(Some(1));
    let big = e.dirs[0].path().join("big.bin");
    std::fs::write(&big, vec![9u8; 4 << 20]).unwrap();
    let item = Target { dir: e.dirs[0].path().to_string_lossy().into_owned(), name: "big.bin".into(), label: "big.bin".into(), size: 4 << 20 };
    let dest = e.dirs[1].path().join("sub").to_string_lossy().into_owned();
    std::fs::create_dir(&dest).unwrap();
    let (from, to) = (e.refs[0], e.refs[1]);
    e.app.start_copy(from, to, dest, vec![item], Conflict::Skip);
    e.wait(|a| !a.jobs.is_empty() || !matches!(a.dialog, Dialog::None));
    out.push(("a transfer under way".into(), e.frame()));
    for j in &e.app.jobs {
        j.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    e.app.dialog = Dialog::None;
    // Dialogs.
    e.app.open_connect();
    out.push(("connect dialog".into(), e.frame()));
    e.app.dialog = Dialog::None;
    e.app.ask_delete();
    out.push(("delete on a production server (red bar)".into(), e.frame()));
    e.app.dialog = Dialog::None;
    e.app.dialog = Dialog::Help(false);
    out.push(("help (F1)".into(), e.frame()));
    e.app.dialog = Dialog::None;
    // Every section of the settings window.
    for s in Sec::ALL {
        e.app.open_settings_at(s);
        out.push((format!("settings: {}", s.label()), e.frame()));
    }
    e.app.settings_win = None;
    out
}

fn report(choice: ColorScheme) -> (usize, String) {
    let mut n = 0;
    let mut text = String::new();
    for (view, found) in views(choice) {
        for f in &found {
            n += 1;
            text += &format!("{choice:?} / {view}: {f}\n");
        }
    }
    (n, text)
}

#[test]
fn every_scheme_draws_readable_text() {
    let mut all = String::new();
    let mut n = 0;
    for c in [ColorScheme::Light, ColorScheme::Dark, ColorScheme::Far] {
        let (k, t) = report(c);
        n += k;
        all += &t;
    }
    if let Some(dir) = std::env::var_os("ROLIDSCP_CONTRAST_REPORT") {
        std::fs::write(std::path::Path::new(&dir), &all).unwrap();
    }
    assert_eq!(n, 0, "text that cannot be read:\n{all}");
}

#[test]
fn the_scheme_of_the_settings_is_the_scheme_drawn() {
    for (choice, want) in [(ColorScheme::Light, Scheme::Light), (ColorScheme::Dark, Scheme::Dark), (ColorScheme::Far, Scheme::Far)] {
        let e = env(choice);
        assert_eq!(look::scheme(&e.ctx), want);
        let v = e.ctx.global_style().visuals.clone();
        assert_eq!(v.dark_mode, want == Scheme::Dark, "{choice:?}");
        if want == Scheme::Far {
            assert_eq!(v.window_fill, Color32::from_rgb(0xC0, 0xC0, 0xC0), "dialogs of FAR");
        }
    }
    // By the system: what the desktop says, light when it says nothing.
    let mut e = env(ColorScheme::System);
    assert_eq!(look::scheme(&e.ctx), Scheme::Light);
    e.app.system_dark = Some(true);
    e.app.apply_scheme(&e.ctx.clone());
    assert_eq!(look::scheme(&e.ctx), Scheme::Dark);
    e.app.system_dark = Some(false);
    e.app.apply_scheme(&e.ctx.clone());
    assert_eq!(look::scheme(&e.ctx), Scheme::Light);
}

#[test]
fn far_does_not_tint_the_list_by_the_tab_color() {
    let e = env(ColorScheme::Far);
    for c in rolid_core::color::PASTEL_PRESETS {
        let tab = Color32::from_rgb(c.1 .0, c.1 .1, c.1 .2);
        assert_eq!(super::list_background(&e.ctx, Color32::WHITE, tab), Color32::from_rgb(0x00, 0x00, 0x80));
    }
    let e = env(ColorScheme::Light);
    let tab = Color32::from_rgb(0xC9, 0xE2, 0xFF);
    assert_ne!(super::list_background(&e.ctx, Color32::WHITE, tab), Color32::WHITE, "light tints the list");
}

/// The texts painted in the last frame, with their rectangles.
pub(super) fn texts(shapes: &[epaint::ClippedShape]) -> Vec<(String, Rect)> {
    let mut flat = Vec::new();
    for c in shapes {
        flatten(&mut flat, c.clip_rect, &c.shape);
    }
    flat.iter()
        .filter_map(|(_, s)| match s {
            Shape::Text(t) => Some((t.galley.job.text.clone(), t.galley.rect.translate(t.pos.to_vec2()))),
            _ => None,
        })
        .collect()
}

impl Env {
    pub(super) fn run(&mut self, events: Vec<egui::Event>) -> Vec<epaint::ClippedShape> {
        let app = &mut self.app;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1400.0, 900.0))),
            events,
            ..Default::default()
        };
        let mut o = self.ctx.run_ui(input, |ui| app.draw_window(ui));
        o.textures_delta.clear();
        o.shapes
    }

    /// Point at the text `label` (the last one painted with exactly that text), and click it.
    pub(super) fn click(&mut self, shapes: &[epaint::ClippedShape], label: &str, press: bool) -> Vec<epaint::ClippedShape> {
        let found = texts(shapes);
        let (_, r) = found
            .iter()
            .rev()
            .find(|(t, _)| t.trim() == label)
            .unwrap_or_else(|| panic!("no text \"{label}\" on the screen: {:?}", found.iter().map(|t| &t.0).collect::<Vec<_>>()));
        let at = r.center();
        let mut out = self.run(vec![egui::Event::PointerMoved(at)]);
        if press {
            let b = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            self.run(vec![b(true)]);
            out = self.run(vec![b(false)]);
        }
        for _ in 0..3 {
            out = self.run(Vec::new());
        }
        out
    }
}

/// FAR: the stripe of the tab color and the line under it lie above the tab
/// text at every text size of the settings (10 – 20 pt) and screen scale; the
/// stripe has a fixed height, the text grows. Accented capitals reach the top
/// of the text.
#[test]
fn the_far_stripe_stays_above_the_tab_text_at_every_size() {
    for ppp in [1.0, 1.5] {
        for size in [10.0, 14.0, 20.0] {
            let mut e = env(ColorScheme::Far);
            e.ctx.set_pixels_per_point(ppp);
            e.app.settings.font_size = Some(size);
            e.app.apply_font();
            e.frame();
            let shapes = e.run(Vec::new());
            let mut flat = Vec::new();
            for c in &shapes {
                flatten(&mut flat, c.clip_rect, &c.shape);
            }
            let found = texts(&shapes);
            for side in 0..2 {
                for (name, color) in OTHER_TABS[side].iter().chain([&MAIN_TABS[side]]) {
                    let r = found.iter().find(|(t, _)| t.trim_end().ends_with(name)).unwrap_or_else(|| panic!("{size} pt: no tab {name}")).1;
                    // The stripe (an own color may be changed to be seen) is the
                    // band right above the text, as wide as the tab.
                    let band = flat.iter().find_map(|(_, s)| match s {
                        Shape::Rect(x)
                            if x.rect.height() <= TAB_STRIPE + 0.01
                                && x.rect.left() < r.left()
                                && x.rect.right() > r.right()
                                && x.rect.top() < r.top()
                                && x.rect.bottom() > r.top() - TAB_STRIPE - 10.0
                                && x.fill != Color32::TRANSPARENT =>
                        {
                            Some(x.rect)
                        }
                        _ => None,
                    });
                    let band = band.unwrap_or_else(|| panic!("{size} pt at {ppp}: the tab {name} ({color:?}) has no stripe"));
                    assert!(
                        band.bottom() + 1.0 <= r.top() + 0.01,
                        "{size} pt at {ppp}: the stripe of {name} ends at {} under the top of its text {}",
                        band.bottom() + 1.0,
                        r.top()
                    );
                }
            }
        }
    }
}


/// The tab strips (the owner's finding in 0.9.4, not seen on the shots of
/// 0.9.4 with one tab a side): several tabs of different colors on both
/// sides, active and not. Dark: the strip and the frame around the panel are
/// dark; FAR: every tab is navy or cyan with the tab color as a stripe.
#[test]
fn the_tab_strips_follow_the_scheme() {
    for choice in [ColorScheme::Light, ColorScheme::Dark, ColorScheme::Far] {
        let mut e = env(choice);
        e.frame();
        let shapes = e.run(Vec::new());
        let mut flat = Vec::new();
        for c in &shapes {
            flatten(&mut flat, c.clip_rect, &c.shape);
        }
        let window = e.ctx.global_style().visuals.panel_fill;
        let found = texts(&shapes);
        let tabs: Vec<(&str, Rgb, bool)> = (0..2)
            .flat_map(|side| OTHER_TABS[side].iter().map(|(n, c)| (*n, *c, false)).chain([(MAIN_TABS[side].0, MAIN_TABS[side].1, true)]))
            .collect();
        for (name, color, active) in tabs {
            let color = Color32::from_rgb(color.0, color.1, color.2);
            let r = found
                .iter()
                .find(|(t, _)| t.trim_end().ends_with(name))
                .unwrap_or_else(|| panic!("{choice:?}: no tab {name}: {:?}", found.iter().map(|t| &t.0).collect::<Vec<_>>()))
                .1;
            let under = fill_under(&flat, r.center(), window);
            match choice {
                ColorScheme::Dark => {
                    if active {
                        assert_eq!(under, color, "dark: the active tab {name} in its color");
                    }
                }
                ColorScheme::Far => {
                    let want = if active { Color32::from_rgb(0x00, 0xAA, 0xAA) } else { Color32::from_rgb(0x00, 0x00, 0x80) };
                    assert_eq!(under, want, "far: the tab {name}");
                    let stripe = flat.iter().any(|(_, s)| {
                        matches!(s, Shape::Rect(x) if x.fill == color && x.rect.height() <= 6.0 && x.rect.bottom() <= r.top() + 1.0
                            && x.rect.left() < r.center().x && x.rect.right() > r.center().x)
                    });
                    assert!(stripe, "far: the tab {name} has a stripe of its color");
                }
                _ => assert_eq!(under, color, "light: the tab {name} in its color"),
            }
        }
        // The strip right of the new tab button of each side (the frame around
        // the panel is the same surface).
        let pluses: Vec<Rect> = found.iter().filter(|(t, _)| t.trim() == "＋").map(|(_, r)| *r).collect();
        assert_eq!(pluses.len(), 2, "{choice:?}: a new tab button a side");
        for (side, p) in pluses.iter().enumerate() {
            let strip = fill_under(&flat, egui::pos2(p.right() + 40.0, p.center().y), window);
            let main = Color32::from_rgb(MAIN_TABS[side].1 .0, MAIN_TABS[side].1 .1, MAIN_TABS[side].1 .2);
            match choice {
                ColorScheme::Dark => assert!(contrast(Color32::WHITE, strip) >= 12.0, "dark: the strip of side {side} is light: {strip:?}"),
                ColorScheme::Far => assert_eq!(strip, Color32::from_rgb(0x00, 0x00, 0x80), "far: the strip of side {side}"),
                _ => assert_eq!(strip, main, "light: the strip of side {side} in the tab color"),
            }
        }
    }
}

/// View → Color scheme lists the four schemes; choosing one draws it at once
/// and remembers it. The open menus are readable in every scheme.
#[test]
fn the_view_menu_chooses_the_scheme() {
    let mut e = env(ColorScheme::Light);
    let mut menus = String::new();
    for (pick, want) in [("FAR", Scheme::Far), ("Dark", Scheme::Dark), ("By the system", Scheme::Light), ("Light", Scheme::Light)] {
        let s = e.run(Vec::new());
        let s = e.click(&s, "View", true);
        let s = e.click(&s, "Color scheme", false);
        for f in audit(&s, e.ctx.global_style().visuals.panel_fill) {
            menus += &format!("{:?} / View → Color scheme: {f}\n", look::scheme(&e.ctx));
        }
        for name in ["By the system", "Light", "Dark", "FAR"] {
            assert!(texts(&s).iter().any(|(t, _)| t.trim() == name), "{name} in the menu");
        }
        e.click(&s, pick, true);
        assert_eq!(look::scheme(&e.ctx), want, "after {pick}");
        let saved = match pick {
            "FAR" => ColorScheme::Far,
            "Dark" => ColorScheme::Dark,
            "Light" => ColorScheme::Light,
            _ => ColorScheme::System,
        };
        assert_eq!(e.app.settings.color_scheme, Some(saved));
    }
    assert!(menus.is_empty(), "menus that cannot be read:\n{menus}");
}
