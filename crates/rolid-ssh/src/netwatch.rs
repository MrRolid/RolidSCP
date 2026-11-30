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
        use rustix::time::{clock_gettime, clock_gettime_dynamic, ClockId, DynamicClockId};
        let d = |t: rustix::time::Timespec| Duration::new(t.tv_sec.max(0) as u64, t.tv_nsec.clamp(0, 999_999_999) as u32);
        let awake = d(clock_gettime(ClockId::Monotonic));
        // Without CLOCK_BOOTTIME no sleep can be seen: both clocks the same.
        let boot = clock_gettime_dynamic(DynamicClockId::Boottime).map(d).unwrap_or(awake);
        Clocks { awake, boot }
    }

    /// The computer slept between `earlier` and `self`.
    pub fn slept_since(&self, earlier: &Clocks) -> bool {
        let awake = self.awake.saturating_sub(earlier.awake);
        let boot = self.boot.saturating_sub(earlier.boot);
        boot.saturating_sub(awake) >= WAKE_GAP
    }
}

/// How often the clocks are compared.
const WAKE_TICK: Duration = Duration::from_secs(2);
/// Network changes come in bursts (an address, then its routes): one report
/// after the line is quiet for this long.
const SETTLE: Duration = Duration::from_millis(700);

/// The netlink groups of address and route changes, IPv4 and IPv6. Not the
/// links: wireless drivers report through them all the time.
const GROUPS: u32 = 0x10 | 0x40 | 0x100 | 0x400; // RTMGRP_IPV4_IFADDR, _IPV4_ROUTE, _IPV6_IFADDR, _IPV6_ROUTE

/// Watches for changes in background threads and calls `on_change` for each
/// (network changes in a burst are reported once). Fails where the system
/// offers no netlink; the wake check then still runs.
pub fn start(on_change: impl Fn(Change) + Send + Sync + 'static) -> std::io::Result<()> {
    let on_change = std::sync::Arc::new(on_change);
    let wake = on_change.clone();
    std::thread::Builder::new().name("rolid-wake".into()).spawn(move || {
        let mut last = Clocks::now();
        loop {
            std::thread::sleep(WAKE_TICK);
            let now = Clocks::now();
            if now.slept_since(&last) {
                tracing::info!("the computer woke from sleep: checking the connections");
                wake(Change::Wake);
            }
            last = now;
        }
    })?;
    let fd = route_socket()?;
    std::thread::Builder::new().name("rolid-netwatch".into()).spawn(move || {
        use rustix::net::{recv, sockopt, RecvFlags};
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            // Block until something changes…
            let _ = sockopt::set_socket_timeout(&fd, sockopt::Timeout::Recv, None);
            match recv(&fd, &mut buf[..], RecvFlags::empty()) {
                Ok(_) => {}
                Err(rustix::io::Errno::INTR | rustix::io::Errno::NOBUFS) => {}
                Err(e) => {
                    tracing::warn!("network watch ended: {e}");
                    return;
                }
            }
            // …then wait until the burst is over.
            let _ = sockopt::set_socket_timeout(&fd, sockopt::Timeout::Recv, Some(SETTLE));
            while recv(&fd, &mut buf[..], RecvFlags::empty()).is_ok() {}
            tracing::info!("the network changed: checking the connections");
            on_change(Change::Network);
        }
    })?;
    Ok(())
}

fn route_socket() -> std::io::Result<rustix::fd::OwnedFd> {
    use rustix::net::{bind, netlink::SocketAddrNetlink, socket_with, AddressFamily, SocketFlags, SocketType};
    // Protocol 0 is NETLINK_ROUTE.
    let fd = socket_with(AddressFamily::NETLINK, SocketType::RAW, SocketFlags::CLOEXEC, None)?;
    bind(&fd, &SocketAddrNetlink::new(0, GROUPS))?;
    Ok(fd)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(awake: u64, boot: u64) -> Clocks {
        Clocks { awake: Duration::from_secs(awake), boot: Duration::from_secs(boot) }
    }

    #[test]
    fn a_gap_between_the_clocks_is_a_wake() {
        let before = at(100, 110);
        assert!(!at(101, 111).slept_since(&before), "a second awake");
        assert!(!at(160, 172).slept_since(&before), "a busy minute, 2 s of drift");
        assert!(at(101, 141).slept_since(&before), "30 s asleep");
        assert!(at(100, 3700).slept_since(&before), "an hour asleep");
    }

    #[test]
    fn the_clocks_are_read_from_the_system() {
        let a = Clocks::now();
        assert!(a.awake > Duration::ZERO && a.boot >= a.awake, "{a:?}");
        std::thread::sleep(Duration::from_millis(20));
        let b = Clocks::now();
        assert!(b.awake > a.awake && !b.slept_since(&a));
    }

    #[test]
    fn the_watch_starts_on_linux() {
        start(|_| {}).expect("netlink route socket");
    }
}
