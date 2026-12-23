# Architecture decision records

Each record keeps one decision that is in force: why it was made and what breaks if it is
"simplified" away. Words are used as in the [glossary](../GLOSSARY.md).

A record is written when a decision is made, not afterwards from memory. Records 0001 to 0009
describe decisions that were already in force when the records were started (0.9.2); their
sources are the code, the commits and the release notes named in each one. What the sources do
not say is listed under "Open questions", not guessed.

A record is not edited to change a decision. A new record replaces it, and the old one gets
"Replaced by NNNN" (or "extended by NNNN") as its status. Answering an open question is noted in
the old record with the number of the new one.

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
| [0010](0010-ssh-config-read-only-hosts.md) | `~/.ssh/config` gives a read-only group of hosts; saved servers do not depend on it | 0.9.2 |
| [0011](0011-terminal-goes-the-way-of-the-panel.md) | The terminal goes the same way as the panel | 0.9.2 |
| [0012](0012-proxycommand-only-from-the-user.md) | `ProxyCommand` runs only what the user wrote, and from the file only after a question | 0.9.2 |
| [0013](0013-socks5-and-http-connect-proxies.md) | SOCKS5 and HTTP CONNECT proxies are set per saved server, never from the environment | 0.9.2 |
| [0014](0014-several-ways-to-one-server.md) | Several ways to one server: one key, refuse on a different key, the first way first | planned 0.9.3 |
| [0015](0015-command-line-options.md) | `--version` and `--help` print and end without starting anything | 0.9.2 |
| [0016](0016-idle-connections-noticed-in-15-s.md) | An idle connection is noticed as lost within 15 s, and at once after a network change | 0.9.2 |
| [0017](0017-no-enter-in-every-production-dialog.md) | Enter confirms no dialog that changes a production server | 0.9.2 |
| [0018](0018-favorite-folders-are-merged.md) | Favorite folders are merged between running copies; tabs and recent places are not | 0.9.2 |
| [0019](0019-system-known-hosts-read.md) | The system-wide list of known servers is read, never written | 0.9.2 |
| [0020](0020-move-verifies-by-default.md) | A move checks the copy by checksum by default, also between local disks | 0.9.2 |
| [0021](0021-one-word-for-one-thing.md) | One word for one thing, and the formal address in Czech | 0.9.2 |
| [0022](0022-one-mask-syntax.md) | One mask syntax for marking, search and ignored files | planned 0.9.6 |
| [0023](0023-given-up-connection-is-cut-off.md) | A given-up connection is cut off, not closed | 0.9.2 |
| [0024](0024-old-session-ended-on-the-server.md) | Late requests: the old session is ended on the server, or the file starts over | planned 0.9.3 |
| [0025](0025-what-a-way-is.md) | What a way is, its time limit, and which servers have ways | planned 0.9.3 |
| [0026](0026-default-proxy-in-the-settings-window.md) | The default proxy is a section of the settings window | planned 0.9.3 |
| [0027](0027-free-space.md) | Free space is the available space of `df`, read often outside the window's thread and apart from SMART; a warning before a transfer that does not fit | planned 0.9.4 |
| [0028](0028-color-schemes.md) | Color schemes by the system, light, dark and FAR, on one palette | planned 0.9.4 |
| [0029](0029-holiday-look-and-window-icon.md) | The window icon is drawn by the program; a star of Bethlehem from 20 December to 6 January | planned 0.9.4 |
| [0030](0030-smart-never-asks-for-a-password.md) | Reading SMART never asks for a password | planned 0.9.4 |
| [0031](0031-check-for-a-new-version.md) | The check for a new version asks for consent first, sends three values and installs nothing | planned 0.9.5 |
| [0032](0032-reconnection-pauses.md) | Reconnection pauses after 30 minutes, after 24 hours when something waits for it | planned 0.9.5 |
| [0033](0033-package-repositories.md) | apt and RPM repositories on GitHub Pages, signed with the release key, filled only by a finished release | planned 0.9.5 |
| [0034](0034-size-units.md) | GB means 1024³ bytes everywhere | in force, written 0.9.5 |
| [0035](0035-lost-graphics-device.md) | A lost graphics device is made again while the program runs, in our copy of egui-wgpu | 0.9.5 |
| [0036](0036-every-end-has-a-reason.md) | Every end of the program has its reason in the log; the next start tells an unfinished run | 0.9.5 |
| [0037](0037-phases-of-a-move.md) | A move names its phases, reads the source once and the copy from the disk; cancel keeps the originals and the finished copies | 0.9.5 |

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
