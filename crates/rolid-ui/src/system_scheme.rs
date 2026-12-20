//! Whether the desktop prefers a light or a dark look (ADR 0028), for the
//! color scheme "by the system". winit says nothing about it on X11, so it
//! is read from the desktop portal: `color-scheme` of the namespace
//! `org.freedesktop.appearance` (0 = no preference, 1 = dark, 2 = light),
//! and followed through its `SettingChanged` signal. Everything runs in a
//! thread of its own: the window never waits for D-Bus.

/// What a value of `color-scheme` means: `Some(true)` = dark, `Some(false)`
/// = light, `None` = no preference (the scheme is then light).
pub fn meaning(value: u32) -> Option<bool> {
    match value {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

const NAMESPACE: &str = "org.freedesktop.appearance";
const KEY: &str = "color-scheme";

/// A number in a variant, also in a variant in a variant (the old `Read`
/// wraps the value once more than `ReadOne`).
fn number(v: &zbus::zvariant::Value<'_>) -> Option<u32> {
    use zbus::zvariant::Value;
    match v {
        Value::U32(n) => Some(*n),
        Value::I32(n) => u32::try_from(*n).ok(),
        Value::U8(n) => Some(u32::from(*n)),
        Value::Value(inner) => number(inner),
        _ => None,
    }
}

/// The value now, through `ReadOne` (portal version 2) or `Read`.
fn read(proxy: &zbus::blocking::Proxy<'_>) -> Option<u32> {
    let one: zbus::Result<zbus::zvariant::OwnedValue> = proxy.call("ReadOne", &(NAMESPACE, KEY));
    let v = match one {
        Ok(v) => v,
        Err(_) => proxy.call::<_, _, zbus::zvariant::OwnedValue>("Read", &(NAMESPACE, KEY)).ok()?,
    };
    number(&v)
}

/// Start following the preference on the session bus (`address` = another
/// bus, for the tests). `report` gets the first answer (`None` when there is
/// no bus, no portal or no preference) and then every change.
pub fn follow(address: Option<String>, report: impl Fn(Option<bool>) + Send + 'static) {
    let spawned = std::thread::Builder::new().name("system-scheme".into()).spawn(move || {
        let conn = match &address {
            Some(a) => zbus::blocking::connection::Builder::address(a.as_str()).and_then(|b| b.build()),
            None => zbus::blocking::Connection::session(),
        };
        let conn = match conn {
            Ok(c) => c,
            Err(e) => {
                tracing::info!("color scheme of the system: no session bus ({e}), light");
                report(None);
                return;
            }
        };
        let proxy = match zbus::blocking::Proxy::new(
            &conn,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        ) {
            Ok(p) => p,
            Err(e) => {
                tracing::info!("color scheme of the system: no portal ({e}), light");
                report(None);
                return;
            }
        };
        // Subscribe before reading, so that no change falls in between.
        let signals = proxy.receive_signal("SettingChanged");
        let first = read(&proxy);
        tracing::info!("color scheme of the system: {first:?}");
        report(first.and_then(meaning));
        let Ok(signals) = signals else { return };
        for m in signals {
            let body = m.body();
            let Ok((namespace, key, value)) = body.deserialize::<(String, String, zbus::zvariant::Value<'_>)>() else {
                continue;
            };
            if namespace == NAMESPACE && key == KEY {
                let v = number(&value);
                tracing::info!("color scheme of the system changed: {v:?}");
                report(v.and_then(meaning));
            }
        }
    });
    if let Err(e) = spawned {
        tracing::warn!("color scheme of the system: no thread ({e})");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
        fn the_values_of_the_portal() {
        assert_eq!(meaning(1), Some(true));
        assert_eq!(meaning(2), Some(false));
        assert_eq!(meaning(0), None);
        assert_eq!(meaning(7), None, "a value of a newer portal");
    }

    /// A portal of our own on a bus of our own.
    struct FakePortal {
        value: std::sync::Arc<std::sync::Mutex<u32>>,
    }

    #[zbus::interface(name = "org.freedesktop.portal.Settings")]
    impl FakePortal {
        fn read_one(&self, namespace: &str, key: &str) -> zbus::fdo::Result<zbus::zvariant::OwnedValue> {
            if (namespace, key) != ("org.freedesktop.appearance", "color-scheme") {
                return Err(zbus::fdo::Error::Failed("unknown".into()));
            }
            Ok(zbus::zvariant::OwnedValue::from(*self.value.lock().unwrap()))
        }

        #[zbus(signal)]
        async fn setting_changed(
            emitter: &zbus::object_server::SignalEmitter<'_>,
            namespace: &str,
            key: &str,
            value: zbus::zvariant::Value<'_>,
        ) -> zbus::Result<()>;
    }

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

    fn private_bus() -> Bus {
        let dir = tempfile::tempdir().unwrap();
        let address = format!("unix:path={}", dir.path().join("bus").display());
        let config = dir.path().join("bus.conf");
        std::fs::write(
            &config,
            format!(
                "<busconfig><type>session</type><listen>{address}</listen>\
                 <policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/>\
                 <allow eavesdrop=\"true\"/><allow own=\"*\"/></policy></busconfig>"
            ),
        )
        .unwrap();
        let daemon = std::process::Command::new("dbus-daemon")
            .arg(format!("--config-file={}", config.display()))
            .arg("--nofork")
            .spawn()
            .expect("dbus-daemon");
        for _ in 0..100 {
            if dir.path().join("bus").exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Bus { daemon, address, _dir: dir }
    }

    fn next(rx: &mpsc::Receiver<Option<bool>>) -> Option<bool> {
        rx.recv_timeout(Duration::from_secs(10)).expect("an answer from the portal thread")
    }

    #[test]
        fn the_preference_is_read_and_followed_through_the_portal() {
        let bus = private_bus();
        let value = std::sync::Arc::new(std::sync::Mutex::new(1u32));
        let conn = zbus::blocking::connection::Builder::address(bus.address.as_str())
            .unwrap()
            .name("org.freedesktop.portal.Desktop")
            .unwrap()
            .serve_at("/org/freedesktop/portal/desktop", FakePortal { value: value.clone() })
            .unwrap()
            .build()
            .unwrap();
        let (tx, rx) = mpsc::channel();
        follow(Some(bus.address.clone()), move |v| {
            let _ = tx.send(v);
        });
        assert_eq!(next(&rx), Some(true), "dark at the start");
        let iface = conn
            .object_server()
            .interface::<_, FakePortal>("/org/freedesktop/portal/desktop")
            .unwrap();
        for (v, want) in [(2u32, Some(false)), (0, None), (1, Some(true))] {
            *value.lock().unwrap() = v;
            zbus::block_on(FakePortal::setting_changed(
                iface.signal_emitter(),
                "org.freedesktop.appearance",
                "color-scheme",
                zbus::zvariant::Value::from(v),
            ))
            .unwrap();
            assert_eq!(next(&rx), want, "after a change to {v}");
        }
        // A change of another setting is not a change of the scheme.
        zbus::block_on(FakePortal::setting_changed(
            iface.signal_emitter(),
            "org.gnome.desktop.interface",
            "font-name",
            zbus::zvariant::Value::from("Sans 10"),
        ))
        .unwrap();
        assert!(rx.recv_timeout(Duration::from_millis(500)).is_err(), "nothing for another setting");
    }

    #[test]
        fn without_a_portal_or_a_bus_the_answer_is_no_preference_and_comes_at_once() {
        // A bus without a portal.
        let bus = private_bus();
        let (tx, rx) = mpsc::channel();
        let t = std::time::Instant::now();
        follow(Some(bus.address.clone()), move |v| {
            let _ = tx.send(v);
        });
        assert_eq!(next(&rx), None);
        assert!(t.elapsed() < Duration::from_secs(3), "{:?}", t.elapsed());
        // No bus at all.
        let (tx, rx) = mpsc::channel();
        follow(Some("unix:path=/nonexistent/rolidscp-test-bus".into()), move |v| {
            let _ = tx.send(v);
        });
        assert_eq!(next(&rx), None);
        // A bus with a portal that says light, then the thread keeps quiet.
        drop(bus);
    }
}
