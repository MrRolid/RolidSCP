# Glossary

The words RolidSCP uses, each with one meaning. Code, help, messages, release notes and
decision records ([docs/adr](adr/README.md)) use them as defined here. A new word, or a new
meaning of an old one, is added here first.

The name in code is given where it differs from the word users read.

## Servers and connections

- **Server**: a computer the program reaches over SSH and SFTP.
- **Saved server**: the settings for one server kept in `profiles.toml`: address, port, user,
  key, tab color, start folder, the production flag, whether the password is saved, the jump host.
  Code: `Profile`. Each has an `id` that never changes and that is unique across running copies.
- **Server manager**: the window where saved servers are added, changed, duplicated and deleted.
- **Production server**: a saved server with the production flag. It gets a red stripe and red
  confirmations, Enter does not confirm a change on it, Overwrite is never preselected, and an
  overwrite is not repeated by itself after a lost connection. See [ADR 0004](adr/0004-production-server.md).
- **Jump host**: a saved server through which another saved server is reached (OpenSSH
  `ProxyJump`). The program connects to the jump host and opens a forwarded channel from there to
  the server. At most four in a row. In the server manager: **Connect through**. The Czech
  translation uses one word for it in every message (see `po/cs.po`).
- **Host from `~/.ssh/config`**: a `Host` entry of the user's OpenSSH configuration, shown in
  the server manager in the read-only group "From ~/.ssh/config". It is not a saved server
  until **Save as server** copies it. See [ADR 0010](adr/0010-ssh-config-read-only-hosts.md).
- **Proxy**: a SOCKS5 or HTTP CONNECT server through which the first connection leaving this
  computer goes. Set per saved server ("the default of Settings", "no proxy" or its own), with an
  optional **default proxy** (the section Proxy of the settings window from 0.9.3, also through
  Settings → Default proxy…, see [ADR 0026](adr/0026-default-proxy-in-the-settings-window.md));
  never taken from environment variables.
  In the server manager: **Proxy**, next to **Proxy command**, which is a different thing. See
  [ADR 0013](adr/0013-socks5-and-http-connect-proxies.md).
- **ProxyCommand**: an outside command that carries the connection on its input and output
  (OpenSSH `ProxyCommand`). From `~/.ssh/config` it runs only after the user **consents** to its
  exact expanded text. See [ADR 0012](adr/0012-proxycommand-only-from-the-user.md).
- **Way** (planned for 0.9.3): one of several routes to one saved server: its own address and
  port, and at most one of a jump host, a proxy or a proxy command. User, key and password belong
  to the saved server. Tried in order, every way but the last for 3 s. Only saved servers have
  ways. The key is checked under the saved server's name on every way. See
  [ADR 0014](adr/0014-several-ways-to-one-server.md) and [0025](adr/0025-what-a-way-is.md).
- **Connection**: one SSH connection to one server, shared by every panel and tab showing that
  server. Code: `Link` (the shared connection with its state) around `SshConnection`.
- **Channel**: one SSH channel inside a connection. Every panel on a server has its own SFTP
  channel; searching, folder sizes and checksums on the server use exec channels.
- **Channel window**: how much the server may send on one channel before the program confirms
  it. 8 MiB. See [ADR 0006](adr/0006-ssh-channel-window.md).
- **Keepalive**: a probe the program sends after 5 s without anything from the server. 15 s
  without an answer make the connection lost. After a network change or a wake from sleep a ping is
  sent at once. See [ADR 0016](adr/0016-idle-connections-noticed-in-15-s.md).
- **Stall**: a transfer that receives nothing from the server for 15 s, a ping after 5 s
  included. A stall makes the connection lost at once, sooner than the keepalive.
- **Lost connection**: the state after the keepalive, a stall, a closed channel, EOF or a
  timeout said the connection is gone. Every operation on it ends at once with "the connection
  to the server was interrupted"; panels on that server are grayed out (⚡). Code:
  `LinkState::Reconnecting`, `VfsError::ConnectionLost`.
- **Reconnection**: making a lost connection again by itself, in the background, without a limit
  on attempts, until it succeeds, needs the user (locked passwords, a question, a server key) or
  is stopped. Not "restoring the connection" or "connecting again". See [ADR 0007](adr/0007-dead-connection-and-reconnection.md).
- **Paused reconnection** (planned for 0.9.5): reconnection that has stopped trying by itself, 30
  minutes after the loss, or 24 hours when a transfer or an edit waits for it. The user, a network
  change or a wake from sleep starts it again. See [ADR 0032](adr/0032-reconnection-pauses.md).
- **Server session**: the process of sshd on the server that serves one connection, with its
  children (the SFTP processes). Known by its PID and start time, learned right after the
  connection is made. After a reconnection the program **ends the old session** (only when both
  still match), so late requests of the given-up connection are refused at the server. See
  [ADR 0024](adr/0024-old-session-ended-on-the-server.md).
- **Late request**: a request of a given-up connection that reaches the server after the new
  connection was made (held by a proxy, a proxy command or a line).
- **Drop-out**: the time a server cannot be reached (a cable out, a line down). It is the cause;
  a **lost connection** is the state it leads to. Not "outage" or "interruption".

## Server keys and passwords

- **Server key**: the public key a server proves itself with. Not "host key", except when
  naming OpenSSH's own terms. Shown to
  the user as a **fingerprint** (SHA-256).
- **Known servers**: the lists server keys are checked against: the program's **own list**
  (`~/.config/rolidscp/known_hosts`), the only one it writes, OpenSSH's
  **`~/.ssh/known_hosts`** and the **system list** `/etc/ssh/ssh_known_hosts`, which it only
  reads. See [ADR 0005](adr/0005-known-hosts-read-only.md) and [0019](adr/0019-system-known-hosts-read.md).
- **Unknown key**: neither list has a key of that type for the server. The user is asked.
- **Changed key**: a list has a different key of the same type for the server. Refused.
- **Disagreement**: one list has the key the server sent, the other a different key of the same
  type. Refused; the message names both files and lines.
- **Revoked key**: a key marked `@revoked` in a list. Refused for every server.
- **Master password**: the password that encrypts the saved passwords. It is not stored
  anywhere.
- **Saved passwords**: server passwords kept in one encrypted file, `vault.bin` (Argon2id +
  XChaCha20-Poly1305). Code: `vault`; in messages always "saved passwords", not "password file"
  or "the new storage". **Locked** when the program does not hold the key to it;
  **unlocked** by the master password; locked again after a set time of not being used.
- **System keyring**: where versions 0.3 and 0.4 kept passwords. Now only read, to move them
  into the saved passwords.

## Panels and tabs

- **Panel**: the left or the right half of the window, showing one folder. Code: `Pane`.
- **Tab**: one location open in a panel, with its own color and name. Each panel has its own
  row of tabs.
- **Location**: a local folder, or a server and a folder on it. Code: `Location`.
- **Workspace**: the tabs of both panels, their locations, colors and names, saved in
  `workspace.toml` and opened again at the next start.
- **Favorite folder**: a location the user saved to go back to (Ctrl+D, the `*` menu, the new
  tab menu). Never called a bookmark. Merged between running copies; tabs and recent places are
  not. See [ADR 0018](adr/0018-favorite-folders-are-merged.md).
- **Recent places**: locations used lately, offered in the new tab menu.
- **Cursor**: the one item the keyboard is on.
- **Marked items**: the items chosen for an operation (Insert, Space, Ctrl+click, Shift ranges,
  a mask). Without marked items an operation takes the item under the cursor.
- **Quick filter**: typing in a panel hides the items whose name does not match: a substring,
  then a fuzzy match. It is not a mask.
- **Available space** (free space in the panel): the space an ordinary user can still write on
  the disk of a location, the same number as `df` gives as "Avail" (`f_bavail`; on a server
  `statvfs@openssh.com`). Shown as "Free: X of Y", where Y is the size of the file system. Code:
  `Space::avail`. See [ADR 0027](adr/0027-free-space.md).
- **Reserved space**: the free space that only the system administrator (root) can use
  (`f_bfree` − `f_bavail`, on ext4 5 % by default). Not available space; shown only in the tooltip.
- **Low space**: the available space under the **warning threshold** (less than 10 % of the disk
  or 25 GB, whichever is smaller) or the **critical threshold** (less than 5 % or 10 GB, and
  always at 0). The disk is the used plus the available space, as in `df`.
- **KB, MB, GB, TB**: powers of 1024 everywhere in the program (1 GB = 1024³ bytes). See
  [ADR 0034](adr/0034-size-units.md).
- **Mask**: a name pattern with `*` (any text) and `?` (one character), several separated by
  `;`, case-insensitive. Used to mark a group and in search (see the open question below).

## Copying and transfers

- **Copy**: an operation that writes files of one location into another (F5, dragging).
- **Upload** / **download**: a copy to a server / from a server.
- **Transfer**: the copying of one file's data, between any two locations, inside a job.
- **Move**: on the same disk or server a rename; otherwise a copy, then the source deleted after
  the checks of [ADR 0003](adr/0003-move-deletes-source-after-verification.md).
- **Verification**: comparing the BLAKE3 checksums of the source and the copy before a moved
  source is deleted. On by default for every move that copies; a rename checks nothing. See
  [ADR 0020](adr/0020-move-verifies-by-default.md).
- **Phase** of a move: copying, writing the copy to the disk, verifying, deleting the original. The
  transfer queue names each and shows its own progress. See [ADR 0037](adr/0037-phases-of-a-move.md).
- **Job**: one operation running in the background: a copy, a move, deleting, moving to the
  trash, changing permissions, packing, extracting.
- **Queue**: the jobs of the window. At most three transfers run at once; further jobs wait. A
  job stopped by a lost connection waits for the reconnection and goes on by itself as long as it
  gets further between losses (an overwrite on a production server waits for "Try again").
- **Conflict**: a target name that already exists. The **conflict choice** of a job is one of
  Overwrite, Skip, Overwrite only older (code: `Newer`) and Resume. The **conflict preset** is the
  choice preselected in the dialog (Skip, Overwrite only older, Overwrite, or none).
- **Part file**: `name.filepart`, where a file is written until it is complete. Only a complete
  file gets the real name. See [ADR 0002](adr/0002-part-files.md).
- **Starting over** (after a reconnection): when the old session could not be ended and the
  connection went through a proxy or a proxy command, an interrupted file is written again from
  the start under a new part file name, not resumed. See [ADR 0024](adr/0024-old-session-ended-on-the-server.md).
- **Part info**: `name.filepart-info`, next to the part file of a file of 1 MiB or more: the
  source path, size and modification time it belongs to.
- **Resume**: continuing a part file instead of starting over. Only when the part info matches
  the source.
- **Replacement**: putting a complete part file in place of an existing target. Atomic where
  the target can rename over a file; otherwise the old file is first renamed aside
  (`name.rolidscp-old`). See [ADR 0001](adr/0001-atomic-replacement.md).
- **Replace journal**: one small file per replacement that is not atomic, in
  `~/.local/state/rolidscp/replace`, written before the first rename and removed after the last.
  The **repair** reads it when a connection to that server is made and finishes or undoes each
  step.
- **Trash**: the desktop's trash (FreeDesktop.org) where F8 moves local files. **Delete
  permanently**: Shift+F8, and every delete on a server.

## Other words

- **Remote edit**: F4 on a server file: a private local copy opened in the editor, uploaded
  through the queue after each save.
- **Running copy**: one process of the program. Two running copies share the configuration
  files. Code: instance. Not "another copy" (copy is an operation) or "another window". See [ADR 0008](adr/0008-two-running-copies-share-settings.md).
- **Run record**: the file `runs/<time>-<pid>.run` in the state folder, there while a running copy
  runs. Left behind, it means that the run did not end properly. See
  [ADR 0036](adr/0036-every-end-has-a-reason.md).
- **Lost graphics**: the driver has taken the graphics device away from the program (for example at a
  switch to another graphical session). The window comes back by itself; not a lost connection. See
  [ADR 0035](adr/0035-lost-graphics-device.md).
- **Log**: the technical text file `~/.local/state/rolidscp/rolidscp.log`, in English, never
  with secrets. Not a record of operations for users.
- **Window system**: how the window is shown: **X11**, **Wayland**, or **XWayland** (an X11
  window inside a Wayland session). See [ADR 0009](adr/0009-wayland-and-xwayland.md).
- **Terminal**: Ctrl+P, a terminal in the panel's folder; on a server `ssh` into it, with the
  saved password passed by the **askpass helper** (the program itself, started by ssh).
- **Color scheme**: the colors of the whole window: **By the system** (light or dark as the
  desktop says), **Light**, **Dark** or **FAR** (dark blue panels in the style of the classic
  dual-panel managers of DOS). Not a theme (a theme in desktops means more than colors). See
  [ADR 0028](adr/0028-color-schemes.md).
- **Holiday look**: from 20 December to 6 January the program's icon has a star of Bethlehem
  (a setting, on by default). See [ADR 0029](adr/0029-holiday-look-and-window-icon.md).
- **Command line options**: `--version` and `--help`, which print and end without creating
  anything. See [ADR 0015](adr/0015-command-line-options.md).
- **Release checks**: the tests run before every release: the **kill test** (`kill -9` at
  random moments), the **bad-line test** (latency, loss, drop-outs in a network namespace), the
  **two-copies test** (running copies saving at once), and when planned the **cable test** (a
  real network cable pulled out on the test machine).

## Decided: one word for one thing

Found while writing this glossary; decided for 0.9.2 in [ADR 0021](adr/0021-one-word-for-one-thing.md).
Messages, help and new release notes use the first word; released notes stay as they were.

1. **Saved server**, not profile (the server manager said "Save profile"). Code: `Profile`.
2. **Reconnection**, not restoring the connection or connecting again.
3. **Lost connection** for the state, **drop-out** for its cause; not outage or interruption.
4. **Saved passwords**, not the password file or the new storage. Code: `vault`.
5. **Running copy**, not another copy or another window. Code: instance.
6. **Mask**: today marking and search read masks differently (a bare word: exact name in
   marking, "contains" in search; `[` ordinary in marking, a set in search). One syntax is
   planned for 0.9.6 with tests: [ADR 0022](adr/0022-one-mask-syntax.md). Until then both meanings
   stay.
7. **Journal** means only the replace journal. The records of part files of packing and
   extracting (`<pid>-<n>.parts`), and of the part files made when a transfer starts over
   (0.9.3, [ADR 0024](adr/0024-old-session-ended-on-the-server.md)), are **part records**; only
   files with a part record are ever cleaned up, the remote edit records (`.meta`) are
   **edit records**. The planned browsable list of operations (0.9.8) is the **operation log**,
   kept apart from the technical log.
8. **Server key**, not host key.
9. **Jump host**: one Czech word for it in every message, the one the translation already uses
   (not the word of the initial analysis).
10. Czech uses the formal address everywhere.
