//! `RolidSCP`: what upstream egui-wgpu does not do – going on after the graphics
//! device was lost (docs/adr/0035-lost-graphics-device.md).
//!
//! A device is lost when the driver says so (on NVIDIA after switching between
//! two graphical sessions). Upstream then panics while it uploads the next
//! frame. Here the painter drops everything that belonged to the device and
//! makes it again: instance, adapter, device, renderer, surfaces and the
//! textures, whose pixels are kept in memory for that. The application above
//! (its state, its threads) does not notice.

use core::{cell::Cell, panic::AssertUnwindSafe, time::Duration};
use std::panic::catch_unwind;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use ahash::HashMap;
use epaint::{ImageData, ImageDelta, TextureId, textures::TexturesDelta};

use crate::{RenderState, WgpuError};

/// What the painter tells the application (`WgpuConfiguration::on_graphics`).
/// Called while eframe holds its own state: only take a note.
pub enum GraphicsEvent<'a> {
    /// A device is ready, the first one or one after a loss.
    Ready(&'a RenderState),

    /// The device cannot be used any more; a new one will be made.
    Lost(&'a str),

    /// A new device could not be made; the next attempt comes by itself.
    Failed(&'a str),
}

/// After this time without a loss the device counts as good again and the
/// pauses between the attempts start from the beginning.
const GOOD_AFTER: Duration = Duration::from_secs(30);

/// Attempts that insist on real graphics when it was there before, before a
/// software renderer is taken (the driver may need a moment).
const INSIST: u32 = 10;

/// The pause before attempt number `n` (from 1).
pub fn pause(n: u32) -> Duration {
    Duration::from_millis(match n {
        0 | 1 => 0,
        2 => 250,
        3 => 500,
        4 => 1000,
        5 => 2000,
        6 => 5000,
        _ => 10_000,
    })
}

thread_local! {
    static GUARDED: Cell<bool> = const { Cell::new(false) };
}

/// Inside drawing code whose panics are caught here (for the panic hook of
/// the application: such a panic does not end the program).
pub fn guarded() -> bool {
    GUARDED.with(|g| g.get())
}

/// Runs `f`; a panic becomes an error with its text.
pub(crate) fn guard<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    let before = GUARDED.with(|g| g.replace(true));
    let r = catch_unwind(AssertUnwindSafe(f));
    GUARDED.with(|g| g.set(before));
    r.map_err(|p| {
        p.downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_else(|| "panic".to_owned())
    })
}

/// Why a device cannot be used any more; the first reason stays. One per
/// device: a late message about an old device does not touch the new one.
#[derive(Clone, Default)]
pub struct Broken(Arc<Mutex<Option<String>>>);

impl Broken {
    pub(crate) fn set(&self, why: impl Into<String>) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_or_insert_with(|| why.into());
    }

    fn get(&self) -> Option<String> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Errors of `device` end here instead of wgpu's default, a panic.
    pub(crate) fn follow(&self, device: &wgpu::Device) {
        let b = self.clone();
        device.set_device_lost_callback(move |reason, text| {
            b.set(format!("device lost ({reason:?}): {text}"));
        });
        let b = self.clone();
        device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            b.set(format!("wgpu error: {e}"));
        }));
    }
}

#[derive(Default)]
pub(crate) struct Recovery {
    /// The state of the device in use.
    pub(crate) broken: Broken,

    /// There was a device once: from then on no error ends the program.
    was_up: bool,

    /// The first device was real graphics, not a software renderer.
    was_real: bool,

    /// Losses and failed attempts without a good time in between.
    tries: u32,

    ready_at: Option<Instant>,
    next: Option<Instant>,

    /// The pixels of every texture, to upload them to a new device.
    images: HashMap<TextureId, ImageDelta>,
}

impl Recovery {
    pub(crate) fn was_up(&self) -> bool {
        self.was_up
    }

    /// The reason when the device in use is lost.
    pub(crate) fn lost(&self) -> Option<String> {
        self.was_up.then(|| self.broken.get()).flatten()
    }

    /// The time to wait before the next attempt; `None` when it can be made now.
    pub(crate) fn wait(&self) -> Option<Duration> {
        let left = self.next?.saturating_duration_since(Instant::now());
        (!left.is_zero()).then_some(left)
    }

    /// A loss or a failed attempt.
    pub(crate) fn failed(&mut self) {
        if self.ready_at.take().is_some_and(|t| t.elapsed() > GOOD_AFTER) {
            self.tries = 0;
        }
        self.tries = self.tries.saturating_add(1);
        self.next = Some(Instant::now() + pause(self.tries));
        // The next device starts with a clean sheet.
        self.broken = Broken::default();
    }

    /// Whether this device will do: a software renderer in place of real
    /// graphics only after some attempts.
    pub(crate) fn accept(&self, state: &RenderState) -> Result<(), WgpuError> {
        let info = state.adapter.get_info();
        if self.was_real && info.device_type == wgpu::DeviceType::Cpu && self.tries < INSIST {
            return Err(WgpuError::CustomNativeAdapterSelectionError(format!(
                "only a software renderer is available ({})",
                info.name
            )));
        }
        Ok(())
    }

    /// A device is ready: the textures go to it.
    pub(crate) fn ready(&mut self, state: &RenderState) {
        if !self.was_up {
            self.was_real = state.adapter.get_info().device_type != wgpu::DeviceType::Cpu;
        }
        self.was_up = true;
        self.ready_at = Some(Instant::now());
        self.next = None;
        let mut renderer = state.renderer.write();
        #[expect(clippy::iter_over_hash_type)] // Order doesn't matter here
        for (id, image) in &self.images {
            renderer.update_texture(&state.device, &state.queue, *id, image);
        }
    }

    /// Keeps what a frame changes in the textures. A frame that was not
    /// painted brings its changes again: that changes nothing.
    pub(crate) fn remember(&mut self, delta: &TexturesDelta) {
        #[expect(clippy::iter_over_hash_type)] // Order doesn't matter here
        for (id, changes) in &delta.set {
            for change in changes {
                match change.pos {
                    None => {
                        self.images.insert(*id, change.clone());
                    }
                    Some(pos) => {
                        if let Some(whole) = self.images.get_mut(id) {
                            patch(whole, pos, change);
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn forget(&mut self, freed: &[TextureId]) {
        for id in freed {
            self.images.remove(id);
        }
    }
}

/// Writes a part of a texture into its kept pixels.
fn patch(whole: &mut ImageDelta, pos: [usize; 2], change: &ImageDelta) {
    let ImageData::Color(part) = &change.image;
    let ImageData::Color(img) = &mut whole.image;
    let img = Arc::make_mut(img);
    let ([w, h], [pw, ph]) = (img.size, part.size);
    if pos[0] + pw > w || pos[1] + ph > h {
        log::warn!("a part of a texture is outside of it: {pos:?} + {pw}x{ph} in {w}x{h}");
        return;
    }
    for y in 0..ph {
        let to = (pos[1] + y) * w + pos[0];
        img.pixels[to..to + pw].copy_from_slice(&part.pixels[y * pw..(y + 1) * pw]);
    }
    whole.options = change.options;
}

#[cfg(test)]
mod tests {
    use super::*;
    use epaint::{Color32, ColorImage, textures::TextureOptions};

    fn img(size: [usize; 2], c: Color32) -> ImageData {
        ImageData::Color(Arc::new(ColorImage::filled(size, c)))
    }

    #[test]
    fn the_kept_pixels_follow_the_changes() {
        let id = TextureId::Managed(0);
        let mut r = Recovery::default();
        let mut d = TexturesDelta::default();
        d.push(id, ImageDelta::full(img([4, 3], Color32::BLACK), TextureOptions::LINEAR));
        d.push(id, ImageDelta::partial([1, 1], img([2, 2], Color32::WHITE), TextureOptions::LINEAR));
        r.remember(&d);
        r.remember(&d); // the same frame once more
        let ImageData::Color(got) = &r.images[&id].image;
        let white: Vec<usize> = (0..12).filter(|i| got.pixels[*i] == Color32::WHITE).collect();
        assert_eq!(white, [5, 6, 9, 10]);
        // A part outside of the texture is left out, not a panic.
        let mut bad = TexturesDelta::default();
        bad.push(id, ImageDelta::partial([3, 2], img([2, 2], Color32::RED), TextureOptions::LINEAR));
        r.remember(&bad);
        r.forget(&[id]);
        assert!(r.images.is_empty());
        d.clear();
        bad.clear();
    }

    #[test]
    fn the_first_reason_stays_and_the_pauses_grow() {
        let mut r = Recovery::default();
        r.broken.set("early");
        assert_eq!(r.lost(), None, "before the first device it is an error of the start");
        r.was_up = true;
        r.broken.set("late");
        assert_eq!(r.lost().as_deref(), Some("early"));
        r.failed();
        assert_eq!((r.lost(), r.wait()), (None, None), "the first attempt comes at once");
        r.failed();
        assert!(r.wait().is_some());
        assert!((1..30).all(|n| pause(n) <= pause(n + 1)));
        // After a good time the pauses start again.
        r.ready_at = Instant::now().checked_sub(GOOD_AFTER * 2);
        r.failed();
        assert_eq!(r.tries, 1);
    }

    #[test]
    fn a_panic_becomes_an_error() {
        assert!(!guarded());
        assert_eq!(guard(guarded), Ok(true));
        assert_eq!(guard(|| panic!("no {}", 1)), Err::<(), _>("no 1".to_owned()));
        assert!(!guarded());
    }
}
