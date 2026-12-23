# 0037. A move names its phases, reads the source once and the copy from the disk

- Status: Accepted (0.9.5); changes how 0003 and 0020 compare; finished copies after a cancel, the
  identity of the source and the preselected Resume decided by the owner 2026-12-23
- Sources: the owner's report (a move of 8.5 GB stood at "8.5 GB of 8.5 GB, 0 B/s, remaining:
  unknown"); `crates/rolid-core/src/copy.rs` (`Phase`, `delete_moved_sources`),
  `crates/rolid-local/src/lib.rs` (`sync_files`, `open_read_from_disk`),
  `crates/rolid-ui/src/app/phase_ui.rs`; `crates/rolid-core/src/vfs.rs` (`FileId`),
  `crates/rolid-ui/src/app/resume_ui.rs`; tests `move_phases.rs`, `move_from_disk.rs`, `source_changed.rs`

## Context

After the last byte was copied, a verified move read the whole source and the whole copy again, and
the queue still showed the finished copy. Two more things came out of the code and a measurement:

- the copy was read from the memory of the system, not from the disk: 0 of 96 MB in the test. The
  check could not find what it is there for;
- nothing waited until the copy was written. The source could be deleted while the only other copy
  was still in memory.

## Decision

A move that copies has four phases, each named in the queue with its own progress:

1. **Copying.** The checksum of the source is made from the bytes as they are read. Every 64 MiB the
   system is asked to write what it has, so that little is left for the end.
2. **Writing the copy to the disk**: `fsync` of the files and their folders; for more than 64 files
   `syncfs` of the file system. An error keeps every original.
3. **Verifying before the original is deleted**: the pages of the copy in memory are dropped
   (`posix_fadvise`, `DONTNEED`) and the copy is read from the disk. All files are verified before
   the first original is deleted.
4. **Deleting the original**, after looking once more whether it changed.

The remaining time counts with the check from the start: everything is read once more at the end.

**Cancel** before phase 4 keeps every original, and during it those not deleted yet. The finished
copies stay in the target, and the message says so, and how to go on: the same move with Resume
copies nothing and only verifies.

**The source on a local disk** is recognized by its size, inode and the times mtime and ctime in
nanoseconds (`FileId`), taken before it is opened, compared before the check and once more right before
each deleting. Any difference keeps the original.

- The clock of the file times moves in steps (4 ms on the tested kernel): 251 of 300 pairs of writes one
  right after the other had equal times. So a file changed within the last step (20 ms; about 2 s on a
  file system that keeps whole or even seconds) is waited for before it is read.
- Deleting one name of a file with more names (hard links) changes the ctime of the others; that is
  not a change when size and mtime stay.
- FAT and exFAT make up inodes anew; there only size and times count.
- The part info has an optional fifth line with it, which older versions ignore. A source that changed
  since a break is copied from the start.

**Resume is preselected** when the target holds the part file of one of the chosen files, where
Overwrite would be preselected or where the file itself is not there. A production server and the
settings Skip and Ask keep their choice; the dialog then only says that there is something to resume.

A continued part file has its source read again in full, because its beginning was read by another run.

## Why

- Deleting finished copies on cancel would throw away hours of work, and would be a deletion the
  user did not ask for. They are complete, have the right size and are only not verified.
- Reading the source once saves half of the check. Measured with 2 GB on one disk: the check took
  9.6 s before and 4.6 s now, the whole move 16.3 s before and 14.4 s now. Before, 3 to 4 s of
  writing were still left to the system after the move had "finished"; now none.

## Consequences

- A source that a failing disk reads wrongly once, during the copy, is no longer noticed: the copy
  and the checksum come from the same bytes. Before, the second reading could differ, but only when
  it did not come from memory. Wrong bytes written to or read from the target are found, now for real.
- A source changed after it was read, within the same second and with the same size, is not noticed
  either: the second reading found it. It concerns servers; local files are recognized as above.
- Between the last look at a local source and its deleting there is still a moment in which another
  program can write to it, and writes through mapped memory (`mmap`) get their new time only later.
  Linux offers no way to delete a file only if it did not change.
- The remaining time takes the check to be as slow as the copy. It is usually faster, so the time
  shown is rather longer than the truth.
- On a server the program cannot ask for the disk: the copy is read back over SFTP, as before. File
  systems in memory have no disk to read from.
- Copying itself is slower than before by the writing that used to be left for later.

## What breaks if it is simplified

- Leaving out the `fsync` or the `DONTNEED`: the check reads memory and passes on a bad disk.
- Verifying and deleting file by file: cancel during the check finds some originals gone.
- Dropping the result of the write that is still on its way at the end of the file: the system may
  tell a write error only once.

## Open questions

- After the program was killed, a move goes on only when the user repeats it. The next start does not
  tell about it; an offer is planned for 0.9.8 (owner, 2026-12-23).
- FAT, exFAT and network disks were not tried with real ones; a file system that keeps whole seconds
  was simulated.
