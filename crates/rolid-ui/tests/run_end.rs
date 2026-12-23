//! Every end of the program has its reason in the log, and the next start
//! says when the last run did not end properly (ADR 0036). The real program
//! on Xvfb.

mod gui;

use std::os::unix::process::ExitStatusExt;
use std::time::Duration;

struct Run {
    screen: gui::Screen,
    home: gui::Home,
    p: gui::Proc,
}

fn run() -> Option<Run> {
    let screen = gui::screen()?;
    let home = gui::Home::new();
    let dir = home.path("home");
    gui::workspace(&home, &dir, &dir);
    let mut p = home.start(&screen, &[]);
    home.wait_log(&mut p, "screen scale", 1, 60);
    std::thread::sleep(Duration::from_millis(500));
    Some(Run { screen, home, p })
}

impl Run {
    fn pid(&self) -> i32 {
        self.p.0.id() as i32
    }

    fn signal(&self, name: &str) {
        assert!(std::process::Command::new("kill").args(["-s", name, &self.pid().to_string()]).status().unwrap().success());
    }

    /// The lines about the end, and what the next start says about it.
    fn end(mut self) -> (std::process::ExitStatus, Vec<String>, Option<String>) {
        let st = gui::ended(&mut self.p, 30);
        let ends = self.home.log().lines().filter(|l| l.contains("RolidSCP end:")).map(String::from).collect();
        // The X server of the next start: this one may be gone.
        let screen = gui::screen().unwrap();
        let mut p = self.home.start(&screen, &[]);
        self.home.wait_log(&mut p, "RolidSCP start", 2, 60);
        self.home.wait_log(&mut p, "graphics: ", 2, 60);
        let told = self.home.log().lines().find(|l| l.contains("the last run did not end properly")).map(String::from);
        (st, ends, told)
    }
}

#[test]
fn a_closed_window() {
    let Some(r) = run() else { return };
    let log = r.home.log();
    assert!(log.contains("graphics: Vulkan, ") || log.contains("graphics: Gl, "), "{log}");
    assert!(log.contains(", driver "), "{log}");
    r.screen.close_window();
    let (st, ends, told) = r.end();
    assert!(st.success(), "{st}");
    assert!(ends.len() == 1 && ends[0].contains("the window was closed"), "{ends:?}");
    assert_eq!(told, None);
}

#[test]
fn a_signal_that_asks_to_end() {
    let Some(r) = run() else { return };
    r.signal("TERM");
    let (st, ends, told) = r.end();
    assert_eq!(st.signal(), Some(15), "{st}");
    assert!(ends.len() == 1 && ends[0].contains("the signal SIGTERM"), "{ends:?}");
    assert_eq!(told, None);
}

#[test]
fn a_kill_is_told_by_the_next_start() {
    let Some(r) = run() else { return };
    let pid = r.pid();
    r.signal("KILL");
    let (_, ends, told) = r.end();
    assert!(ends.is_empty(), "{ends:?}");
    let told = told.expect("the next start says nothing");
    assert!(told.contains("left no reason") && told.contains(&format!("pid {pid}")), "{told}");
}

#[test]
fn a_panic_with_its_text_and_place() {
    let Some(r) = run() else { return };
    r.home.control("panic");
    let (st, ends, told) = r.end();
    assert_eq!(st.code(), Some(101), "{st}");
    let wanted = |l: &str| l.contains("test panic in the thread of the window") && l.contains("test_control.rs:");
    assert!(ends.len() == 1 && wanted(&ends[0]), "{ends:?}");
    assert!(wanted(&told.unwrap()));
}

#[test]
fn a_fault_of_a_library() {
    let Some(r) = run() else { return };
    r.signal("SEGV");
    let (st, ends, told) = r.end();
    assert_eq!(st.signal(), Some(11), "{st}");
    assert!(ends.len() == 1 && ends[0].contains("SIGSEGV"), "{ends:?}");
    assert!(told.unwrap().contains("SIGSEGV"));
}

#[test]
fn a_lost_x_server() {
    let Some(mut r) = run() else { return };
    r.screen.server.0.kill().unwrap();
    r.screen.server.0.wait().unwrap();
    let (st, ends, told) = r.end();
    assert!(!st.success(), "{st}");
    // From libX11, or a panic of winit (then a second one can end it by SIGABRT).
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert!(told.as_deref().is_some_and(|t| t.contains("X server")), "{told:?}, {ends:?}");
}

/// Two copies at once: the one running is not taken for a crashed one.
#[test]
fn a_running_copy_is_not_a_crash() {
    let Some(r) = run() else { return };
    let mut second = r.home.start(&r.screen, &[]);
    r.home.wait_log(&mut second, "graphics: ", 2, 60);
    assert!(!r.home.log().contains("did not end properly"), "{}", r.home.log());
}
