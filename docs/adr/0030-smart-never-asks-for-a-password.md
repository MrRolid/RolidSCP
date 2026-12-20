# 0030. Reading SMART never asks for a password

- Status: Accepted, planned for 0.9.4
- Sources: the owner's report (a password dialog after switching to another session with
  Ctrl+Alt+F8 and back); `crates/rolid-disk/src/udisks.rs`

## Context

The program asks UDisks2 to read SMART again (`SmartUpdate`) and reads the attributes. polkit
allows it in an active local session; in an inactive one (another session on the screen) it asks
for the administrator's password, and the dialog appeared when the user came back.

## Decision

- Every call to UDisks2 carries `auth.no_user_interaction = true`: without the right, UDisks2
  refuses instead of asking.
- Before reading, the program asks logind whether its session is active
  (`/org/freedesktop/login1/session/auto`, `Active`); when it is not, nothing is read.
- Without the right the reading is simply not shown (as a disk without SMART); no error, no
  question.
- `smartctl` is never run through `sudo` or `pkexec`.

## Why

- A file manager must not ask for the administrator's password for a disk temperature.

## Consequences

- In an inactive session the badge keeps its last reading, or none.

## What breaks if it is simplified

- **Leaving out the option on one call:** polkit asks again on that call.
- **Reading in an inactive session:** the question waits on the screen of the other session.

## Open questions

- None.
