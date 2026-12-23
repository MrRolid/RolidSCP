# 0036. Every end of the program has its reason in the log

- Status: Accepted (0.9.5)
- Sources: the owner's report (0035); `crates/rolid-ui/src/run_end.rs`,
  `crates/rolid-ui/tests/run_end.rs`

## Context

When the program disappeared from a session in the background, its log just stopped. A panic went
only to stderr, which nobody sees for a program started from a menu; a signal, a crash in a library
and a lost X server left nothing at all.

## Decision

- The last line of a run says why it ended: the window was closed, a signal (TERM, INT, HUP), a
  panic with its text and place, graphics that could not be restored, the X server gone, a fault of a
  library (SEGV, BUS, ILL, FPE, ABRT) or a library that called `exit`.
- A panic in a thread that is not the window's is logged as a warning; the program goes on.
- Every run has a **run record** in `runs/` of the state folder, locked with `flock` while the
  program runs and deleted when it ended in order. A signal that asks to end counts as in order. The
  next start writes that the last run did not end properly, with the reason when there is one, and
  deletes the record.
- A signal ends the program as before, right after the line is written.

## Why

- A lock ends with the process, whatever ended it. A running copy (0008) is never taken for a crashed
  one, and a PID used again cannot confuse it.

## Consequences

- After SIGKILL or a power failure only the next start says something, without a reason.

## What breaks if it is simplified

- **Writing the log from the handler of a fault with the usual functions:** they allocate and lock; a
  crash inside the allocator would hang the program instead of ending it. Only `write` is used there.
- **A PID in the record instead of a lock:** after a restart of the computer another program may have
  that PID, and the crash is not told.

## Open questions

- None.
