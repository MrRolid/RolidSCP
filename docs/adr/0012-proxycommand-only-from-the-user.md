# 0012. `ProxyCommand` runs only what the user wrote, and from the file only after a question

- Status: Accepted (0.9.2)
- Sources: the owner's answers to the 0.9.2 questions 4 and 6; 0010

## Context

`ProxyCommand` runs an outside command whose input and output carry the SSH connection. It is
the most flexible way to a server and the most dangerous: whoever can write the command runs
code as the user.

## Decision

- A command is taken only from the user's own `~/.ssh/config` (with its `Include` files) or from
  the field of a saved server. Never from anything a server sends.
- A command from the file is shown **expanded** (`%h %p %r %%` replaced) before it is run the
  first time, and runs only after the user confirms it. The consent is bound to the **exact
  text** of the expanded command and kept in the program's own state; any change of the text
  asks again.
- A command in the field of a saved server was typed by the user in the program: it runs without
  a question.
- It is run as OpenSSH does, through `sh -c` with the program's environment. Its standard error
  goes to the log. The program keeps the child's handle and ends that child when the connection
  ends; no other process is stopped.
- `ProxyJump` and `ProxyCommand` on one server exclude each other, as in OpenSSH: the manager
  does not allow both, and from the file the first one found wins.
- `ProxyCommand none` means a direct connection.

## Why

- It works as in OpenSSH, so commands from the user's file keep working, but nothing runs that
  the user did not see.
- Binding the consent to the text, not to the host, means an edited file (by the user or by
  anything that can write it) asks again.

## Consequences

- The first connection to a host with `ProxyCommand` from the file asks once.
- A command that does not end when its input closes is ended by the program.

## What breaks if it is simplified

- Consent per host instead of per text: a changed command runs without a question.
- Running the command without the shell: commands written for OpenSSH (pipes, `$VAR`) break.
- Stopping processes by name instead of by the handle: unrelated processes can be stopped.

## Open questions

- None.
