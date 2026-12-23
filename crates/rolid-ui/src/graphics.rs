//! The graphics device: what is drawn with goes to the log at the start, and
//! a lost device is made again while the program runs (ADR 0035). The work is
//! done in our copy of egui-wgpu (`vendor/egui-wgpu`); here is what the
//! program knows about it, and when it gives up.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use eframe::egui_wgpu::{self, recover::GraphicsEvent, wgpu};

/// How long a new device may fail, counted only while the user is in this
/// session, before the program ends in order. Without a picture nobody can
/// see or stop what it does.
const GIVE_UP_AFTER: Duration = Duration::from_secs(120);

/// A device that was fine for this long starts the count again.
const GOOD_AFTER: Duration = Duration::from_secs(30);

#[derive(Default)]
struct State {
    /// Ready now (since when).
    ready: Option<Instant>,
    /// Losses since the start.
    losses: u32,
    /// Trouble without a good time in between.
    trouble: Option<Trouble>,
}

struct Trouble {
    since: Instant,
    failed: u32,
    last: String,
    /// The time the user was here, counted by [`give_up`].
    here: Duration,
    counted: Instant,
}

static STATE: Mutex<State> = Mutex::new(State { ready: None, losses: 0, trouble: None });

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// "Vulkan, NVIDIA GeForce RTX 3060 (DiscreteGpu), driver NVIDIA 580.95.05".
pub fn describe(i: &wgpu::AdapterInfo) -> String {
    let name = if i.name.is_empty() { "unknown card" } else { &i.name };
    let driver = [i.driver.as_str(), i.driver_info.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ");
    let driver = if driver.is_empty() { "unknown".into() } else { driver };
    format!("{:?}, {name} ({:?}), driver {driver}", i.backend, i.device_type)
}

fn event(e: GraphicsEvent<'_>) {
    let mut s = state();
    match e {
        GraphicsEvent::Ready(rs) => {
            #[cfg(debug_assertions)]
            crate::test_control::device(&rs.device);
            let what = describe(&rs.adapter.get_info());
            match &s.trouble {
                None => tracing::info!("graphics: {what}"),
                Some(t) => tracing::info!("graphics restored after {} ms, {} failed attempts: {what}", t.since.elapsed().as_millis(), t.failed),
            }
            s.ready = Some(Instant::now());
        }
        GraphicsEvent::Lost(why) => {
            if let Some(t) = s.ready.take() {
                if t.elapsed() > GOOD_AFTER {
                    s.trouble = None;
                } else if let Some(t) = &mut s.trouble {
                    t.counted = Instant::now();
                }
            }
            s.losses += 1;
            tracing::warn!("graphics lost (number {}), the window is made again; transfers go on: {}", s.losses, one_line(why));
            trouble(&mut s, why);
        }
        GraphicsEvent::Failed(why) => {
            s.ready = None;
            let t = trouble(&mut s, why);
            t.failed += 1;
            // Every 10 s for hours, while another session is on the screen.
            if t.failed <= 10 || t.failed.is_multiple_of(60) {
                tracing::warn!("graphics not restored, attempt {}: {}", t.failed, one_line(why));
            }
        }
    }
}

fn trouble<'a>(s: &'a mut State, why: &str) -> &'a mut Trouble {
    let now = Instant::now();
    let t = s.trouble.get_or_insert_with(|| Trouble { since: now, failed: 0, last: String::new(), here: Duration::ZERO, counted: now });
    t.last = one_line(why);
    t
}

pub fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The options of the window's graphics.
pub fn options() -> egui_wgpu::WgpuConfiguration {
    #[allow(unused_mut)]
    let mut o = egui_wgpu::WgpuConfiguration { on_graphics: std::sync::Arc::new(event), ..Default::default() };
    #[cfg(debug_assertions)]
    crate::test_control::refuse_devices(&mut o);
    o
}

fn limit() -> Duration {
    #[cfg(debug_assertions)]
    if let Some(ms) = std::env::var("ROLIDSCP_TEST_GIVE_UP_MS").ok().and_then(|v| v.parse().ok()) {
        return Duration::from_millis(ms);
    }
    GIVE_UP_AFTER
}

/// In every frame: the reason when the graphics cannot be restored and the
/// program has to end. `here` says whether this session is on the screen
/// (asked at most every 2 s, only while there is no picture).
pub fn give_up(here: impl FnOnce() -> bool) -> Option<String> {
    let mut s = state();
    if s.ready.is_some_and(|t| t.elapsed() > GOOD_AFTER) {
        s.trouble = None;
    }
    if s.ready.is_some() {
        // There is a picture: only the time without one counts, also when the
        // device is lost again and again (switching between two sessions).
        return None;
    }
    let t = s.trouble.as_mut()?;
    let step = t.counted.elapsed();
    if step >= Duration::from_secs(2).min(limit() / 4) {
        // A long pause between two frames is no proof that the user was here.
        if here() {
            t.here += step.min(Duration::from_secs(15));
        }
        t.counted = Instant::now();
    }
    (t.here >= limit()).then(|| format!("the graphics could not be restored in {} s ({} failed attempts): {}", t.here.as_secs(), t.failed, t.last))
}

/// Whether the user is in this session, as logind says; asked in a thread of
/// its own, so a system bus that does not answer cannot stop the window.
/// Without an answer: yes.
pub fn session_on_screen() -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ACTIVE: AtomicBool = AtomicBool::new(true);
    static ASKING: AtomicBool = AtomicBool::new(false);
    if !ASKING.swap(true, Ordering::Relaxed) {
        std::thread::spawn(|| {
            let a = rolid_disk::udisks::system_bus().and_then(|c| rolid_disk::udisks::session_active(&c));
            ACTIVE.store(a.unwrap_or(true), Ordering::Relaxed);
            ASKING.store(false, Ordering::Relaxed);
        });
    }
    ACTIVE.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The time without a picture counts only while the user is here.
    #[test]
    fn it_gives_up_only_while_the_user_is_here() {
        let past = |t: &mut Trouble, s: u64| t.counted = Instant::now().checked_sub(Duration::from_secs(s)).unwrap();
        assert_eq!(give_up(|| true), None, "no trouble");
        event(GraphicsEvent::Lost("test"));
        event(GraphicsEvent::Failed("no\n device"));
        for _ in 0..100 {
            past(state().trouble.as_mut().unwrap(), 10);
            assert_eq!(give_up(|| false), None, "another session is on the screen");
        }
        let mut n = 0;
        let why = loop {
            past(state().trouble.as_mut().unwrap(), 10);
            n += 1;
            if let Some(w) = give_up(|| true) {
                break w;
            }
        };
        assert_eq!(n, 12, "120 s");
        assert!(why.contains("no device") && why.contains("1 failed"), "{why}");
        // Lost again and again, but there is a picture in between.
        *state() = State::default();
        for _ in 0..100 {
            event(GraphicsEvent::Lost("test"));
            state().ready = Some(Instant::now());
            past(state().trouble.as_mut().unwrap(), 10);
            assert_eq!(give_up(|| true), None);
        }
        event(GraphicsEvent::Lost("test"));
        assert!(state().trouble.as_ref().unwrap().counted.elapsed() < Duration::from_secs(5), "the time with a picture does not count");
        // A good time ends the trouble.
        state().ready = Instant::now().checked_sub(GOOD_AFTER * 2);
        assert_eq!(give_up(|| true), None);
        *state() = State::default();
    }
}
