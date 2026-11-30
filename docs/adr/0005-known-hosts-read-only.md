# 0005. `~/.ssh/known_hosts` is only read; the program writes its own list

- Status: Accepted (0.9.1), extended by 0019
- Sources: `crates/rolid-ssh/src/hostkeys.rs`, `crates/rolid-ui/src/terminal.rs`
  (`known_hosts`, `known_hosts_option`), commits 05b2b1b, 9afe21a; release notes 0.9.1;
  tests `crates/rolid-ssh/tests/known_hosts.rs`

## Context

Up to 0.9.0 the program wrote the server keys the user accepted into `~/.ssh/known_hosts`,
through a library reader that failed on a whole file for one line it did not understand. That
file belongs to OpenSSH and to the user: other tools read it, people hash it, keep it under
version control or manage it by hand.

## Decision

- Two lists of known servers: the program's own, `~/.config/rolidscp/known_hosts`, and
  `~/.ssh/known_hosts`. Both are read; **only the own list is written**. Keys trusted with
  earlier versions stay in `~/.ssh/known_hosts` and keep counting; nothing is moved.
- The program reads both itself, following sshd(8) "SSH_KNOWN_HOSTS FILE FORMAT": comma
  lists, hashed names, `*` `?` `!`, `[host]:port`, tabs. A line with an unknown key type or
  `@cert-authority` is skipped, not an error.
- The result over both lists:
  - known in one or both and nowhere different: connect;
  - unknown in both: ask the user, and save to the own list;
  - **changed** (a list has a different key of the same type, none has this one): refuse;
  - **disagreement** (one list has this key, the other a different key of the same type):
    refuse and name both files and lines;
  - `@revoked`: refuse, for every server the line matches;
  - a list that exists but cannot be read: refuse.
- A conflict is only between keys of the **same type**; a server with an Ed25519 and an RSA key
  known in different lists is not a conflict. The key types already known for a server are
  offered first in the key exchange.
- Adding a key holds a lock on the own list (two running copies added an empty line before).
- The terminal (Ctrl+P) passes both lists to ssh with `StrictHostKeyChecking=yes`, so it
  never asks and never writes either.

## Why

- Writing into a file the program does not own can damage what the user set up there; reading
  it keeps the keys the user already trusts.
- When the lists disagree, one of them is wrong, and the program cannot know which. A possible
  attack is the case to stop at, not to resolve by preferring one file.
- A file that fails as a whole for one unusual line makes every server "unknown", which teaches
  the user to accept keys without looking.

## Consequences

- A key accepted in RolidSCP is not known to `ssh` in a terminal outside the program.
- The user may have to delete a wrong line by hand; the message names it.
- Host certificates (`@cert-authority`) are not supported: such servers are asked about like
  unknown ones.

## What breaks if it is simplified

- Writing to `~/.ssh/known_hosts` again "so OpenSSH knows the key too": the file is changed
  behind the user's back, hashed files get unhashed lines, and the 0.9.1 promise is broken.
- Reading only the own list: every server trusted before 0.9.1 becomes unknown.
- Taking the first list that knows the server: a changed key in the other list (a possible
  attack, or a reinstalled server) is never seen.
- Comparing keys without their type: a server with two keys of different types is refused for
  no reason.
- Going back to a library reader that rejects the whole file: one unknown line makes all
  servers unknown.

## Open questions

- `UserKnownHostsFile` and `GlobalKnownHostsFile` from `~/.ssh/config` are not read. Answered
  (0.9.2) by 0010 and 0019: read for hosts from the file, never written.
- The system-wide list `/etc/ssh/ssh_known_hosts` is read neither by the panels nor by the
  terminal (it passes `GlobalKnownHostsFile=/dev/null`). Answered (0.9.2) by 0019: read, never
  written, in the panels and the terminal.
