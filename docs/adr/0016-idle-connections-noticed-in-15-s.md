# 0016. An idle connection is noticed as lost within 15 s, and at once after a network change

- Status: Accepted (0.9.2); replaces the keepalive times of 0007
- Sources: the owner's answer to the 0.9.2 question 9; 0007; `crates/rolid-ssh/src/link.rs`

## Context

Up to 0.9.1 an idle connection (no operation waiting) was noticed as lost only by the keepalive,
documented as 45 s (15 s × 3), while a waiting operation was noticed after 15 s (the stall check,
0007). An idle window showed a dead server as connected for most of a minute. The test written for this
record measured 60 s, not 45 s: russh gives a connection up when the interval runs out once more
after the last unanswered probe, so the time is interval × (max + 1).

## Decision

- The keepalive probes after **5 s** without anything from the server; the connection is lost
  **15 s** after the last data (`KEEPALIVE_MAX` = 2, as russh counts). The limit is the same as
  the stall check of 0007. Test: `crates/rolid-ssh/tests/idle.rs`.
- After a **change of the network** (an address or a route added or removed, seen through
  netlink) and after the computer **wakes from sleep** (the monotonic and the wall clock
  drift apart by more than a few seconds, or the system's sleep signal), every connection gets a
  ping at once; no answer within 5 s makes it lost.
- Reconnection stays as in 0007: in the background, the same pauses, no limit.

## Why

- One limit of 15 s everywhere is easy to explain and to test.
- A probe every 5 s is a few dozen bytes; it costs the server nothing.
- After a network change or a wake the old connection is most likely dead; asking at once saves
  the 15 s.

## Consequences

- On a line that delays everything for more than 15 s a working idle connection is taken as lost
  and made again. The stall check already carries the same risk.

## What breaks if it is simplified

- Going back to 15 s × 3: an idle window shows a dead server as connected for 60 s.
- Setting `KEEPALIVE_MAX` to 3 "because the decision says 3 probes": 20 s, as russh counts.
- Dropping the ping after a network change: after a switch of Wi-Fi the first operation waits
  for the stall check instead of reconnecting at once.
- Making the connection lost on a network change without a ping: a change of an unrelated
  interface (a VPN coming up, a Docker bridge) drops working connections.

## Open questions

- None.
