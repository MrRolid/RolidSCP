# 0027. Free space: what is shown, when it is read, and the check before a transfer

- Status: Accepted, planned for 0.9.4
- Sources: the owner's report and answers to the 0.9.4 questions 2–5;
  `crates/rolid-local/src/lib.rs` (`space`), `crates/rolid-ssh/src/lib.rs` (`space`),
  `crates/rolid-ui/src/app.rs` (`request_space`), `crates/rolid-ui/src/app/refresh.rs`

## Context

On a full ext4 disk `df` gave 0 available and 100 % used, while 0.9.2 showed about 49.8 GB free.
The program already read `f_bavail` (the space of an ordinary user) on local disks and
`blocks_avail` on servers, since before 0.9.2. The space was read only after a folder was listed,
and a local folder is listed again only when something changes in it: a disk filled or emptied
elsewhere (the trash) left an old number on the screen until the panel was refreshed by hand.

There was no check of the space before a copy or move; only a failed write looked at it.

## Decision

- **What:** the shown free space is the **available space** (`f_bavail × f_frsize`; on a server
  `statvfs@openssh.com`), the same number as `df`. The size is `f_blocks`. The used percentage is
  counted as `df` does: used / (used + available), rounded up. The **reserved space**
  (`f_bfree − f_bavail`, never below 0) is given in the tooltip when it is not 0.
- **Thresholds:** warning under min(10 % of the disk, 25 GB), critical under min(5 %, 10 GB) and
  always at 0, where the disk is used + available. GB is 1024³ bytes, as everywhere in the
  program (confirmed by 0034). Both levels are drawn as a filled badge, because the
  text lies on the tab color.
- **When:** for the panels on screen only (the current tab of each side), not while the window is
  minimized:
  - a local disk every 3 s while the window has the focus, every 10 s without it;
  - a server and a network file system (NFS, SMB, sshfs…) every 30 s;
  - at once after the program's own operations; on a server at most once in 5 s.
- **How:** the query never runs in the thread of the window. At most one query per panel is under
  way; a new one starts only after the last one has really ended (a dead network disk blocks one
  thread, not a growing number of them). After 10 s without an answer the shown number counts as
  unknown. A query to a server never connects again and shows no error.
- **Apart from SMART:** reading the space never reads the disks, the file system type or SMART.
  These are read after a folder is listed, as before.
- **Before a transfer:** a copy, a move that copies (to another disk or server) and a drop into a
  panel first count the size of the sources (at most 3 s) and read the available space of the
  target. When the files do not fit, a warning says how much is needed and how much is available
  (and reserved), with **Copy anyway** (**Move anyway**) and **Cancel**. Cancel is the default and
  Enter confirms nothing. A move on one disk is a rename and is not checked. "Try again", remote
  edits and copies out of an archive are not checked. When the space is not known or the count is
  not finished and what was counted fits, the transfer starts as before.

## Why

- The number people compare is the one of `df`; the reserve is only for root and would let a
  transfer fail at a "free" disk.
- `statvfs` reads counters kept in memory by the kernel; it does not wake a sleeping disk on local
  file systems, so a short interval is cheap. Servers and network disks get a long one.
- A dead NFS or sshfs mount blocks `statvfs` for minutes; in the thread of the window it would
  freeze the program.
- SMART may wake a disk or ask for rights; it must not run every few seconds.
- A warning, not a ban: overwritten files, resumed part files and compression can make a
  transfer fit that does not seem to.

## Consequences

- A new field `Space::free` (`f_bfree`, SFTP `blocks_free`).
- The check can warn when the files would fit because they overwrite others, and it cannot see a
  quota on a server.
- The program run as root still shows the available space of an ordinary user, like `df`.

## What breaks if it is simplified

- **Showing `f_bfree`:** the panel shows space a user cannot write (99.8 GB on a full 2 TB ext4).
- **Reading only after a listing:** the number goes stale when something outside the folder changes.
- **Reading in the thread of the window, or with a timeout that starts the next query:** a dead
  network disk freezes the window, or piles up blocked threads.
- **Reading the space together with the disks and SMART:** SMART is read every 3 s.
- **Enter or a preselected "Copy anyway":** a full disk is accepted by a key pressed out of habit.

## Open questions

- Units: GB of 1024³ bytes or GiB. Answered by 0034: GB of 1024³ bytes.
