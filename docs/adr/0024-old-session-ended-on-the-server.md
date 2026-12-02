# 0024. Late requests: the old session is ended on the server, or the file starts over

- Status: Accepted, planned for 0.9.3
- Sources: the owner's answers to the 0.9.3 questions 1 to 5; the test
  `crates/rolid-ssh/tests/late_through_proxy.rs`; 0002, 0007, 0012, 0013, 0023

## Context

[0023](0023-given-up-connection-is-cut-off.md) cuts a given-up connection off, so the kernel of
this computer delivers nothing more. The reset reaches only the next hop. A SOCKS5 or HTTP
CONNECT proxy, or a proxy command (`ssh -W`, `nc`), then closes its own connection to the server
the usual way, and its kernel keeps sending what it holds until the line behind it comes back
(on Linux about 15 minutes; a proxy process can hold data longer). The server then carries out
the old requests after the new connection did the same work.

The test of 0.9.3 shows it through all three kinds of way: a late "open with truncate" of the
part file turns the first 2 MiB of the finished file into zeros, and a late "open with create"
leaves a stray part file. A direct connection passes.

What can come late: opens of a part file by name, writes through a handle already open, close
and attributes, the rename of a part file and the steps of a replacement
([0001](0001-atomic-replacement.md)), deleting and making folders. Requests that already reached
the server and wait in its SFTP process can be carried out late on every way, also directly.

Variants considered: waiting until the old connection is surely gone (no limit can be known),
a part file of its own per connection continued by a copy on the server (the copy is not safe
while late writes still arrive; `copy-data` is rare), renaming the part file before continuing
(the old writer keeps the same file open), and verifying the whole file before it is finished
(misses what arrives after the check). The analysis is in the owner's notes.

## Decision

- **A proxy command is ended at once** when its connection is given up (through its own handle,
  0012), so operations waiting on it end at once instead of at the stall limit.
- **The old session is ended on the server.** Right after a connection is made, one exec channel
  learns the **server session** of that connection: the PID of the process of sshd that serves it
  and that process's start time. After a reconnection, before anything is written again, the new
  connection ends the server session of the given-up one: that process and its children (the
  SFTP processes, which could otherwise finish the requests already in their pipe), and waits
  until they are gone. Late data then meet a closed socket on the server and are refused there.
- This is done for **every way**: direct, through a jump host, through a proxy and through a
  proxy command.
- **Only the processes of the program's own old connection are ended**, checked by the PID and
  the start time learned when that connection was made. Before anything is ended, the PID must
  still belong to a process with exactly that start time, and each child is checked the same
  way. **When the program is not sure, it ends nothing**: no PID learned (no shell, SFTP only,
  Windows), the start time cannot be read, the PID belongs to another process now, a process
  does not end in time, or the exec fails. A transfer then uses the fallback.
- **Fallback: the file starts over in a new part file.** When the old session could not be
  ended and the given-up connection went through a proxy or a proxy command, an interrupted file
  is not continued: it is written again from the start under a new part file name of this
  connection. The queue and the log say why ("continuing through a proxy is not safe"). It is
  done without a question. On a direct way or through a jump host, where 0023 already holds, the
  transfer continues as before.
- **Stray part files are cleaned up only from the program's own records.** Each part file the
  fallback creates is written in a **part record** in the state folder before it is opened.
  Cleanup (at the end of the job, and at the next connection to that server) deletes only files
  that have such a record and still look as the record says; never anything by its name alone.
  A late "open with create" after the cleanup can leave an empty file, which 0002 reports and
  never continues; the help says so.
- Verifying a continued file by checksum is not part of the protection (see 0002, open
  question): it misses what arrives after the check.

## Why

- Ending the session on the server is the only variant that covers every kind of late request,
  also those already waiting at the server, and it keeps resuming fast.
- A wrong PID would end someone else's process. The PID and start time from the connection's
  own start, checked again just before, make a reused PID harmless; when in doubt doing nothing
  and starting the file over costs time, never data.
- Starting over under a new name keeps late requests on the old name and the old file.

## Consequences

- One exec at every connection and one more after a reconnection.
- The server's log shows the old session ended by a signal; the program's log says which PID was
  ended and why, or why nothing was ended.
- On servers without a shell (SFTP-only accounts, chroot) a big file through a proxy is sent
  again from the start after every drop-out.
- Deleting, renaming and making folders after a reconnection through a proxy on such servers
  stay unprotected against late requests; the help and the known problems say so.

## What breaks if it is simplified

- **Ending the old process by PID alone, or by name (`pkill sshd`):** a reused PID or another
  session of the same user is ended.
- **Ending only the session process, not its children:** the SFTP process finishes the requests
  already in its pipe.
- **Ending "probably right" processes when the check is unsure:** see the first point; the
  fallback exists for this.
- **Cleaning up part files by the pattern of their names:** part files of another running copy,
  another program or an earlier version of the file are deleted.
- **Not ending the proxy command:** operations wait 15 s on a connection already given up.

## Open questions

- None.
