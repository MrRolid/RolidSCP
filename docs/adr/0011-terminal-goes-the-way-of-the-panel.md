# 0011. The terminal goes the same way as the panel

- Status: Accepted (0.9.2)
- Sources: the owner's answer to the 0.9.2 question 3; `crates/rolid-ui/src/terminal.rs`; 0005, 0010

## Context

The terminal (Ctrl+P) runs `ssh` for a server panel. Up to 0.9.1 it ran it without `-F`, so
`~/.ssh/config` applied to the terminal but not to the panel: a `ProxyJump`, `User` or
`IdentityFile` there could send the terminal elsewhere than the panel.

## Decision

- For a **saved server** the terminal runs `ssh -F /dev/null` and gives every option
  explicitly (address, port, user, key, jump hosts, proxy, the lists of known servers with
  `StrictHostKeyChecking=yes`).
- For a **host from `~/.ssh/config`** (0010) the terminal runs `ssh <alias>` with the file, plus
  the lists of known servers and `StrictHostKeyChecking=yes`, which come after the file is read
  on the command line and so win.

## Why

The panel and the terminal reach the same server the same way and check the same keys.

## Consequences

Options of the file that the program does not set itself (for example `ControlMaster`) no longer
apply to the terminal of a saved server. For a host from the file they still do.

## What breaks if it is simplified

- Dropping `-F /dev/null`: the terminal of a saved server can go another way than the panel,
  and a `StrictHostKeyChecking no` in the file is used by the terminal.

## Open questions

- None.
