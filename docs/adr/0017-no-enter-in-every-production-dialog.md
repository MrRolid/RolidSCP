# 0017. Enter confirms no dialog that changes a production server

- Status: Accepted (0.9.2); extends 0004
- Sources: the owner's answer to the open question of 0004; `crates/rolid-ui/src/dialog.rs`

## Context

0004 turned Enter off for production servers in four dialogs (copy, files dropped from another
program, move, new folder). The other dialogs that change a production server (a new file, a
rename, permissions, deleting, the terminal) were not covered by a test.

## Decision

- **Every** dialog that changes a production server or starts something on it takes no Enter
  as a confirmation: copy, drop, move, new folder, new file, rename, permissions, delete (to the
  trash and permanent), the terminal (Ctrl+P on a production server). Only a click on the
  button confirms.
- A test per dialog presses Enter in it with a production server and checks that nothing
  happened; what fails is fixed.

## Why

One rule for all dialogs, with a test for each, instead of a list that a new dialog can miss.

## Consequences

- On a production server every change needs the mouse (or Tab to the button and Space).

## What breaks if it is simplified

- A new dialog written without `dialog::confirm`: Enter changes a production server again; the
  tests of this record are the check.

## Open questions

- Whether a delete job stopped by a lost connection is continued by itself on production (0004)
  stays open.
