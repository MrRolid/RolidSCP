//! Changes that make open connections doubtful (ADR 0016): the network changed
//! (an address or a route added or removed, seen through netlink) or the
//! computer woke from sleep. Each is a reason to ping every connection at once
//! instead of waiting for the keepalive.

use std::time::Duration;

/// Why the connections should be checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Network,
    Wake,
}

/// A wake is a gap of at least this much between the clock that counts sleep
/// and the one that does not.
pub const WAKE_GAP: Duration = Duration::from_secs(3);

/// The two clocks read at one moment: `awake` stops during sleep
/// (CLOCK_MONOTONIC), `boot` does not (CLOCK_BOOTTIME).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clocks {
    pub awake: Duration,
    pub boot: Duration,
}

impl Clocks {
    pub fn now() -> Clocks {
        Clocks { awake: Duration::ZERO, boot: Duration::ZERO }
    }

    /// The computer slept between `earlier` and `self`.
    pub fn slept_since(&self, earlier: &Clocks) -> bool {
        let _ = earlier;
        false
    }
}

/// Watches for changes in background threads and calls `on_change` for each
/// (network changes in a burst are reported once). Fails where the system
/// offers no netlink; the wake check then still runs.
pub fn start(on_change: impl Fn(Change) + Send + Sync + 'static) -> std::io::Result<()> {
    let _ = on_change;
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(awake: u64, boot: u64) -> Clocks {
        Clocks { awake: Duration::from_secs(awake), boot: Duration::from_secs(boot) }
    }

    #[test]
    #[ignore = "tests first (0.9.2): idle connections, ADR 0016"]
    fn a_gap_between_the_clocks_is_a_wake() {
        let before = at(100, 110);
        assert!(!at(101, 111).slept_since(&before), "a second awake");
        assert!(!at(160, 172).slept_since(&before), "a busy minute, 2 s of drift");
        assert!(at(101, 141).slept_since(&before), "30 s asleep");
        assert!(at(100, 3700).slept_since(&before), "an hour asleep");
    }

    #[test]
    #[ignore = "tests first (0.9.2): idle connections, ADR 0016"]
    fn the_clocks_are_read_from_the_system() {
        let a = Clocks::now();
        assert!(a.awake > Duration::ZERO && a.boot >= a.awake, "{a:?}");
        std::thread::sleep(Duration::from_millis(20));
        let b = Clocks::now();
        assert!(b.awake > a.awake && !b.slept_since(&a));
    }

    #[test]
    #[ignore = "tests first (0.9.2): idle connections, ADR 0016"]
    fn the_watch_starts_on_linux() {
        start(|_| {}).expect("netlink route socket");
    }
}
