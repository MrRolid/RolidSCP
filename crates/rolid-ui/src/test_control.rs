//! Faults made from outside, for the tests that run the real program
//! (`tests/device_loss.rs`, `tests/run_end.rs`). Only in debug builds: the
//! released program has nothing of this.
//!
//! `ROLIDSCP_TEST_CONTROL` names a folder. A file that appears there is taken
//! (deleted) and does what its name says:
//! - `lose-device`: the graphics device becomes invalid, as the driver does it;
//! - `panic`: the thread of the window panics in its next frame.
//!
//! While the file `no-device` is there, no new graphics device can be made.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use eframe::{egui, egui_wgpu::wgpu};

static DEVICE: Mutex<Option<wgpu::Device>> = Mutex::new(None);
static PANIC: AtomicBool = AtomicBool::new(false);

pub fn dir() -> Option<PathBuf> {
    std::env::var_os("ROLIDSCP_TEST_CONTROL").map(PathBuf::from)
}

/// The device in use now.
pub fn device(d: &wgpu::Device) {
    if dir().is_some() {
        *DEVICE.lock().unwrap() = Some(d.clone());
    }
}

/// Starts watching the folder.
pub fn watch(ctx: &egui::Context) {
    let Some(dir) = dir() else { return };
    let ctx = ctx.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(20));
        if std::fs::remove_file(dir.join("lose-device")).is_ok() {
            let d = DEVICE.lock().unwrap().clone();
            tracing::info!("test: the graphics device is made invalid");
            if let Some(d) = d {
                d.destroy();
            }
            ctx.request_repaint();
        }
        if std::fs::remove_file(dir.join("panic")).is_ok() {
            PANIC.store(true, Ordering::Relaxed);
            ctx.request_repaint();
        }
    });
}

/// In every frame of the window.
pub fn frame() {
    assert!(!PANIC.load(Ordering::Relaxed), "test panic in the thread of the window");
}

/// Without the file `no-device` devices are made as usual.
pub fn refuse_devices(o: &mut eframe::egui_wgpu::WgpuConfiguration) {
    let Some(dir) = dir() else { return };
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(c) = &mut o.wgpu_setup {
        c.native_adapter_selector = Some(std::sync::Arc::new(move |all, surface| {
            if dir.join("no-device").exists() {
                return Err("test: no graphics device".into());
            }
            all.iter().find(|a| surface.is_none_or(|s| a.is_surface_supported(s))).cloned().ok_or_else(|| "no adapter".into())
        }));
    }
}
