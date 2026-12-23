# 0003. A move deletes the source only after checking the copy

- Status: Accepted (0.8.14; finished moves after a kill 0.8.16); the default replaced by 0020
- Sources: `crates/rolid-core/src/copy.rs` (`delete_moved_sources`, `checksum`),
  `crates/rolid-ui/src/app/rename_ui.rs` (`verify_by_default`), commits a59900c, b252c82;
  release notes 0.8.14

## Context

A move between disks or servers is a copy followed by deleting the source. Deleting is the only
step that cannot be undone: if the copy is incomplete or wrong, or the source changed while it
was copied, the data is gone.

## Decision

On the same disk or server a move is a rename. Otherwise, after the copy, each source file is
deleted only when all of these hold:

1. the target exists with the size the source had when it was read;
2. the source still exists with that size and modification time (it did not change during the
   copy; since 0.9.5 local files also with the same inode and ctime, [0037](0037-phases-of-a-move.md));
3. with **verification** on, the BLAKE3 checksums of the source and the target are equal (both
   read again in full; since 0.9.5 the source's is made while it is copied, [0037](0037-phases-of-a-move.md)).

A file that fails a check stays, and the summary names it: changed during the move, checksum
mismatch, or kept for another reason. Source folders are removed only when they became empty.
Nothing else is deleted.

Verification is on by default when the target is a server and can be turned off in the dialog.
A move continued with Resume after a kill moves the files that were already complete only when
their checksums match; with verification off their sources stay.

## Why

- Size and time catch a source that is still being written and a target cut off by a break.
- A checksum catches what size cannot: wrong bytes. The target is read back from where it was
  written, so a server that stored something else is caught too.
- Reading everything twice costs time; across a network that is the case worth paying for, so
  it is the default there.

## Consequences

- A verified move to a server reads each file once more on both sides: on a slow line it takes
  about twice as long as the copy alone.
- A source can remain after a "successful" move; the summary says why.

## What breaks if it is simplified

- Deleting sources as soon as the copy job reports success: a target cut short by a server, a
  full disk that the server did not report, or a source appended to during the copy loses data.
- Comparing only sizes: wrong content of the right size is not caught.
- Using the checksum of the data as it was sent instead of reading the target back: what the
  server actually stored is never checked.
- Deleting the source folder with its contents instead of empty folders only: files added to it
  during the move are lost.

## Open questions

- Why BLAKE3 and not SHA-256, which the release checks use? Answered (0.9.2): the original
  reason is unknown beyond the comment of commit a59900c (0.8.14), "already in the build:
  rolid-ui" (the checksum dialog had it since 0.8.13). Today's reason: one checksum that is
  already built in (pure Rust, the `pure` feature, no C code), fast for large files, and the
  check compares two files the program reads itself, so it needs no compatibility with other
  tools. A measurement against SHA-256 was not made.
- Why is verification off by default for a move between two local disks? The reason is not
  recorded. Replaced (0.9.2) by 0020: on by default for every move that copies.
- On a server the target is read back over SFTP; using the server's own checksum tool (as the
  checksum dialog does, 0.8.3) would save the download. Was this considered?
