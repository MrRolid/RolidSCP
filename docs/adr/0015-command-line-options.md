# 0015. `--version` and `--help` print and end without starting anything

- Status: Accepted (0.9.2)
- Sources: the owner's answer to the 0.9.2 question 8; `CLAUDE.md` ("Running the program");
  `crates/rolid-ui/src/terminal.rs` (`helper_if_asked`)

## Context

Up to 0.9.1 the program read no arguments: every start opened the window and wrote the log, so
even a "harmless" run touched the user's folders. The binary also serves as the password helper
of the terminal (`ROLIDSCP_ASKPASS`), which must keep working.

## Decision

- `--version` prints `RolidSCP <version>` as About shows it (with the pre-release label), and on
  a second line `commit <hash>` when the build knew the commit; it ends with code 0.
- `--help` prints the options and ends with code 0.
- Both create nothing: no log, no folders, no configuration, no window. A test runs them with an
  empty HOME and checks that it stays empty.
- An unknown option prints an error and the hint `--help` to standard error and ends with code 2
  instead of opening the window.
- The password helper is checked first, as before, so its environment keeps priority.
- Help F1 has an entry "Command line". The menu gets nothing new: Help → About already shows the
  version.
- The rule for agents not to run the program with the real HOME stays without an exception for
  `--version`.

## Why

- A version check should not create a configuration folder or a log.
- Code 2 for usage errors is the usual convention; opening the window for a mistyped option hides
  the mistake.

## Consequences

- Scripts and packages can ask for the version without a display.

## What breaks if it is simplified

- Parsing the arguments after the log is opened: `--version` writes the log again.
- Ignoring unknown options: a typo starts the whole program.

## Open questions

- None.
