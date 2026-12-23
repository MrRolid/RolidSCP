//! Reading SMART never asks for a password (ADR 0030), checked against a
//! UDisks2 and a logind of our own on a D-Bus of our own: the program's
//! `DBUS_SYSTEM_BUS_ADDRESS` points there, so the very functions the panel
//! calls (`health::read_disk`, `health::read_temperature`) talk to them.
//!
//! - Every method call to UDisks2 carries `auth.no_user_interaction = true`
//!   (a boolean), and none asks the bus for interactive authorization.
//! - While logind says the session is not active, UDisks2 is not touched at
//!   all: no method call, no property read.
//! - When polkit refuses, the SMART reading is silently not shown: no
//!   question, no error.
//! - Without logind (or without a session) the reading goes on, with the
//!   option: polkit cannot ask then either.
//!
//! One test in this file: it sets the address of the system bus for the
//! whole process. The fake disks have names no real disk has.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rolid_disk::health::{read_disk, read_temperature};
use rolid_disk::physical::NoSmart;
use rolid_disk::smart::Kind;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue};

const ATA: &str = "rolidfakeata0";
const NVME: &str = "rolidfakenvme0";
const ATA_DRIVE: &str = "/org/freedesktop/UDisks2/drives/Fake_HDD_ATA0001";
const NVME_DRIVE: &str = "/org/freedesktop/UDisks2/drives/Fake_NVMe_NV0001";

/// One method call that reached the fake UDisks2.
#[derive(Clone, Debug)]
struct Call {
    member: String,
    /// `auth.no_user_interaction` as sent (`None` = not there).
    no_user_interaction: Option<OwnedValue>,
    nowakeup: Option<OwnedValue>,
    /// The ALLOW_INTERACTIVE_AUTHORIZATION flag of the message.
    interactive: bool,
}

#[derive(Default)]
struct State {
    calls: Vec<Call>,
    /// Property reads (Get/GetAll reach the getters).
    reads: usize,
    /// What polkit decides for SMART calls.
    allowed: bool,
    /// A call without the option while polkit would refuse: a password dialog.
    asked: Vec<String>,
}

type Shared = Arc<Mutex<State>>;

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.UDisks2.Error")]
enum UdisksError {
    #[zbus(error)]
    ZBus(zbus::Error),
    NotAuthorizedCanObtain(String),
    NotAuthorizedDismissed(String),
}

/// What a SMART method of the fake does with the caller's options, as
/// UDisks2 with polkit does: allowed, refused without asking, or asked.
fn polkit(state: &Shared, member: &str, hdr: &zbus::message::Header<'_>, opts: &HashMap<String, OwnedValue>) -> Result<(), UdisksError> {
    let mut s = state.lock().unwrap();
    let interactive = hdr.primary().flags().contains(zbus::message::Flags::AllowInteractiveAuth);
    let nui = opts.get("auth.no_user_interaction").cloned();
    s.calls.push(Call { member: member.into(), no_user_interaction: nui.clone(), nowakeup: opts.get("nowakeup").cloned(), interactive });
    if s.allowed {
        return Ok(());
    }
    let refuses_quietly = nui.as_ref().and_then(|v| bool::try_from(v).ok()) == Some(true);
    if refuses_quietly {
        Err(UdisksError::NotAuthorizedCanObtain("Not authorized to perform operation".into()))
    } else {
        s.asked.push(member.into());
        Err(UdisksError::NotAuthorizedDismissed("The authentication dialog was dismissed".into()))
    }
}

fn read(state: &Shared) {
    state.lock().unwrap().reads += 1;
}

struct Block {
    drive: OwnedObjectPath,
    state: Shared,
}

#[zbus::interface(name = "org.freedesktop.UDisks2.Block")]
impl Block {
    #[zbus(property)]
    fn drive(&self) -> OwnedObjectPath {
        read(&self.state);
        self.drive.clone()
    }
}

struct Drive {
    model: &'static str,
    serial: &'static str,
    rotation: i32,
    state: Shared,
}

#[zbus::interface(name = "org.freedesktop.UDisks2.Drive")]
impl Drive {
    #[zbus(property)]
    fn model(&self) -> String {
        read(&self.state);
        self.model.into()
    }
    #[zbus(property)]
    fn serial(&self) -> String {
        read(&self.state);
        self.serial.into()
    }
    #[zbus(property)]
    fn connection_bus(&self) -> String {
        read(&self.state);
        String::new()
    }
    #[zbus(property)]
    fn revision(&self) -> String {
        read(&self.state);
        "1.0".into()
    }
    #[zbus(property)]
    fn size(&self) -> u64 {
        read(&self.state);
        2_000_398_934_016
    }
    #[zbus(property)]
    fn rotation_rate(&self) -> i32 {
        read(&self.state);
        self.rotation
    }
}

/// `org.freedesktop.UDisks2.Drive.Ata` of a hard disk at 38 °C.
struct Ata {
    state: Shared,
}

/// One row of `SmartGetAttributes` (`a(ysqiiixia{sv})`).
type Row = (u8, String, u16, i32, i32, i32, i64, i32, HashMap<String, OwnedValue>);

#[zbus::interface(name = "org.freedesktop.UDisks2.Drive.Ata")]
impl Ata {
    fn smart_update(&self, options: HashMap<String, OwnedValue>, #[zbus(header)] hdr: zbus::message::Header<'_>) -> Result<(), UdisksError> {
        polkit(&self.state, "Ata.SmartUpdate", &hdr, &options)
    }

    fn smart_get_attributes(&self, options: HashMap<String, OwnedValue>, #[zbus(header)] hdr: zbus::message::Header<'_>) -> Result<Vec<Row>, UdisksError> {
        polkit(&self.state, "Ata.SmartGetAttributes", &hdr, &options)?;
        Ok(vec![
            (5, "reallocated-sector-count".into(), 0x33, 100, 100, 36, 0, 3, HashMap::new()),
            (194, "temperature-celsius-2".into(), 0x22, 62, 50, 0, 311_150, 4, HashMap::new()),
        ])
    }

    #[zbus(property)]
    fn smart_supported(&self) -> bool {
        read(&self.state);
        true
    }
    #[zbus(property)]
    fn smart_updated(&self) -> u64 {
        read(&self.state);
        1_766_300_000
    }
    #[zbus(property)]
    fn smart_failing(&self) -> bool {
        read(&self.state);
        false
    }
    #[zbus(property)]
    fn smart_temperature(&self) -> f64 {
        read(&self.state);
        311.15
    }
    #[zbus(property)]
    fn smart_power_on_seconds(&self) -> u64 {
        read(&self.state);
        3600 * 1000
    }
    #[zbus(property)]
    fn smart_selftest_status(&self) -> String {
        read(&self.state);
        "success".into()
    }
}

/// `org.freedesktop.UDisks2.NVMe.Controller` at 41 °C, 3 % worn.
struct Nvme {
    state: Shared,
}

#[zbus::interface(name = "org.freedesktop.UDisks2.NVMe.Controller")]
impl Nvme {
    fn smart_update(&self, options: HashMap<String, OwnedValue>, #[zbus(header)] hdr: zbus::message::Header<'_>) -> Result<(), UdisksError> {
        polkit(&self.state, "NVMe.SmartUpdate", &hdr, &options)
    }

    fn smart_get_attributes(
        &self,
        options: HashMap<String, OwnedValue>,
        #[zbus(header)] hdr: zbus::message::Header<'_>,
    ) -> Result<HashMap<String, OwnedValue>, UdisksError> {
        polkit(&self.state, "NVMe.SmartGetAttributes", &hdr, &options)?;
        let mut a = HashMap::new();
        a.insert("percent_used".to_string(), OwnedValue::from(3u8));
        a.insert("avail_spare".to_string(), OwnedValue::from(100u8));
        a.insert("spare_thresh".to_string(), OwnedValue::from(10u8));
        a.insert("media_errors".to_string(), OwnedValue::from(0u64));
        Ok(a)
    }

    #[zbus(property)]
    fn smart_updated(&self) -> u64 {
        read(&self.state);
        1_766_300_000
    }
    #[zbus(property)]
    fn smart_critical_warning(&self) -> Vec<String> {
        read(&self.state);
        Vec::new()
    }
    #[zbus(property)]
    fn smart_power_on_hours(&self) -> u64 {
        read(&self.state);
        1200
    }
    #[zbus(property)]
    fn smart_temperature(&self) -> u16 {
        read(&self.state);
        314
    }
}

/// `org.freedesktop.login1.Session` of `session/auto`.
struct Session {
    active: Arc<Mutex<bool>>,
}

#[zbus::interface(name = "org.freedesktop.login1.Session")]
impl Session {
    #[zbus(property)]
    fn active(&self) -> bool {
        *self.active.lock().unwrap()
    }
}

/// A dbus-daemon of our own, ended by its saved process when dropped.
struct Bus {
    daemon: std::process::Child,
    address: String,
    _dir: tempfile::TempDir,
}

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}

fn private_bus() -> Option<Bus> {
    let dir = tempfile::tempdir().unwrap();
    let address = format!("unix:path={}", dir.path().join("bus").display());
    let config = dir.path().join("bus.conf");
    std::fs::write(
        &config,
        format!(
            "<busconfig><type>session</type><listen>{address}</listen>\
             <policy context=\"default\"><allow send_destination=\"*\"/><allow receive_sender=\"*\"/>\
             <allow own=\"*\"/></policy></busconfig>"
        ),
    )
    .unwrap();
    let daemon = match std::process::Command::new("dbus-daemon").arg(format!("--config-file={}", config.display())).arg("--nofork").spawn() {
        Ok(d) => d,
        // CI installs dbus: there the test must run.
        Err(e) if std::env::var_os("CI").is_none() => {
            eprintln!("skipped: dbus-daemon cannot be started ({e})");
            return None;
        }
        Err(e) => panic!("dbus-daemon: {e}"),
    };
    for _ in 0..250 {
        if dir.path().join("bus").exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    // A test that hangs ends the bus and itself instead of waiting forever.
    let pid = daemon.id();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(120));
        eprintln!("the test hangs: the bus is ended");
        let _ = std::process::Command::new("kill").arg(pid.to_string()).status();
        std::process::exit(101);
    });
    Some(Bus { daemon, address, _dir: dir })
}

fn udisks(bus: &Bus, state: &Shared) -> zbus::blocking::Connection {
    let path = |s: &str| OwnedObjectPath::from(ObjectPath::try_from(s.to_string()).unwrap());
    zbus::blocking::connection::Builder::address(bus.address.as_str())
        .unwrap()
        .name("org.freedesktop.UDisks2")
        .unwrap()
        .serve_at(format!("/org/freedesktop/UDisks2/block_devices/{ATA}"), Block { drive: path(ATA_DRIVE), state: state.clone() })
        .unwrap()
        .serve_at(format!("/org/freedesktop/UDisks2/block_devices/{NVME}"), Block { drive: path(NVME_DRIVE), state: state.clone() })
        .unwrap()
        .serve_at(ATA_DRIVE, Drive { model: "Fake HDD", serial: "ATA0001", rotation: 7200, state: state.clone() })
        .unwrap()
        .serve_at(ATA_DRIVE, Ata { state: state.clone() })
        .unwrap()
        .serve_at(NVME_DRIVE, Drive { model: "Fake NVMe", serial: "NV0001", rotation: 0, state: state.clone() })
        .unwrap()
        .serve_at(NVME_DRIVE, Nvme { state: state.clone() })
        .unwrap()
        .build()
        .unwrap()
}

fn logind(bus: &Bus, active: &Arc<Mutex<bool>>) -> zbus::blocking::Connection {
    zbus::blocking::connection::Builder::address(bus.address.as_str())
        .unwrap()
        .name("org.freedesktop.login1")
        .unwrap()
        .serve_at("/org/freedesktop/login1/session/auto", Session { active: active.clone() })
        .unwrap()
        .build()
        .unwrap()
}

/// Every call carried the option as `true` and none allowed interaction;
/// nothing asked. Clears the record.
fn all_quiet(state: &Shared, what: &str) -> Vec<Call> {
    let mut s = state.lock().unwrap();
    let calls = std::mem::take(&mut s.calls);
    for c in &calls {
        let v = c.no_user_interaction.as_ref().map(bool::try_from);
        assert!(matches!(v, Some(Ok(true))), "{what}: {} without auth.no_user_interaction = true: {c:?}", c.member);
        assert!(!c.interactive, "{what}: {} allows interactive authorization", c.member);
    }
    assert!(s.asked.is_empty(), "{what}: a password dialog for {:?}", s.asked);
    s.reads = 0;
    calls
}

fn untouched(state: &Shared, what: &str) {
    let mut s = state.lock().unwrap();
    assert!(s.calls.is_empty(), "{what}: method calls in an inactive session: {:?}", s.calls);
    assert_eq!(s.reads, 0, "{what}: property reads in an inactive session");
    assert!(s.asked.is_empty(), "{what}: a password dialog for {:?}", s.asked);
    s.reads = 0;
}

/// The log of this process, for [`told_once`].
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A SATA disk has no NVMe interface. It is read every few minutes, and the
/// log says it once, not every time (0.9.4 wrote a warning of zbus each time).
fn told_once(log: &Log, cache: &std::path::Path) {
    for _ in 0..3 {
        read_temperature(ATA, Kind::Hdd);
        assert!(read_disk(ATA, cache, true).result.is_ok());
    }
    // zbus fills its cache in a task of its own.
    std::thread::sleep(Duration::from_millis(500));
    let text = String::from_utf8_lossy(&log.0.lock().unwrap()).into_owned();
    let lines: Vec<&str> = text.lines().filter(|l| l.contains("NVMe") || l.contains("GetAll")).collect();
    assert_eq!(lines.len(), 1, "{lines:#?}");
}

#[test]
fn smart_never_asks_for_a_password() {
    let log = Log::default();
    let to = log.clone();
    tracing_subscriber::fmt().with_ansi(false).with_writer(move || to.clone()).init();
    let Some(bus) = private_bus() else { return };
    // The only test of this binary: nothing else reads the environment now.
    std::env::set_var("DBUS_SYSTEM_BUS_ADDRESS", &bus.address);
    let state: Shared = Arc::new(Mutex::new(State { allowed: true, ..Default::default() }));
    let _udisks = udisks(&bus, &state);
    let active = Arc::new(Mutex::new(true));
    let login = logind(&bus, &active);
    let cache = tempfile::tempdir().unwrap();
    let cache = cache.path().join("smart.json");

    // 1. Active session, polkit allows: read as before, every call quiet.
    let h = read_disk(ATA, &cache, true);
    let r = h.result.as_ref().unwrap_or_else(|e| panic!("ATA read: {e:?}"));
    assert_eq!(r.report.model, "Fake HDD");
    assert_eq!(r.report.kind, Kind::Hdd);
    assert_eq!(r.report.temp_c, Some(38.0));
    assert!(r.report.attrs.iter().any(|a| a.id == 5), "{:?}", r.report.attrs);
    let calls = all_quiet(&state, "ATA read");
    assert!(calls.iter().any(|c| c.member == "Ata.SmartGetAttributes"), "{calls:?}");
    let h = read_disk(NVME, &cache, true);
    let r = h.result.as_ref().unwrap_or_else(|e| panic!("NVMe read: {e:?}"));
    assert_eq!(r.report.kind, Kind::Nvme);
    assert_eq!(r.report.wear_used, Some(3.0));
    let calls = all_quiet(&state, "NVMe read");
    assert!(calls.iter().any(|c| c.member == "NVMe.SmartGetAttributes"), "{calls:?}");
    assert_eq!(read_temperature(ATA, Kind::Hdd), Some(38.0));
    let calls = all_quiet(&state, "ATA temperature");
    let up = calls.iter().find(|c| c.member == "Ata.SmartUpdate").expect("the ATA temperature asks UDisks2 to read again");
    assert!(matches!(up.nowakeup.as_ref().map(bool::try_from), Some(Ok(true))), "a sleeping disk is not woken up: {up:?}");
    assert_eq!(read_temperature(NVME, Kind::Nvme), Some(41.0));
    let calls = all_quiet(&state, "NVMe temperature");
    assert!(calls.iter().any(|c| c.member == "NVMe.SmartUpdate"), "{calls:?}");

    // 2. Active session, polkit refuses: no question, the reading is not shown.
    state.lock().unwrap().allowed = false;
    for disk in [ATA, NVME] {
        let h = read_disk(disk, &cache, true);
        assert_eq!(h.result.as_ref().err(), Some(&NoSmart::NotOffered), "{disk} without the right: {:?}", h.result.as_ref().map(|r| &r.report.model));
        all_quiet(&state, &format!("{disk} read without the right"));
    }
    // UDisks2's own last reading, read again without the right to refresh it.
    assert_eq!(read_temperature(ATA, Kind::Hdd), Some(38.0));
    all_quiet(&state, "ATA temperature without the right");
    assert_eq!(read_temperature(NVME, Kind::Nvme), Some(41.0));
    all_quiet(&state, "NVMe temperature without the right");

    // 3. Another session on the screen: UDisks2 is not touched at all.
    state.lock().unwrap().allowed = true;
    *active.lock().unwrap() = false;
    for disk in [ATA, NVME] {
        let h = read_disk(disk, &cache, true);
        assert_eq!(h.result.as_ref().err(), Some(&NoSmart::Inactive), "{disk} in an inactive session");
        untouched(&state, &format!("{disk} read in an inactive session"));
        let h = read_disk(disk, &cache, false);
        assert_eq!(h.result.as_ref().err(), Some(&NoSmart::Inactive), "{disk} in an inactive session, from the cache");
        untouched(&state, &format!("{disk} cached read in an inactive session"));
    }
    assert_eq!(read_temperature(ATA, Kind::Hdd), None);
    assert_eq!(read_temperature(NVME, Kind::Nvme), None);
    untouched(&state, "temperatures in an inactive session");

    // 4. Back in the session: read again.
    *active.lock().unwrap() = true;
    assert!(read_disk(ATA, &cache, true).result.is_ok());
    all_quiet(&state, "ATA read after coming back");

    // 5. No logind on the bus: read, with the option (polkit cannot ask either).
    login.release_name("org.freedesktop.login1").expect("logind leaves the bus");
    assert!(read_disk(ATA, &cache, true).result.is_ok(), "without logind");
    assert_eq!(read_temperature(ATA, Kind::Hdd), Some(38.0));
    let calls = all_quiet(&state, "without logind");
    assert!(calls.iter().any(|c| c.member == "Ata.SmartUpdate"), "{calls:?}");

    // 6. A disk without NVMe in the log.
    told_once(&log, &cache);
}
