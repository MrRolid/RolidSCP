//! The free space of the panels on screen keeps up by itself (ADR 0027).
//!
//! * A local disk is read every [`LOCAL_FOCUSED`] while the window has the
//!   focus, every [`LOCAL_UNFOCUSED`] without it; a server or a network file
//!   system every [`FAR`]. Only the current tab of each side, never while the
//!   window is minimized.
//! * After the program's own operations at once; a server at most once in
//!   [`AFTER_OP_FAR`].
//! * The query runs in the background runtime, never in the thread of the
//!   window. At most one query per panel is under way: the next one starts
//!   only when the last one has really ended (a dead network disk blocks one
//!   thread, not more). After [`UNANSWERED`] the shown number is unknown.
//! * Only the space is read here: the disks, the file system type and SMART
//!   are read after a folder is listed (`App::request_disk_info`).

use std::time::{Duration, Instant};

use eframe::egui;

use super::{App, PaneRef};

pub const LOCAL_FOCUSED: Duration = Duration::from_secs(3);
pub const LOCAL_UNFOCUSED: Duration = Duration::from_secs(10);
pub const FAR: Duration = Duration::from_secs(30);
pub const AFTER_OP_FAR: Duration = Duration::from_secs(5);
pub const UNANSWERED: Duration = Duration::from_secs(10);

/// How far the disk of a panel is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// A disk of this computer.
    Local,
    /// NFS, SMB, sshfs…: `statvfs` goes over the network.
    Network,
    /// A server panel (SFTP).
    Server,
}

/// The polling state of one panel.
#[derive(Clone, Copy, Debug, Default)]
pub struct Poll {
    /// When the last query was started.
    pub asked: Option<Instant>,
    /// A query is under way (cleared only by its answer).
    pub in_flight: bool,
    /// One of the program's own operations ended since the last query.
    pub after_op: bool,
}

/// The time between two queries.
pub fn interval(reach: Reach, focused: bool) -> Duration {
    match (reach, focused) {
        (Reach::Local, true) => LOCAL_FOCUSED,
        (Reach::Local, false) => LOCAL_UNFOCUSED,
        (Reach::Network | Reach::Server, _) => FAR,
    }
}

/// How long until the space of a panel should be read (zero = now; `None` =
/// not while a query is under way).
pub fn wait(poll: &Poll, reach: Reach, focused: bool, now: Instant) -> Option<Duration> {
    if poll.in_flight {
        return None;
    }
    let Some(asked) = poll.asked else { return Some(Duration::ZERO) };
    let every = match (poll.after_op, reach) {
        (true, Reach::Local) => Duration::ZERO,
        (true, _) => AFTER_OP_FAR,
        (false, _) => interval(reach, focused),
    };
    Some(every.saturating_sub(now.saturating_duration_since(asked)))
}

/// Should the space of a panel be read now?
#[cfg(test)]
pub fn due(poll: &Poll, reach: Reach, focused: bool, now: Instant) -> bool {
    wait(poll, reach, focused, now) == Some(Duration::ZERO)
}

impl App {
    /// Once per frame: read the space of the panels on screen when due, and
    /// plan the next wake-up.
    pub(super) fn space_frame(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.viewport().focused).unwrap_or(true);
        let minimized = ctx.input(|i| i.viewport().minimized).unwrap_or(false);
        if let Some(next) = self.space_frame_at(Instant::now(), focused, minimized) {
            ctx.request_repaint_after(next + Duration::from_millis(20));
        }
    }

    /// [`Self::space_frame`] at a given time; returns when the next query is due.
    pub(super) fn space_frame_at(&mut self, now: Instant, focused: bool, minimized: bool) -> Option<Duration> {
        // Forget the tabs that were closed (a query under way ends by itself).
        let tabs: std::collections::HashSet<u64> = self.all_panes().map(|(r, _)| r.tab).collect();
        self.space_poll.retain(|t, _| tabs.contains(t));
        if minimized {
            return None;
        }
        let mut next: Option<Duration> = None;
        for at in self.shown_panes() {
            let Some(reach) = self.reach(at) else { continue };
            let poll = self.space_poll.get(&at.tab).copied().unwrap_or_default();
            // No answer for too long: the number on the screen is not known any more.
            if poll.in_flight && poll.asked.is_some_and(|t| now.saturating_duration_since(t) >= UNANSWERED) {
                if let Some(p) = self.pane_mut(at) {
                    p.space = None;
                }
            }
            match wait(&poll, reach, focused, now) {
                Some(w) if w.is_zero() => {
                    let path = self.pane(at).map(|p| p.path.clone()).unwrap_or_default();
                    self.request_space_at(at, path, now);
                    let every = interval(reach, focused);
                    next = Some(next.map_or(every, |n| n.min(every)));
                }
                Some(w) => next = Some(next.map_or(w, |n| n.min(w))),
                None => {
                    // Wake up to show the space as unknown when no answer comes.
                    let left = poll.asked.map(|t| UNANSWERED.saturating_sub(now.saturating_duration_since(t))).filter(|d| !d.is_zero());
                    if let Some(l) = left {
                        next = Some(next.map_or(l, |n| n.min(l)));
                    }
                }
            }
        }
        next
    }

    /// How far the disk of a panel on screen is; `None` = its space is not
    /// read now (a search, a panel being listed, a lost connection).
    fn reach(&self, at: PaneRef) -> Option<Reach> {
        let p = self.pane(at)?;
        if p.offline || p.loading || p.search.is_some() {
            return None;
        }
        let (fs, _, remote) = self.disk_of(at, &p.path)?;
        if let Some(r) = &remote {
            // Never connect again for the space, and no error.
            if self.link(&r.target.key()).is_some_and(|l| !l.state().is_up()) {
                return None;
            }
        }
        Some(if fs.is_remote() || remote.is_some() {
            Reach::Server
        } else if !super::refresh::watchable(p.fstype.as_deref()) {
            Reach::Network
        } else {
            Reach::Local
        })
    }

    /// One of the program's own operations ended: read the space of the
    /// panels on screen at once (a server at most once in [`AFTER_OP_FAR`]).
    pub(super) fn space_after_op(&mut self) {
        for at in self.shown_panes() {
            self.space_poll.entry(at.tab).or_default().after_op = true;
        }
        self.ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(now: Instant, secs_ago: u64) -> Poll {
        Poll { asked: Some(now - Duration::from_secs(secs_ago)), in_flight: false, after_op: false }
    }

    #[test]
    fn intervals_by_how_far_the_disk_is() {
        assert_eq!(interval(Reach::Local, true), Duration::from_secs(3));
        assert_eq!(interval(Reach::Local, false), Duration::from_secs(10));
        assert_eq!(interval(Reach::Network, true), Duration::from_secs(30));
        assert_eq!(interval(Reach::Server, true), Duration::from_secs(30));
        assert_eq!(interval(Reach::Server, false), Duration::from_secs(30));
    }

    #[test]
    fn a_query_is_due_after_its_interval_and_never_while_one_is_under_way() {
        let now = Instant::now() + Duration::from_secs(100);
        assert!(due(&Poll::default(), Reach::Local, true, now), "never read: at once");
        assert!(!due(&at(now, 2), Reach::Local, true, now));
        assert!(due(&at(now, 3), Reach::Local, true, now));
        assert!(!due(&at(now, 9), Reach::Local, false, now), "without the focus every 10 s");
        assert!(due(&at(now, 10), Reach::Local, false, now));
        assert!(!due(&at(now, 29), Reach::Server, true, now));
        assert!(due(&at(now, 30), Reach::Server, true, now));
        assert!(!due(&at(now, 29), Reach::Network, true, now), "a network disk like a server");
        let busy = Poll { in_flight: true, ..at(now, 300) };
        assert!(!due(&busy, Reach::Local, true, now), "one query at a time");
        assert!(!due(&Poll { after_op: true, ..busy }, Reach::Local, true, now));
    }

    #[test]
    fn after_an_own_operation_at_once_and_a_server_at_most_once_in_5_s() {
        let now = Instant::now() + Duration::from_secs(100);
        let op = |secs_ago| Poll { after_op: true, ..at(now, secs_ago) };
        assert!(due(&op(0), Reach::Local, true, now), "a local disk at once");
        assert!(due(&op(1), Reach::Local, false, now));
        assert!(!due(&op(4), Reach::Server, true, now), "a server not twice in 5 s");
        assert!(due(&op(5), Reach::Server, true, now));
        assert!(due(&op(5), Reach::Network, true, now));
    }
}
