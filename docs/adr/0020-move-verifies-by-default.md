# 0020. A move checks the copy by checksum by default, also between local disks

- Status: Accepted (0.9.2); replaces the default of 0003
- Sources: the owner's answer to the open question of 0003;
  `crates/rolid-ui/src/app/rename_ui.rs` (`verify_by_default`)

## Context

0003 compared checksums before deleting a moved source by default only for moves to a server.
Between two local disks the box "Verify by checksum before deleting the source" started off; the
reason was not recorded.

## Decision

- The box starts **on** for every move that copies: to and from a server, between servers and
  between local disks.
- A move that is a **rename** on the same file system (or on the same server) copies nothing and
  so checks nothing; the box is shown greyed out there.
- The box is chosen per move and was never saved, so there is no older setting to keep: a user
  who turns it off turns it off for that move.

## Why

A local disk can return wrong data too (a failing USB stick, a bad cable); the source is deleted
only once, so it is worth reading the copy back.

## Consequences

- A move between local disks reads both files again: about twice the time of the copy for large
  files.

## What breaks if it is simplified

- Turning the box off "because it is local": a copy damaged on the way loses the only good copy.

## Open questions

- None.
