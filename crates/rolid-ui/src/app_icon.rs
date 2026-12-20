//! The icon of the program, drawn by the program (ADR 0029): the picture of
//! `packaging/rolidscp.svg` (a window with three tabs and two panels and an
//! arrow between them), and in the holiday season a golden star of Bethlehem
//! with a tail above it. Own drawing, nothing downloaded.

use eframe::egui;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// The size of the window icon (the desktop scales it for the task bar and Alt+Tab).
pub const WINDOW_ICON_PX: u32 = 128;

/// The icon as RGBA (not premultiplied), `px` × `px`, with the star or without.
pub fn rgba(px: u32, star: bool) -> Vec<u8> {
    let mut pm = Pixmap::new(px, px).expect("a size above 0");
    let unit = px as f32 / 64.0;
    let base = Transform::from_scale(unit, unit);
    if star {
        // The picture smaller, down and to the left; the star with its tail above it.
        window(&mut pm, base.pre_translate(-0.56, 17.76).pre_scale(0.78, 0.78));
        tail(&mut pm, base);
        bethlehem(&mut pm, base, px);
    } else {
        window(&mut pm, base);
    }
    pm.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    }).collect()
}

/// The window icon for egui.
pub fn icon_data(px: u32, star: bool) -> egui::IconData {
    egui::IconData { rgba: rgba(px, star), width: px, height: px }
}

fn hex(v: u32) -> Color {
    Color::from_rgba8((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

fn paint(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(c);
    p.anti_alias = true;
    p
}

/// A rounded rectangle in the units of the 64 × 64 picture.
fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> tiny_skia::Path {
    let mut b = PathBuilder::new();
    // The corners as quadratic curves (close enough to arcs at these sizes).
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.quad_to(x + w, y, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.quad_to(x + w, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.quad_to(x, y + h, x, y + h - r);
    b.line_to(x, y + r);
    b.quad_to(x, y, x + r, y);
    b.close();
    b.finish().expect("a rectangle")
}

/// The picture of `packaging/rolidscp.svg`.
fn window(pm: &mut Pixmap, t: Transform) {
    let frame = 0x3b4252;
    let fill = |pm: &mut Pixmap, path: &tiny_skia::Path, c: u32| pm.fill_path(path, &paint(hex(c)), FillRule::Winding, t, None);
    fill(pm, &rounded(2.0, 6.0, 60.0, 52.0, 7.0), frame);
    fill(pm, &rounded(6.0, 10.0, 16.0, 7.0, 2.0), 0xFFD1DC);
    fill(pm, &rounded(24.0, 10.0, 16.0, 7.0, 2.0), 0xC1F0D6);
    fill(pm, &rounded(42.0, 10.0, 16.0, 7.0, 2.0), 0xC9E2FF);
    fill(pm, &rounded(6.0, 20.0, 25.0, 34.0, 3.0), 0xFFF7B8);
    fill(pm, &rounded(33.0, 20.0, 25.0, 34.0, 3.0), 0xDCD3FF);
    let mut b = PathBuilder::new();
    b.move_to(14.0, 37.0);
    b.line_to(42.0, 37.0);
    b.move_to(36.0, 31.0);
    b.line_to(42.0, 37.0);
    b.line_to(36.0, 43.0);
    let arrow = b.finish().expect("the arrow");
    let stroke = Stroke { width: 3.5, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
    pm.stroke_path(&arrow, &paint(hex(frame)), &stroke, t, None);
}

/// The center of the star and the length of its long and short rays (units of 64).
const STAR: (f32, f32) = (49.0, 14.5);
const LONG: f32 = 13.0;
const SHORT: f32 = 7.0;
const INNER: f32 = 3.6;

/// The tail: a narrowing band of light from the star to the left, fading out.
fn tail(pm: &mut Pixmap, t: Transform) {
    let (cx, cy) = STAR;
    let mut b = PathBuilder::new();
    b.move_to(cx - 1.0, cy - 4.5);
    b.quad_to(26.0, 4.0, 2.5, 3.0);
    b.quad_to(25.0, 9.5, cx - 1.0, cy + 4.5);
    b.close();
    let path = b.finish().expect("the tail");
    let stops = vec![
        tiny_skia::GradientStop::new(0.0, Color::from_rgba8(0xFF, 0xD5, 0x4A, 235)),
        tiny_skia::GradientStop::new(0.55, Color::from_rgba8(0xFF, 0xC8, 0x2E, 150)),
        tiny_skia::GradientStop::new(1.0, Color::from_rgba8(0xFF, 0xC8, 0x2E, 0)),
    ];
    let shader = tiny_skia::LinearGradient::new(
        tiny_skia::Point::from_xy(cx, cy),
        tiny_skia::Point::from_xy(2.5, 3.0),
        stops,
        tiny_skia::SpreadMode::Pad,
        Transform::identity(),
    )
    .expect("a gradient");
    let paint = Paint { shader, anti_alias: true, ..Default::default() };
    pm.fill_path(&path, &paint, FillRule::Winding, t, None);
}

/// The star of Bethlehem: eight rays, the four long ones up, down and to the
/// sides, golden from a light middle, with a brown line around it so that it
/// is seen on a light panel too.
fn bethlehem(pm: &mut Pixmap, t: Transform, px: u32) {
    let (cx, cy) = STAR;
    let mut b = PathBuilder::new();
    for i in 0..16 {
        let a = std::f32::consts::PI / 8.0 * i as f32 - std::f32::consts::FRAC_PI_2;
        let r = match i % 4 {
            0 => LONG,
            2 => SHORT,
            _ => INNER,
        };
        let (x, y) = (cx + r * a.cos(), cy + r * a.sin());
        if i == 0 {
            b.move_to(x, y);
        } else {
            b.line_to(x, y);
        }
    }
    b.close();
    let path = b.finish().expect("the star");
    let stops = vec![
        tiny_skia::GradientStop::new(0.0, hex(0xFFF8D0)),
        tiny_skia::GradientStop::new(0.35, hex(0xFFD23C)),
        tiny_skia::GradientStop::new(1.0, hex(0xF0A500)),
    ];
    let shader = tiny_skia::RadialGradient::new(
        tiny_skia::Point::from_xy(cx, cy),
        tiny_skia::Point::from_xy(cx, cy),
        LONG,
        stops,
        tiny_skia::SpreadMode::Pad,
        Transform::identity(),
    )
    .expect("a gradient");
    let fill = Paint { shader, anti_alias: true, ..Default::default() };
    // The line at least about a pixel wide at small sizes, thin at big ones.
    let width = (64.0 / px as f32 * 0.8).max(1.0);
    let line = Stroke { width, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
    pm.stroke_path(&path, &paint(hex(0x8A5A00)), &line, t, None);
    pm.fill_path(&path, &fill, FillRule::Winding, t, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pixels of the star: gold (much red and green, little blue). The
    /// picture itself has no such color (its lightest yellow has blue 184).
    fn gold(p: &[u8]) -> bool {
        p[3] > 128 && p[0] > 200 && p[1] > 130 && p[2] < 110
    }

    fn at(img: &[u8], px: u32, x: u32, y: u32) -> &[u8] {
        let i = ((y * px + x) * 4) as usize;
        &img[i..i + 4]
    }

    #[test]
    fn the_icon_is_drawn_in_every_size() {
        for px in [16, 32, 64, 128, 256] {
            let img = rgba(px, false);
            assert_eq!(img.len(), (px * px * 4) as usize);
            // Most of it is covered (the window fills 60 × 52 of 64 × 64).
            let covered = img.chunks(4).filter(|p| p[3] > 200).count() as u32;
            assert!(covered > px * px / 2, "{px}: {covered} pixels covered");
            if px >= 32 {
                // The dark frame of the window in the middle of its left edge.
                let p = at(&img, px, px * 3 / 64, px / 2);
                assert!(p[3] > 200 && p[0] < 90, "{px}: the frame {p:?}");
            }
            assert!(!img.chunks(4).any(gold), "{px}: no star outside the season");
        }
    }

    /// The star of Bethlehem: gold, above the picture (in the top third, at
    /// least a few pixels even at 16 px), and the picture is still there.
    #[test]
    fn the_star_is_above_the_icon() {
        for (px, least) in [(16, 6), (32, 25), (64, 100), (256, 1500)] {
            let img = rgba(px, true);
            let golden: Vec<(u32, u32)> = img
                .chunks(4)
                .enumerate()
                .filter(|(_, p)| gold(p))
                .map(|(i, _)| (i as u32 % px, i as u32 / px))
                .collect();
            assert!(golden.len() >= least, "{px}: {} gold pixels", golden.len());
            let top = golden.iter().filter(|(_, y)| *y < px * 2 / 5).count();
            assert!(top * 10 >= golden.len() * 9, "{px}: the star is above the picture");
            assert_ne!(img, rgba(px, false));
            // The two panels of the picture are still seen.
            let panels = img.chunks(4).filter(|p| p[3] > 200 && p[0] > 210 && p[2] > 170 && p[1] > 200).count();
            assert!(panels as u32 > px * px / 12, "{px}: the picture under the star ({panels})");
        }
    }

    /// The previews for the owner: ROLIDSCP_ICON_PREVIEW=<folder> writes the
    /// icon with and without the star in 16, 32, 64 and 256 px as PNG.
    #[test]
    fn previews_when_asked() {
        let Some(dir) = std::env::var_os("ROLIDSCP_ICON_PREVIEW") else { return };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        for px in [16, 32, 64, 256] {
            for star in [true, false] {
                let name = format!("icon-{}-{px}.png", if star { "star" } else { "plain" });
                image::save_buffer(dir.join(name), &rgba(px, star), px, px, image::ExtendedColorType::Rgba8).unwrap();
            }
        }
    }
}
