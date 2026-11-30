# 0018. Favorite folders are merged between running copies; tabs and recent places are not

- Status: Accepted (0.9.2); extends 0008
- Sources: the owner's answer to the open question of 0008; `crates/rolid-config/src/shared.rs`

## Context

`workspace.toml` keeps the tabs, the favorite folders and the recent places. Up to 0.9.1 it was
saved without the merge of 0008: the last running copy to save it won, so a favorite folder
added in the other copy could be lost.

## Decision

- **Favorite folders** are merged as the saved servers are (0008): under the lock, against the
  text last read, item by item. A favorite added or removed in one copy stays added or removed
  after the other copy saves.
- **Tabs** and **recent places** belong to the window: the last save wins, as before.

## Why

- A favorite folder is something the user made on purpose and expects to keep.
- The tabs of two windows are two different states; merging them would mix the windows.

## Consequences

- After closing two windows the tabs of the one closed last are restored.

## What breaks if it is simplified

- Saving the whole file without the merge: a favorite added in one window is lost when the other
  window saves.
- Merging the tabs too: a window starts with the tabs of both.

## Open questions

- None.
