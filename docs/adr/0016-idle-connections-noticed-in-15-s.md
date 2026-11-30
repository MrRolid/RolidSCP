# 0016. An idle connection is noticed as lost within 15 s, and at once after a network change

- Status: Accepted (0.9.2); replaces the keepalive times of 0007
- Sources: the owner's answer to the 0.9.2 question 9; 0007; `crates/rolid-ssh/src/link.rs`

## Context

Up to 0.9.1 an idle connection (no operation waiting) was noticed as lost only by the keepalive,
after up to 45 s (15 s × 3), while a waiting operation was noticed after 15 s (the stall check,
0007). An idle window showed a dead server as connected for most of a minute.

## Decision

- The keepalive probes every **5 s**; **3** unanswered probes (15 s) make the connection lost.
  The limit is the same as the stall check of 0007.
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

- Going back to 15 s × 3: an idle window shows a dead server as connected for 45 s.
- Dropping the ping after a network change: after a switch of Wi-Fi the first operation waits
  for the stall check instead of reconnecting at once.
- Making the connection lost on a network change without a ping: a change of an unrelated
  interface (a VPN coming up, a Docker bridge) drops working connections.

## Open questions

- None.
