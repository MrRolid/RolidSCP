# 0004. Production servers: no Enter, no preselected Overwrite, no repeated overwrite

- Status: Accepted (flag since the server manager, before 0.4; no automatic repeat 0.6.0;
  confirmations 0.8.14)
- Sources: `crates/rolid-ui/src/dialog.rs` (`confirm`), `crates/rolid-ui/src/app.rs`
  (`initial_conflict`, `auto_retry`), commit a59900c; release notes 0.8.14; the initial
  analysis of the project (internal, section 3.1)

## Context

The program was started because sessions of different servers are easy to confuse, and a
production server is confused with a test server most often. A key pressed out of habit (Enter
on a dialog) must not overwrite or delete anything there.

## Decision

A saved server can be marked as a **production server**. Then:

- it has a red stripe, and operations that change it ask first, in red;
- in the dialogs of copying and uploading (F5, dragging between panels), of files dropped from
  another program, of moving and of a new folder, **Enter does not confirm**; only a click on
  the button does (`dialog::confirm`, test `one_enter_never_confirms_on_a_production_server`);
- **Overwrite is never preselected**: a conflict preset of Overwrite becomes Skip;
- after a lost connection, a job that could **overwrite** is not continued by itself; it
  stops with "On a production server overwriting is not repeated by itself after an outage:
  check the state and press Try again". A job with Skip continues by itself, as it cannot
  overwrite;
- thumbnails are not loaded from it unless turned on.

## Why

- Enter is pressed out of habit; a click on a red button is a decision.
- After an outage the state of a production server may have changed (someone else fixed
  something); repeating an overwrite by itself would undo that without anyone deciding.
- Skip cannot destroy anything, so it needs no new decision.

## Consequences

- Work on production servers takes more clicks. This is intended.
- The flag is the user's: the program does not guess which server is production.

## What breaks if it is simplified

- One generic confirmation for all servers, or Enter allowed "for speed": the habit of Enter
  overwrites production files.
- Taking the user's preset of Overwrite as it is: a drop or F5 to production overwrites without
  a choice made for production.
- Treating production like any server in the automatic retry: an overwrite started before an
  outage is repeated minutes later, over changes made in between.

## Open questions

- Enter is turned off by `dialog::confirm` in the four dialogs above. Other operations on
  production (a new file, a typed rename, permissions, deleting, the terminal) ask in their own
  dialogs; whether Enter confirms any of them is not checked by a test. Should the rule be
  "every dialog that changes a production server", with a test over all of them?

- The analysis (0.6.0) says deleting on production is not repeated by itself either. The code of
  the retry (`auto_retry`) covers copies; whether a delete job stopped by a lost connection is
  continued by itself on production is not confirmed here.
