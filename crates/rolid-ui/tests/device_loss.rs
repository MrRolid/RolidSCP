//! The graphics device is lost while the program runs (switching between two
//! graphical sessions on NVIDIA does it): the window comes back by itself and
//! nothing else is touched (ADR 0035). The real program on Xvfb; the device
//! is made invalid by `test_control.rs`.

mod gui;

use std::time::Duration;

/// Starts with a folder of files and one picture; the cursor is on the picture.
fn start(env: &[(&str, &str)]) -> Option<(gui::Screen, gui::Home, gui::Proc)> {
    let screen = gui::screen()?;
    let home = gui::Home::new();
    let dir = home.path("home/files");
    std::fs::create_dir(&dir).unwrap();
    let icon = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/screenshots");
    let png = std::fs::read_dir(icon).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "png"));
    std::fs::copy(png.expect("a picture"), dir.join("a picture.png")).unwrap();
    for i in 0..30 {
        std::fs::write(dir.join(format!("file {i:02}.txt")), "x").unwrap();
    }
    gui::workspace(&home, &dir, &dir);
    let mut p = home.start(&screen, env);
    home.wait_log(&mut p, "screen scale", 1, 60);
    screen.settled();
    screen.focus();
    screen.key(gui::DOWN);
    Some((screen, home, p))
}

/// Loses the device `n` times while the pointer moves, so that it also
/// happens in the middle of a frame; the window must look as before.
fn lose(screen: &gui::Screen, home: &gui::Home, p: &mut gui::Proc, n: usize) {
    let before = screen.settled();
    for k in 1..=n {
        home.control("lose-device");
        let end = std::time::Instant::now() + Duration::from_secs(30);
        while home.log().matches("graphics restored").count() < k {
            assert!(p.0.try_wait().unwrap().is_none(), "the program ended:\n{}", home.stderr());
            assert!(std::time::Instant::now() < end, "not restored:\n{}", home.log());
            screen.wiggle();
        }
    }
    // The text cursor may change meanwhile; missing texts or icons would be far
    // more. Without the row with the free space of the disk: other tests write
    // to the same disk, and a number of another width moves the whole row.
    let without_space = |mut shot: Vec<u8>| {
        let row = shot.len() / gui::H as usize;
        shot[140 * row..160 * row].fill(0);
        shot
    };
    let share = gui::different(&without_space(screen.settled()), &without_space(before));
    assert!(share < 0.001, "the window looks different: {share}");
}

#[test]
fn the_window_and_an_open_dialog_come_back() {
    let Some((screen, home, mut p)) = start(&[]) else { return };
    screen.key(gui::F7);
    std::thread::sleep(Duration::from_millis(500));
    for c in "unfinished".chars() {
        screen.key(c as u32);
    }
    lose(&screen, &home, &mut p, 5);
    // The dialog is not only a picture: Enter makes the folder.
    screen.key(gui::ENTER);
    std::thread::sleep(Duration::from_secs(1));
    assert!(home.path("home/files/unfinished").is_dir());
}

/// A second window (the viewer) with a picture, whose pixels only the graphics
/// device had.
#[test]
fn the_viewer_with_a_picture_comes_back() {
    let Some((screen, home, mut p)) = start(&[]) else { return };
    let without = screen.settled();
    screen.key(gui::F3);
    std::thread::sleep(Duration::from_secs(1));
    assert!(gui::different(&screen.settled(), &without) > 0.1, "no viewer");
    lose(&screen, &home, &mut p, 3);
}

/// The same with OpenGL, for computers without Vulkan.
#[test]
fn the_window_comes_back_with_opengl() {
    let Some((screen, home, mut p)) = start(&[("WGPU_BACKEND", "gl")]) else { return };
    assert!(home.log().contains("graphics: Gl, "), "{}", home.log());
    lose(&screen, &home, &mut p, 3);
}

#[path = "../../rolid-ssh/tests/sshd/mod.rs"]
mod sshd;

/// A big file on its way to a real SSH server, both panels in the workspace.
struct Transfer {
    screen: gui::Screen,
    home: gui::Home,
    _srv: sshd::Sshd,
    src: std::path::PathBuf,
    dst: std::path::PathBuf,
}

/// Limited to 30 MiB/s, so that it is under way for a known time.
fn transfer(name: &str, mib: usize) -> Option<Transfer> {
    use std::io::Write;
    let screen = gui::screen()?;
    let srv = sshd::Sshd::start(name)?;
    let home = gui::Home::new();
    let (src, dst) = (home.path("home/src"), srv.data_dir("dst"));
    std::fs::create_dir(&src).unwrap();
    let mut f = std::io::BufWriter::new(std::fs::File::create(src.join("big.bin")).unwrap());
    let mut x = 88_172_645_463_325_252u64;
    for _ in 0..mib * 1024 * 128 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        f.write_all(&x.to_le_bytes()).unwrap();
    }
    f.flush().unwrap();
    std::fs::create_dir(home.path("home/.ssh")).unwrap();
    std::fs::copy(&srv.known_hosts, home.path("home/.ssh/known_hosts")).unwrap();
    std::fs::write(home.path("cfg/settings.toml"), "speed_limit_kib = 30720\n").unwrap();
    std::fs::write(
        home.path("cfg/workspace.toml"),
        format!(
            "active_side = 0\n[left]\nactive = 0\n[[left.tab]]\ncolor = \"#FFFFFF\"\n[left.tab.location]\nkind = \"local\"\npath = \"{}\"\n\
             [right]\nactive = 0\n[[right.tab]]\ncolor = \"#FFFFFF\"\n[right.tab.location]\nkind = \"remote\"\npath = \"{}\"\n\
             [right.tab.location.target]\nhost = \"127.0.0.1\"\nport = {}\nuser = \"{}\"\nkey_path = \"{}\"\n",
            src.display(),
            dst.display(),
            srv.port,
            srv.user,
            srv.client_key.display()
        ),
    )
    .unwrap();
    Some(Transfer { screen, home, _srv: srv, src, dst })
}

impl Transfer {
    /// F5 and Enter: the copy is under way when its part file grows.
    fn copy(&self, p: &mut gui::Proc) {
        self.home.wait_log(p, "server clock of", 1, 60);
        self.screen.settled();
        self.screen.focus();
        for key in [gui::DOWN, gui::F5, gui::ENTER] {
            self.screen.key(key);
            std::thread::sleep(Duration::from_millis(700));
        }
        let end = std::time::Instant::now() + Duration::from_secs(20);
        while self.part().is_none_or(|n| n < 1 << 20) {
            if std::time::Instant::now() > end {
                panic!("no transfer; in the target: {:?}\n{}", std::fs::read_dir(&self.dst).unwrap().flatten().collect::<Vec<_>>(), self.home.log());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn part(&self) -> Option<u64> {
        std::fs::metadata(self.dst.join("big.bin.filepart")).ok().map(|m| m.len())
    }

    fn sum(p: &std::path::Path) -> String {
        let out = std::process::Command::new("sha256sum").arg(p).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().split(' ').next().unwrap().to_string()
    }
}

/// The device is lost three times while a file goes to a server: the transfer
/// is not interrupted and the file is the same.
#[test]
fn a_transfer_goes_on_while_the_device_is_lost() {
    let Some(t) = transfer("device-loss", 300) else { return };
    let mut p = t.home.start(&t.screen, &[]);
    t.copy(&mut p);
    for n in 1..=3 {
        t.home.control("lose-device");
        t.home.wait_log(&mut p, "graphics restored", n, 30);
        std::thread::sleep(Duration::from_millis(500));
        assert!(t.part().is_some(), "the transfer ended before loss {n}: the file is too small for this test");
    }
    let end = std::time::Instant::now() + Duration::from_secs(90);
    while !t.dst.join("big.bin").exists() {
        assert!(std::time::Instant::now() < end, "the transfer did not end:\n{}", t.home.log());
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(Transfer::sum(&t.src.join("big.bin")), Transfer::sum(&t.dst.join("big.bin")));
    assert!(!t.home.log().contains("connection lost"), "{}", t.home.log());
    assert!(p.0.try_wait().unwrap().is_none(), "the program ended");
}

/// No device can be made any more: the transfer is stopped in order, its part
/// file stays, the reason is in the log and the next start tells it.
#[test]
fn it_ends_in_order_when_the_device_does_not_come_back() {
    let Some(t) = transfer("no-device", 300) else { return };
    let mut p = t.home.start(&t.screen, &[("ROLIDSCP_TEST_GIVE_UP_MS", "3000")]);
    t.copy(&mut p);
    t.home.control("no-device");
    t.home.control("lose-device");
    let st = gui::ended(&mut p, 40);
    let log = t.home.log();
    assert_eq!(st.code(), Some(1), "{log}");
    assert!(log.contains("RolidSCP end: the graphics could not be restored"), "{log}");
    assert!(log.contains("test: no graphics device"), "{log}");
    assert!(log.contains("operations stopped after") && log.contains(" 0 still running"), "{log}");
    assert!(t.part().is_some_and(|n| n > 0) && t.dst.join("big.bin.filepart-info").exists(), "the part file stays");
    std::fs::remove_file(t.home.path("ctl/no-device")).unwrap();
    let mut p = t.home.start(&t.screen, &[]);
    t.home.wait_log(&mut p, "the last run did not end properly", 1, 60);
    assert!(t.home.log().lines().any(|l| l.contains("did not end properly") && l.contains("could not be restored")));
}

/// A folder of the memory disk, another file system than the target folder:
/// there a move has to copy, verify and delete.
fn move_between_disks(mib: usize, env: &[(&str, &str)]) -> Option<(Move, gui::Proc)> {
    let from = tempfile::tempdir_in("/dev/shm").ok()?;
    let to = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    use std::os::unix::fs::MetadataExt;
    let dev = |p: &std::path::Path| std::fs::metadata(p).unwrap().dev();
    if dev(from.path()) == dev(to.path()) {
        eprintln!("no second file system for a move: skipped");
        return None;
    }
    let screen = gui::screen()?;
    let home = gui::Home::new();
    let data: Vec<u8> = (0..mib as u32 * 1024 * 256).flat_map(|i| i.wrapping_mul(0x9E37_79B1).to_le_bytes()).collect();
    std::fs::write(from.path().join("big.bin"), data).unwrap();
    std::fs::write(home.path("cfg/settings.toml"), "speed_limit_kib = 51200\n").unwrap();
    gui::workspace(&home, from.path(), to.path());
    let t = Move { screen, home, from, to };
    let mut p = t.home.start(&t.screen, env);
    t.home.wait_log(&mut p, "screen scale", 1, 60);
    t.screen.settled();
    t.screen.focus();
    for key in [gui::DOWN, gui::F6, gui::ENTER] {
        t.screen.key(key);
        std::thread::sleep(Duration::from_millis(700));
    }
    let end = std::time::Instant::now() + Duration::from_secs(20);
    while !t.to.path().join("big.bin.filepart").exists() {
        assert!(std::time::Instant::now() < end, "no move:\n{}", t.home.log());
        std::thread::sleep(Duration::from_millis(20));
    }
    Some((t, p))
}

struct Move {
    screen: gui::Screen,
    home: gui::Home,
    from: tempfile::TempDir,
    to: tempfile::TempDir,
}

/// The device is lost while a move copies, and again and again while it writes
/// to the disk, verifies and deletes: the move ends as it should.
#[test]
fn a_move_goes_on_while_the_device_is_lost_in_every_phase() {
    let Some((t, mut p)) = move_between_disks(400, &[]) else { return };
    let (src, dst) = (t.from.path().join("big.bin"), t.to.path().join("big.bin"));
    let sum = Transfer::sum(&src);
    let (mut losses, mut after_the_copy) = (0, 0);
    let end = std::time::Instant::now() + Duration::from_secs(120);
    while src.exists() {
        assert!(std::time::Instant::now() < end, "the move did not end:\n{}", t.home.log());
        // Copied under its real name, the original still there: written and verified.
        let copied = dst.exists();
        // The pauses between the attempts grow: two losses while it copies.
        if !copied && losses == 2 {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        t.home.control("lose-device");
        losses += 1;
        after_the_copy += usize::from(copied && src.exists());
        t.home.wait_log(&mut p, "graphics restored", losses, 30);
        std::thread::sleep(Duration::from_millis(if copied { 0 } else { 300 }));
    }
    assert_eq!(Transfer::sum(&dst), sum, "the original is gone, the copy has to be whole");
    eprintln!("{losses} losses, {after_the_copy} of them after the copy");
    assert!(losses > 1, "{losses} losses");
    std::thread::sleep(Duration::from_secs(1));
    assert!(p.0.try_wait().unwrap().is_none(), "the program ended:\n{}\n{}", t.home.log(), t.home.stderr());
}

/// The driver panics while the lost device is dropped (seen with lavapipe: "a
/// SwapchainAcquireSemaphore that is still in use"). The dead device must not
/// stay in the painter, or a new one is never made.
#[test]
fn a_panic_while_the_lost_device_is_dropped_does_not_stop_the_recovery() {
    let Some(screen) = gui::screen() else { return };
    let home = gui::Home::new();
    let mut p = home.start(&screen, &[("ROLIDSCP_TEST_DROP_PANIC", "1")]);
    home.wait_log(&mut p, "screen scale", 1, 60);
    screen.settled();
    for n in 1..=2 {
        home.control("lose-device");
        home.wait_log(&mut p, "graphics restored", n, 30);
    }
    assert!(home.log().contains("while dropping the lost graphics device"), "{}", home.log());
}

/// The graphics does not come back and the program ends in the middle of a
/// move: the original is where it was.
#[test]
fn a_move_keeps_its_original_when_the_graphics_does_not_come_back() {
    let Some((t, mut p)) = move_between_disks(800, &[("ROLIDSCP_TEST_GIVE_UP_MS", "3000")]) else { return };
    let sum = Transfer::sum(&t.from.path().join("big.bin"));
    t.home.control("no-device");
    t.home.control("lose-device");
    assert_eq!(gui::ended(&mut p, 40).code(), Some(1), "{}", t.home.log());
    assert_eq!(Transfer::sum(&t.from.path().join("big.bin")), sum);
    assert!(t.to.path().join("big.bin.filepart").exists(), "the part file stays");
}
