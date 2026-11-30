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
  the server. At most four in a row. In the server manager: **Connect through**.
- **Connection**: one SSH connection to one server, shared by every panel and tab showing that
  server. Code: `Link` (the shared connection with its state) around `SshConnection`.
- **Channel**: one SSH channel inside a connection. Every panel on a server has its own SFTP
  channel; searching, folder sizes and checksums on the server use exec channels.
- **Channel window**: how much the server may send on one channel before the program confirms
  it. 8 MiB. See [ADR 0006](adr/0006-ssh-channel-window.md).
- **Keepalive**: a probe the program sends on an idle connection every 15 s. Three unanswered
  probes make the connection lost.
- **Stall**: a transfer that receives nothing from the server for 15 s, a ping after 5 s
  included. A stall makes the connection lost at once, sooner than the keepalive.
- **Lost connection**: the state after the keepalive, a stall, a closed channel, EOF or a
  timeout said the connection is gone. Every operation on it ends at once with "the connection
  to the server was interrupted"; panels on that server are grayed out (⚡). Code:
  `LinkState::Reconnecting`, `VfsError::ConnectionLost`.
- **Reconnection**: making a lost connection again by itself, in the background, without a limit
  on attempts, until it succeeds, needs the user (locked passwords, a question, a server key) or
  is stopped. UI: "reconnecting", "restore the connection". See [ADR 0007](adr/0007-dead-connection-and-reconnection.md).
- **Drop-out**: the time a server cannot be reached (a cable out, a line down). It causes a lost
  connection; it is not the same thing.

## Server keys and passwords

- **Server key**: the public key a server proves itself with (host key in OpenSSH). Shown to
  the user as a **fingerprint** (SHA-256).
- **Known servers**: the two lists server keys are checked against: the program's **own list**
  (`~/.config/rolidscp/known_hosts`), the only one it writes, and OpenSSH's
  **`~/.ssh/known_hosts`**, which it only reads. See [ADR 0005](adr/0005-known-hosts-read-only.md).
- **Unknown key**: neither list has a key of that type for the server. The user is asked.
- **Changed key**: a list has a different key of the same type for the server. Refused.
- **Disagreement**: one list has the key the server sent, the other a different key of the same
  type. Refused; the message names both files and lines.
- **Revoked key**: a key marked `@revoked` in a list. Refused for every server.
- **Master password**: the password that encrypts the saved passwords. It is not stored
  anywhere.
- **Saved passwords**: server passwords kept in one encrypted file, `vault.bin` (Argon2id +
  XChaCha20-Poly1305). Code: `vault`. **Locked** when the program does not hold the key to it;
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
  tab menu). Never called a bookmark.
- **Recent places**: locations used lately, offered in the new tab menu.
- **Cursor**: the one item the keyboard is on.
- **Marked items**: the items chosen for an operation (Insert, Space, Ctrl+click, Shift ranges,
  a mask). Without marked items an operation takes the item under the cursor.
- **Quick filter**: typing in a panel hides the items whose name does not match: a substring,
  then a fuzzy match. It is not a mask.
- **Mask**: a name pattern with `*` (any text) and `?` (one character), several separated by
  `;`, case-insensitive. Used to mark a group and in search (see the open question below).

## Copying and transfers

- **Copy**: an operation that writes files of one location into another (F5, dragging).
- **Upload** / **download**: a copy to a server / from a server.
- **Transfer**: the copying of one file's data, between any two locations, inside a job.
- **Move**: on the same disk or server a rename; otherwise a copy, then the source deleted after
  the checks of [ADR 0003](adr/0003-move-deletes-source-after-verification.md).
- **Verification**: comparing the BLAKE3 checksums of the source and the copy before a moved
  source is deleted. On by default when the target is a server.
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
  files. Code: instance. See [ADR 0008](adr/0008-two-running-copies-share-settings.md).
- **Log**: the technical text file `~/.local/state/rolidscp/rolidscp.log`, in English, never
  with secrets. Not a record of operations for users.
- **Window system**: how the window is shown: **X11**, **Wayland**, or **XWayland** (an X11
  window inside a Wayland session). See [ADR 0009](adr/0009-wayland-and-xwayland.md).
- **Terminal**: Ctrl+P, a terminal in the panel's folder; on a server `ssh` into it, with the
  saved password passed by the **askpass helper** (the program itself, started by ssh).
- **Release checks**: the tests run before every release: the **kill test** (`kill -9` at
  random moments), the **bad-line test** (latency, loss, drop-outs in a network namespace), the
  **two-copies test** (running copies saving at once), and when planned the **cable test** (a
  real network cable pulled out on the test machine).

## Open: different words for one thing

Found while writing this glossary. Until they are decided, the words above are the ones to use.

1. **Saved server or profile.** The help and most messages say "saved server"; the server
   manager says "Save profile", "Profile saved", "Profile deleted"; the code says `Profile`.
2. **Reconnecting, restoring the connection, connecting again.** All three are used in messages
   and release notes for the same thing.
3. **Drop-out, outage, interruption, lost connection.** Release notes and messages mix the cause
   (drop-out, outage) and the state (lost, interrupted).
4. **Saved passwords, the password file, the new storage, the vault.** The messages use the first
   three; the code says vault.
5. **Running copy, another window, instance.** Messages say "another window of the program" and
   "another copy"; "copy" also means the copy operation. The code says instance.
6. **Two kinds of masks.** Marking a group: a word without `*` or `?` matches only that exact
   name, `[` is an ordinary character. Search: a word without `*`, `?` or `[` means "contains", and
   `[abc]` is a set of characters. The same word "mask" means two different things.
7. **Journal.** Besides the replace journal there are the records of part files of packing and
   extracting (`<pid>-<n>.parts`) and the remote edit records (`.meta`). The planned "log of
   operations" (0.9.5) must not be called a log or a journal without deciding which.
8. **Host key, server key.** The help says host key once; the messages say server key.
