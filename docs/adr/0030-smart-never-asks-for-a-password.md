# 0030. Reading SMART never asks for a password

- Status: Accepted, planned for 0.9.4
- Sources: the owner's report (a password dialog after switching to another session with
  Ctrl+Alt+F8 and back); `crates/rolid-disk/src/udisks.rs`, `crates/rolid-disk/src/health.rs`;
  the test `crates/rolid-disk/tests/udisks_no_password.rs` (a UDisks2 and a logind of its own on a
  D-Bus of its own)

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
  question. A refused `SmartGetAttributes` means no SMART from UDisks2 for that disk (`smartctl`,
  which runs without rights, may still read it); a refused `SmartUpdate` of the temperature leaves
  UDisks2's own last reading, which it refreshes by itself.
- When logind cannot be asked (no logind, no session), the reading goes on: the option alone keeps
  polkit from asking. Stopping then would end SMART on systems without logind.
- A reading skipped in an inactive session (`NoSmart::Inactive`) keeps the last reading on the
  panel; a disk that has none is read again at the next listing of its folder. The temperature is
  not read either then; the last one stays.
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
