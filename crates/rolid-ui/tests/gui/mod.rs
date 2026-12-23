//! The real program on a private X server (Xvfb), with a throwaway HOME.
#![allow(dead_code)]

use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, ImageFormat};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

/// A child process ended by its own handle.
pub struct Proc(pub Child);

impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub struct Screen {
    pub server: Proc,
    pub display: String,
    c: RustConnection,
    root: u32,
}

pub const DOWN: u32 = 0xff54;
pub const ENTER: u32 = 0xff0d;
pub const F3: u32 = 0xffc0;
pub const F5: u32 = 0xffc2;
pub const F6: u32 = 0xffc3;
pub const F7: u32 = 0xffc4;
pub const W: u16 = 1280;
pub const H: u16 = 800;

/// A private X server; `None` (and a message) when Xvfb is not installed. The
/// CI has it, so there it is an error.
pub fn screen() -> Option<Screen> {
    let (rd, wr) = std::io::pipe().unwrap();
    rustix::io::fcntl_setfd(&wr, rustix::io::FdFlags::empty()).unwrap();
    let fd = std::os::fd::AsRawFd::as_raw_fd(&wr);
    let child = Command::new("Xvfb")
        .args(["-displayfd", &fd.to_string(), "-screen", "0", &format!("{W}x{H}x24"), "-nolisten", "tcp"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(child) = child else {
        assert!(std::env::var_os("CI").is_none(), "Xvfb is missing in the CI");
        eprintln!("Xvfb is not installed: the test with an X server is skipped");
        return None;
    };
    let server = Proc(child);
    drop(wr);
    let mut num = String::new();
    std::io::BufReader::new(rd).read_line(&mut num).unwrap();
    let display = format!(":{}", num.trim());
    let (c, n) = RustConnection::connect(Some(&display)).unwrap();
    let root = c.setup().roots[n].root;
    // The pointer in a corner: nothing on the screen reacts to it.
    c.xtest_fake_input(6, 0, 0, root, (W - 1) as i16, (H - 1) as i16, 0).unwrap();
    c.flush().unwrap();
    Some(Screen { server, display, c, root })
}

impl Screen {
    /// The pixels of the screen.
    pub fn shot(&self) -> Vec<u8> {
        self.c.get_image(ImageFormat::Z_PIXMAP, self.root, 0, 0, W, H, !0).unwrap().reply().unwrap().data
    }

    /// Waits until the screen shows something and stays the same for 1 s.
    pub fn settled(&self) -> Vec<u8> {
        let end = Instant::now() + Duration::from_secs(60);
        let (mut last, mut since) = (self.shot(), Instant::now());
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let now = self.shot();
            // A blinking text cursor is no change.
            if different(&now, &last) > 0.0002 {
                (last, since) = (now, Instant::now());
            } else if since.elapsed() > Duration::from_secs(1) && colors(&last) > 20 {
                return last;
            }
            assert!(Instant::now() < end, "the screen does not settle ({} colors)", colors(&last));
        }
    }

    /// The program's window gets the keyboard (there is no window manager).
    pub fn focus(&self) {
        let kids = self.c.query_tree(self.root).unwrap().reply().unwrap().children;
        for w in kids {
            let g = self.c.get_geometry(w).unwrap().reply().unwrap();
            if g.width > 600 {
                self.c.set_input_focus(x11rb::protocol::xproto::InputFocus::POINTER_ROOT, w, x11rb::CURRENT_TIME).unwrap();
            }
        }
        self.c.flush().unwrap();
        std::thread::sleep(Duration::from_millis(200));
    }

    /// Moves the pointer over the window and back into its corner.
    pub fn wiggle(&self) {
        for i in 0..10i16 {
            self.c.xtest_fake_input(6, 0, 0, self.root, 300 + 20 * i, 300 + 10 * i, 0).unwrap();
            self.c.flush().unwrap();
            std::thread::sleep(Duration::from_millis(7));
        }
        self.c.xtest_fake_input(6, 0, 0, self.root, (W - 1) as i16, (H - 1) as i16, 0).unwrap();
        self.c.flush().unwrap();
    }

    /// Presses and releases the key with this keysym.
    pub fn key(&self, keysym: u32) {
        let s = self.c.setup();
        let (min, max) = (s.min_keycode, s.max_keycode);
        let m = self.c.get_keyboard_mapping(min, max - min + 1).unwrap().reply().unwrap();
        let per = m.keysyms_per_keycode as usize;
        let at = m.keysyms.chunks(per).position(|k| k[0] == keysym).expect("no such key");
        let code = min + at as u8;
        for kind in [2, 3] {
            self.c.xtest_fake_input(kind, code, 0, self.root, 0, 0, 0).unwrap();
            self.c.flush().unwrap();
            std::thread::sleep(Duration::from_millis(40));
        }
    }

    /// Asks the window to close, as the X in its title bar does.
    pub fn close_window(&self) {
        use x11rb::protocol::xproto::{ClientMessageEvent, EventMask};
        let atom = |n: &str| self.c.intern_atom(false, n.as_bytes()).unwrap().reply().unwrap().atom;
        let (protocols, delete) = (atom("WM_PROTOCOLS"), atom("WM_DELETE_WINDOW"));
        for w in self.c.query_tree(self.root).unwrap().reply().unwrap().children {
            if self.c.get_geometry(w).unwrap().reply().unwrap().width > 600 {
                let ev = ClientMessageEvent::new(32, w, protocols, [delete, 0, 0, 0, 0]);
                self.c.send_event(false, w, EventMask::NO_EVENT, ev).unwrap();
            }
        }
        self.c.flush().unwrap();
    }
}

/// The share of pixels that differ.
pub fn different(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    let n = a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0).filter(|(a, b)| a != b).count();
    n as f64 / (a.len() / 4) as f64
}

fn colors(px: &[u8]) -> usize {
    px.as_chunks::<4>().0.iter().step_by(7).map(|p| [p[0], p[1], p[2]]).collect::<std::collections::HashSet<_>>().len()
}

/// Folders of one program: HOME, settings, state, log, control.
pub struct Home {
    pub dir: tempfile::TempDir,
}

impl Home {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        for d in ["home", "cfg", "state", "log", "ctl", "run"] {
            std::fs::create_dir(dir.path().join(d)).unwrap();
        }
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.path().join("run"), std::fs::Permissions::from_mode(0o700)).unwrap();
        Self { dir }
    }

    pub fn path(&self, p: &str) -> PathBuf {
        self.dir.path().join(p)
    }

    pub fn start(&self, screen: &Screen, env: &[(&str, &str)]) -> Proc {
        // A core limit of 1 byte: no dump of the memory by the system (it takes
        // half a minute). prlimit becomes the program, with the same PID.
        let mut c = Command::new("prlimit");
        c.args(["--core=1:1", env!("CARGO_BIN_EXE_rolidscp")]).env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("LANG", "C.UTF-8")
            .env("HOME", self.path("home"))
            .env("XDG_RUNTIME_DIR", self.path("run"))
            .env("ROLIDSCP_CONFIG_DIR", self.path("cfg"))
            .env("ROLIDSCP_STATE_DIR", self.path("state"))
            .env("ROLIDSCP_LOG_DIR", self.path("log"))
            .env("ROLIDSCP_TEST_CONTROL", self.path("ctl"))
            .env("ROLIDSCP_DATE", "2026-06-15")
            .env("DISPLAY", &screen.display)
            .envs(env.iter().copied())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(std::fs::OpenOptions::new().create(true).append(true).open(self.path("stderr")).unwrap());
        Proc(c.spawn().unwrap())
    }

    pub fn control(&self, name: &str) {
        std::fs::write(self.path("ctl").join(name), "").unwrap();
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(self.path("log/rolidscp.log")).unwrap_or_default()
    }

    pub fn stderr(&self) -> String {
        std::fs::read_to_string(self.path("stderr")).unwrap_or_default()
    }

    /// Waits until the log has `text` `n` times.
    pub fn wait_log(&self, p: &mut Proc, text: &str, n: usize, secs: u64) {
        let end = Instant::now() + Duration::from_secs(secs);
        while self.log().matches(text).count() < n {
            if let Some(st) = p.0.try_wait().unwrap() {
                panic!("the program ended ({st}) before {text:?}:\n{}", self.stderr());
            }
            assert!(Instant::now() < end, "no {text:?} in the log:\n{}", self.log());
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// The end of the program within `secs`.
#[track_caller]
pub fn ended(p: &mut Proc, secs: u64) -> std::process::ExitStatus {
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        if let Some(st) = p.0.try_wait().unwrap() {
            return st;
        }
        assert!(
            Instant::now() < end,
            "the program did not end: {}",
            std::fs::read_to_string(format!("/proc/{}/status", p.0.id())).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Two local panels.
pub fn workspace(home: &Home, left: &Path, right: &Path) {
    let side = |name: &str, p: &Path| {
        format!("[{name}]\nactive = 0\n[[{name}.tab]]\ncolor = \"#FFFFFF\"\n[{name}.tab.location]\nkind = \"local\"\npath = \"{}\"\n", p.display())
    };
    std::fs::write(home.path("cfg/workspace.toml"), format!("active_side = 0\n{}{}", side("left", left), side("right", right))).unwrap();
}
