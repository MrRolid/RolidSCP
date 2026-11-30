# 0001. A finished file replaces its target atomically, or through a journal

- Status: Accepted (atomic rename on servers 0.5.1; journal 0.8.14; journal synced 0.8.16)
- Sources: `crates/rolid-core/src/replace.rs`, `crates/rolid-ssh/src/lib.rs` (`POSIX_RENAME`),
  commits a59900c, 537617d, 71bcf9a; tests `crates/rolid-ssh/tests/posix_rename.rs`
  (`upload_replaces_atomically_and_by_fallback`), `crates/rolid-local/tests/replace.rs`

## Context

A copy, an upload of a remote edit, packing and extracting write a new file that must take the
place of an existing one. If the program, the connection or the computer stops in between, the
real name must never hold a truncated file and must not be empty for longer than a rename.

Plain SFTPv3 `rename` refuses an existing target, so on a server "rename over" is not always
available.

## Decision

The complete part file is put in place by `rolid_core::replace::safe_replace`:

1. Where the backend can rename over a file, one rename: locally `rename(2)`, on a server the
   extension `posix-rename@openssh.com`. Whether the server offers it is found out at the first
   replacement and remembered.
2. Otherwise three steps: the target is renamed aside to `name.rolidscp-old`, the part file is
   renamed to the real name, the aside file is deleted. If the second rename fails, the aside
   file is renamed back.
3. Before step 2 starts, the step is written to the **replace journal** on this computer
   (`~/.local/state/rolidscp/replace`, one small file per replacement, written to a temporary
   file, synced, renamed, the folder synced). It is removed when the step is done.
4. Every time a connection to a server is made, the **repair** reads the journal for that
   server and finishes or undoes each step. Steps of this process or of another running copy
   that are still under way are left alone.

A rename that only changes letter case goes through a temporary name `.name.rolid-renaming`,
journaled the same way. The repair also knows the older leftover names `.rolid-zaloha` and
`.rolid-prejmenovani` (0.8.13 and before).

## Why

- A truncated file under the real name looks complete and can be used or copied on without
  anyone noticing. A missing name at least shows.
- Atomic rename has no moment without the file; it is used wherever it exists.
- Without it, the moment without the file cannot be avoided, but it can be recorded and repaired.
  The journal is on this computer because the server is exactly what may be unreachable.

## Consequences

- Kill test (0.8.16 to 0.9.1): no lost or damaged file after `kill -9` at random moments.
- A server without `posix-rename` can show `name.rolidscp-old` for a moment, and after a crash
  until the next connection to it.
- The journal must be read before anything else is done on a server after connecting.

## What breaks if it is simplified

- Writing straight to the real name: an interrupted transfer leaves a truncated file that looks
  finished.
- Delete then rename instead of rename aside: a failure between them loses the original with
  nothing to go back to.
- Dropping the journal "because posix-rename is everywhere": servers without it (an SFTPv3 server
  that only has plain `rename`) lose the name after a crash between the two renames, and the
  `.rolidscp-old` file stays for good.
- Not syncing the journal: after a power loss the step happened on the server but the record is
  gone, so the repair does nothing.
- Repairing steps of another running copy: it undoes a replacement that copy is in the middle of.

## Open questions

- Which of the servers tested in 0.8.18 (OpenSSH 7.6 to 10.0, Dropbear, BusyBox, chroot) do not
  offer `posix-rename` and so use the three steps in practice? The fallback is tested against a
  server with the extension turned off, not against a named real server.
