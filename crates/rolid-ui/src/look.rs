//! Look of dialogs and popups: a dark border around every window, popup and
//! menu (the soft shadow stays), black text with darker hints (contrast ≥ 7:1,
//! the same inverted in dark mode), and one kind of dialog button – taller,
//! with a colored icon per action; the Enter button has a thicker border
//! (inspired by Double Commander). Text is hinted and drawn on whole pixels.

use eframe::egui::{self, Color32, Response, RichText, Stroke, Theme, Ui, Vec2};

use crate::icons;

/// Text and hints in light mode.
pub const TEXT_LIGHT: Color32 = Color32::BLACK;
pub const WEAK_LIGHT: Color32 = Color32::from_rgb(0x4a, 0x4a, 0x4a);
/// The same contrast in dark mode.
pub const TEXT_DARK: Color32 = Color32::WHITE;
pub const WEAK_DARK: Color32 = Color32::from_rgb(0xb8, 0xb8, 0xb8);
/// Border of windows, dialogs, popups and menus.
pub const BORDER_WIDTH: f32 = 1.5;

// ------------------------------------------------------------ color schemes

/// The scheme being drawn (ADR 0028); "by the system" is already resolved.
#[allow(dead_code)] // ADR 0028, tests first
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Scheme {
    #[default]
    Light,
    Dark,
    Far,
}

impl Scheme {
    /// The scheme of a choice in the settings; `system_dark` is what the
    /// desktop says (`None` = it says nothing, which means light).
    pub fn resolve(choice: rolid_config::ColorScheme, system_dark: Option<bool>) -> Scheme {
        use rolid_config::ColorScheme as C;
        let _ = system_dark;
        match choice {
            // Stub until ADR 0028 is implemented (tests first).
            C::System | C::Light | C::Dark | C::Far => Scheme::Light,
        }
    }
}

#[allow(dead_code)] // ADR 0028, tests first
/// Colors that depend on how light the surface under them is: every scheme
/// has a set for light surfaces and one for dark ones ([`tones`] picks by
/// `dark_mode` of the `Ui`, which a dark region of a light scheme sets).
#[derive(Debug)]
pub struct Tones {
    pub text: Color32,
    pub weak: Color32,
    /// Action colors: button icons, and text that says ok, info, danger or warning.
    pub green: Color32,
    pub blue: Color32,
    pub red: Color32,
    pub orange: Color32,
    /// Title bar of a dialog (fill, text), and the red one (production, deleting).
    pub bar: (Color32, Color32),
    pub danger_bar: (Color32, Color32),
    /// Under a hovered small control (the ✕ of a dialog).
    pub hover: Color32,
    /// Outline of a button Enter does not press, and of fields.
    pub outline: Color32,
    /// Fill of a warning notice and of an error notice (text in `text`,
    /// `orange` or `red`).
    pub note: Color32,
    pub error_bg: Color32,
    /// Found text in the viewer: every match, the current one (text in `text`).
    pub find: Color32,
    pub find_current: Color32,
    /// Squares under a transparent image.
    pub checker: (Color32, Color32),
    /// Folder and archive glyphs of the path drop-down.
    pub folder_glyph: Color32,
    pub archive_glyph: Color32,
}

#[allow(dead_code)] // ADR 0028, tests first
/// How the default colors of file types are chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KindLook {
    Light,
    Dark,
    Far,
}

#[allow(dead_code)] // ADR 0028, tests first
/// The file list and the path row above it.
#[derive(Debug)]
pub struct ListColors {
    /// Background of the list; `None` = the text background tinted by the tab color.
    pub bg: Option<Color32>,
    /// The cursor row of the active panel.
    pub cursor: Color32,
    /// Names on the cursor row; `None` = they keep their own colors.
    pub cursor_text: Option<Color32>,
    /// The cursor row on a marked item (fill, name); `None` = `cursor` and `marked`.
    pub cursor_marked: Option<(Color32, Color32)>,
    pub marked: Color32,
    pub kinds: KindLook,
    /// Own colors of file types from the settings are used.
    pub own_kind_colors: bool,
    /// Path row of the active and of the inactive panel (fill, text);
    /// `None` = made from the tab color.
    pub path_active: Option<(Color32, Color32)>,
    pub path_inactive: Option<(Color32, Color32)>,
    /// The frame of a panel; `None` = the tab color.
    pub frame: Option<Color32>,
    /// The stripe under the path row of a production server.
    pub stripe: Color32,
    /// The path row of a production server (fill, text); `None` = as any other.
    pub production_path: Option<(Color32, Color32)>,
    /// Free space under the warning and under the critical threshold (fill, text).
    pub space_low: (Color32, Color32),
    pub space_crit: (Color32, Color32),
    /// Badges in the path row get an outline in the color of its text.
    pub badge_outline: bool,
}

#[allow(dead_code)] // ADR 0028, tests first
/// A bar with its own surface (fill, text).
pub type Surface = (Color32, Color32);

#[allow(dead_code)] // ADR 0028, tests first
/// Every color of one scheme.
#[derive(Debug)]
pub struct Palette {
    pub scheme: Scheme,
    /// Dialogs and windows are dark (egui's dark theme).
    pub dark: bool,
    pub on_light: Tones,
    pub on_dark: Tones,
    pub list: ListColors,
    /// The bar at the bottom of the window; `None` = as the window.
    pub status: Option<Surface>,
    /// The version pill in that bar; `None` = a button as any other.
    pub pill: Option<Surface>,
    /// The menu bar and menus, and the chosen item; `None` = as the window.
    pub menu: Option<(Surface, Surface)>,
}

#[allow(dead_code)] // ADR 0028, tests first
const LIGHT_TONES: Tones = Tones {
    text: TEXT_LIGHT,
    weak: WEAK_LIGHT,
    green: GREEN,
    blue: BLUE,
    red: RED,
    orange: ORANGE,
    bar: (Color32::from_rgb(0xd6, 0xe2, 0xf3), TEXT_LIGHT),
    danger_bar: (Color32::from_rgb(0xf6, 0xd0, 0xd0), TEXT_LIGHT),
    hover: Color32::from_gray(200),
    outline: Color32::from_gray(150),
    note: Color32::from_rgb(0xff, 0xf1, 0xc6),
    error_bg: Color32::from_rgb(0xf6, 0xd0, 0xd0),
    find: Color32::from_rgb(0xff, 0xe8, 0x7a),
    find_current: Color32::from_rgb(0xff, 0xa5, 0x3a),
    checker: (Color32::from_gray(235), Color32::from_gray(250)),
    folder_glyph: Color32::from_rgb(0xb8, 0x86, 0x00),
    archive_glyph: Color32::from_rgb(0x8a, 0x55, 0x22),
};

#[allow(dead_code)] // ADR 0028, tests first
const DARK_TONES: Tones = Tones {
    text: TEXT_DARK,
    weak: WEAK_DARK,
    green: GREEN_D,
    blue: BLUE_D,
    red: RED_D,
    orange: ORANGE_D,
    bar: (Color32::from_rgb(0x2a, 0x3c, 0x58), TEXT_DARK),
    danger_bar: (Color32::from_rgb(0x5a, 0x22, 0x22), TEXT_DARK),
    hover: Color32::from_gray(80),
    outline: WEAK_DARK,
    note: Color32::from_rgb(0x4a, 0x3a, 0x10),
    error_bg: Color32::from_rgb(0x5a, 0x22, 0x22),
    find: Color32::from_rgb(0x6b, 0x55, 0x00),
    find_current: Color32::from_rgb(0xb0, 0x60, 0x00),
    checker: (Color32::from_gray(40), Color32::from_gray(52)),
    folder_glyph: Color32::from_rgb(0xf0, 0xc0, 0x40),
    archive_glyph: Color32::from_rgb(0xd8, 0xa0, 0x60),
};

#[allow(dead_code)] // ADR 0028, tests first
/// The light scheme: the look of 0.9.3.
pub static LIGHT: Palette = Palette {
    scheme: Scheme::Light,
    dark: false,
    on_light: LIGHT_TONES,
    on_dark: DARK_TONES,
    list: ListColors {
        bg: None,
        cursor: Color32::from_rgb(184, 224, 255),
        cursor_text: None,
        cursor_marked: None,
        marked: Color32::from_rgb(180, 0, 0),
        kinds: KindLook::Light,
        own_kind_colors: true,
        path_active: None,
        path_inactive: None,
        frame: None,
        stripe: Color32::from_rgb(210, 30, 30),
        production_path: None,
        space_low: (Color32::from_rgb(0xf5, 0x9e, 0x0b), Color32::from_rgb(0x2b, 0x1a, 0x00)),
        space_crit: (Color32::from_rgb(0xc6, 0x28, 0x28), Color32::WHITE),
        badge_outline: false,
    },
    status: None,
    pill: None,
    menu: None,
};

#[allow(dead_code)] // ADR 0028, tests first
/// The palette of a scheme.
pub fn palette_of(s: Scheme) -> &'static Palette {
    // Stub until ADR 0028 is implemented (tests first).
    let _ = s;
    &LIGHT
}

fn scheme_id() -> egui::Id {
    egui::Id::unique("rolid-color-scheme")
}

/// The scheme being drawn (light until one is set).
pub fn scheme(ctx: &egui::Context) -> Scheme {
    ctx.data(|d| d.get_temp(scheme_id())).unwrap_or_default()
}

#[allow(dead_code)] // ADR 0028, tests first
/// The palette being drawn.
pub fn palette(ctx: &egui::Context) -> &'static Palette {
    palette_of(scheme(ctx))
}

#[allow(dead_code)] // ADR 0028, tests first
/// The tones for the surface `ui` draws on.
pub fn tones(ui: &Ui) -> &'static Tones {
    let p = palette(ui.ctx());
    if ui.visuals().dark_mode {
        &p.on_dark
    } else {
        &p.on_light
    }
}

/// Draw `s` from now on: the visuals of egui and the palette.
pub fn set_scheme(ctx: &egui::Context, s: Scheme) {
    // Stub until ADR 0028 is implemented (tests first).
    ctx.data_mut(|d| d.insert_temp(scheme_id(), s));
}

#[allow(dead_code)] // ADR 0028, tests first
/// A part of the main window that has a surface of its own in some schemes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    /// The two panels: tabs, path rows, lists.
    Panels,
    /// The bar at the bottom: transfers, messages, function keys.
    Status,
    /// The menu bar.
    Menu,
}

#[allow(dead_code)] // ADR 0028, tests first
/// The visuals of the windows and dialogs of a scheme.
pub fn visuals_of(s: Scheme) -> egui::Visuals {
    // Stub until ADR 0028 is implemented (tests first).
    let _ = s;
    let mut v = egui::Visuals::light();
    tune(&mut v, false);
    v
}

#[allow(dead_code)] // ADR 0028, tests first
/// The visuals of a region of a scheme; `None` = as the window.
pub fn region_visuals(s: Scheme, r: Region) -> Option<egui::Visuals> {
    // Stub until ADR 0028 is implemented (tests first).
    let _ = (s, r);
    None
}

#[allow(dead_code)] // ADR 0028, tests first
/// Give `ui` the visuals of `r` (nothing in schemes without a surface for it).
pub fn region(ui: &mut Ui, r: Region) {
    if let Some(v) = region_visuals(scheme(ui.ctx()), r) {
        *ui.visuals_mut() = v;
    }
}

#[allow(dead_code)] // ADR 0028, tests first
/// The text of a progress bar over its fill and over its track.
pub fn progress_text(v: &egui::Visuals) -> (Color32, Color32) {
    // Stub until ADR 0028 is implemented (tests first).
    (v.selection.stroke.color, v.selection.stroke.color)
}

/// Install the look for both themes.
pub fn apply(ctx: &egui::Context) {
    ctx.style_mut_of(Theme::Light, |s| tune(&mut s.visuals, false));
    ctx.style_mut_of(Theme::Dark, |s| tune(&mut s.visuals, true));
}

fn tune(v: &mut egui::Visuals, dark: bool) {
    let (text, weak, border) = if dark { (TEXT_DARK, WEAK_DARK, TEXT_DARK) } else { (TEXT_LIGHT, WEAK_LIGHT, TEXT_LIGHT) };
    v.window_stroke = Stroke::new(BORDER_WIDTH, border);
    v.widgets.noninteractive.fg_stroke.color = text;
    v.widgets.inactive.fg_stroke.color = text;
    v.widgets.hovered.fg_stroke.color = text;
    v.widgets.active.fg_stroke.color = text;
    v.weak_text_color = Some(weak);
    same_geometry(&mut v.widgets);
    // Sharp text: glyphs hinted to the pixel grid, no sub-pixel positions
    // (egui renders each glyph at four offsets otherwise, which blurs it).
    v.text_options.font_hinting = true;
    v.text_options.subpixel_binning = false;
}

/// Hovering or pressing may change only colors, never sizes. egui gives an
/// inactive widget no outline and a hovered one a 1 px outline and shrinks the
/// inner margin to match, which holds only while a widget keeps egui's own
/// stroke: a button with its own stroke (the selected row of a list, the
/// default dialog button, tabs) kept the margin shrunk on hover and so changed
/// size. Every state gets the same outline width (invisible when inactive)
/// and no expansion.
pub(crate) fn same_geometry(w: &mut egui::style::Widgets) {
    for s in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        s.expansion = 0.0;
        if s.bg_stroke.width != OUTLINE {
            if s.bg_stroke.width <= 0.0 {
                s.bg_stroke.color = Color32::TRANSPARENT;
            }
            s.bg_stroke.width = OUTLINE;
        }
    }
}

/// The outline width of every widget state.
const OUTLINE: f32 = 1.0;

/// What a dialog button does – decides its icon and color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // Move (F6), Download, Lock, Info: planned actions
pub enum Role {
    Copy,
    Upload,
    Download,
    Move,
    Delete,
    Cancel,
    /// Close / Not now / Back – leaves without doing anything, not a "no".
    Close,
    Ok,
    Save,
    Connect,
    Overwrite,
    Open,
    Edit,
    Search,
    Folder,
    NewFolder,
    Unlock,
    Lock,
    Trust,
    Send,
    Info,
    Pack,
    Unpack,
}

pub const GREEN: Color32 = Color32::from_rgb(0x1b, 0x7a, 0x33);
pub const BLUE: Color32 = Color32::from_rgb(0x1f, 0x5f, 0xbf);
pub const RED: Color32 = Color32::from_rgb(0xc6, 0x28, 0x28);
pub const ORANGE: Color32 = Color32::from_rgb(0xc2, 0x58, 0x00);
const GREEN_D: Color32 = Color32::from_rgb(0x6c, 0xd6, 0x86);
const BLUE_D: Color32 = Color32::from_rgb(0x84, 0xb4, 0xff);
const RED_D: Color32 = Color32::from_rgb(0xff, 0x7a, 0x7a);
const ORANGE_D: Color32 = Color32::from_rgb(0xff, 0xa8, 0x4d);

impl Role {
    /// Icon and color.
    pub fn icon(self, dark: bool) -> (&'static str, Color32) {
        let (green, blue, red, orange) =
            if dark { (GREEN_D, BLUE_D, RED_D, ORANGE_D) } else { (GREEN, BLUE, RED, ORANGE) };
        let plain = if dark { TEXT_DARK } else { TEXT_LIGHT };
        match self {
            Role::Copy => (icons::COPY, green),
            Role::Upload => (icons::UPLOAD, green),
            Role::Download => (icons::DOWNLOAD, green),
            Role::Move => (icons::MOVE, blue),
            Role::Delete => (icons::TRASH, red),
            Role::Cancel => (icons::X, red),
            Role::Close => (icons::X, plain),
            Role::Ok | Role::Save | Role::Send => (icons::CHECK, green),
            Role::Connect => (icons::PLUG, blue),
            Role::Overwrite => (icons::WARNING, orange),
            Role::Open => (icons::OPEN_EXTERNAL, blue),
            Role::Edit => (icons::PENCIL, blue),
            Role::Search => (icons::SEARCH, blue),
            Role::Folder => (icons::FOLDER_OPEN, plain),
            Role::NewFolder => (icons::FOLDER_PLUS, green),
            Role::Unlock => (icons::LOCK_OPEN, green),
            Role::Lock => (icons::LOCK, plain),
            Role::Trust => (icons::SHIELD_CHECK, green),
            Role::Info => (icons::INFO, blue),
            Role::Pack => (icons::PACKAGE, green),
            Role::Unpack => (icons::UNPACK, green),
        }
    }
}

/// A dialog button: `btn(Role::Copy, tr!("Copy (Enter)")).default(true).ui(ui)`.
pub struct DlgButton {
    role: Role,
    text: RichText,
    default: bool,
    enabled: bool,
}

pub fn btn(role: Role, text: impl Into<RichText>) -> DlgButton {
    DlgButton { role, text: text.into(), default: false, enabled: true }
}

/// Minimum height of dialog buttons.
pub const BUTTON_HEIGHT: f32 = 32.0;

impl DlgButton {
    /// The button Enter presses: thicker border.
    pub fn default(mut self, on: bool) -> Self {
        self.default = on;
        self
    }

    pub fn enabled(mut self, on: bool) -> Self {
        self.enabled = on;
        self
    }

    pub fn ui(self, ui: &mut Ui) -> Response {
        let dark = ui.visuals().dark_mode;
        let (glyph, color) = self.role.icon(dark);
        let text_color = if dark { TEXT_DARK } else { TEXT_LIGHT };
        let mut text = self.text.size(crate::fonts::fs(14.5));
        if self.role == Role::Overwrite {
            text = text.color(color);
        }
        let stroke = if self.default {
            Stroke::new(2.5, text_color)
        } else {
            Stroke::new(1.0, if dark { WEAK_DARK } else { Color32::from_gray(150) })
        };
        let b = egui::Button::new((icons::icon(glyph, color, 18.0), text))
            .min_size(Vec2::new(0.0, BUTTON_HEIGHT))
            .stroke(stroke);
        ui.scope(|ui| {
            ui.spacing_mut().button_padding = Vec2::new(14.0, 6.0);
            ui.add_enabled(self.enabled, b)
        })
        .inner
    }
}

#[allow(dead_code)] // ADR 0028, tests first
/// WCAG contrast ratio of two colors.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn lum(c: Color32) -> f32 {
        let ch = |v: u8| {
            let s = v as f32 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_and_hints_have_enough_contrast() {
        for dark in [false, true] {
            let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
            tune(&mut v, dark);
            let bg = v.window_fill();
            assert!(contrast(v.text_color(), bg) >= 15.0, "text, dark={dark}");
            assert!(contrast(v.weak_text_color(), bg) >= 7.0, "hints, dark={dark}: {}", contrast(v.weak_text_color(), bg));
            // Also on the panel background.
            assert!(contrast(v.weak_text_color(), v.panel_fill) >= 7.0, "hints on panel, dark={dark}");
            assert!(v.window_stroke.width >= 1.5 && v.window_stroke.width <= 2.0);
        }
    }

    /// The size of a button with its own outline, with the pointer away and over it.
    fn button_sizes(tuned: bool, stroke: Stroke) -> (egui::Rect, egui::Rect) {
        let ctx = egui::Context::default();
        if tuned {
            apply(&ctx);
        }
        let mut rect = egui::Rect::NOTHING;
        let run = |pos: Option<egui::Pos2>| {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(400.0, 200.0))),
                ..Default::default()
            };
            if let Some(p) = pos {
                input.events.push(egui::Event::PointerMoved(p));
            }
            let mut r = egui::Rect::NOTHING;
            let mut out = ctx.run_ui(input, |ui| {
                r = ui.add(egui::Button::new("Home folder").stroke(stroke)).rect;
            });
            out.textures_delta.clear();
            r
        };
        for _ in 0..2 {
            rect = run(None);
        }
        let mut over = rect;
        for _ in 0..3 {
            over = run(Some(rect.center()));
        }
        (rect, over)
    }

    #[test]
    fn hover_changes_only_colors() {
        for dark in [false, true] {
            let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
            tune(&mut v, dark);
            let w = &v.widgets;
            for s in [&w.noninteractive, &w.inactive, &w.hovered, &w.active, &w.open] {
                assert_eq!(s.expansion, 0.0, "dark={dark}");
                assert_eq!(s.bg_stroke.width, w.inactive.bg_stroke.width, "dark={dark}");
            }
        }
        // Buttons with their own outline (selected rows, tabs, the Enter button).
        for stroke in [Stroke::new(2.0, Color32::BLACK), Stroke::new(1.0, Color32::GRAY), Stroke::NONE] {
            let (away, over) = button_sizes(true, stroke);
            assert!(away.is_positive());
            assert_eq!(away, over, "{stroke:?}");
        }
        // The check itself sees the fault of egui's own look.
        let (away, over) = button_sizes(false, Stroke::new(2.0, Color32::BLACK));
        assert_ne!(away, over, "the test no longer notices a hover change");
    }

    fn hex(c: Color32) -> String {
        format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
    }

    /// The colors the owner approved for FAR (ADR 0028).
    #[test]
    #[ignore = "ADR 0028: tests first, not implemented yet"]
    fn far_has_the_approved_colors() {
        let p = palette_of(Scheme::Far);
        let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        assert_eq!(p.scheme, Scheme::Far);
        let l = &p.list;
        assert_eq!(l.bg, Some(rgb(0x000080)), "panels");
        assert_eq!(l.cursor, rgb(0x00AAAA));
        assert_eq!(l.cursor_text, Some(rgb(0x000000)), "every name black on the cursor");
        assert_eq!(l.cursor_marked, Some((rgb(0x006D77), rgb(0xFFFF55))), "variant A");
        assert_eq!(l.marked, rgb(0xFFFF55));
        assert_eq!(l.kinds, KindLook::Far);
        assert!(!l.own_kind_colors, "own colors of file types are not used");
        assert_eq!(l.path_active, Some((rgb(0x00AAAA), rgb(0x000000))));
        assert_eq!(l.path_inactive, Some((rgb(0x000080), rgb(0x55FFFF))));
        assert_eq!(l.frame, Some(rgb(0x00AAAA)), "lines");
        assert_eq!(l.stripe, rgb(0xFF5555));
        assert_eq!(l.production_path, Some((rgb(0xAA0000), rgb(0xFFFFFF))));
        assert_eq!(l.space_low.0, rgb(0xFFAA00));
        assert_eq!(l.space_crit, (rgb(0xAA0000), rgb(0xFFFFFF)));
        assert_eq!(p.on_dark.text, rgb(0x55FFFF), "names");
        assert_eq!(p.on_dark.weak, rgb(0x2AC8C8), "other columns");
        assert_eq!(p.on_light.text, rgb(0x000000));
        assert_eq!(p.on_light.weak, rgb(0x303030), "hints");
        assert_eq!(p.on_light.danger_bar, (rgb(0xAA0000), rgb(0xFFFFFF)));
        assert_eq!(p.status, Some((rgb(0x000000), rgb(0x55FFFF))));
        assert_eq!(p.pill, Some((rgb(0x00AAAA), rgb(0x000000))));
        assert_eq!(p.menu, Some(((rgb(0x00AAAA), rgb(0x000000)), (rgb(0x000000), rgb(0xFFFFFF)))));
        let v = visuals_of(Scheme::Far);
        assert!(!v.dark_mode);
        assert_eq!(v.window_fill, rgb(0xC0C0C0), "dialogs");
        assert_eq!(v.extreme_bg_color, rgb(0x00AAAA), "fields");
        assert_eq!(v.widgets.inactive.weak_bg_fill, rgb(0x00AAAA), "buttons");
        assert_eq!(v.hyperlink_color, rgb(0x000080), "links");
        let panels = region_visuals(Scheme::Far, Region::Panels).expect("panels of their own");
        assert!(panels.dark_mode);
        assert_eq!(panels.panel_fill, rgb(0x000080));
        assert_eq!(panels.text_color(), rgb(0x55FFFF));
        let status = region_visuals(Scheme::Far, Region::Status).expect("a bar of its own");
        assert_eq!(status.panel_fill, rgb(0x000000));
        assert_eq!(status.extreme_bg_color, rgb(0x000080), "the track of the progress");
        assert_eq!(status.selection.bg_fill, rgb(0x00AAAA), "the fill of the progress");
        let menu = region_visuals(Scheme::Far, Region::Menu).expect("a menu bar of its own");
        assert_eq!(menu.panel_fill, rgb(0x00AAAA));
        assert_eq!(menu.window_fill, rgb(0x00AAAA), "the menus");
        // Light and dark have no regions of their own.
        for s in [Scheme::Light, Scheme::Dark] {
            for r in [Region::Panels, Region::Status, Region::Menu] {
                assert!(region_visuals(s, r).is_none(), "{s:?} {r:?}");
            }
        }
        assert!(visuals_of(Scheme::Dark).dark_mode);
        assert!(!visuals_of(Scheme::Light).dark_mode);
    }

    #[test]
    #[ignore = "ADR 0028: tests first, not implemented yet"]
    fn the_choice_and_the_system_give_the_scheme() {
        use rolid_config::ColorScheme as C;
        assert_eq!(Scheme::resolve(C::Light, Some(true)), Scheme::Light);
        assert_eq!(Scheme::resolve(C::Dark, Some(false)), Scheme::Dark);
        assert_eq!(Scheme::resolve(C::Far, None), Scheme::Far);
        assert_eq!(Scheme::resolve(C::System, Some(true)), Scheme::Dark);
        assert_eq!(Scheme::resolve(C::System, Some(false)), Scheme::Light);
        assert_eq!(Scheme::resolve(C::System, None), Scheme::Light, "no preference is light");
        for s in [Scheme::Light, Scheme::Dark, Scheme::Far] {
            assert_eq!(palette_of(s).scheme, s);
        }
        // Without a scheme set: light (the tests and the first frame).
        assert_eq!(scheme(&egui::Context::default()), Scheme::Light);
    }

    /// Every pair of colors a scheme paints (ADR 0028): text and hints of
    /// dialogs at least 7 : 1, colored text and names at least 4.5 : 1,
    /// icons and lines at least 3 : 1.
    #[test]
    #[ignore = "ADR 0028: tests first, not implemented yet"]
    fn every_pair_of_every_scheme_has_enough_contrast() {
        let mut bad = Vec::new();
        let mut check = |s: Scheme, what: &str, fg: Color32, bg: Color32, need: f32| {
            let r = contrast(fg, bg);
            if r < need {
                bad.push(format!("{s:?}: {what}: {} on {} {r:.2} : 1 (need {need})", hex(fg), hex(bg)));
            }
        };
        for s in [Scheme::Light, Scheme::Dark, Scheme::Far] {
            let p = palette_of(s);
            let v = visuals_of(s);
            // The surfaces of the window and what is drawn on them.
            let mut surfaces = vec![("dialog", &p.on_light, v.window_fill), ("window", &p.on_light, v.panel_fill)];
            if s == Scheme::Dark {
                surfaces = vec![("dialog", &p.on_dark, v.window_fill), ("window", &p.on_dark, v.panel_fill)];
            }
            for r in [Region::Panels, Region::Status] {
                if let Some(rv) = region_visuals(s, r) {
                    surfaces.push((if r == Region::Panels { "panels" } else { "status bar" }, &p.on_dark, rv.panel_fill));
                }
            }
            for (name, t, bg) in &surfaces {
                check(s, &format!("text on {name}"), t.text, *bg, 7.0);
                check(s, &format!("hints on {name}"), t.weak, *bg, 7.0);
                for (c, n) in [(t.green, "green"), (t.blue, "blue"), (t.red, "red"), (t.orange, "orange")] {
                    check(s, &format!("{n} text on {name}"), c, *bg, 4.5);
                }
                check(s, &format!("text on a notice on {name}"), t.text, t.note, 7.0);
                check(s, &format!("orange on a notice on {name}"), t.orange, t.note, 4.5);
                check(s, &format!("red on a notice on {name}"), t.red, t.note, 4.5);
                check(s, &format!("text on an error notice on {name}"), t.text, t.error_bg, 7.0);
                check(s, &format!("found text on {name}"), t.text, t.find, 4.5);
                check(s, &format!("current found text on {name}"), t.text, t.find_current, 4.5);
                check(s, &format!("folder glyph on {name}"), t.folder_glyph, *bg, 3.0);
                check(s, &format!("archive glyph on {name}"), t.archive_glyph, *bg, 3.0);
            }
            let dt = if s == Scheme::Dark { &p.on_dark } else { &p.on_light };
            check(s, "dialog title", dt.bar.1, dt.bar.0, 7.0);
            check(s, "red dialog title", dt.danger_bar.1, dt.danger_bar.0, 7.0);
            check(s, "✕ on a hovered close button", dt.bar.1, dt.hover, 4.5);
            // Buttons: their text, and the icon of every action on them.
            let w = &v.widgets;
            for (st, n) in [(&w.inactive, "button"), (&w.hovered, "hovered button"), (&w.active, "pressed button")] {
                check(s, &format!("text of a {n}"), st.fg_stroke.color, st.weak_bg_fill, 4.5);
            }
            for (c, n) in [(dt.green, "green"), (dt.blue, "blue"), (dt.red, "red"), (dt.orange, "orange")] {
                check(s, &format!("{n} icon on a button"), c, w.inactive.weak_bg_fill, 3.0);
            }
            check(s, "text in a field", v.text_color(), v.extreme_bg_color, 7.0);
            check(s, "selected text", v.selection.stroke.color, v.selection.bg_fill, 4.5);
            check(s, "link", v.hyperlink_color, v.window_fill, 4.5);
            // The file list.
            let l = &p.list;
            let lt = if s == Scheme::Light { &p.on_light } else { &p.on_dark };
            let bgs: Vec<(String, Color32)> = match l.bg {
                Some(bg) => vec![("list".into(), bg)],
                None => {
                    let base = if s == Scheme::Dark { Color32::from_gray(10) } else { Color32::WHITE };
                    rolid_core::color::PASTEL_PRESETS
                        .iter()
                        .map(|(n, c)| (format!("list tinted {n}"), crate::app::blend(base, Color32::from_rgb(c.0, c.1, c.2), crate::app::LIST_TINT)))
                        .collect()
                }
            };
            let kinds: Vec<(String, Color32)> = crate::pane::kinds::FileKind::COLORED
                .iter()
                .filter_map(|&k| Some((format!("{k:?}"), k.default_color_of(l.kinds)?)))
                .chain([("names".into(), lt.text), ("other columns".into(), lt.weak), ("marked".into(), l.marked)])
                .collect();
            for (bn, bg) in &bgs {
                for (kn, c) in &kinds {
                    check(s, &format!("{kn} on {bn}"), *c, *bg, 4.5);
                }
                check(s, &format!("production stripe on {bn}"), l.stripe, *bg, 3.0);
                check(s, &format!("error text on {bn}"), lt.red, *bg, 4.5);
            }
            match l.cursor_text {
                Some(c) => check(s, "names on the cursor", c, l.cursor, 4.5),
                None => {
                    for (kn, c) in &kinds {
                        check(s, &format!("{kn} on the cursor"), *c, l.cursor, 4.5);
                    }
                }
            }
            match l.cursor_marked {
                Some((bg, fg)) => check(s, "a marked name on the cursor", fg, bg, 4.5),
                None => check(s, "a marked name on the cursor", l.marked, l.cursor, 4.5),
            }
            for (n, pr) in [("active path row", l.path_active), ("inactive path row", l.path_inactive), ("production path row", l.production_path)] {
                if let Some((bg, fg)) = pr {
                    check(s, n, fg, bg, 4.5);
                }
            }
            check(s, "low space badge", l.space_low.1, l.space_low.0, 4.5);
            check(s, "critical space badge", l.space_crit.1, l.space_crit.0, 4.5);
            if let Some((bg, fg)) = p.status {
                check(s, "status bar", fg, bg, 7.0);
            }
            if let Some((bg, fg)) = p.pill {
                check(s, "version pill", fg, bg, 4.5);
            }
            if let Some(((bg, fg), (cbg, cfg))) = p.menu {
                check(s, "menu", fg, bg, 7.0);
                check(s, "chosen menu item", cfg, cbg, 7.0);
            }
            // Progress: the text over the fill and over the track (see `progress`).
            let sv = region_visuals(s, Region::Status).unwrap_or_else(|| v.clone());
            let (on_fill, on_track) = progress_text(&sv);
            check(s, "progress text on the fill", on_fill, sv.selection.bg_fill, 4.5);
            check(s, "progress text on the track", on_track, sv.extreme_bg_color, 4.5);
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn action_colors_are_readable() {
        // Icon colors on the light button background (≥ 3:1 for graphics).
        for c in [GREEN, BLUE, RED, ORANGE] {
            assert!(contrast(c, Color32::from_gray(230)) >= 3.0, "{c:?}");
        }
        assert_eq!(Role::Delete.icon(false), (icons::TRASH, RED));
        assert_eq!(Role::Overwrite.icon(false).0, icons::WARNING);
        assert_eq!(Role::Cancel.icon(false), (icons::X, RED));
    }
}

/// ADR 0028: every color comes from the palette. A color written in place
/// (`Color32::from_rgb(…)`, `from_gray(…)`, `Color32::BLACK`…) outside this
/// file shows up wrong in some scheme. Allowed: colors the user chose (tab
/// colors, own colors of file types), colors of image data and of syntax
/// highlighting, the QR code (black on white in every scheme), the drawn
/// icons of the bar above the panels (each with its own outline), text
/// measured but not painted, and the tests.
#[cfg(test)]
mod no_colors_in_place {
    /// (file, what may stay in it, why).
    const ALLOWED: &[(&str, &str, &str)] = &[
        ("app/menu.rs", "egui::Color32::WHITE", "the quiet zone of the QR code"),
        ("app/menu.rs", "egui::Color32::BLACK", "the modules of the QR code"),
        ("pane/navbar.rs", "Color32::from_rgb(r, g, b)", "drawn icons with their own outline"),
        ("pane/navbar.rs", "Color32::from_rgb(line.0, line.1, line.2)", "drawn icons with their own outline"),
        ("pane/navbar.rs", "Color32::from_gray(l)", "a drawn icon when disabled"),
        ("pane/kinds.rs", "Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)", "a color the user typed"),
        ("pane/kinds.rs", "Some(Color32::from_rgb(r, g, b))", "the default colors of file types, by scheme"),
        ("app.rs", "Color32::from_rgb(c.0, c.1, c.2)", "a tab color the user chose"),
        ("app.rs", "Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))", "a blend of two colors"),
        ("pane.rs", "Color32::from_rgb(c.0, c.1, c.2)", "a tab color the user chose"),
        ("app/viewer/text.rs", "Color32::from_rgb(s.rgb[0], s.rgb[1], s.rgb[2])", "syntax highlighting"),
        ("app/viewer/image.rs", "ColorImage::from_rgba_unmultiplied", "image data"),
        ("pane/thumbs.rs", "ColorImage::from_rgba_unmultiplied", "image data"),
    ];

    /// Code of a file without its tests (`#[cfg(test)] mod …` to the end).
    fn code(text: &str) -> &str {
        match text.find("#[cfg(test)]\nmod ") {
            Some(i) => &text[..i],
            None => text,
        }
    }

    #[test]
    #[ignore = "ADR 0028: tests first, not implemented yet"]
    fn every_color_comes_from_the_palette() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        let mut stack = vec![root.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    files.push(p);
                }
            }
        }
        let pattern = |l: &str| -> bool {
            ["from_rgb(", "from_rgba_premultiplied(", "from_rgba_unmultiplied(", "from_gray(", "from_white_alpha(", "from_black_alpha("]
                .iter()
                .any(|p| l.contains(p))
                || ["::BLACK", "::WHITE", "::GRAY", "::RED", "::GREEN", "::BLUE", "::YELLOW", "::LIGHT_", "::DARK_"]
                    .iter()
                    .any(|p| l.contains(&format!("Color32{p}")))
        };
        let mut bad = Vec::new();
        for f in files {
            let rel = f.strip_prefix(&root).unwrap().to_string_lossy().into_owned();
            if rel == "look.rs" || rel.ends_with("_tests.rs") || rel.starts_with("bench") || rel == "fuzz_mutate.rs" {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap();
            for (n, l) in code(&text).lines().enumerate() {
                let t = l.trim();
                if t.starts_with("//") || !pattern(t) {
                    continue;
                }
                // Text that is only measured: its color is never seen.
                if t.contains("layout_no_wrap(") && !t.contains("painter.galley") && (t.contains(".size()") || t.contains("Color32::WHITE).size")) {
                    continue;
                }
                if t.contains("p.image(") || t.contains("Color32::WHITE);") && t.contains("image") {
                    continue;
                }
                if ALLOWED.iter().any(|(file, what, _)| *file == rel && t.contains(what)) {
                    continue;
                }
                bad.push(format!("{rel}:{}: {t}", n + 1));
            }
        }
        assert!(bad.is_empty(), "colors written in place (take them from look::palette):\n{}", bad.join("\n"));
    }
}
