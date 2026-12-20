//! The holiday look (ADR 0029): the window icon with the star of Bethlehem
//! in the season, kept up to date while the program runs, and the icon as a
//! texture for the pill at the bottom and the About dialog.

use std::sync::Arc;
use std::time::Instant;

use eframe::egui;

use super::App;
use crate::{app_icon, holiday};

impl App {
    /// The star is shown now: the holiday look is on and it is the season.
    pub(crate) fn holiday_star(&self) -> bool {
        !self.settings.holiday_look_off && self.holiday.season
    }

    /// Every frame: the date once a minute (by the local clock), and the
    /// window icon when it should change.
    pub(crate) fn holiday_frame(&mut self, ctx: &egui::Context) {
        let due = self.holiday.last_check.is_none_or(|t| t.elapsed() >= holiday::CHECK);
        if due {
            self.holiday.season = holiday::is_holiday(self.holiday.today());
            self.holiday.last_check = Some(Instant::now());
        }
        let star = self.holiday_star();
        if self.holiday.sent != Some(star) {
            tracing::info!("window icon: {}", if star { "with the star of Bethlehem" } else { "without the star" });
            let icon = self.window_icon();
            ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(icon)));
            self.holiday.sent = Some(star);
        }
        // Without events egui sleeps: wake up for the next check of the date.
        ctx.request_repaint_after(holiday::CHECK);
    }

    /// The icon of the windows of the program (the main one, settings,
    /// viewers): with the star while it is shown.
    pub(crate) fn window_icon(&mut self) -> Arc<egui::IconData> {
        let star = self.holiday_star();
        match &self.window_icon {
            Some((s, icon)) if *s == star => icon.clone(),
            _ => {
                let icon = Arc::new(app_icon::icon_data(app_icon::WINDOW_ICON_PX, star));
                self.window_icon = Some((star, icon.clone()));
                icon
            }
        }
    }

    /// View → Holiday look.
    pub(crate) fn toggle_holiday_look(&mut self) {
        self.settings.holiday_look_off = !self.settings.holiday_look_off;
        self.save_settings();
    }

    /// The icon of the program `points` big (sharp at the scale of the
    /// screen), with the star or without.
    pub(crate) fn icon_texture(&mut self, ctx: &egui::Context, points: f32, star: bool) -> egui::TextureHandle {
        let px = (points * ctx.pixels_per_point()).round().max(1.0) as u32;
        self.icon_tex
            .entry((px, star))
            .or_insert_with(|| {
                let image = egui::ColorImage::from_rgba_unmultiplied([px as usize, px as usize], &app_icon::rgba(px, star));
                ctx.load_texture(format!("rolidscp-icon-{px}-{star}"), image, egui::TextureOptions::LINEAR)
            })
            .clone()
    }
}
