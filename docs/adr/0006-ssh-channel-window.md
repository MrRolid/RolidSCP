# 0006. The SSH channel window is 8 MiB

- Status: Accepted (0.8.18)
- Sources: `crates/rolid-ssh/src/lib.rs` (`SSH_CHANNEL_WINDOW`, `SFTP_READS_IN_FLIGHT`,
  `SFTP_WRITES_IN_FLIGHT`, `SFTP_REQUEST_TIMEOUT`, tests
  `the_channel_window_does_not_hold_back_a_download` and
  `a_slow_line_does_not_time_out_a_working_transfer`), commits db768d1, b81ce44; release notes
  and roadmap 0.8.17, 0.8.18

## Context

The bad-line test of 0.8.17 found downloads over a line with a long round trip much slower than
OpenSSH's `sftp` (32 MiB at 100 ms: 24 s against 9.5 s), while uploads were equal. The cause was
the SSH channel window of the library: russh's default of 2 MB, topped up only when half of it
is used, let the server send only 1 to 2 MB per round trip.

## Decision

- Every channel is opened with a window of 8 MiB (`SSH_CHANNEL_WINDOW`).
- It goes together with the requests a transfer keeps on the way: 16 reads of up to 255 kB
  (about 4 MB) and 64 writes of 32 kB (2 MB). A test checks that half of the window holds all
  the reads on the way.
- It goes together with the request timeout of 90 s: on a slow line the last request on the way
  waits for all the data before it. A test checks that a line of 64 kB/s still finishes in time,
  and that the keepalive (45 s) notices a dead connection before the timeout does.

## Why

- Measured: 128 MiB at 100 ms took 29 s with the default window, 14 s with 8 MiB, against
  19 to 26 s for OpenSSH's `sftp`.
- Room for twice the data on the way means the server never waits for a window top-up while
  the reads are answered.
- Before 0.8.17, 64 reads of 255 kB with a 30 s timeout made every line under about 0.5 MB/s
  "time out" and reconnect while it still worked.

## Consequences

- A server may send up to 8 MiB on one channel before the program confirms it.
- Changing the reads on the way, their size or the window means changing the others; the two
  tests fail otherwise.

## What breaks if it is simplified

- Going back to the library default: downloads over distant lines take about twice as long.
- Raising the reads on the way without the window: the window holds them back again.
- Raising the reads on the way without the timeout, or lowering the timeout "to notice dead
  connections sooner": slow but working lines are dropped and reconnected in a loop. Dead
  connections are noticed by the keepalive and the stall check (0007), not by the timeout.

## Open questions

- None recorded. The measurement behind the reads on the way (16) is from the bad-line test of
  0.8.17; whether more would help on lines faster than 40 MB/s at 100 ms was not measured.
