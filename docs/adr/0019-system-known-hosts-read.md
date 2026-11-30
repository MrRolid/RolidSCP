# 0019. The system-wide list of known servers is read, never written

- Status: Accepted (0.9.2); extends 0005
- Sources: the owner's answer to the open question of 0005; sshd(8) "SSH_KNOWN_HOSTS FILE FORMAT"

## Context

OpenSSH reads `/etc/ssh/ssh_known_hosts` (and `ssh_known_hosts2`) next to the user's lists. Up
to 0.9.1 neither the panels nor the terminal read it; the terminal even passed
`GlobalKnownHostsFile=/dev/null`.

## Decision

- The panels read `/etc/ssh/ssh_known_hosts` and `/etc/ssh/ssh_known_hosts2` as a third list,
  with the same rules as 0005 (disagreement, `@revoked`, same key type). They never write it.
- A missing system list is normal. One that exists but cannot be read is skipped with a note in
  the log, not refused: the user cannot fix a system file.
- The terminal passes the same files as `GlobalKnownHostsFile`.
- `GlobalKnownHostsFile` and `UserKnownHostsFile` from `~/.ssh/config` (0010) replace these
  defaults for hosts from the file, as in OpenSSH.

## Why

Administrators put the keys of their servers there; ignoring it makes those servers "unknown" and
teaches the user to accept keys without looking.

## Consequences

- A server whose key the system list knows is not asked about.
- A disagreement between the system list and the user's list refuses the connection, with both
  files and lines named.

## What breaks if it is simplified

- Refusing on an unreadable system list: a file with wrong permissions, which only root can fix,
  blocks every connection.

## Open questions

- None.
