# 0010. `~/.ssh/config` gives a read-only group of hosts; saved servers do not depend on it

- Status: Accepted (0.9.2)
- Sources: the owner's answers to the 0.9.2 questions (1, 2); ROADMAP 0.9.2; 0005

## Context

Many users already describe their servers in `~/.ssh/config`. Before 0.9.2 the panels did not
read it at all, while the terminal (Ctrl+P) ran `ssh` with it, so the two could reach one server
in different ways. Three ways were possible: a one-time import into saved servers, a live
read-only group of the hosts in the file, or the file applied to every connection as `ssh` does.

## Decision

- The `Host` entries of `~/.ssh/config` (without wildcards) are shown in the server manager as
  a separate group "From ~/.ssh/config". The group is **read only**: the file is read again when
  the manager opens and on every connection to such a host; the program never writes the file.
- **Save as server** copies such a host into the saved servers. From then on it is an ordinary
  saved server; the file no longer changes it.
- Saved servers are **not** affected by the file. A change of `Host *` in the file does not
  change them.
- Only these keywords are taken, with OpenSSH's rules (first value wins, `Host` and `Match`
  blocks, `Include` with `~` and relative paths, `%h %p %r %u %%` where OpenSSH allows them):
  `Host`, `Match` (only `host`, `originalhost`, `user`, `localuser`, `all`), `Include`,
  `HostName`, `Port`, `User`, `IdentityFile`, `IdentitiesOnly`, `ProxyJump`, `ProxyCommand`
  (0012), `HostKeyAlias`, `ConnectTimeout`, `UserKnownHostsFile` and `GlobalKnownHostsFile`
  (read only, 0005, 0019).
- `Match exec` runs a command: such a block is skipped as a whole, and the program says so in
  the group ("a `Match exec` block was skipped").
- Keywords that weaken security (`StrictHostKeyChecking no` or `accept-new`,
  `UserKnownHostsFile /dev/null`, old ciphers, key exchanges and key types added with `+`) are
  ignored **visibly**: the host shows a note what was ignored.
- Other keywords are ignored and written to the log once per file read.
- A file that cannot be read, or a line that cannot be understood, never stops the program: the
  group shows the error with the file and line, the saved servers work as before.

## Why

- Saved servers stay predictable: a wildcard block in the file cannot silently change a server
  marked as production, its color or its jump host.
- A user of the file does not have to copy anything to use it.
- A fixed list of keywords keeps the file from becoming a way around the checks of server keys
  (0005): no `StrictHostKeyChecking no`, no command run without a question.

## Consequences

- A host from the file has no color, no production flag and no saved password until it is saved
  as a server.
- A keyword the program does not take (for example `ControlMaster`, `LocalForward`) has no effect
  in the panels; it is in the log.

## What breaks if it is simplified

- Applying the file to saved servers too: a `Host *` block changes every server, including
  production ones, without the user seeing it.
- Taking every keyword: `StrictHostKeyChecking no` from the file turns off the key check, and
  `Match exec` runs commands when the manager is opened.
- Failing on the first unknown line: a file written for a newer OpenSSH hides all hosts.

## Open questions

- None.
