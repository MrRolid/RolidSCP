# 0002. Files are written to `.filepart`; a part file is continued only with matching `.filepart-info`

- Status: Accepted (`.filepart` since the queue of phase 2, before 0.4; `.filepart-info` 0.8.14;
  confirmed bytes 0.8.18)
- Sources: `crates/rolid-core/src/copy.rs` (`PARTIAL_SUFFIX`, `PARTIAL_INFO_SUFFIX`,
  `RESUME_INFO_MIN`, `RESUME_MARGIN`, `resume_offset`), `crates/rolid-archive/src/journal.rs`,
  commits a59900c, b81ce44, b252c82, 4798f5c; release notes 0.8.14, 0.8.16, 0.8.18

## Context

Transfers of large files break: a lost connection, a cancel, a killed program. Starting over
costs hours on a big file over a slow line. But continuing the wrong part file (one left by
another source, or by an older version of the same file) produces a file that has the right size
and wrong content.

## Decision

- Every file is written to `name.filepart` in the target folder and gets the real name only when
  complete ([0001](0001-atomic-replacement.md)). The name follows WinSCP.
- A file of 1 MiB or more (`RESUME_INFO_MIN`) gets `name.filepart-info` next to its part file:
  a header line `rolidscp-filepart 1`, the source path (hex), its size and its modification time
  in seconds; since 0.9.5 for local sources also the inode and both times in nanoseconds
  ([0037](0037-phases-of-a-move.md)).
- With the conflict choice Resume, a part file is continued only when its part info matches the
  source path, size and time exactly. A part file without part info, with part info that does not
  match or cannot be read is not continued, not deleted and not overwritten: it is left and
  reported ("cannot be confirmed that it belongs to the same source file"). The user can start
  over with Overwrite.
- Smaller files get no part info and are written again from the start.
- On a server, a continuation starts after the bytes the server confirmed in this run of the
  program. After a restart, when that is not known, it starts `RESUME_MARGIN` (2 MiB) before the
  end of the part file, because writes are pipelined and a server need not apply them in order.
- A part info whose part file is gone is deleted.
- Packing and extracting record their current part file in the state folder
  (`<pid>-<n>.parts`); at the next start the part files of processes that no longer run are
  deleted.

## Why

- Path, size and time are what the program can learn about a source without reading it all; a
  source changed since the break almost always changes size or time.
- Leaving a foreign part file alone is safe; guessing wrong is not.
- The margin covers a hole just before the end that out-of-order writes could leave; rewriting
  2 MiB is cheap against a wrong file.

## Consequences

- A target folder can contain `.filepart` and `.filepart-info` files after a break; the help
  explains them.
- Resume across program restarts works only for files from 1 MiB.
- A source changed within the same second without changing size would be continued wrongly
  (see the open questions).

## What breaks if it is simplified

- Appending to any `.filepart` that exists: a part file of another source, or of the previous
  version of the file, is completed into a file with wrong content and the right size.
- Deleting part files that do not match: an interrupted transfer of another running copy, or
  of another program, is destroyed.
- Continuing exactly at the end of the part file after a restart: a hole left by out-of-order
  writes stays in the file.
- Writing straight to the real name to "save a rename": see 0001.

## Open questions

- Why 1 MiB as the limit for part info? Answered (0.9.2): the original reason is unknown; the
  commit that set it (a59900c, 0.8.14) says only that a smaller part file is written again.
  Today's reason: below 1 MiB writing the file again costs less than a round trip for the part
  info file, and since 0.8.15 the same limit sorts out the small files that are sent 16 at a
  time (`SMALL_FILE`), which gain nothing from resuming.
- Should a resumed file be verified by checksum at the end (as a move is, 0003)? Today a copy
  with Resume relies on path, size and time only. Partly answered (0.9.3) by
  [0024](0024-old-session-ended-on-the-server.md): not as the protection against late requests;
  a choice to verify resumed files may come later.
- The `.filepart` name comes from WinSCP; is compatibility with WinSCP's part files intended
  (would WinSCP continue ours, or we theirs)? Not recorded.
