//! RolidSCP — dual-panel file manager for local disks and SFTP servers.

// tr!, trc!, trn!, trnc! everywhere in the crate.
#[macro_use]
extern crate rolid_i18n;

mod secret;
mod bundled_libs;
mod startup_error;
mod ssh_hosts;
mod app;
mod archive_fs;
mod checksum;
mod cli;
mod dirsize;
mod fonts;
mod graphics;
mod help;
mod holiday;
mod app_icon;
mod icons;
mod look;
mod system_scheme;
mod dialog;
mod open_rule;
mod pane;
mod run_end;
mod terminal;
#[cfg(debug_assertions)]
mod test_control;
mod version;
#[cfg(test)]
#[path = "../../rolid-core/tests/support/mutate.rs"]
mod fuzz_mutate;
#[cfg(test)]
mod bench;
#[cfg(test)]
mod bench_big;
#[cfg(test)]
mod bench_kill;
#[cfg(test)]
mod bench_net;
#[cfg(test)]
mod bench_servers;
#[cfg(test)]
mod bench_space;

/// Log to `rolid_config::log_path()` (and stderr). Default level: info for our
/// crates, warnings for libraries; `RUST_LOG` overrides. Secrets are never logged.
fn init_logging() {
    use tracing_subscriber::prelude::*;
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn,rolid_disk=info,rolid_ssh=info,rolidscp=info"));
    let path = rolid_config::log_path();
    let file = path.parent().and_then(|d| std::fs::create_dir_all(d).ok()).and_then(|_| {
        // Keep the log small: start over when it grows past 2 MB. The old one
        // is kept as `rolidscp.log.old` (a running copy goes on writing into it).
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > 2_000_000) {
            let _ = std::fs::rename(&path, path.with_extension("log.old"));
        }
        let mut o = std::fs::OpenOptions::new();
        o.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        o.open(&path).ok()
    });
    let file_layer = file.map(|f| {
        tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(f))
    });
    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(file_layer)
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .try_init();
    // The PID tells the lines of two running copies apart (they share the log).
    tracing::info!(version = env!("CARGO_PKG_VERSION"), pid = std::process::id(), log = %path.display(), "RolidSCP start");
}

/// Records of the part files of packing and extracting (see `rolid_archive::journal`).
/// The records of part files of their own that transfers start over in
/// after an unsafe reconnection (ADR 0024), next to the archive jobs' records.
pub fn part_records() -> rolid_core::partrec::PartRecords {
    rolid_core::partrec::PartRecords::new(parts_dir())
}

pub fn parts_dir() -> std::path::PathBuf {
    rolid_config::state_dir().join("parts")
}

fn main() -> eframe::Result {
    // Started by ssh as the SSH_ASKPASS helper of a Ctrl+P terminal: answer and
    // end, before any logging or window.
    // Started by ssh as the ProxyCommand through a SOCKS5 or HTTP proxy (ADR
    // 0013); first, as it has the helper's variables too (it asks the same
    // offer for the proxy's password).
    if let Some(code) = terminal::relay_if_asked() {
        std::process::exit(code);
    }
    if let Some(code) = terminal::helper_if_asked() {
        std::process::exit(code);
    }
    // --version, --help, unknown options: print and end, before the log or
    // any folder is created (ADR 0015).
    if let cli::Action::Exit { code, stdout, stderr } = cli::parse(std::env::args_os().skip(1)) {
        use std::io::Write;
        let _ = std::io::stdout().write_all(stdout.as_bytes());
        let _ = std::io::stderr().write_all(stderr.as_bytes());
        std::process::exit(code);
    }
    let xkb = bundled_libs::prepare_env();
    init_logging();
    let _end = run_end::Guard;
    // Libraries the AppImage carries, for systems that lack them.
    if let Some(dir) = xkb {
        tracing::info!(dir = %dir.display(), "no keyboard data folder on the system: XKB_CONFIG_ROOT set to the AppImage's");
    }
    bundled_libs::load();
    startup_error::install_panic_hook();
    run_end::start();
    // The journal of unfinished replacements of files on servers (repaired at
    // the next connection).
    rolid_core::replace::set_journal_dir(rolid_config::state_dir().join("replace"));
    // Part files of packing and extracting left by a killed program.
    std::thread::spawn(|| {
        for p in rolid_archive::journal::clean(&parts_dir()) {
            tracing::info!(path = %p.display(), "removed a part file left by an interrupted pack or extract");
        }
    });
    // Background runtime for all I/O; the UI thread never blocks on disk or network.
    let rt = runtime();
    let handle = rt.handle().clone();
    run_end::follow_signals(&handle);

    // "On Wayland, use X11": read before the window exists (it takes effect
    // only at the start). The environment stays as it is, so programs started
    // from here (the editor, a terminal) are not moved to X11.
    let settings = match rolid_config::load_file::<rolid_config::Settings>(app::SETTINGS_FILE) {
        Ok(s) => s,
        Err(e) => e.0,
    };
    let x11_on_wayland = settings.x11_on_wayland;
    // The icon of the window from the start (ADR 0029); the app keeps it up to date.
    let today = holiday::date_from_env().unwrap_or_else(holiday::local_today);
    let star = !settings.holiday_look_off && holiday::is_holiday(today);
    let backend = app::x11_drag::choose(x11_on_wayland);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("RolidSCP")
            .with_app_id("rolidscp")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([640.0, 400.0])
            .with_icon(std::sync::Arc::new(app_icon::icon_data(app_icon::WINDOW_ICON_PX, star))),
        // Installed by the app with a guard instead (fonts::GuardedFontProvider):
        // eframe's own one ends the program on a system without fonts.
        system_font_fallback: false,
        // A lost graphics device is made again while the program runs (ADR 0035).
        wgpu_options: graphics::options(),
        event_loop_builder: (backend == app::x11_drag::Backend::XWayland).then(|| -> eframe::EventLoopBuilderHook {
            Box::new(|b| {
                use winit::platform::x11::EventLoopBuilderExtX11;
                b.with_x11();
            })
        }),
        ..Default::default()
    };
    let res = eframe::run_native(
        "RolidSCP",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, handle)))),
    );
    rt.shutdown_timeout(std::time::Duration::from_secs(1));
    if let Err(e) = &res {
        startup_error::report(&e.to_string());
        run_end::broke(&format!("the window system or the graphics: {e}"));
    }
    if app::gave_up() {
        // The reason is in the log already.
        std::process::exit(1);
    }
    run_end::ended("the window was closed");
    res
}

/// Stack of the background threads. Copying, deleting and measuring walk
/// folder trees recursively: a path of 4 096 bytes can be ~2 000 folders deep,
/// which needs more than the default 2 MiB (only what is used takes memory).
const IO_STACK: usize = 16 * 1024 * 1024;

/// Background runtime for all I/O; the UI thread never blocks on disk or network.
pub(crate) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("rolid-io")
        .thread_stack_size(IO_STACK)
        .build()
        .expect("tokio runtime")
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use rolid_core::copy::{CopyJob, Progress};
    use rolid_core::Vfs;

    /// A tree as deep as a path allows (~1 800 folders) is copied, measured and
    /// deleted on the program's runtime without running out of stack (with the
    /// default 2 MiB the program crashed at ~1 000 levels).
    #[test]
    fn a_very_deep_tree_does_not_overflow_the_stack() {
        let base = tempfile::Builder::new().prefix("r").tempdir().unwrap();
        let src = base.path().join("s");
        let mut deep = src.clone();
        for _ in 0..1800 {
            deep.push("d");
        }
        assert!(deep.as_os_str().len() < 4000, "{}", deep.as_os_str().len());
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(deep.join("f"), "bottom").unwrap();
        let root = base.path().to_string_lossy().into_owned();
        let rt = super::runtime();
        let done = rt
            .block_on(rt.spawn(async move {
                let fs: Arc<dyn Vfs> = Arc::new(rolid_local::LocalFs);
                let stop = AtomicBool::new(false);
                let totals = rolid_core::copy::measure(fs.as_ref(), &[(root.clone(), "s".into())], &stop, &|_| {}).await;
                let cb = |_: &Progress| {};
                let mut job = CopyJob::new(fs.as_ref(), fs.as_ref(), Arc::new(AtomicBool::new(false)), &cb);
                fs.mkdir(&format!("{root}/t")).await.unwrap();
                job.copy_items_retrying(&[(root.clone(), "s".into())], &format!("{root}/t"), 0, |_| async { false }).await.unwrap();
                let copied = job.progress().files_done;
                crate::app::remove_recursive(fs.as_ref(), &format!("{root}/t")).await.unwrap();
                crate::app::remove_recursive(fs.as_ref(), &format!("{root}/s")).await.unwrap();
                (totals.files, copied)
            }))
            .unwrap();
        assert_eq!(done, (1, 1));
        assert!(std::fs::read_dir(base.path()).unwrap().next().is_none());
    }
}
