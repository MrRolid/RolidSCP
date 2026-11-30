# 0008. Running copies merge their saves of the shared files

- Status: Accepted, extended by 0018 (0.8.20; unique server ids 0.9.0; locked known hosts 0.9.1)
- Sources: `crates/rolid-config/src/shared.rs` (`lock`, `merge3`),
  `crates/rolid-config/src/lib.rs` (`write_atomic`), commits 71bcf9a, 230580d, b8405e0, 9afe21a;
  roadmap 0.8.20, 0.9.0, 0.9.1; release notes 0.9.1 ("Known problems")

## Context

Users start the program twice (two windows, two desktops). Both copies save the same files:
`settings.toml`, `profiles.toml` (the saved servers), `vault.bin` (the saved passwords) and the
own list of known servers. Before 0.8.20 the last save won: a test with two processes adding
servers lost all servers of one of them.

## Decision

- Each copy remembers the text it last read from or wrote to each shared file.
- On saving, under a lock (`flock` on the configuration folder itself, so no lock file is left),
  the copy reads the file again. If it changed since, the three versions are merged
  (`merge3`): tables key by key, lists of servers item by item by `id`; what the other copy
  changed stays, what this copy changed is added, and where both changed the same value the
  save being made now wins.
- Every file is written atomically (`write_atomic`): a temporary file with a name of this
  process and call, mode 0600, synced, renamed over the file, the folder synced.
- A window takes the other copy's settings and servers every few seconds while it is drawn.
- Server ids carry 32 random bits, so two copies never create the same id.
- A new master password in one copy makes the other refuse to overwrite the saved passwords.
- The own list of known servers is locked while a key is added.
- Values a file holds that this version does not know (from a newer version) are kept on save.
  A file that cannot be read as a whole is copied to `<name>.damaged` and read key by key.

## Why

- A lock alone is not enough: each copy holds its whole state in memory and would write it back
  over the other's changes. Merging against what was last seen keeps both.
- The temporary name per process stops two copies from renaming each other's half-written file.
- Keeping unknown values lets a user go back to an older version and return without loss.

## Consequences

- A window that is left alone (not drawn) takes the other copy's changes only at its next
  redraw, for example a mouse move. Nothing is lost: every save merges. This is listed under
  "Known problems".
- Where both copies change the same value, the later save wins without a question.
- The two-copies test is part of the release checks.

## What breaks if it is simplified

- Writing the in-memory state without reading the file first: the other copy's servers or
  passwords are lost (the 0.8.19 bug).
- A fixed temporary name (`settings.toml.tmp`): two copies write into one temporary file and one
  renames the other's half-written file into place.
- Ids from time and a counter only: two copies duplicating a server at the same moment create
  one id, and the merge keeps one server.
- Dropping unknown values: going back to an older version and returning loses the newer
  settings.
- Merging the saved passwords like the settings after a change of the master password: two keys
  in one file, and passwords that cannot be read.

## Open questions

- `workspace.toml` (tabs, favorite folders, recent places) is saved without the merge (`save`,
  not `sync`): the last copy to save it wins, and a favorite folder added in the other copy can be
  lost. Answered (0.9.2) by 0018: favorite folders are merged, tabs and recent places are not.
