//! Why the program ended: every end has its reason in `rolidscp.log`
//! (ADR 0036). A closed window, a signal, a panic, lost graphics, a lost
//! X server and a fault of a library are written when they happen. What cannot be written
//! (SIGKILL, a power failure) is noticed by the next start: every run has a
//! **run record** in `runs/` of the state folder, locked while the program
//! runs and deleted when it ended in order.

use std::fs::File;
use std::io::Write;
use std::os::fd::IntoRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Mutex;

/// The record of this run; the open file holds the lock.
static RECORD: Mutex<Option<(PathBuf, File)>> = Mutex::new(None);
/// The reason is known (the first one stays).
static ENDED: AtomicBool = AtomicBool::new(false);
static LAST_PANIC: Mutex<Option<String>> = Mutex::new(None);
/// The files for a fault signal, where only `write` is allowed.
static LOG_FD: AtomicI32 = AtomicI32::new(-1);
static RECORD_FD: AtomicI32 = AtomicI32::new(-1);

fn runs_dir() -> PathBuf {
    rolid_config::state_dir().join("runs")
}

/// What an earlier run left: `None` for a run that still goes on.
fn left_over(path: &Path) -> Option<String> {
    let f = File::open(path).ok()?;
    f.try_lock().ok()?;
    let text = std::fs::read_to_string(path).ok()?;
    let _ = std::fs::remove_file(path);
    Some(text)
}

/// The runs that ended without their record being deleted: (start, reason).
fn unfinished(dir: &Path) -> Vec<(String, Option<String>)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "run")).collect();
    paths.sort();
    let one = |p: &PathBuf| {
        let text = left_over(p)?;
        let mut lines = text.lines();
        let start = lines.next().filter(|l| !l.is_empty()).unwrap_or("unknown start").to_string();
        let why = lines.collect::<Vec<_>>().join("; ");
        Some((start, (!why.is_empty()).then_some(why)))
    };
    paths.iter().filter_map(one).collect()
}

/// After the log is open: writes about earlier runs and begins this one.
pub fn start() {
    let dir = runs_dir();
    for (start, why) in unfinished(&dir) {
        match why {
            Some(w) => tracing::warn!("the last run did not end properly ({start}): {w}"),
            None => tracing::warn!(
                "the last run did not end properly ({start}): it left no reason (killed, a power failure or a computer switched off)"
            ),
        }
    }
    let now = chrono::Local::now();
    let path = dir.join(format!("{}-{}.run", now.format("%Y%m%d-%H%M%S%3f"), std::process::id()));
    let made = || -> std::io::Result<File> {
        std::fs::create_dir_all(&dir)?;
        // Locked before it has its name: a copy starting now must not take it for a left-over.
        let tmp = path.with_extension("new");
        let mut f = File::create(&tmp)?;
        f.lock()?;
        writeln!(f, "version {}, pid {}, started {}", env!("CARGO_PKG_VERSION"), std::process::id(), now.format("%Y-%m-%d %H:%M:%S"))?;
        std::fs::rename(&tmp, &path)?;
        Ok(f)
    };
    match made() {
        Ok(f) => {
            if let Ok(d) = f.try_clone() {
                RECORD_FD.store(d.into_raw_fd(), Ordering::Relaxed);
            }
            *RECORD.lock().unwrap_or_else(|e| e.into_inner()) = Some((path, f));
        }
        Err(e) => tracing::warn!("no run record in {}: {e}", dir.display()),
    }
    if let Ok(f) = std::fs::OpenOptions::new().append(true).open(rolid_config::log_path()) {
        LOG_FD.store(f.into_raw_fd(), Ordering::Relaxed);
    }
    signals::install();
    // SAFETY: a plain function without arguments that lives as long as the program.
    unsafe { libc::atexit(at_exit) };
    if std::env::var_os("DISPLAY").is_some() {
        xlib::install();
    }
}

/// The program ends in order (also by a signal): the reason goes to the log
/// and the run record goes away. Only the first call counts.
pub fn ended(why: &str) {
    if !ENDED.swap(true, Ordering::Relaxed) {
        tracing::info!("RolidSCP end: {why}");
        if let Some((path, _)) = RECORD.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// The program ends because something broke: the reason goes to the log and
/// into the run record, for the next start.
pub fn broke(why: &str) {
    if !ENDED.swap(true, Ordering::Relaxed) {
        tracing::error!("RolidSCP end: {why}");
        record(why);
    }
}

/// `exit` called by a library, past everything above: only `write` here, the
/// rest of the program is being taken down.
extern "C" fn at_exit() {
    if !ENDED.swap(true, Ordering::Relaxed) {
        write_raw("RolidSCP end: a library ended the program (exit)\n");
    }
}

/// Into the log and the run record with `write` only.
fn write_raw(text: &'static str) {
    for fd in [&LOG_FD, &RECORD_FD] {
        let fd = fd.load(Ordering::Relaxed);
        if fd >= 0 {
            // SAFETY: a static text and a descriptor that is never closed.
            unsafe { libc::write(fd, text.as_ptr().cast(), text.len()) };
        }
    }
}

fn record(why: &str) {
    if let Some((_, f)) = RECORD.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        let _ = writeln!(f, "{}", crate::graphics::one_line(why));
    }
}

/// From the panic hook: where and why. `caught` = the program goes on.
pub fn panicked(text: &str, at: &str, caught: bool) {
    let name = std::thread::current().name().unwrap_or("without a name").to_string();
    // winit panics when the X server goes away under its hands.
    let x11 = if at.contains("/x11/") { "the connection to the X server failed, " } else { "" };
    let what = format!("{x11}panic in the thread {name} at {at}: {}", crate::graphics::one_line(text));
    if caught || name != "main" {
        // Threads and tasks have their owners, who tell the user.
        tracing::warn!("{what} (the program goes on)");
    } else {
        tracing::error!("{what}");
        // At once: a second panic on the way out ends the program by SIGABRT,
        // where nothing can be written any more.
        let mut last = LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_none() {
            record(&what);
            *last = Some(what);
        }
    }
}

/// Held by `main` for the whole run: a panic that leaves `main` is the reason.
pub struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let p = LAST_PANIC.lock().unwrap_or_else(|e| e.into_inner()).take();
            if !ENDED.swap(true, Ordering::Relaxed) {
                // The run record has it already.
                tracing::error!("RolidSCP end: {}", p.as_deref().unwrap_or("panic"));
            }
        }
    }
}

mod signals {
    use super::*;

    const ASKED: [(i32, &str); 3] = [(libc::SIGTERM, "SIGTERM"), (libc::SIGINT, "SIGINT"), (libc::SIGHUP, "SIGHUP")];
    const FAULTS: [(i32, &str); 5] = [
        (libc::SIGSEGV, "RolidSCP end: a fault of the program or a library, SIGSEGV\n"),
        (libc::SIGBUS, "RolidSCP end: a fault of the program or a library, SIGBUS\n"),
        (libc::SIGILL, "RolidSCP end: a fault of the program or a library, SIGILL\n"),
        (libc::SIGFPE, "RolidSCP end: a fault of the program or a library, SIGFPE\n"),
        (libc::SIGABRT, "RolidSCP end: the program or a library gave up, SIGABRT\n"),
    ];
    static PREVIOUS: Mutex<Vec<(i32, libc::sigaction)>> = Mutex::new(Vec::new());

    fn current(sig: i32) -> libc::sigaction {
        // SAFETY: only reads the action of a valid signal into a zeroed struct.
        unsafe {
            let mut a: libc::sigaction = std::mem::zeroed();
            libc::sigaction(sig, std::ptr::null(), &mut a);
            a
        }
    }

    /// In the signal handler: only `write`, `sigaction`, `raise` and atomics.
    extern "C" fn fault(sig: i32, info: *mut libc::siginfo_t, _: *mut libc::c_void) {
        if let Some((_, text)) = FAULTS.iter().find(|(s, _)| *s == sig) {
            write_raw(text);
        }
        ENDED.store(true, Ordering::Relaxed);
        // SAFETY: the system gives a valid pointer (SA_SIGINFO).
        if unsafe { (*info).si_code } <= 0 {
            // Sent by a process (abort, kill), so it does not come again by itself.
            // SAFETY: the default action, then the signal, delivered after the return.
            unsafe {
                libc::signal(sig, libc::SIG_DFL);
                libc::raise(sig);
            }
            return;
        }
        // The action from before runs when the fault repeats after the return
        // (the message about a full stack, the core dump of the system).
        let prev = PREVIOUS.try_lock().ok().and_then(|p| p.iter().find(|(s, _)| *s == sig).map(|(_, a)| *a));
        // SAFETY: sets back an action the system gave us, or the default one.
        unsafe {
            match prev {
                Some(a) => {
                    libc::sigaction(sig, &a, std::ptr::null_mut());
                }
                None => {
                    libc::signal(sig, libc::SIG_DFL);
                }
            }
        }
    }

    pub fn install() {
        let mut prev = PREVIOUS.lock().unwrap_or_else(|e| e.into_inner());
        for (sig, _) in FAULTS {
            prev.push((sig, current(sig)));
            // SAFETY: the handler does only what a signal handler may; it runs
            // on the signal stack the runtime made for its threads.
            unsafe {
                let mut a: libc::sigaction = std::mem::zeroed();
                a.sa_sigaction = fault as *const () as libc::sighandler_t;
                a.sa_flags = libc::SA_ONSTACK | libc::SA_SIGINFO;
                libc::sigaction(sig, &a, std::ptr::null_mut());
            }
        }
    }

    /// Signals that ask the program to end: the reason first, then the end as
    /// the system does it. One ignored from outside (nohup) stays ignored.
    pub fn follow(rt: &tokio::runtime::Handle) {
        let _in = rt.enter();
        for (sig, name) in ASKED {
            if current(sig).sa_sigaction == libc::SIG_IGN {
                continue;
            }
            match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::from_raw(sig)) {
                Ok(mut s) => {
                    rt.spawn(async move {
                        s.recv().await;
                        ended(&format!("the signal {name}"));
                        // SAFETY: the default action of the signal, then the signal again.
                        unsafe {
                            libc::signal(sig, libc::SIG_DFL);
                            libc::raise(sig);
                        }
                    });
                }
                Err(e) => tracing::warn!("{name} cannot be followed: {e}"),
            }
        }
    }
}

pub use signals::follow as follow_signals;

mod xlib {
    /// When the X server goes away, libX11 ends the program with `exit(1)` and
    /// a line on stderr only: the reason goes to the log first.
    unsafe extern "C" fn io_error(_: *mut x11_dl::xlib::Display) -> std::os::raw::c_int {
        super::broke("the X server is gone (libX11 reports an input/output error)");
        0
    }

    pub fn install() {
        // The same libX11 winit loads: the handler belongs to the process.
        if let Ok(x) = x11_dl::xlib::Xlib::open() {
            // SAFETY: sets a handler that is there for the whole run.
            unsafe { (x.XSetIOErrorHandler)(Some(io_error)) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_left_record_is_told_once_and_a_running_copy_is_left_alone() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("1.run"), "version 1, pid 7, started then\n").unwrap();
        std::fs::write(d.path().join("2.run"), "version 1, pid 8, started then\npanic at x\n").unwrap();
        std::fs::write(d.path().join("other"), "").unwrap();
        let running = File::create(d.path().join("3.run")).unwrap();
        running.lock().unwrap();
        let got = unfinished(d.path());
        assert_eq!(
            got,
            [("version 1, pid 7, started then".to_string(), None), ("version 1, pid 8, started then".to_string(), Some("panic at x".to_string()))]
        );
        assert!(unfinished(d.path()).is_empty(), "told only once");
        assert!(d.path().join("3.run").exists() && d.path().join("other").exists());
    }
}
