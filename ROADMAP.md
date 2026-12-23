# Roadmap

RolidSCP moves your files, often on servers that matter. So reliability comes first and new features
second: the 0.8 series (closed with 0.8.20) got no new features, only fixes and stress tests of
what was already there. Small new features come in 0.9, large ones from 1.0 alpha.

This is a plan, not a promise. There are no dates, and the order within a section can change.
Releases are listed on the [Releases](https://github.com/MrRolid/RolidSCP/releases) page.

## 0.8.x: hardening (done)

No new features. Each release tests one area under load, fixes what breaks and adds tests that would
catch it again.

- **0.8.15 Many files:** a folder with a million files, deep folder trees, memory use, sorting,
  search, folder sizes, copying and deleting millions of small files. Unusual file names (invalid
  UTF-8, line breaks, different Unicode forms) and special files such as pipes, sockets and devices.
- **0.8.16 Big files and marking:** what was tested for real and what was simulated:
  - Real: one file of 2 GiB copied to a local SFTP server and back through the program's copy code,
    a copy canceled and one killed in the middle, both continued from the part file, every copy
    compared by checksum. The planned test with a real file over 100 GB was not finished and moves
    to 0.8.17.
  - Simulated: files of 1 TiB, 1 PiB, 8 EiB and up to the largest size a file can have, from a
    synthetic data source whose content is computed instead of stored: resuming near the end, the
    counters, totals larger than the numbers can hold, the remaining time. A whole terabyte streamed
    through the copy code in memory.
  - Real: a full disk in the middle of a transfer on both sides (a small RAM disk, also behind the
    local SFTP server), and sparse files. A disk quota is simulated (the error a quota gives).
  - Real: the program killed (SIGKILL) at random moments of copying and moving to and from a server,
    uploading an edited file, packing, extracting, and saving the settings and the password vault.
  - Marking as in other file managers: Shift+click marks a range from the last clicked item, Shift
    with the arrows, Page Up, Page Down, Home and End extends it and going back unmarks only that
    range, a click without a key keeps the marks, Ctrl+A marks all and a second press unmarks.
    Measured in a folder of a million files.
- **0.8.17 Bad connections:** what was tested:
  - Transfers to and from a local SFTP server in a private network namespace whose line was made
    bad on purpose: high latency, jitter, packet loss, a speed changing every few seconds, repeated
    short and long drop-outs, a connection frozen for longer than the keepalive limit, and all of it
    at once. A big file and a folder of small files went up and back through the program's own
    copy code, and every file was compared by checksum. Fixed on the way: a slow line no longer
    drops a working connection, a transfer goes on as long as it gets further, and a file
    continued several times is counted once.
  - Also: the path above a panel is clickable part by part, bigger colored icons in the bar above
    the panels, the mask dialogs remember their options, packing and extracting clean up after a
    kill, the first key of the quick filter in a folder of a million files under 0.1 s, the news in
    the program translated into all eight languages, and release tags always annotated.
  - Not done, moved to 0.8.18: a real file over 100 GB copied to a server and back, a transfer
    running overnight with memory checks, and the computer going to sleep and waking up during a
    session.
- **0.8.18 Servers and distributions:** what was tested:
  - A line that is down for 30 seconds and up for only 8, again and again, is survived: a
    connection on which nothing comes from the server for 15 seconds while the program waits is
    taken as dead and made again at once (a ping after 5 seconds tells a slow server from a dead
    line), reconnection is tried every few seconds in the first three minutes, and an upload
    continues from the part the server confirmed. The other bad-line scenarios of 0.8.17 measured
    again, next to OpenSSH's `sftp`.
  - Downloading over a line with a long round trip: the SSH channel window of the library (2 MB)
    held the transfer back; with 8 MiB a download at 100 ms takes about half the time.
  - Servers without a physical machine, in user namespaces without root: OpenSSH 7.6, 8.2, 9.2,
    9.6 and 10.0, Dropbear 2022 and 2025, an SFTP-only account without a shell, BusyBox (Alpine)
    and a chroot SFTP server. Each: connecting, listing, transfers both ways with SHA-256, F4,
    permissions, renaming, deleting, archives, and what the program does without `du`, `find`,
    `df` or a shell.
  - The deb, rpm and AppImage packages installed by each distribution's package manager and used
    in the program's window (on a virtual screen): Debian, Ubuntu, Linux Mint, Fedora, openSUSE
    and Arch.
  - A faulty and hostile server: false sizes, names with `..`, `/` and control characters, links
    pointing outside the target folder, huge and endless listings, a file without end, a server
    that stops answering. Nothing is written outside the target folder, and nothing crashes or
    hangs.
  - The AppImage on a minimal system without network, as the AppImage catalog tests it: it now
    carries the libraries the program opens at run time that such a system lacks (keyboard, X11
    cursor and input, Wayland cursor and EGL) and uses them only where the system has none, and a
    start that fails before the window opens shows its error in a window instead of ending
    silently. Both are checked on every build.
  - Moved to a separate test machine: a real file over 100 GB, a transfer running overnight with
    memory checks, the computer going to sleep and waking up during a session, a network cable
    pulled out (all done in 0.8.19), a Windows server and a NAS (not done yet).
  - Not done yet, moved to 0.8.19 and then to 0.8.20: X11 against Wayland, high-DPI screens, ACLs,
    extended attributes, and time zones and server clocks that are off.
- **0.8.19 Updates and real hardware:** what was done:
  - Done: the AppImage carries update information for AppImageUpdate (the newest release on
    GitHub, pre-releases included) and every release has its `.zsync` file, listed in
    `SHA256SUMS` (suggested by the AppImage catalog). Checked on every build: an older AppImage
    finds the update and updating it gives the new AppImage byte for byte.
  - Done on a separate test machine (Linux Mint 22.3, 1 Gbit/s network): a file of 110 GiB
    uploaded over the network and downloaded, each canceled at half and resumed, and killed at
    half and resumed by a new process, every copy equal by SHA-256 (the upload at up to 117 MB/s,
    OpenSSH's `sftp` 116 MB/s; memory under 18 MB, 9 open files); the real window uploading 100 GiB
    through the night at its speed limit of 4 MiB/s for 7 hours, its memory constant (224 MB, less
    than 0.2 MB more after 7 hours), 20 open files throughout, the copy equal; the AppImage of 0.8.18
    started on the real system by an ordinary user, without installing it.
  - Done on the same test machine, by hand, with the program's real window: its network cable
    pulled out for 30 seconds and for 5 minutes during an upload and during a download, and the
    test machine put to sleep and woken during an upload. Each time the program noticed the loss
    within 16 seconds, connected again within 7 seconds of the test machine being reachable,
    finished the transfer without the user, and the copy was equal by SHA-256.
  - Not done yet: a Windows server and a NAS.
- **0.8.20 Polish:** what was done:
  - The remaining time of a transfer is calm: it counts down by itself, does not go up because of a
    short drop in speed and shows "unknown" while the line stands still. Replayed on the recorded
    outages of 0.8.19 it went up 0 to 3 times instead of 94 to 304 times; uploading 110 GiB on the
    test machine it was within 5 % at every quarter.
  - X11 and Wayland (Weston at scale 1 and 2), high-DPI screens at 125, 150 and 200 %, and the 22
    dialogs in German, French and Polish: nothing cut off. The function-key bar keeps the labels that
    fit. The symbols of the window come from the program's own icons, so a system without fonts shows
    them too.
  - The menu bar by keyboard (F10); screen readers hear the folder list, the item under the cursor,
    the buttons and the dialogs; the transfer error summary is a dialog like the others.
  - ACLs, extended attributes and times: what a copy keeps is tested against a real OpenSSH server
    and written in the help; zip times are kept in UTC to the second, right in every time zone.
  - Fuzz testing of everything the program reads, on every build (one crash found and fixed); the
    licences, sources and security advisories of all dependencies checked with cargo deny on every
    build; the code compared with all 904 libraries in the local cache (nothing taken over); a load
    test with 10 000 files on every build, compared with the build before.
  - Two copies of the program at once keep each other's changes (servers, settings, saved
    passwords). A damaged settings file is kept as a copy and costs only what is damaged; values
    of newer versions stay in the files, so going back to an older version and returning loses
    nothing. Tested with the settings of every version from 0.1 to 0.8.19.
  - Signed checksums of the release files and reproducible packages, checked by a second build in
    CI; the AppImage update from 0.8.19 is checked against the release's checksums.
  - Moved to 0.9: keeping ACLs and extended attributes on local copies, a warning for a server clock
    that is off, context menus by keyboard. Not done yet: a Windows server and a NAS.

## 0.9.x: small new features

Each release brings three to five of them. Cheap features and the ones others build on come first.
Every new feature comes with tests of its error cases, help and translations in all eight languages,
and takes over the settings of older versions; before each release the kill, bad-line and two-copies
tests are run again.

- **0.9.0 Settings window (done):**
  - Settings in a window of their own (Ctrl+,), with a tree of sections and a filter. The settings
    spread over the Settings menu (speed limit, conflict choices, editor, locking of saved
    passwords, automatic refresh) are there too; the menu keeps its quick items. Saving writes only
    what was changed in the window. The later settings of 0.9 go into it.
  - Duplicating a connection in the site manager: a copy with all settings; you choose whether the
    saved password is copied too.
  - Context menus by keyboard: Shift+F10 or the Menu key for the item under the cursor,
    Ctrl+Shift+F10 or Ctrl+Menu for the tab (the tab colors too).
  - A warning when a server's clock is off by more than a minute (in the line at the bottom, the
    tab's tooltip and under "Overwrite only older"); it can be turned off.
  - Found by the two-copies test: two copies of the program adding or duplicating a server at the
    same moment could give both the same id, and the merge kept only one. Fixed.
- **0.9.1 Jump host (done):**
  - Server keys checked against `~/.ssh/known_hosts` too, next to the program's own list, read by the
    program itself as OpenSSH reads it (hashed names, wildcards, negation, `@revoked`). The program
    never writes to `~/.ssh/known_hosts`: keys you accept go only to its own list. When the two lists
    disagree about a server, the program does not connect and names both lines. The key types already
    known for a server are asked for first.
  - Connecting through a jump host (ProxyJump): a saved server can go through another saved server,
    at most four in a row, with its own key or password; the keys of both servers are checked, the
    connection is restored after a drop-out the same way, and the terminal (Ctrl+P) goes the same way.
  - Trash for local deleting: F8 moves files on local disks to the desktop's trash (FreeDesktop.org,
    also the trash of another disk), Shift+F8 deletes permanently; servers are always permanent.
  - Drag and drop on Wayland (issue #1), the cheap part: winit 0.30, which eframe uses, has no drag
    and drop on Wayland, so files cannot be dragged in or out there. A setting "On Wayland, use X11
    (XWayland)" (off by default, takes effect after a restart, says what is lost: sharpness at
    fractional scaling and the separation from other X11 programs, which can read the keyboard and
    so the master password), Help → Drag and drop on Wayland, a note at the bottom the first time a
    drag leaves the window on Wayland, and the help in all languages. Tested in nested GNOME (mutter
    48): through XWayland dragging works both ways. Fixed with it: a drag out ended without a drop
    when the desktop hid its target window at the release (KWin).
  - Found by the two-copies test: two copies trusting server keys at the same moment could add an
    empty line to the list (harmless). Fixed; the kill test now covers the trash too.
  - Network cable pulled out on the test machine, 30 s and 5 min, during a 12 GiB upload through it
    as the jump host: both times connected again through the jump host by itself, SHA-256 equal.
- **0.9.2 SSH config and proxies:**
  - `~/.ssh/config`: its hosts as a read-only group in the server manager, "Save as server" makes
    a saved server of one; saved servers do not depend on the file. Only a fixed list of keywords,
    nothing that weakens the check of server keys, no `Match exec`
    ([ADR 0010](docs/adr/0010-ssh-config-read-only-hosts.md)).
  - `ProxyCommand` per saved server, and from `~/.ssh/config` only after you confirm its exact
    text; ended with the connection, its error output in the log
    ([ADR 0012](docs/adr/0012-proxycommand-only-from-the-user.md)).
  - SOCKS5 and HTTP CONNECT proxies per saved server ("the default of Settings", "no proxy" or
    its own) and Settings → Default proxy…: the name resolved by the proxy, only the first
    connection, no environment variables, the password only in the saved passwords and for HTTP
    only after a warning ([ADR 0013](docs/adr/0013-socks5-and-http-connect-proxies.md)).
  - The terminal (Ctrl+P) goes the same way as the panel: `ssh -F /dev/null` for a saved server,
    `ssh <name>` for a host of the file, the program's key check winning; through a proxy with the
    program itself as ssh's `ProxyCommand` ([ADR 0011](docs/adr/0011-terminal-goes-the-way-of-the-panel.md)).
  - `--version` and `--help` ([ADR 0015](docs/adr/0015-command-line-options.md)).
  - A lost connection noticed within 15 s also in an idle window, and at once after a network
    change or a wake from sleep ([ADR 0016](docs/adr/0016-idle-connections-noticed-in-15-s.md)).
  - From the decision records: Enter confirms no dialog that changes a production server (0017),
    favorite folders merged between running copies (0018), the system-wide known hosts read (0019),
    a move between local disks checks the copy by default (0020), one word for one thing in the
    messages and the formal address in Czech (0021).
  - Found by the bad-line test: after a dead line, the connection given up still delivered its
    last requests to the server when the line came back (a stray `.filepart`, a changed file).
    A given-up connection is now cut off at once
    ([ADR 0023](docs/adr/0023-given-up-connection-is-cut-off.md)).
- **0.9.3 Several ways to one server:**
  - A connection can have more than one address, for example one in the local network and one
    through a jump host. They are tried in the order you set, the local network first; when one
    does not work, the next is used. The server key is checked under one name on every way, and a
    different key stops the connection instead of trying the next way. After a drop-out the
    program starts again from the first one, and it shows which way you are connected
    ([ADR 0014](docs/adr/0014-several-ways-to-one-server.md)).
  - Late requests through a proxy: cutting off a given-up connection
    ([ADR 0023](docs/adr/0023-given-up-connection-is-cut-off.md)) does not reach past a SOCKS5 or
    HTTP proxy or a proxy command, which can still deliver its last requests later. First a test
    that shows the fault, then an analysis of the ways to protect against it (for example a
    `.filepart` of its own for each connection, or waiting until the old connection is surely
    gone), with what each costs and a recommendation.
  - The default proxy moves from its own dialog (Settings → Default proxy…) into the settings
    window ([ADR 0026](docs/adr/0026-default-proxy-in-the-settings-window.md)).
  - Done: the old server session is ended after a reconnection, else the file starts over in a
    part file of its own ([ADR 0024](docs/adr/0024-old-session-ended-on-the-server.md)); what a
    way is, its 3 s limit and the terminal's way
    ([ADR 0025](docs/adr/0025-what-a-way-is.md)).
  - Added: a server that does not answer (a name that cannot be looked up, a connection that times
    out or is blocked by a firewall) says so, and every connection attempt is logged with its
    address and the step where it ended. Switching ways was verified in network namespaces only;
    the test on real hardware is postponed. The proxies were verified on this computer only; the
    test against the separate test machine is postponed.
- **0.9.4 Free space and color schemes:**
  - Free space is the space available to you, the same number as `df` shows, in local and server
    panels; the tooltip also gives the space reserved for the system. It refreshes by itself (local
    panels every few seconds, servers every 30 s) and at once after the program's own operations,
    never in the thread of the window and apart from reading SMART. It is colored under a threshold,
    and a copy or move to another disk warns first when the files do not fit
    ([ADR 0027](docs/adr/0027-free-space.md)).
  - Color schemes on one palette: by the system, light, dark and FAR, the look of the classic
    dual-panel managers of DOS, a Christmas gift for MoDDO(CZ)
    ([ADR 0028](docs/adr/0028-color-schemes.md)).
  - Holiday look: from 20 December to 6 January the program's icon has a star of Bethlehem; the
    window has the program's own icon ([ADR 0029](docs/adr/0029-holiday-look-and-window-icon.md)).
  - The transfer speed is shown 2 s after a transfer starts; the remaining time still waits until
    it is reliable.
  - Reading SMART never asks for a password ([ADR 0030](docs/adr/0030-smart-never-asks-for-a-password.md)).
  - Verified on one computer only: the SMART change against a stand-in UDisks2 and logind, reading the
    free space without a spinning disk that sleeps, the star as a property of the window without a
    desktop. The tests on real hardware and on the separate test machine are postponed.
  - The published release was checked on the same computer: signature, checksums, the packages built
    again the same, and the AppImage of 0.9.3 updated to 0.9.4 by AppImageUpdate and started. The same
    update on the separate test machine is postponed.
- **0.9.5 Safer moves and a lost graphics device:**
  - Fix: the program could end by itself after switching between two graphical sessions (Ctrl+Alt+F7,
    Ctrl+Alt+F8), which lost the graphics device. The window comes back by itself, and transfers and
    connections go on ([ADR 0035](docs/adr/0035-lost-graphics-device.md)). The log says why the
    program ended, every time ([ADR 0036](docs/adr/0036-every-end-has-a-reason.md)).
  - Fix: unreadable text in drop-down lists of the FAR scheme; the contrast check covers what is
    really drawn in lists, menus and dialogs.
  - Fix: the check at the end of a move looked as if the program hung. The transfer queue names what
    it does (writing to the disk, verifying, deleting the original) with its own progress, and the
    remaining time counts with it. The source is read only once, and the copy is really read from the
    disk ([ADR 0037](docs/adr/0037-phases-of-a-move.md)).
  - A move notices a local original that changed meanwhile by its size, inode and the exact times of
    its last change, also within the same second; at any difference the original stays.
  - Copy and Move preselect Resume when an unfinished transfer of the same file is in the target.
  - The installation test on openSUSE Tumbleweed uses a daily snapshot from the archive of openSUSE,
    so that a file missing on its main server no longer stops a release.
  - The program was killed in every phase of a move, and lost its graphics device during one: no
    original was gone without its complete copy.
  - Not verified: a real power failure, a disk that stores wrong data, FAT, exFAT and network disks,
    and the graphics recovery on more than one real computer. The tests on the separate test machine
    are postponed.
- **0.9.6 Package repositories** (moved from 0.9.5):
  - Reconnection to a server that does not answer pauses after 30 minutes, or after 24 hours when a
    transfer or an edit waits for it, and says so
    ([ADR 0032](docs/adr/0032-reconnection-pauses.md)). A changed address of the saved server is used
    at once.
  - Size units stay as they are, GB of 1024³ bytes, and the help says so
    ([ADR 0034](docs/adr/0034-size-units.md)).
  - An apt repository for Debian, Ubuntu and Linux Mint, signed with the release key: added once,
    then the program comes with the updates of the system
    ([ADR 0033](docs/adr/0033-package-repositories.md)).
  - After it, a signed RPM repository for Fedora and openSUSE.
  - Last in this version: a check for a new version, only with your consent. It sends the version of
    the program and the name and version of the system, at most once a day, and nothing without
    the consent. A new version is shown quietly on the RolidSCP button and in the About dialog;
    the program never downloads or installs anything itself
    ([ADR 0031](docs/adr/0031-check-for-a-new-version.md)).
- **0.9.7 Masks and your own tools** (moved from 0.9.6):
  - One mask syntax for marking, search and ignored files, with one table of tests; it changes how
    some marking masks match ([ADR 0022](docs/adr/0022-one-mask-syntax.md)).
  - Ignored files by masks.
  - Your own viewer, file comparison tool and terminal (your own editor already works).
- **0.9.8 Control and looks** (moved from 0.9.7):
  - Custom columns: which columns, in which order.
  - Display density: icon size, row height, font.
  - Layout: show or hide parts of the window (hiding the toolbar and the bar above the panels already
    works).
  - Custom keyboard shortcuts.
  - Mouse and keyboard behavior.
  - After a start the program offers to finish or drop the transfers its last run did not finish
    ([ADR 0037](docs/adr/0037-phases-of-a-move.md)).
- **0.9.9 Command line and records** (moved from 0.9.8):
  - A command line under the panels: on the left the current folder, then a field for a command. In
    a local panel the command runs in the current folder, in a server panel over SSH in the current
    remote folder. The output appears in a window. On a production server the command needs a
    confirmation first. A history of commands, never with passwords in it.
  - An operation log you can browse.
  - Import of saved servers from WinSCP and FileZilla.
  - Keeping ACLs and extended attributes when copying between disks (a choice, off by default). SFTP
    cannot carry them, so to and from a server it stays as it is.

What turns out to be hard or risky moves to 1.0, with the reason written here.

Already available: ssh-agent and passphrase-protected keys, colors by file type, an external editor,
and "Open with" associations per file type.

## 1.0 alpha and later: large features

- A Windows version from the same code, with the system-specific parts in separate modules.
- FTP and FTPS (explicit and implicit TLS) as another protocol: listings, transfers, resuming,
  reconnecting after a drop-out and the same protections of your data as with SFTP. Passwords only
  in the password vault; plain FTP without encryption only when you allow it in the connection
  settings.
- File sharing in the local network, compatible with the LocalSend protocol.
- A transfer queue that survives a restart of the program.
- Comparing and synchronizing folders.
- Renaming many files at once.
- A customizable toolbar.
- A built-in editor.
- Sharper text: letter positions on whole pixels.
- Native drag and drop on Wayland, both ways. It waits for eframe on winit 0.31: winit has it there
  (merged in July 2026, so far only in 0.31 betas), and the port of egui and eframe to winit 0.31 is
  not done yet. Writing it ourselves on top of winit 0.30 (our own Wayland data device on winit's
  connection) would be 1 200 to 2 000 lines, thrown away once eframe moves on: too large for 0.9.

Then beta, release candidates and 1.0.

## Not planned

- Plugins in the style of Double Commander or Total Commander (archive, file system, viewer and
  content plugins).
- A Flatpak package. RolidSCP is offered as deb, rpm and AppImage.

## Suggesting a feature

Open an issue: [github.com/MrRolid/RolidSCP/issues/new](https://github.com/MrRolid/RolidSCP/issues/new).
Describe what you want to do and why. A real situation from your work helps more than a list of
features from another program. Bugs, and above all anything that could lose data, go before new
features.
