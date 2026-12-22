# 0032. Reconnection pauses after 30 minutes, after 24 hours when something waits for it

- Status: Accepted, planned for 0.9.5; replaces "without a limit" in 0007, its other times stay
- Sources: the owner's report and answers (2026-12-22 and 2026-12-23); 0007, 0016;
  `crates/rolid-ssh/src/link.rs` (`backoff`, `drive_reconnect`, `reconnect_once`)

## Context

Reconnection had no limit on purpose, so that a queue lives through the night (0007). A saved server
whose address no longer exists is then tried until the program ends. A missing name cannot be told
from a VPN that is off: both give "name not found".

By reading the code: the loop runs only for a connection that worked once since the start, and it
keeps the address it began with, also when the saved server is changed meanwhile.

## Decision

- An idle lost connection is tried for **30 minutes** after the loss. When a transfer or an edit that
  was not uploaded waits for it, for **24 hours**.
- Then reconnection **pauses**, it is not given up: the panel says since when the server has not
  answered, with **Connect now** and **Edit server…**. A network change or a wake from sleep
  (0016) starts it again.
- A waiting transfer ends among the failed ones and can be tried again. Its `.filepart` and an edit
  that was not uploaded stay and can be finished.
- A changed address, port, user or way of the saved server is used by the next attempt.
- A missing name does not stop it sooner.
- Tests first, for three cases: the address disappears while the program runs; the address is
  changed in the saved server; the server never connected since the start.

## Why

- 30 minutes cover a restart of a server and of a router; 24 hours cover the night.
- A pause with a button says what is going on; an endless attempt looks like a broken program.

## Consequences

- A server that is down for longer than the limit needs a click, a network change or a wake.

## What breaks if it is simplified

- **One limit for all:** either a queue fails overnight, or a dead address is tried for a day.
- **Stopping at once when the name is missing:** a VPN that is off for a minute stops the queue.
- **Deleting the part file when the transfer ends:** hours of a transfer are lost.

## Open questions

- Which of the three cases the owner saw is not known; the tests decide what has to be fixed.
