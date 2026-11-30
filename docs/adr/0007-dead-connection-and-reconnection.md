# 0007. Dead connection detection and reconnection times

- Status: Accepted (reconnection 0.6.0; times as below 0.8.18); the keepalive times replaced by
  0016
- Sources: `crates/rolid-ssh/src/link.rs` (`KEEPALIVE_INTERVAL`, `KEEPALIVE_MAX`, `STALL_LIMIT`,
  `BACKOFF_SECS`, `FREQUENT_FOR`, `backoff`), `crates/rolid-ssh/src/lib.rs` (`TCP_TRY`,
  `CLOSED_POLL`), commits db768d1, b81ce44; release notes 0.8.18, 0.8.19, 0.9.1;
  tests `crates/rolid-ssh/tests/reconnect.rs`, `stall.rs`

## Context

A connection can die without any error: a cable out, a laptop asleep, a line that drops packets
without a reset. TCP alone notices that after many minutes. Until 0.8.17, a line that was down
for 30 s and up for 8 s, again and again, was never used: the keepalive (45 s) and the request
timeout noticed the loss late, and reconnection with pauses of 1, 2, 4 … 30 s missed the short
windows when the line was up.

## Decision

- **Keepalive**: a probe every 15 s on every connection; 3 unanswered probes (45 s) make the
  connection lost. (Measured in 0.9.2: russh needed 60 s; replaced by 0016.)
- **Stall**: while an operation waits for the server, 15 s without anything from it (a ping is
  sent after 5 s, to tell a slow server from a dead line) make the connection lost at once.
- A closed channel, EOF and the library's timeouts also mean a lost connection. Operations
  under way check every 100 ms (`CLOSED_POLL`) whether their connection still exists, and end at
  once when it does not.
- After a loss every operation on the connection fails at once with "the connection to the
  server was interrupted"; nothing hangs.
- **Reconnection**: pauses of 1, 2, 3 s, then 3 s until 3 minutes after the loss; then every
  10 s; after 10 minutes every 30 s; without a limit. Within one attempt a new TCP connection is
  tried every 4 s (`TCP_TRY`), because the first packets sent into a dead line are resent by the
  system only after 1, 3, 7, 15 s.
- Reconnection stops and waits for the user only when it needs them: locked saved passwords,
  a question from the server, a server key to check. Through a jump host the same way is taken.
- One reconnection per server serves all its panels and tabs; then each panel opens a new SFTP
  channel with its next operation, and the replace journal is repaired (0001).

## Why

- Measured on the test machine (0.8.19, 0.9.1): the loss is noticed within 15 to 16 s and the
  connection is made again within 7 s of the line being back, also through a jump host after a
  5-minute outage.
- Fast attempts in the first minutes catch a line that is back for a moment; slower attempts
  later do not hammer a server that is down for long.
- Failing at once instead of waiting keeps the window responsive and lets the queue wait for the
  reconnection instead of failing file by file.

## Consequences

- An **idle** connection (no operation waiting) is noticed as lost only by the keepalive, after
  up to 45 s. The stall check covers only operations that wait for the server.
- A server that is slow to answer for more than 15 s while nothing comes is taken as dead and
  reconnected; the ping after 5 s keeps a slow but alive server from that.
- Reconnection never gives up on its own; the user stops it (Cancel in the bar of the lost
  connection).

## What breaks if it is simplified

- Relying on the keepalive alone: a flapping line (30 s down, 8 s up) is never used again, as in
  0.8.17.
- Relying on the request timeout to notice dead connections: see 0006; slow lines are dropped.
- Exponential backoff to 30 s from the start: the short windows of a flapping line are missed.
- A limit on attempts: a server down for an hour is not reconnected when it comes back, and a
  queue waiting overnight fails.
- One reconnection per panel: several connections race to the same server and the repair runs
  more than once.

## Open questions

- Should an idle window notice a lost connection sooner than 45 s? Answered (0.9.2) by 0016:
  15 s, and at once after a network change or a wake from sleep.
