# Architecture decision records

Each record keeps one decision that is in force: why it was made and what breaks if it is
"simplified" away. Words are used as in the [glossary](../GLOSSARY.md).

A record is written when a decision is made, not afterwards from memory. Records 0001 to 0009
describe decisions that were already in force when the records were started (0.9.2); their
sources are the code, the commits and the release notes named in each one. What the sources do
not say is listed under "Open questions", not guessed.

A record is not edited to change a decision. A new record replaces it, and the old one gets
"Replaced by NNNN" as its status.

| No. | Decision | Since |
|---|---|---|
| [0001](0001-atomic-replacement.md) | A finished file replaces its target atomically, or through a journal | 0.5.1, 0.8.14 |
| [0002](0002-part-files.md) | Files are written to `.filepart`; a part file is continued only with matching `.filepart-info` | before 0.4, 0.8.14 |
| [0003](0003-move-deletes-source-after-verification.md) | A move deletes the source only after checking the copy | 0.8.14 |
| [0004](0004-production-server.md) | Production servers: no Enter, no preselected Overwrite, no repeated overwrite | 0.6.0, 0.8.14 |
| [0005](0005-known-hosts-read-only.md) | `~/.ssh/known_hosts` is only read; the program writes its own list | 0.9.1 |
| [0006](0006-ssh-channel-window.md) | The SSH channel window is 8 MiB | 0.8.18 |
| [0007](0007-dead-connection-and-reconnection.md) | Dead connection detection and reconnection times | 0.6.0, 0.8.18 |
| [0008](0008-two-running-copies-share-settings.md) | Running copies merge their saves of the shared files | 0.8.20 |
| [0009](0009-wayland-and-xwayland.md) | On Wayland, XWayland only by a setting; native drag and drop waits for eframe | 0.9.1 |

## Template

```markdown
# NNNN. Title

- Status: Accepted (version) | Replaced by NNNN
- Sources: commits, release notes, files

## Context
## Decision
## Why
## Consequences
## What breaks if it is simplified
## Open questions
```
