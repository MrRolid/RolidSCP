//! SMART data from UDisks2 over D-Bus (no root needed): `Drive.Ata` for
//! SATA disks, `NVMe.Controller` for NVMe.
//!
//! Never a password (ADR 0030): every method call carries
//! `auth.no_user_interaction = true`, so without the right polkit refuses
//! instead of asking, and a refused reading is simply not shown; logind
//! tells whether this session is active, and nothing is read while it is not.

use std::collections::HashMap;

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use crate::smart::{Attr, Kind, Report, Source};

const DEST: &str = "org.freedesktop.UDisks2";

/// The option of every method call: polkit refuses instead of asking.
const NO_QUESTION: &str = "auth.no_user_interaction";

/// Options of a method call: [`NO_QUESTION`] and `extra`.
fn options(extra: &[(&'static str, bool)]) -> HashMap<&'static str, Value<'static>> {
    let mut o = HashMap::new();
    o.insert(NO_QUESTION, Value::from(true));
    for (k, v) in extra {
        o.insert(*k, Value::from(*v));
    }
    o
}

/// polkit refused the call (with [`NO_QUESTION`] it never asks).
fn refused(e: &zbus::Error) -> bool {
    matches!(e, zbus::Error::MethodError(name, _, _) if name.as_str().starts_with("org.freedesktop.UDisks2.Error.NotAuthorized"))
}

/// The system bus (`DBUS_SYSTEM_BUS_ADDRESS` when set); `None` without one.
pub fn system_bus() -> Option<Connection> {
    Connection::system().ok()
}

/// Whether the login session of this program is active, from logind
/// (`session/auto`: the caller's session, else the user's display session).
/// `Some(false)` while another session is on the screen; `None` when logind
/// or a session cannot be asked.
pub fn session_active(conn: &Connection) -> Option<bool> {
    let p = zbus::blocking::proxy::Builder::<Proxy>::new(conn)
        .destination("org.freedesktop.login1")
        .ok()?
        .path("/org/freedesktop/login1/session/auto")
        .ok()?
        .interface("org.freedesktop.login1.Session")
        .ok()?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .ok()?;
    p.get_property::<bool>("Active").ok()
}

/// Object path part for a kernel device name (UDisks escapes all but letters and digits).
fn escape(name: &str) -> String {
    let mut s = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() {
            s.push(b as char);
        } else {
            s.push_str(&format!("_{b:02x}"));
        }
    }
    s
}

/// The drive of a whole disk and what UDisks knows about it.
pub struct Drive {
    conn: Connection,
    path: OwnedObjectPath,
    pub model: String,
    pub serial: String,
    pub bus: String,
}

/// Without a cache of the properties: they are read anew every time anyway,
/// and zbus writes a warning for every proxy of an interface that is not there.
fn proxy<'a>(conn: &Connection, path: &'a OwnedObjectPath, iface: &'a str) -> zbus::Result<Proxy<'a>> {
    zbus::blocking::proxy::Builder::<Proxy>::new(conn)
        .destination(DEST)?
        .path(path.as_str())?
        .interface(iface)?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
}

const NVME: &str = "org.freedesktop.UDisks2.NVMe.Controller";

/// Writes once per run and drive why there is no NVMe data; a SATA disk is
/// asked every few minutes.
fn tell_no_nvme(drive: &OwnedObjectPath, e: &zbus::Error) {
    static TOLD: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let mut told = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    if !told.iter().any(|d| d == drive.as_str()) {
        told.push(drive.as_str().to_string());
        tracing::info!("{} has no {NVME}, its ATA data are read ({e})", drive.as_str());
    }
}

/// The UDisks drive of `disk` (`sda`, `nvme0n1`) on the system bus; `None`
/// without UDisks.
pub fn drive(disk: &str) -> Option<Drive> {
    drive_on(&system_bus()?, disk)
}

/// The UDisks drive of `disk` on `conn`.
pub fn drive_on(conn: &Connection, disk: &str) -> Option<Drive> {
    let conn = conn.clone();
    let block = OwnedObjectPath::try_from(format!("/org/freedesktop/UDisks2/block_devices/{}", escape(disk))).ok()?;
    let b = proxy(&conn, &block, "org.freedesktop.UDisks2.Block").ok()?;
    let path: OwnedObjectPath = b.get_property("Drive").ok()?;
    if path.as_str() == "/" {
        return None;
    }
    let (model, serial, bus) = {
        let d = proxy(&conn, &path, "org.freedesktop.UDisks2.Drive").ok()?;
        let g = |k: &str| d.get_property::<String>(k).unwrap_or_default();
        (g("Model"), g("Serial"), g("ConnectionBus"))
    };
    Some(Drive { conn, path, model, serial, bus })
}

fn num(v: &OwnedValue) -> Option<u64> {
    if let Ok(x) = u64::try_from(v) {
        return Some(x);
    }
    if let Ok(x) = i64::try_from(v) {
        return u64::try_from(x).ok();
    }
    if let Ok(x) = u32::try_from(v) {
        return Some(x as u64);
    }
    if let Ok(x) = u16::try_from(v) {
        return Some(x as u64);
    }
    if let Ok(x) = u8::try_from(v) {
        return Some(x as u64);
    }
    None
}

/// Kelvin from UDisks to °C (0 = unknown).
fn kelvin(k: f64) -> Option<f64> {
    (k > 1.0).then(|| (k - 273.15).round())
}

impl Drive {
    /// Read SMART; `None` when UDisks has no SMART data for this drive or
    /// polkit refused it (not shown then, no question).
    pub fn smart(&self) -> Option<Report> {
        let got = match self.nvme() {
            Some(got) => got,
            None => self.ata()?,
        };
        let mut r = got.ok()?;
        r.model = self.model.clone();
        r.serial = self.serial.clone();
        if let Ok(d) = proxy(&self.conn, &self.path, "org.freedesktop.UDisks2.Drive") {
            r.firmware = d.get_property::<String>("Revision").unwrap_or_default();
            r.size = d.get_property::<u64>("Size").ok().filter(|s| *s > 0);
        }
        Some(r)
    }

    /// The temperature now (°C). Asks UDisks to read the disk again first, but
    /// never wakes up a sleeping disk; without the right to do that (refused,
    /// never asked) UDisks gives its own last reading (it refreshes it every
    /// few minutes).
    pub fn temperature(&self) -> Option<f64> {
        if let Ok(p) = proxy(&self.conn, &self.path, NVME) {
            if let Ok(k) = p.get_property::<u16>("SmartTemperature") {
                let _ = p.call_method("SmartUpdate", &(options(&[]),));
                let k = p.get_property::<u16>("SmartTemperature").unwrap_or(k);
                return kelvin(k as f64);
            }
        }
        let p = proxy(&self.conn, &self.path, "org.freedesktop.UDisks2.Drive.Ata").ok()?;
        if !p.get_property::<bool>("SmartSupported").unwrap_or(false) {
            return None;
        }
        let _ = p.call_method("SmartUpdate", &(options(&[("nowakeup", true)]),));
        p.get_property::<f64>("SmartTemperature").ok().and_then(kelvin)
    }

    /// `None`: no NVMe SMART; `Some(Err(Refused))`: polkit refused.
    fn nvme(&self) -> Option<Result<Report, Refused>> {
        let p = proxy(&self.conn, &self.path, NVME).ok()?;
        let updated: u64 = p.get_property("SmartUpdated").inspect_err(|e| tell_no_nvme(&self.path, e)).ok()?;
        if updated == 0 {
            return None;
        }
        let mut r = Report::new(Kind::Nvme, Source::Udisks);
        let warn: Vec<String> = p.get_property("SmartCriticalWarning").unwrap_or_default();
        r.nvme_critical = Some(warn.iter().fold(0u32, |acc, w| {
            acc | match w.as_str() {
                "spare" => 0x01,
                "temperature" => 0x02,
                "degraded" => 0x04,
                "readonly" => 0x08,
                "volatile_mem" => 0x10,
                "pmr_readonly" => 0x20,
                _ => 0x80,
            }
        }));
        r.power_on_hours = p.get_property::<u64>("SmartPowerOnHours").ok();
        r.temp_c = p.get_property::<u16>("SmartTemperature").ok().and_then(|k| kelvin(k as f64));
        let a: HashMap<String, OwnedValue> = match p.call("SmartGetAttributes", &(options(&[]),)) {
            Ok(a) => a,
            Err(e) if refused(&e) => return Some(Err(Refused)),
            Err(_) => HashMap::new(),
        };
        let g = |k: &str| a.get(k).and_then(num);
        r.spare = g("avail_spare").map(|v| v as f64);
        r.spare_thresh = g("spare_thresh").map(|v| v as f64);
        r.wear_used = g("percent_used").map(|v| v as f64);
        r.written_bytes = g("total_data_written");
        r.power_cycles = g("power_cycles");
        r.unsafe_shutdowns = g("unsafe_shutdowns");
        r.media_errors = g("media_errors");
        let mut keys: Vec<&String> = a.keys().collect();
        keys.sort();
        for k in keys {
            let raw = a.get(k).and_then(num).map(|n| n.to_string()).unwrap_or_else(|| format!("{:?}", a[k]));
            r.attrs.push(Attr { id: 0, name: k.clone(), raw, ..Default::default() });
        }
        Some(Ok(r))
    }

    /// `None`: no ATA SMART; `Some(Err(Refused))`: polkit refused.
    fn ata(&self) -> Option<Result<Report, Refused>> {
        let p = proxy(&self.conn, &self.path, "org.freedesktop.UDisks2.Drive.Ata").ok()?;
        let supported: bool = p.get_property("SmartSupported").unwrap_or(false);
        let updated: u64 = p.get_property("SmartUpdated").unwrap_or(0);
        if !supported || updated == 0 {
            return None;
        }
        let rotation: i32 = proxy(&self.conn, &self.path, "org.freedesktop.UDisks2.Drive").ok().and_then(|d| d.get_property("RotationRate").ok()).unwrap_or(-1);
        let mut r = Report::new(if rotation == 0 { Kind::Ssd } else { Kind::Hdd }, Source::Udisks);
        r.failing = p.get_property("SmartFailing").unwrap_or(false);
        r.temp_c = p.get_property::<f64>("SmartTemperature").ok().and_then(kelvin);
        r.power_on_hours = p.get_property::<u64>("SmartPowerOnSeconds").ok().filter(|s| *s > 0).map(|s| s / 3600);
        let st: String = p.get_property("SmartSelftestStatus").unwrap_or_default();
        r.self_test_failed = match st.as_str() {
            "success" => Some(false),
            s if s.starts_with("error") || s == "fatal" => Some(true),
            _ => None,
        };
        type Row = (u8, String, u16, i32, i32, i32, i64, i32, HashMap<String, OwnedValue>);
        let rows: Vec<Row> = match p.call("SmartGetAttributes", &(options(&[]),)) {
            Ok(rows) => rows,
            Err(e) if refused(&e) => return Some(Err(Refused)),
            Err(_) => Vec::new(),
        };
        for (id, name, _flags, value, worst, thresh, pretty, unit, _) in rows {
            // libatasmart units: 2 ms, 3 sectors, 4 mK, 5/6 percent, 7 MB.
            let raw = match unit {
                2 => format!("{} h", pretty / 3_600_000),
                4 => format!("{} °C", (pretty - 273_150) / 1000), // i18n-ok: a unit
                7 => format!("{pretty} MB"), // i18n-ok: a unit
                _ => pretty.to_string(),
            };
            if id == 241 && unit == 7 {
                r.written_bytes = u64::try_from(pretty).ok().map(|v| v << 20);
            }
            let opt = |v: i32| (v >= 0).then_some(v as i64);
            let failing = value >= 0 && thresh > 0 && value <= thresh;
            r.attrs.push(Attr { id: id as u32, name, value: opt(value), worst: opt(worst), thresh: opt(thresh), raw, failing });
        }
        r.fill_from_ata_attrs();
        Some(Ok(r))
    }
}

/// polkit refused a SMART call.
struct Refused;

#[cfg(test)]
mod tests {
    #[test]
    fn every_call_says_not_to_ask() {
        let o = super::options(&[("nowakeup", true)]);
        assert_eq!(o.get("auth.no_user_interaction"), Some(&zbus::zvariant::Value::from(true)));
        assert_eq!(o.get("nowakeup"), Some(&zbus::zvariant::Value::from(true)));
        assert_eq!(super::options(&[]).len(), 1);
    }

    /// A method call added later without the option would ask for a
    /// password again (ADR 0030): every call in this file passes `options(`.
    #[test]
    fn no_call_is_made_without_the_option() {
        let src = include_str!("udisks.rs");
        let code = &src[..src.find("#[cfg(test)]").unwrap()];
        let calls: Vec<&str> = code.lines().filter(|l| l.contains(".call(") || l.contains(".call_method(")).collect();
        assert_eq!(calls.len(), 4, "{calls:#?}");
        for l in calls {
            assert!(l.contains("options("), "a call without the option: {l}");
        }
    }

    #[test]
    fn object_path_names() {
        assert_eq!(super::escape("nvme0n1"), "nvme0n1");
        assert_eq!(super::escape("dm-0"), "dm_2d0");
    }
}
