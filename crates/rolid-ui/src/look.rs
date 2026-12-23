//! Look of dialogs and popups: a dark border around every window, popup and
//! menu (the soft shadow stays), black text with darker hints (contrast ≥ 7:1,
//! the same inverted in dark mode), and one kind of dialog button – taller,
//! with a colored icon per action; the Enter button has a thicker border
//! (inspired by Double Commander). Text is hinted and drawn on whole pixels.

use eframe::egui::{self, Color32, Response, RichText, Stroke, Theme, Ui, Vec2};

use crate::icons;

/// Text and hints in light mode.
const TEXT_LIGHT: Color32 = Color32::BLACK;
const WEAK_LIGHT: Color32 = Color32::from_rgb(0x4a, 0x4a, 0x4a);
/// The same contrast in dark mode.
const TEXT_DARK: Color32 = Color32::WHITE;
const WEAK_DARK: Color32 = Color32::from_rgb(0xb8, 0xb8, 0xb8);
/// Border of windows, dialogs, popups and menus.
pub const BORDER_WIDTH: f32 = 1.5;

// ------------------------------------------------------------ color schemes

/// The scheme being drawn (ADR 0028); "by the system" is already resolved.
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
        match choice {
            C::System if system_dark == Some(true) => Scheme::Dark,
            C::System | C::Light => Scheme::Light,
            C::Dark => Scheme::Dark,
            C::Far => Scheme::Far,
        }
    }
}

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

/// How the default colors of file types are chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KindLook {
    Light,
    Dark,
    Far,
}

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
    /// Free space under the warning and under the critical threshold.
    pub space_low: Badge,
    pub space_crit: Badge,
}

/// A badge of a level (free space, disk health): its usual colors and the
/// turned ones for a row on which the usual fill cannot be seen ([`badge_on`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Badge {
    pub normal: Surface,
    pub inverse: Surface,
}

/// A bar with its own surface (fill, text).
pub type Surface = (Color32, Color32);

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
    // Darker than up to 0.9.3 (#b88600 was 2.6 : 1 on the drop-down).
    folder_glyph: Color32::from_rgb(0x9a, 0x70, 0x00),
    archive_glyph: Color32::from_rgb(0x8a, 0x55, 0x22),
};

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

/// Low and very low free space in light and dark: amber and red, turned
/// (dark brown with amber text, white with red text) on a row on which they
/// cannot be seen. Amber is light enough for 3 : 1 on the strong path rows
/// made from any tab color (#F59E0B up to 0.9.4 was 2.5 : 1 on some).
const LOW_BADGE: Badge = Badge {
    normal: (Color32::from_rgb(0xff, 0xcc, 0x33), Color32::from_rgb(0x2b, 0x1a, 0x00)),
    inverse: (Color32::from_rgb(0x2b, 0x1a, 0x00), Color32::from_rgb(0xff, 0xcc, 0x33)),
};
const CRIT_BADGE: Badge = Badge {
    normal: (Color32::from_rgb(0xc6, 0x28, 0x28), Color32::WHITE),
    inverse: (Color32::WHITE, Color32::from_rgb(0xc6, 0x28, 0x28)),
};

/// The surface of the dark window under the tab strips (egui's dark panel).
const DARK_PANEL: Color32 = Color32::from_gray(27);
/// How much of the tab color the strip of the dark scheme gets: a hint.
const DARK_STRIP_HINT: f32 = 0.10;
/// How much of the tab color an inactive tab of the dark scheme gets.
const DARK_TAB_TINT: f32 = 0.35;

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
        space_low: LOW_BADGE,
        space_crit: CRIT_BADGE,
    },
    status: None,
    pill: None,
    menu: None,
};

/// The dark scheme: the dark branches the code had, now reachable.
pub static DARK: Palette = Palette {
    scheme: Scheme::Dark,
    dark: true,
    on_light: LIGHT_TONES,
    on_dark: DARK_TONES,
    list: ListColors {
        bg: None,
        cursor: Color32::from_rgb(20, 60, 90),
        cursor_text: None,
        cursor_marked: None,
        marked: Color32::from_rgb(255, 140, 140),
        kinds: KindLook::Dark,
        own_kind_colors: false,
        path_active: None,
        path_inactive: None,
        frame: None,
        // The red of the light scheme was 2.0–2.2 : 1 on the dark lists (owner, 0.9.4: #FF5555).
        stripe: Color32::from_rgb(0xFF, 0x55, 0x55),
        production_path: None,
        space_low: LOW_BADGE,
        space_crit: CRIT_BADGE,
    },
    status: None,
    pill: None,
    menu: None,
};

/// FAR (ADR 0028, the colors the owner approved).
mod far {
    use eframe::egui::Color32;
    pub const NAVY: Color32 = Color32::from_rgb(0x00, 0x00, 0x80);
    /// Buttons and frames in the navy panels.
    pub const NAVY_BUTTON: Color32 = Color32::from_rgb(0x00, 0x00, 0xA8);
    pub const NAVY_HOVER: Color32 = Color32::from_rgb(0x00, 0x00, 0xD0);
    pub const CYAN: Color32 = Color32::from_rgb(0x00, 0xAA, 0xAA);
    pub const CYAN_HOVER: Color32 = Color32::from_rgb(0x55, 0xFF, 0xFF);
    pub const CYAN_PRESSED: Color32 = Color32::from_rgb(0x00, 0x8B, 0x8B);
    pub const NAME: Color32 = Color32::from_rgb(0x55, 0xFF, 0xFF);
    pub const COLUMNS: Color32 = Color32::from_rgb(0x2A, 0xC8, 0xC8);
    pub const YELLOW: Color32 = Color32::from_rgb(0xFF, 0xFF, 0x55);
    pub const GREY: Color32 = Color32::from_rgb(0xC0, 0xC0, 0xC0);
    pub const HINT: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
    pub const BLACK: Color32 = Color32::BLACK;
    pub const WHITE: Color32 = Color32::WHITE;
    pub const RED: Color32 = Color32::from_rgb(0xAA, 0x00, 0x00);
    pub const DARK_RED: Color32 = Color32::from_rgb(0x80, 0x00, 0x00);
    pub const LIGHT_RED: Color32 = Color32::from_rgb(0xFF, 0x55, 0x55);
    pub const AMBER: Color32 = Color32::from_rgb(0xFF, 0xAA, 0x00);
    pub const LIGHT_GREEN: Color32 = Color32::from_rgb(0x55, 0xFF, 0x55);
    pub const MAGENTA: Color32 = Color32::from_rgb(0xFF, 0x55, 0xFF);
    pub const PEACH: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x6C);
}

/// FAR: the grey dialogs.
const FAR_DIALOG_TONES: Tones = Tones {
    text: far::BLACK,
    weak: far::HINT,
    // Dark enough for 4.5 : 1 on the grey and 3 : 1 on a cyan button.
    green: Color32::from_rgb(0x00, 0x4D, 0x1A),
    blue: far::NAVY,
    red: Color32::from_rgb(0x8B, 0x00, 0x00),
    orange: Color32::from_rgb(0x6E, 0x33, 0x00),
    bar: (far::CYAN, far::BLACK),
    danger_bar: (far::RED, far::WHITE),
    hover: far::CYAN_HOVER,
    outline: far::BLACK,
    note: Color32::from_rgb(0xFF, 0xFF, 0xAA),
    error_bg: Color32::from_rgb(0xFF, 0xC8, 0xC8),
    find: far::YELLOW,
    find_current: far::AMBER,
    checker: (Color32::from_rgb(0xB0, 0xB0, 0xB0), Color32::from_rgb(0xC8, 0xC8, 0xC8)),
    folder_glyph: Color32::from_rgb(0x6E, 0x50, 0x00),
    archive_glyph: Color32::from_rgb(0x6E, 0x33, 0x00),
};

/// FAR: the navy panels and the black bar at the bottom.
const FAR_PANEL_TONES: Tones = Tones {
    text: far::NAME,
    weak: far::COLUMNS,
    green: far::LIGHT_GREEN,
    blue: far::YELLOW,
    red: far::LIGHT_RED,
    orange: far::AMBER,
    bar: (far::CYAN, far::BLACK),
    danger_bar: (far::RED, far::WHITE),
    hover: far::NAVY_HOVER,
    outline: far::CYAN,
    note: Color32::from_rgb(0x00, 0x00, 0x50),
    error_bg: Color32::from_rgb(0x50, 0x00, 0x00),
    find: Color32::from_rgb(0x00, 0x6D, 0x77),
    find_current: Color32::from_rgb(0x8A, 0x4B, 0x00),
    checker: (Color32::from_rgb(0x00, 0x00, 0x60), Color32::from_rgb(0x00, 0x00, 0x90)),
    folder_glyph: far::YELLOW,
    archive_glyph: far::PEACH,
};

pub static FAR: Palette = Palette {
    scheme: Scheme::Far,
    dark: false,
    on_light: FAR_DIALOG_TONES,
    on_dark: FAR_PANEL_TONES,
    list: ListColors {
        bg: Some(far::NAVY),
        cursor: far::CYAN,
        cursor_text: Some(far::BLACK),
        cursor_marked: Some((Color32::from_rgb(0x00, 0x6D, 0x77), far::YELLOW)),
        marked: far::YELLOW,
        kinds: KindLook::Far,
        own_kind_colors: false,
        path_active: Some((far::CYAN, far::BLACK)),
        path_inactive: Some((far::NAVY, far::NAME)),
        frame: Some(far::CYAN),
        stripe: far::LIGHT_RED,
        production_path: Some((far::RED, far::WHITE)),
        // Amber on the navy and the red row, black with amber text on the cyan one.
        space_low: Badge { normal: (far::AMBER, far::BLACK), inverse: (far::BLACK, far::AMBER) },
        // White with red text on the navy and the red row, dark red on the cyan one
        // (#AA0000 of the palette is under 3 : 1 on all three).
        space_crit: Badge { normal: (far::WHITE, far::RED), inverse: (far::DARK_RED, far::WHITE) },
    },
    status: Some((far::BLACK, far::NAME)),
    pill: Some((far::CYAN, far::BLACK)),
    menu: Some(((far::CYAN, far::BLACK), (far::BLACK, far::WHITE))),
};

/// The names of FAR: folders white, programs green, archives magenta,
/// images and media peach, the rest in the color of names.
pub fn far_kind_color(k: crate::pane::kinds::FileKind) -> Option<Color32> {
    use crate::pane::kinds::FileKind as K;
    match k {
        K::Folder => Some(far::WHITE),
        K::Executable => Some(far::LIGHT_GREEN),
        K::Archive => Some(far::MAGENTA),
        K::Image | K::Audio | K::Video => Some(far::PEACH),
        K::Symlink | K::Code | K::Text | K::Document | K::Other => None,
    }
}

/// The palette of a scheme.
pub fn palette_of(s: Scheme) -> &'static Palette {
    match s {
        Scheme::Light => &LIGHT,
        Scheme::Dark => &DARK,
        Scheme::Far => &FAR,
    }
}

fn scheme_id() -> egui::Id {
    egui::Id::unique("rolid-color-scheme")
}

/// The scheme being drawn (light until one is set).
pub fn scheme(ctx: &egui::Context) -> Scheme {
    ctx.data(|d| d.get_temp(scheme_id())).unwrap_or_default()
}

/// The palette being drawn.
pub fn palette(ctx: &egui::Context) -> &'static Palette {
    palette_of(scheme(ctx))
}

/// The tones of the dialogs and windows (where there is no `Ui` yet).
pub fn dialog_tones(ctx: &egui::Context) -> &'static Tones {
    let p = palette(ctx);
    if p.dark {
        &p.on_dark
    } else {
        &p.on_light
    }
}

/// A pill of its own (the disk health badge without a warning): a white fill
/// with the light tones on it, in every scheme.
pub const PILL: Color32 = Color32::from_rgba_premultiplied(230, 230, 230, 230);
/// Its icon when the health is not known (3 : 1 on the pill, as an icon).
pub const PILL_UNKNOWN: Color32 = Color32::from_gray(120);
/// Its icon when the disk is fine.
pub const PILL_OK: Color32 = GREEN;

/// Badges of dragging and dropping, the same in every scheme (white text
/// on them at least 4.5 : 1): a drop that goes, one that is refused, the
/// number of items at the pointer; the folder row a drop goes into.
pub const DROP_OK: Color32 = Color32::from_rgb(30, 130, 60);
/// Up to 0.9.3 gray 120 (4.4 : 1 with white).
pub const DROP_REFUSED: Color32 = Color32::from_gray(105);
pub const DRAG_COUNT: Color32 = Color32::from_rgb(40, 90, 170);
pub const BADGE_TEXT: Color32 = Color32::WHITE;
pub const DROP_ROW_FILL: Color32 = Color32::from_rgba_premultiplied(30, 110, 45, 120);
pub const DROP_ROW_EDGE: Color32 = Color32::from_rgb(20, 150, 50);

/// The tones for the surface `ui` draws on.
pub fn tones(ui: &Ui) -> &'static Tones {
    let p = palette(ui.ctx());
    if ui.visuals().dark_mode {
        &p.on_dark
    } else {
        &p.on_light
    }
}

/// Draw `s` from now on: the visuals of egui and the palette. Only the
/// colors change: the text options (hinting, the contrast of the font) stay.
pub fn set_scheme(ctx: &egui::Context, s: Scheme) {
    let before = ctx.data(|d| d.get_temp::<Scheme>(scheme_id()));
    if before != Some(s) {
        tracing::info!("color scheme: {:?}", palette_of(s).scheme);
    }
    ctx.data_mut(|d| d.insert_temp(scheme_id(), s));
    let theme = if palette_of(s).dark { Theme::Dark } else { Theme::Light };
    // The light slot holds the light or the FAR dialogs, the dark one the dark scheme.
    if before != Some(s) {
        ctx.style_mut_of(theme, |st| {
            let options = st.visuals.text_options;
            st.visuals = visuals_of(s);
            st.visuals.text_options = options;
        });
    }
    if ctx.theme() != theme {
        ctx.set_theme(theme);
    }
}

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

/// The visuals of the windows and dialogs of a scheme.
pub fn visuals_of(s: Scheme) -> egui::Visuals {
    match s {
        Scheme::Light => {
            let mut v = egui::Visuals::light();
            tune(&mut v, false);
            v
        }
        Scheme::Dark => {
            let mut v = egui::Visuals::dark();
            tune(&mut v, true);
            v
        }
        Scheme::Far => far_dialogs(),
    }
}

/// Text color of every state of the widgets.
fn ink(v: &mut egui::Visuals, text: Color32, weak: Color32) {
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.fg_stroke.color = text;
    }
    v.weak_text_color = Some(weak);
    v.override_text_color = None;
}

/// One state of the widgets: fill (both kinds) and text.
fn state(w: &mut egui::style::WidgetVisuals, fill: Color32, text: Color32) {
    w.bg_fill = fill;
    w.weak_bg_fill = fill;
    w.fg_stroke.color = text;
}

/// FAR: grey dialogs and windows, cyan fields and buttons.
fn far_dialogs() -> egui::Visuals {
    let t = &FAR_DIALOG_TONES;
    let mut v = egui::Visuals::light();
    tune(&mut v, false);
    v.disabled_alpha = 0.7;
    v.window_fill = far::GREY;
    v.panel_fill = far::GREY;
    v.faint_bg_color = Color32::from_rgb(0xB4, 0xB4, 0xB4);
    v.extreme_bg_color = far::CYAN;
    v.text_edit_bg_color = Some(far::CYAN);
    v.code_bg_color = Color32::from_rgb(0xA8, 0xA8, 0xA8);
    v.window_stroke = Stroke::new(BORDER_WIDTH, far::BLACK);
    v.hyperlink_color = far::NAVY;
    v.selection.bg_fill = far::NAVY;
    v.selection.stroke = Stroke::new(1.0, far::WHITE);
    v.warn_fg_color = t.orange;
    v.error_fg_color = t.red;
    ink(&mut v, t.text, t.weak);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = far::GREY;
    w.noninteractive.weak_bg_fill = far::GREY;
    w.noninteractive.bg_stroke.color = Color32::from_rgb(0x70, 0x70, 0x70);
    state(&mut w.inactive, far::CYAN, far::BLACK);
    state(&mut w.hovered, far::CYAN_HOVER, far::BLACK);
    w.hovered.bg_stroke.color = far::BLACK;
    state(&mut w.active, far::CYAN_PRESSED, far::BLACK);
    w.active.bg_stroke.color = far::BLACK;
    state(&mut w.open, far::CYAN, far::BLACK);
    v.text_cursor.stroke.color = far::BLACK;
    same_geometry(&mut v.widgets);
    v
}

/// FAR: a dark surface (the panels navy, the bar at the bottom black).
fn far_dark(fill: Color32) -> egui::Visuals {
    let t = &FAR_PANEL_TONES;
    let mut v = egui::Visuals::dark();
    tune(&mut v, true);
    v.window_fill = fill;
    v.panel_fill = fill;
    v.faint_bg_color = fill;
    v.extreme_bg_color = far::NAVY;
    v.text_edit_bg_color = Some(far::NAVY);
    v.code_bg_color = far::NAVY_BUTTON;
    v.window_stroke = Stroke::new(BORDER_WIDTH, far::CYAN);
    v.hyperlink_color = far::YELLOW;
    v.selection.bg_fill = far::CYAN;
    v.selection.stroke = Stroke::new(1.0, far::BLACK);
    v.warn_fg_color = t.orange;
    v.error_fg_color = t.red;
    ink(&mut v, t.text, t.weak);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = fill;
    w.noninteractive.weak_bg_fill = fill;
    w.noninteractive.bg_stroke.color = far::CYAN;
    state(&mut w.inactive, far::NAVY_BUTTON, far::NAME);
    w.inactive.bg_stroke.color = far::CYAN;
    state(&mut w.hovered, far::NAVY_HOVER, far::WHITE);
    w.hovered.bg_stroke.color = far::CYAN;
    state(&mut w.active, far::CYAN, far::BLACK);
    state(&mut w.open, far::CYAN, far::BLACK);
    v.text_cursor.stroke.color = far::NAME;
    same_geometry(&mut v.widgets);
    v
}

/// FAR: the cyan menu bar and menus, the chosen item black.
fn far_menu() -> egui::Visuals {
    let mut v = far_dialogs();
    v.window_fill = far::CYAN;
    v.panel_fill = far::CYAN;
    // Key names in the text color of their item: black, white on the chosen one
    // (egui takes the color of the widget for this one).
    v.weak_text_color = Some(Color32::PLACEHOLDER);
    v.selection.bg_fill = far::BLACK;
    v.selection.stroke = Stroke::new(1.0, far::WHITE);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = far::CYAN;
    w.noninteractive.weak_bg_fill = far::CYAN;
    w.noninteractive.bg_stroke.color = Color32::from_rgb(0x00, 0x55, 0x55);
    // Check boxes in a menu: a grey box with a black mark.
    state(&mut w.inactive, far::GREY, far::BLACK);
    state(&mut w.hovered, far::BLACK, far::WHITE);
    state(&mut w.active, far::BLACK, far::WHITE);
    state(&mut w.open, far::BLACK, far::WHITE);
    v
}

/// The visuals of a region of a scheme; `None` = as the window.
pub fn region_visuals(s: Scheme, r: Region) -> Option<egui::Visuals> {
    // Only FAR has surfaces of its own.
    let p = palette_of(s);
    match r {
        Region::Panels => p.list.bg.map(far_dark),
        Region::Status => p.status.map(|(fill, _)| far_dark(fill)),
        Region::Menu => p.menu.map(|_| far_menu()),
    }
}

/// Give `ui` the visuals of `r` (nothing in schemes without a surface for
/// it). The text options (hinting, the contrast of the font for a light or
/// a dark surface) follow the surface.
pub fn region(ui: &mut Ui, r: Region) {
    if let Some(mut v) = region_visuals(scheme(ui.ctx()), r) {
        let mut options = ui.visuals().text_options;
        if v.dark_mode != ui.visuals().dark_mode {
            options.color_transfer_function = crate::fonts::transfer(crate::fonts::contrast(), v.dark_mode);
        }
        v.text_options = options;
        *ui.visuals_mut() = v;
    }
}

/// The fill of a region (for the frame of its panel); `None` = as the window.
pub fn region_fill(ctx: &egui::Context, r: Region) -> Option<Color32> {
    region_visuals(scheme(ctx), r).map(|v| v.panel_fill)
}

const MENU_WEAK_DARK: Color32 = Color32::from_rgb(0xd4, 0xd4, 0xd4);

/// Something in a menu that has no fill of its own under the pointer (a check
/// box, a radio button, a heading that opens): in FAR its text stays black, the
/// white of a chosen item is for its black fill only.
pub fn unfilled<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        if palette(ui.ctx()).menu.is_some() {
            let w = &mut ui.visuals_mut().widgets;
            for s in [&mut w.hovered, &mut w.active, &mut w.open] {
                state(s, far::WHITE, far::BLACK);
            }
        }
        add(ui)
    })
    .inner
}

/// The chosen row of a list over the panels (fill, text): as the cursor row
/// where the scheme has one with its own text color (FAR: cyan with black),
/// else as selected text.
pub fn chosen_row(ui: &Ui) -> Surface {
    let l = &palette(ui.ctx()).list;
    let s = &ui.visuals().selection;
    l.cursor_text.map_or((s.bg_fill, s.stroke.color), |text| (l.cursor, text))
}

/// The style of menus and context menus: the menu surface of the scheme
/// (FAR: cyan) with egui's menu look.
pub fn menu_style(ctx: &egui::Context) -> egui::style::StyleModifier {
    let v = region_visuals(scheme(ctx), Region::Menu);
    let options = ctx.global_style().visuals.text_options;
    egui::style::StyleModifier::from(move |s: &mut egui::Style| {
        if let Some(v) = &v {
            s.visuals = v.clone();
            s.visuals.text_options = options;
        } else if s.visuals.dark_mode {
            // Key names also on a checked item (#B8B8B8 was 3.7 : 1).
            s.visuals.weak_text_color = Some(MENU_WEAK_DARK);
        }
        egui::containers::menu::menu_style(s);
    })
}

/// `color` when it can be seen on `bg` (3 : 1, as for icons), else `fallback`.
pub fn seen_on(color: Color32, bg: Color32, fallback: Color32) -> Color32 {
    if contrast(color, bg) >= 3.0 {
        color
    } else {
        fallback
    }
}

/// The text of a progress bar over its fill and over its track: the text
/// color of the surface where that reads, else black or white.
pub fn progress_text(v: &egui::Visuals) -> (Color32, Color32) {
    let best = |bg: Color32| {
        [v.text_color(), v.selection.stroke.color, Color32::BLACK, Color32::WHITE]
            .into_iter()
            .find(|c| contrast(*c, bg) >= 4.5)
            .unwrap_or(Color32::BLACK)
    };
    (best(v.selection.bg_fill), best(v.extreme_bg_color))
}

/// A progress bar whose text can be read over the fill and over the track
/// (each part in its own color). `fill` = a color of its own for the fill.
pub fn progress(ui: &mut Ui, frac: f32, text: impl Into<String>, width: f32, fill: Option<Color32>) -> Response {
    let h = ui.spacing().interact_size.y;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let mut v = ui.visuals().clone();
    if let Some(f) = fill {
        v.selection.bg_fill = f;
    }
    let (on_fill, on_track) = progress_text(&v);
    let p = ui.painter();
    let r = rect.height() / 2.0;
    p.rect_filled(rect, r, v.extreme_bg_color);
    let split = rect.left() + rect.width() * frac.clamp(0.0, 1.0);
    let done = egui::Rect::from_min_max(rect.min, egui::pos2(split, rect.bottom()));
    if done.width() > 0.0 {
        p.rect_filled(done, r, v.selection.bg_fill);
    }
    let text = text.into();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let galley = p.layout_no_wrap(text.clone(), font.clone(), on_track);
    let pos = egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0);
    let right = egui::Rect::from_min_max(egui::pos2(split, rect.top()), rect.max).intersect(rect);
    p.with_clip_rect(right.intersect(p.clip_rect())).galley(pos, galley, on_track);
    let galley = p.layout_no_wrap(text, font, on_fill);
    p.with_clip_rect(done.intersect(p.clip_rect())).galley(pos, galley, on_fill);
    resp
}

/// The path row made from the tab color (light and dark): the active panel
/// gets a strong, saturated version of the tab color with white text, the
/// inactive one a muted one with dark (light in dark mode) text.
pub fn path_row(accent: Color32, active: bool, dark: bool) -> (Color32, Color32) {
    use egui::ecolor::HsvaGamma;
    let t = HsvaGamma::from(accent);
    let hsv = |s: f32, v: f32| -> Color32 { HsvaGamma { h: t.h, s, v, a: 1.0 }.into() };
    if active {
        let s = if t.s < 0.05 { 0.0 } else { (t.s * 3.0).clamp(0.6, 0.9) };
        (hsv(s, 0.42), Color32::WHITE)
    } else if dark {
        (hsv((t.s * 0.6).min(0.35), 0.25), Color32::from_gray(205))
    } else {
        (hsv((t.s * 0.5).min(0.18), 0.92), Color32::from_gray(60))
    }
}

/// The colors of a badge on a row with the fill `row`: the usual ones when
/// their fill is seen on the row (3 : 1), else the turned ones, else black or
/// white with the text that reads best on it.
pub fn badge_on(b: &Badge, row: Color32) -> Surface {
    for c in [b.normal, b.inverse] {
        if contrast(c.0, row) >= 3.0 {
            return c;
        }
    }
    let fill = if contrast(Color32::BLACK, row) >= contrast(Color32::WHITE, row) { Color32::BLACK } else { Color32::WHITE };
    let text = [b.normal.0, b.inverse.0, b.normal.1, b.inverse.1].into_iter().find(|c| contrast(*c, fill) >= 4.5);
    (fill, text.unwrap_or_else(|| text_for(fill)))
}

/// Black or white text, whichever reads better on `bg`; the soft black of the
/// tabs where it reads (≥ 4.5 : 1).
fn text_for(bg: Color32) -> Color32 {
    let soft = crate::pane::text_on(bg);
    if contrast(soft, bg) >= 4.5 {
        soft
    } else if contrast(Color32::BLACK, bg) >= contrast(Color32::WHITE, bg) {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

/// How a tab is drawn: its fill and text, its outline, and in FAR the
/// stripe in the tab color on top with the line under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabLook {
    pub fill: Color32,
    pub text: Color32,
    pub stroke: Stroke,
    /// The tab color as a stripe on the tab (color, the line between it and the tab).
    pub stripe: Option<(Color32, Color32)>,
}

/// A tab of the color `tab`, the active one of its panel or not. Light: the
/// tab in its color. Dark: the active tab in its color, the others dark with
/// some of it. FAR: navy with cyan text, the active one cyan with black text,
/// the tab color as a stripe on top with a line in the text color under it.
pub fn tab_look(s: Scheme, tab: Color32, active: bool) -> TabLook {
    let colored = |fill: Color32| {
        let text = text_for(fill);
        let stroke = if active { Stroke::new(2.0, text) } else { Stroke::new(1.0, text.gamma_multiply(0.35)) };
        TabLook { fill, text, stroke, stripe: None }
    };
    match s {
        Scheme::Light => colored(tab),
        Scheme::Dark if active => colored(tab),
        Scheme::Dark => colored(crate::app::blend(DARK_PANEL, tab, DARK_TAB_TINT)),
        Scheme::Far => {
            let (fill, text, stroke) =
                if active { (far::CYAN, far::BLACK, Stroke::new(1.0, far::BLACK)) } else { (far::NAVY, far::NAME, Stroke::new(1.0, far::CYAN)) };
            TabLook { fill, text, stroke, stripe: Some((far_stripe(tab, fill, text), text)) }
        }
    }
}

/// The tab color as a stripe on a FAR tab of the fill `fill` with a line of
/// `edge` under it: as it is when it is seen on the tab or on the line
/// (3 : 1), else brought towards white or black until it is seen on the line
/// (a dark red on the cyan tab: neither is 3 : 1).
fn far_stripe(tab: Color32, fill: Color32, edge: Color32) -> Color32 {
    if contrast(tab, fill) >= 3.0 || contrast(tab, edge) >= 3.0 {
        return tab;
    }
    let away = if contrast(Color32::WHITE, edge) >= contrast(Color32::BLACK, edge) { Color32::WHITE } else { Color32::BLACK };
    (1..=10)
        .map(|i| crate::app::blend(tab, away, i as f32 / 10.0))
        .find(|c| contrast(*c, edge) >= 3.0)
        .unwrap_or(away)
}

/// The strip of tabs above a panel and the frame around it, for the color
/// `tab` of its active tab: the tab color in light, dark with a hint of it
/// in dark (a pastel there shone in the dark window), navy in FAR.
pub fn tab_strip(s: Scheme, tab: Color32) -> Color32 {
    match s {
        Scheme::Light => tab,
        Scheme::Dark => crate::app::blend(DARK_PANEL, tab, DARK_STRIP_HINT),
        Scheme::Far => far::NAVY,
    }
}

/// The outline of a panel on its strip (`None` = none).
pub fn panel_outline(s: Scheme, tab: Color32, active: bool) -> Option<Stroke> {
    match (palette_of(s).list.frame, active) {
        (Some(line), active) => Some(Stroke::new(if active { 2.0 } else { 1.0 }, line)),
        // Dark: the line in the tab color, which shows it on the dark strip.
        (None, true) if s == Scheme::Dark => Some(Stroke::new(2.0, seen_on(tab, tab_strip(s, tab), WEAK_DARK))),
        (None, true) => Some(Stroke::new(2.0, crate::pane::text_on(tab).gamma_multiply(0.7))),
        (None, false) => None,
    }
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
    // Inactive texts stay 3 : 1 on every surface (egui's 0.5 was 2.4 : 1 for key names in light).
    v.disabled_alpha = if dark { 0.5 } else { 0.62 };
    // egui's light link blue is 2.8 : 1 on the window.
    if !dark {
        v.hyperlink_color = BLUE;
    }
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

const GREEN: Color32 = Color32::from_rgb(0x1b, 0x7a, 0x33);
const BLUE: Color32 = Color32::from_rgb(0x1f, 0x5f, 0xbf);
const RED: Color32 = Color32::from_rgb(0xc6, 0x28, 0x28);
/// Darker than up to 0.9.3 (#c25800 was 4.2 : 1 on the window).
const ORANGE: Color32 = Color32::from_rgb(0x9c, 0x46, 0x00);
const GREEN_D: Color32 = Color32::from_rgb(0x6c, 0xd6, 0x86);
const BLUE_D: Color32 = Color32::from_rgb(0x84, 0xb4, 0xff);
/// Lighter than up to 0.9.3 (#ff7a7a was 4.3 : 1 on a notice and on lists of some tab colors).
const RED_D: Color32 = Color32::from_rgb(0xff, 0x8a, 0x8a);
const ORANGE_D: Color32 = Color32::from_rgb(0xff, 0xa8, 0x4d);

impl Role {
    /// Icon and color, in the tones of the surface (see [`tones`]).
    pub fn icon(self, t: &Tones) -> (&'static str, Color32) {
        let (green, blue, red, orange, plain) = (t.green, t.blue, t.red, t.orange, t.text);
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
        let t = tones(ui);
        let (glyph, color) = self.role.icon(t);
        // An inactive button has no action color: it would be too pale.
        let color = if self.enabled { color } else { t.text };
        let mut text = self.text.size(crate::fonts::fs(14.5));
        if self.role == Role::Overwrite && self.enabled {
            // The warning color as text only where it reads on the button.
            let fill = ui.visuals().widgets.inactive.weak_bg_fill;
            if contrast(color, fill) >= 4.5 {
                text = text.color(color);
            }
        }
        let stroke = if self.default { Stroke::new(2.5, t.text) } else { Stroke::new(1.0, t.outline) };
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
        assert_eq!(l.space_low.normal, (rgb(0xFFAA00), rgb(0x000000)));
        // Very low space: #AA0000 of the approved palette is under 3 : 1 on the navy,
        // the cyan and the red row; white with red text, dark red on cyan (owner, 0.9.4).
        assert_eq!(l.space_crit, Badge { normal: (rgb(0xFFFFFF), rgb(0xAA0000)), inverse: (rgb(0x800000), rgb(0xFFFFFF)) });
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

    /// Tab colors: the presets and colors a user can type (dark, strong, grey,
    /// black, white, navy as the panels of FAR, cyan as its cursor).
    fn tab_colors() -> Vec<(String, Color32)> {
        rolid_core::color::PASTEL_PRESETS
            .iter()
            .map(|(n, c)| (n.to_string(), Color32::from_rgb(c.0, c.1, c.2)))
            .chain(
                [
                    ("own dark", Color32::from_rgb(0x20, 0x30, 0x40)),
                    ("own strong", Color32::from_rgb(0xE0, 0x10, 0x60)),
                    ("own grey", Color32::from_gray(128)),
                    ("own black", Color32::BLACK),
                    ("own white", Color32::WHITE),
                    ("own navy", far::NAVY),
                    ("own cyan", far::CYAN),
                    ("own red", far::RED),
                ]
                .map(|(n, c)| (n.to_string(), c)),
            )
            .collect()
    }

    /// Every path row a scheme can draw: from every tab color, active and not,
    /// and the row of a production server.
    fn path_rows(s: Scheme) -> Vec<(String, Surface)> {
        let l = &palette_of(s).list;
        let mut rows = Vec::new();
        for active in [true, false] {
            let own = if active { l.path_active } else { l.path_inactive };
            let state = if active { "active" } else { "inactive" };
            match own {
                Some(r) => rows.push((format!("{state} path row"), r)),
                None => {
                    for (n, c) in tab_colors() {
                        rows.push((format!("{state} path row of {n}"), path_row(c, active, palette_of(s).dark)));
                    }
                }
            }
        }
        if let Some(r) = l.production_path {
            rows.push(("production path row".into(), r));
        }
        rows
    }

    /// The stripe of a production server is a line that can be seen on every
    /// list: 3 : 1 in every scheme (the owner chose #FF5555 for the dark one).
    #[test]
    fn the_production_stripe_can_be_seen_on_every_list() {
        let mut bad = Vec::new();
        for s in [Scheme::Light, Scheme::Dark, Scheme::Far] {
            let l = &palette_of(s).list;
            let lists: Vec<(String, Color32)> = match l.bg {
                Some(bg) => vec![("list".into(), bg)],
                None => {
                    let base = if s == Scheme::Dark { Color32::from_gray(10) } else { Color32::WHITE };
                    tab_colors().into_iter().map(|(n, c)| (format!("list tinted {n}"), crate::app::blend(base, c, crate::app::LIST_TINT))).collect()
                }
            };
            for (n, bg) in lists {
                if contrast(l.stripe, bg) < 3.0 {
                    bad.push(format!("{s:?}: production stripe {} on {n} {} {:.2} : 1", hex(l.stripe), hex(bg), contrast(l.stripe, bg)));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// A badge of low and of very low space (and of the disk health) on any
    /// path row: its fill at least 3 : 1 against the row, its text at least
    /// 4.5 : 1 on the fill – an outline alone is not enough.
    #[test]
    fn badges_can_be_seen_on_every_row() {
        let mut bad = Vec::new();
        for s in [Scheme::Light, Scheme::Dark, Scheme::Far] {
            let l = &palette_of(s).list;
            for (rn, (row, text)) in path_rows(s) {
                if contrast(text, row) < 4.5 {
                    bad.push(format!("{s:?}: text of the {rn}: {} on {} {:.2}", hex(text), hex(row), contrast(text, row)));
                }
                for (bn, b) in [("low space", &l.space_low), ("critical space", &l.space_crit)] {
                    let (fill, ink) = badge_on(b, row);
                    let (f, t) = (contrast(fill, row), contrast(ink, fill));
                    if f < 3.0 || t < 4.5 {
                        bad.push(format!("{s:?}: {bn} badge on the {rn} ({}): fill {} {f:.2} : 1, text {} {t:.2} : 1", hex(row), hex(fill), hex(ink)));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// The tabs above a panel (the owner's finding in 0.9.4): in the dark
    /// scheme the strip and the frame are dark with at most a hint of the
    /// tab color; FAR draws its tabs navy with cyan text and the active one
    /// cyan with black text, the tab color only as a stripe on the tab. Every
    /// tab text can be read, and the stripe can be seen.
    #[test]
    fn tabs_follow_the_scheme() {
        let mut bad = Vec::new();
        let mut say = |m: String| bad.push(m);
        for s in [Scheme::Light, Scheme::Dark, Scheme::Far] {
            for (n, c) in tab_colors() {
                let strip = tab_strip(s, c);
                for active in [true, false] {
                    let t = tab_look(s, c, active);
                    let state = if active { "active" } else { "inactive" };
                    if contrast(t.text, t.fill) < 4.5 {
                        say(format!("{s:?}: text of the {state} tab {n}: {} on {} {:.2}", hex(t.text), hex(t.fill), contrast(t.text, t.fill)));
                    }
                    match s {
                        Scheme::Light => {
                            assert_eq!(t.fill, c, "light: the tab in its color");
                            assert_eq!(t.stripe, None);
                        }
                        Scheme::Dark => {
                            assert_eq!(t.stripe, None);
                            if active {
                                assert_eq!(t.fill, c, "dark: the active tab in its color");
                            } else if contrast(TEXT_DARK, t.fill) < 4.5 {
                                say(format!("dark: the inactive tab {n} is light: {}", hex(t.fill)));
                            }
                        }
                        Scheme::Far => {
                            let want = if active { (far::CYAN, far::BLACK) } else { (far::NAVY, far::NAME) };
                            if (t.fill, t.text) != want {
                                say(format!("far: the {state} tab {n} is {} / {}", hex(t.fill), hex(t.text)));
                            }
                            match t.stripe {
                                None => say(format!("far: the {state} tab {n} has no stripe")),
                                Some((stripe, edge)) => {
                                    // The presets as they are; an own color can be brought
                                    // towards white or black until it is seen.
                                    if stripe != c && !n.starts_with("own") {
                                        say(format!("far: the stripe of {n} is {}", hex(stripe)));
                                    }
                                    // Seen on the tab, or on a line that is seen on the tab.
                                    let seen = contrast(stripe, t.fill) >= 3.0 || (contrast(stripe, edge) >= 3.0 && contrast(edge, t.fill) >= 3.0);
                                    if !seen {
                                        say(format!("far: the stripe of {n} on the {state} tab: {:.2} on the tab, {:.2} on its line {}", contrast(stripe, t.fill), contrast(stripe, edge), hex(edge)));
                                    }
                                }
                            }
                        }
                    }
                }
                match s {
                    Scheme::Light => assert_eq!(strip, c, "light: the strip in the tab color"),
                    Scheme::Dark => {
                        // Dark: white text on it as on the window (≥ 12 : 1 = a dark surface).
                        if contrast(TEXT_DARK, strip) < 12.0 {
                            say(format!("dark: the strip of {n} is not dark: {} ({:.2} : 1 with white)", hex(strip), contrast(TEXT_DARK, strip)));
                        }
                        let active = panel_outline(s, c, true).expect("the active panel is outlined");
                        if contrast(active.color, strip) < 3.0 {
                            say(format!("dark: the outline of the active panel {n}: {:.2}", contrast(active.color, strip)));
                        }
                    }
                    Scheme::Far => assert_eq!(strip, far::NAVY, "far: the strip navy"),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn the_dark_strip_lies_on_the_dark_window() {
        assert_eq!(visuals_of(Scheme::Dark).panel_fill, DARK_PANEL);
    }

    #[test]
    fn action_colors_are_readable() {
        // Icon colors on the light button background (≥ 3:1 for graphics).
        for c in [GREEN, BLUE, RED, ORANGE] {
            assert!(contrast(c, Color32::from_gray(230)) >= 3.0, "{c:?}");
        }
        assert_eq!(Role::Delete.icon(&LIGHT_TONES), (icons::TRASH, RED));
        assert_eq!(Role::Overwrite.icon(&LIGHT_TONES).0, icons::WARNING);
        assert_eq!(Role::Cancel.icon(&LIGHT_TONES), (icons::X, RED));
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
        ("pane/navbar.rs", "let slash = if enabled", "the slash of the drawn root folder icon"),
        ("pane/kinds.rs", "Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)", "a color the user typed"),
        ("pane/kinds.rs", "Some(Color32::from_rgb(r, g, b))", "the default colors of file types, by scheme"),
        ("app.rs", "Color32::from_rgb(c.0, c.1, c.2)", "a tab color the user chose"),
        ("app.rs", "Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))", "a blend of two colors"),
        ("pane.rs", "Color32::from_rgb(c.0, c.1, c.2)", "a tab color the user chose"),
        ("app/viewer/text.rs", "Color32::from_rgb(s.rgb[0], s.rgb[1], s.rgb[2])", "syntax highlighting"),
        ("app/viewer/image.rs", "ColorImage::from_rgba_unmultiplied", "image data"),
        ("pane/thumbs.rs", "ColorImage::from_rgba_unmultiplied", "image data"),
        ("app/holiday_ui.rs", "ColorImage::from_rgba_unmultiplied", "the icon of the program as image data"),
    ];

    /// Code of a file without its tests (`#[cfg(test)] mod … {` to the end;
    /// `#[cfg(test)] mod name;` only names a file of tests).
    fn code(text: &str) -> &str {
        let mut from = 0;
        while let Some(i) = text[from..].find("#[cfg(test)]\nmod ") {
            let at = from + i;
            let line_end = text[at + 18..].find('\n').map_or(text.len(), |e| at + 18 + e);
            if text[at..line_end].trim_end().ends_with('{') {
                return &text[..at];
            }
            from = line_end;
        }
        text
    }

    #[test]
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
