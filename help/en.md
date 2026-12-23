# RolidSCP help

RolidSCP is a dual-panel file manager for local disks and SFTP servers. Each panel has tabs; a tab is
one place (a local folder or a folder on a server) with its own name and color. Every function is in
the menus, most also on the toolbar and the function-key bar at the bottom. The list of all keyboard
shortcuts is on the second page of this window.

**F10** opens the menu bar without the mouse: **←** **→** go between the menus, **↑** **↓** through the
items, **→** into a submenu, **Enter** picks an item, **Esc** closes the menu.

With a screen reader (Orca) the list says the item under the cursor (its name, "folder" or the size,
and whether it is selected), the buttons and dialogs their names.

## Panels and tabs

- **Tab** switches between the left and the right panel. The active panel has a stronger header.
- **Enter** or a double click opens a folder, an archive (as a read-only folder) or a file in its
  default application. Programs and scripts are never started without asking; files on a server are
  never run. **Backspace** goes one level up.
- **Ctrl+T** opens a menu for a new tab: the home folder, favorites, saved servers and recent places;
  type to filter it. **Ctrl+W** closes the tab, **Ctrl+Tab** switches tabs. A right click on a tab
  offers Duplicate, Rename, Color, Close and Close other tabs; a double click renames it. Hover over a
  tab to see its server, address and path. **Ctrl+K** finds a tab or a saved server by name.
- Context menus by keyboard: **Shift+F10** or the **Menu** key opens the menu of the item under the
  cursor (on `..` or in an empty folder the menu of the folder), **Ctrl+Shift+F10** or **Ctrl+Menu**
  the menu of the active tab. **↑ ↓** move, **→** opens a submenu (in Change color **↓** or **Tab**
  goes through the colors), **Enter** picks, **Esc** closes. Both are also in the menu bar: **File →
  Context menu of the item…** and **Settings → Tab menu…**.
- **Ctrl+D** adds the folder to the favorites or removes it. The favorites and the recent folders are
  under the ★ button of the bar (`*` when the bar is hidden); **File → Favorite folders…** renames and
  orders them.
- In the **Ctrl+T** menu (and the **+** button by the tabs) the favorites are always shown: **＋ Add the
  current folder** adds the folder of the active panel (also on a server), ✏ renames a favorite and 🗑
  removes it (click once more to confirm, **Esc** goes back).
- Start typing to filter the list; **Esc** clears the filter.
- **Ctrl+F1**, **Ctrl+F2** and **Ctrl+Shift+F1** switch between the brief list, the detailed list and
  thumbnails. **Alt+←** and **Alt+→** go back and forward in the folder history.
- Every dialog works the same: **Enter** presses the highlighted button, **Esc** or the ✕ cancels,
  **Tab** moves between the fields. Drag a dialog by its title bar; ⓘ shows more help.
- Tabs, colors and folders are saved all the time and restored at the next start.
- Above each panel there is a bar: a drop-down with the folders on the path from the root (**Alt+↓**;
  arrows, **Enter**, **Esc**), for a local panel also the disks of this computer with their size; then
  Back, Forward, Up one level, Root folder (**`Ctrl+\`**), Home folder (**Ctrl+H**), Refresh and the
  favorites (★). Inside an archive the drop-down starts with the folder the archive is in; in search
  results it is not available. **View → Bar above the panels** hides the bar; the `/ .. ~ *` buttons
  then return to the path row.
- Every part of the path is a button: a click opens that folder (also on a server and inside an
  archive; a click on the folder you are in refreshes it), the middle button opens it in a new tab
  next to the current one, and the part under the mouse is highlighted. A path too long for the row
  is shortened from the left with “…” (a click on it opens the drop-down of the path); the last part
  always stays whole. To type a path, double-click the empty part of the row, click the pencil at
  its end or press **Ctrl+G**.
- On its right the path row shows the free space of the disk (a thin bar and “Free: X of Y”), its
  file system (ext4, btrfs, nfs4, fuse.sshfs…) and, for disks of this computer, a badge with the
  disk health; in a narrow panel “Free:”, then the size of the disk and then the file system are
  left out. Inside an archive it shows the disk the archive is on. Click it for the details.
- The free space is the space available to you, the same number as `df` shows (“Avail”). Hover over
  it to see the size of the disk, the used percentage as `df` counts it and, when there is some, the
  space reserved for the system, which only the administrator can use. Under 10 % of the disk or 25
  GB (whichever is smaller) the text is an amber badge, under 5 % or 10 GB, and always at 0, a red
  one. Where that color would not stand out from the path row, the badge is turned: dark with amber
  text, or white with red text. The number keeps up by itself: on the disks of this computer every 3 s (every 10 s when the
  window does not have the focus), on servers and network disks every 30 s, and at once when a
  transfer or another operation of the program ends.
- A right click on the empty space of the list (or on `..`) offers **New file…**, **New folder**,
  **Refresh**, **Add folder to favorites**, **Open terminal here** and **Disk properties…** (free
  space, file system and disk health).
- In the detailed list thin lines separate the columns. Drag a line between the column titles to change
  the width of the column on its right; a double click fits the column to its content. Name takes the
  rest of the panel, so it grows with a wider window; in a narrow panel Permissions and then Modified
  are hidden. The widths are kept for the left and the right panel separately (also after a restart);
  **View → Reset column widths** brings back the defaults. A name or an extension that does not fit ends
  with “…”; hover over it to see it whole.
- The listings keep up by themselves. A folder on this computer shows changes made by other programs
  within a moment. A folder on a server (or on a network disk) is refreshed when you come back to it –
  another tab, the other panel or back to the window – if the listing is older than 5 seconds, and while
  the window is active also every 30 seconds (**View → Automatic refresh**: off, 10 s, 30 s, 1 min or
  5 min; a folder with more than 20 000 items at most every 5 minutes). The cursor, the marks, the
  scroll position, the sort and the computed folder sizes stay. Nothing is refreshed while you rename in
  the list, drag or a dialog is open, and a lost connection is not tried. After your own operations all
  the tabs showing the folder are refreshed; **Ctrl+R** refreshes at once.

## Selecting files

- **Insert**, **Space** or **Ctrl+click** marks an item; **Ctrl+A** marks all or nothing.
- **Shift+click** marks the items from the last clicked or marked one to the clicked one. **Shift**
  with **↑ ↓ PgUp PgDn Home End** marks from there to the cursor as it moves; going back unmarks only
  what this range marked. **Tools → Select to the top / Select to the bottom** does the same as
  **Shift+Home** and **Shift+End**. A click without a key moves the cursor and keeps the marks.
  The start of the range is found again by its name after a refresh, a sort or the quick filter;
  `..` is never marked. Dragging still copies, and **Shift** held when the files are dropped moves
  them (Shift+click alone never moves anything).
- **Num+** marks a group by a mask such as `*.jpg;*.png`, **Alt+−** unmarks one, **Alt+I**
  inverts the selection.
- The mask dialogs of **Num+** and **Alt+−** remember the last mask and whether **Include folders**
  is on, each for itself and also after a restart. On a server marked as production
  **Include folders** is always off when the dialog opens, and the choice made there is not
  remembered.
- The line under the list shows how many items are marked and their size.
- **Alt+Space** (or **Shift+Space**) counts the size of the folder under the cursor or of the marked
  folders, **Alt+Shift+Enter** of all folders in the panel.

## Copying, moving, renaming

- **F5** copies the marked items (or the item under the cursor) to the folder of the other panel,
  **F6** moves them. Both work between disks and servers, also between two servers.
- The target folder of copying and moving can be edited, picked from the recent targets or chosen with
  **Browse…** (on the disk or on the server).
- Drag files with the mouse to the other panel, onto a folder, onto `..` or onto a tab (hold them over a
  tab to switch to it). Dragging copies, with **Shift** it moves, **Esc** cancels the drag. The copy or
  move dialog always asks first.
- When a file already exists in the target, choose: skip, overwrite only older files, overwrite, or
  resume an interrupted transfer. The default choice can be set in the Settings menu.
- Files are written under a temporary name and renamed when they are complete, so a broken
  transfer never leaves a half-written file under the real name.
- Resuming continues only a part file (`.filepart`) of the same source file: its path, size and
  modification time are kept next to it. A part file of another or an unknown source is left alone
  and reported; choose **Overwrite** to start over.
- When the target holds the part file of a file you copy or move, the dialog says so and **Resume** is
  preselected, where otherwise **Overwrite** would be or where the file itself is not in the target
  yet. Your own choice is never changed.
- A file on a local disk counts as changed also when its size and modification time are the same: the
  program looks at its number on the disk (inode) and at the time of its last change too, both times
  in nanoseconds. Then it is not resumed, and a move does not delete it. Servers tell only the size
  and whole seconds.
- **Why a file is sometimes sent again from the start:** after a drop-out an interrupted file
  continues from its part file. Before that, the new connection ends the old connection's session on
  the server, so nothing the old connection sent can arrive there late. When that is not possible (a
  server without a shell, for example an SFTP-only account) and the connection goes through a proxy
  or a proxy command, continuing is not safe: the proxy can still deliver the old connection's last
  requests. The file is then sent again from the start under a part file name of its own
  (`name.r….filepart`); the queue and the log say so. Part files left behind this way are deleted at
  the end of the transfer and at the next connection, but only those the program recorded and that
  still look as recorded. A late request can still leave an empty part file after that; it is never
  continued. On such servers deleting, renaming and creating folders right after a drop-out through a
  proxy are not protected against late requests either.
- When the target disk fills up or the disk quota is used up, the transfer stops and says so; an
  older file of the same name stays as it was and the written part is kept. Free some space and press
  **Try again** in the transfer queue: the transfer continues where it stopped. A server often
  reports only "Failure"; the program then looks at the free space on the server to tell.
- Before a copy, or a move to another disk or server, the program counts the size of the files (at
  most 3 s) and looks at the space available on the target. When they do not fit, it says how much
  is needed and how much is available, and asks: **Cancel** is preselected and Enter cancels; **Copy
  anyway** (**Move anyway**) starts the transfer, for example when it overwrites files and so needs
  less. A move on the same disk is only a rename and is not checked.
- Moving between disks or servers deletes a source file only when it did not change during the
  transfer (size and modification time) and the copy has the same size. With **Verify by checksum
  before deleting the source** (on by default, also between local disks) the copy is
  written to the disk, read back from there and compared first; a difference is reported and the
  source stays. The transfer queue names these steps (**Writing the copy to the disk**, **Verifying
  before the original is deleted**, **Deleting the original**), and the remaining time counts with
  them. Meanwhile the file is in both places. **Cancel** before the deleting starts keeps every
  original; the finished copies stay in the target too. To finish such a move, move the same items
  again with **Resume an interrupted transfer**: nothing is copied again, the copies are only
  verified.
- **F2** or **Shift+F6** renames right in the list: the name without the extension is selected,
  **Enter** confirms, **Esc** cancels.
- **F7** creates a folder. **F8** moves files on this computer's disks to the trash of the desktop
  (with a confirmation): file managers show it and can put the files back; a file on another disk goes
  to that disk's own trash, and where there is none (a read-only disk) nothing is deleted and the
  program says so. **Shift+F8** deletes permanently; files on a server are always deleted permanently
  (the question says ON THE SERVER). The trash can be turned off in **Settings → Copying and moving**. Deleting
  runs in the transfer queue with the number of deleted items; **Cancel** stops it (what is deleted by
  then stays deleted).
- Pipes (FIFO), sockets, devices and symbolic links that lead nowhere (a missing target or a loop) are
  not copied: they are skipped and listed in the report at the end, the rest of the copy goes on.
- Unusual names are copied exactly: line breaks, a backslash, names of 255 bytes, and on this
  computer's disks also names that are not valid UTF-8. The list shows them on one line: control
  characters as `\n` or `\t`, each invalid byte as `\xFF`. A name that is not valid UTF-8 cannot be
  sent to a server (SFTP takes names as text); it is reported.
- The transfer queue runs up to three transfers at a time. The speed limit is in the copy dialog.
  The speed of a transfer shows 2 s after the first bytes move; the remaining time comes once the
  speed is steady (after 10 to 30 s).
- **What a copy keeps** besides the content: the permissions (read, write, execute; setuid, setgid
  and sticky are left out) and the modification time. It does not keep the owner and group (the copy
  belongs to the user who writes it), ACLs, extended attributes (also SELinux labels and file
  capabilities) or hard links (each link becomes a file of its own). SFTP cannot carry ACLs or extended
  attributes at all. An overwritten file is replaced by a new one, so its own ACLs and attributes are
  gone too; the new file gets what the folder gives new files (for example a default ACL).
- **Times** are shown in this computer's time zone, the times of files on a server too, whatever the
  server's own time zone. **Overwrite only older** compares the times to the second, independently of
  time zones. A copy keeps the time of its source, so a wrong clock on the server does not matter for
  copied files; it matters for files changed on the server, which get the server's time: with the
  server's clock an hour ahead, a file changed there looks an hour newer.
- **Dragging out to other applications** (X11): drag files or folders out of the window, for example
  onto a file manager or an editor. Local files are copied, with **Shift** moved. Files from a server or
  an archive are only copied: an application that supports saving directly (XDS) gets them downloaded
  into its folder through the transfer queue; otherwise they are downloaded into a private temporary
  folder first (over 1 GiB you are asked), which is deleted when no longer used and at exit. Some
  applications wait only about 30 seconds for the files, so large downloads may not get through that
  way. Back over the window the drag continues inside; **Esc** cancels it. On Wayland see **Drag and drop on Wayland** below.

## Drag and drop on Wayland <!-- wayland -->

- On Wayland, files cannot be dragged to or from other programs yet (a file manager, a mail program,
  a chat), in either direction. The window library the program is built on has no drag and drop on
  Wayland; its next version has it, and the program will use it when it is ready. Dragging between
  the panels and tabs works.
- **The remedy:** show the window through XWayland, as an X11 window. Dragging then works wherever the
  desktop passes drags on between X11 and Wayland programs. GNOME does it both ways (tested); in a
  test with KDE Plasma (KWin 6.3) files could be dragged into the program, but not out of it, the same
  as from other X11 programs.
- Turn on **Settings → Drag and drop → On Wayland, use X11 (XWayland)** and start the program again.
  It is off by default. Or start it once like this from a terminal: `WAYLAND_DISPLAY= rolidscp` (deb
  and rpm), or `WAYLAND_DISPLAY= ./RolidSCP-0.9.1-x86_64.AppImage` with the name of your AppImage.
- **What you lose:** text is less sharp with fractional scaling (for example 125 % or 150 %): XWayland
  draws the window at scale 1 and the desktop stretches it; at 100 % and 200 % it stays sharp. With
  monitors at different scales the window has one scale for all. **Other X11 programs can read what
  you type in the window, the master password too**; a Wayland window keeps programs apart. The
  clipboard and input methods go through XWayland.
- The first time files are dragged out of the window on Wayland, the line at the bottom of the window
  says that it does not work; **What to do…** opens this part of the help. **Help → Drag and drop on
  Wayland…** shows it too, with what the window runs on now.

## Servers

- **Ctrl+O** opens the server manager. Enter the server as `host` or `user@host:port`, save it with a
  name and a tab color (**Save server**), and connect with **Enter**.
- **Duplicate…** under the list of saved servers makes a copy with all its settings under a new name
  ("Web (copy)"). When the server has a saved password, you choose whether it is copied too (that
  needs the master password); by default it is not. Unsaved changes in the form are not copied.
- Mark a server as a **production server**: its tabs get a red header, and dangerous actions ask
  once more (deleting cannot be confirmed with Enter).
- On a production server copying, uploading, moving and creating a folder cannot be confirmed with
  Enter either, and copying never starts with Overwrite (Skip existing is preselected instead).
- **Connect through** another saved server (a jump host, ProxyJump in OpenSSH): the program first
  connects to that server, with its own key or saved password, and from there to this one. The
  address of this server is then the one the jump host sees, for example an address in its local
  network. The keys of both servers are checked, and a question about an unknown key says which of
  them it is. A jump host can have its own jump host (at most four in a row). After a drop-out the
  connection is made again the same way, and the terminal (**Ctrl+P**) goes the same way too. A
  saved server that others go through cannot be deleted until they get another way.
- **Hosts from `~/.ssh/config`** (Settings → Hosts from ~/.ssh/config…, or the group under the
  saved servers in the server manager): the `Host` entries of your `~/.ssh/config` without wildcards,
  read only. The file is read again when the manager opens and on every connection, and it is never
  changed. Taken are `HostName`, `Port`, `User`, `IdentityFile`, `IdentitiesOnly`, `ProxyJump`,
  `ProxyCommand` (see below), `HostKeyAlias`, `ConnectTimeout`, `UserKnownHostsFile` and `GlobalKnownHostsFile` (only read), with
  `Host`, `Match` (`host`, `originalhost`, `user`, `localuser`, `all`) and `Include`, as in OpenSSH.
  A `Match exec` block is skipped (it would run a command), and settings that would weaken the check
  of server keys (`StrictHostKeyChecking no`, `UserKnownHostsFile /dev/null`, old algorithms added
  with `+`) are ignored: the host shows ⚠ and what was left out. Other keywords only go to the log.
  **Save as server** makes an ordinary saved server of the host (and of its jump hosts); the file no
  longer changes it. Saved servers never take anything from the file.
- **Proxy command** (ProxyCommand in OpenSSH): a saved server can be reached through a command
  instead of a direct connection, for example `nc -X connect -x proxy:3128 %h %p`. It runs with
  `sh -c` on this computer (`%h`, `%p`, `%r` are the address, port and user, `%%` a percent sign),
  its error output goes to the log and explains a failed connection, and it is ended when the
  connection ends. A command you type in the server manager runs without a question. A
  `ProxyCommand` from `~/.ssh/config` is shown with everything filled in and runs only after you
  confirm it; exactly that text is remembered, and when the file changes it, you are asked again (a
  reconnection never runs a changed command by itself). A proxy command and **Connect through**
  exclude each other, as in OpenSSH.
- **Several ways to one server** (Settings → Ways to this server…, or **Other ways** in the
  server manager): a saved server can be reached by more than one way, for example by its address in
  the local network and from outside through a jump host or a proxy. Each way has its own address and
  port and at most one of a jump host, a proxy and a proxy command; the user, key and password are
  the server's. The ways are tried in order, the address above first; every way but the last gets 3
  seconds, and only a way that cannot be connected moves to the next one. The server key is checked
  under the name of the first way on every way: a different key on any way refuses the connection,
  and no other way is tried. The way in use is shown in the bar above the panel and in the tab's
  tooltip; after a drop-out the connection starts again from the first way. Hosts of
  `~/.ssh/config` have the one way the file gives.
- The terminal (Ctrl+P) of a server with several ways goes the way the panel's connection goes;
  without a connection it takes the first way that answers a short check (3 seconds for each but the
  last), and ssh checks the key under the name of the first way as well.
- **Proxy** (SOCKS5 or HTTP CONNECT): in the server manager a saved server can go through a proxy:
  “the default of Settings”, “no proxy”, or its own (address, port, optional user and password). The
  default proxy is set in Settings → **Default proxy…** (the section Default proxy of the settings window, saved with its Save, the password only in the saved passwords); quick connections use it too. The proxy
  resolves the server's name, so names only its network knows work too. Only the first connection
  that leaves this computer goes through it: the server itself, or the first jump host. The
  environment variables `ALL_PROXY` and `https_proxy` are not used. The proxy password is kept only
  in the saved passwords (behind the master password); an HTTP proxy gets it unencrypted, so a
  password for an HTTP proxy is saved only after you confirm a warning. The terminal (Ctrl+P) goes
  the same way: ssh gets this program as its `ProxyCommand`, and the saved proxy password is passed
  to it the way an ssh password is, never on a command line. A proxy cannot be combined with a proxy
  command; hosts of `~/.ssh/config` take their way from the file.
- The server's key is checked against two lists: the program's own list of known servers
  (`~/.config/rolidscp/known_hosts`) and `~/.ssh/known_hosts`, which the program only reads and never
  changes. A new key is added to the program's own list only after you confirm its fingerprint; a
  changed key is refused, and so is a key marked `@revoked`. When the two lists disagree about a
  server (one has the key the server sent, the other a different one), the program does not connect
  and names both lines: ask the server's administrator which key is right and delete the wrong line.
  The system-wide list `/etc/ssh/ssh_known_hosts`, which the administrator keeps, is read as a third
  list (also by the terminal) and never changed; if it cannot be read, it is skipped.
- Login tries ssh-agent, your keys, then the password. Saved passwords are kept encrypted, protected
  by a master password.
- Saved passwords lock again a set time after their last use (Settings → Master password (saved
  passwords) → Lock automatically, 60 seconds by default); the status bar shows the time left. Locking
  also forgets the passwords kept for reconnecting.
- When the connection drops, RolidSCP connects again by itself and interrupted transfers continue. A
  transfer goes on as long as it gets further between the drop-outs; after five drop-outs in a row
  without progress it stops, and you can start it again from the queue.
- Right after connecting, the program learns which process of the server serves the connection
  (one short command, only where the server has a shell). After a drop-out the new connection ends
  that process and its children on the server before anything is written again, so requests of the
  old connection still on their way are refused by the server. Only that process is ended, checked by
  its number and start time; when the program is not sure, it ends nothing. The log says what was
  ended or why not.
- When nothing comes from the server for 15 seconds while the program waits for it, the connection
  is taken as dead and made again at once (a short check after 5 seconds tells a slow server from a
  dead line). In the first three minutes after a drop-out it is tried every few seconds, then every
  10 seconds, after ten minutes every 30 seconds. An upload continues from the last part the server
  confirmed.
- A connection nothing waits for (an idle window) is checked too: when the server does not answer
  for 15 seconds, it is taken as lost and made again. After a change of the network (another Wi-Fi,
  a cable plugged in or out, a VPN) and when the computer wakes from sleep, every server is asked at
  once, and a connection that does not answer within 5 seconds is made again.
- The same holds when the network cable is pulled out for minutes or the server goes to sleep: the
  program keeps trying, and the transfer continues as soon as the server can be reached again.
- On a server without a shell or without some tools (`du`, `find`, `df`, `sha256sum`, for example
  BusyBox or an SFTP-only account), everything is done over SFTP alone: folder sizes and searching
  by walking the folders, checksums by reading the files.
- A faulty or hostile server cannot make the program write outside the target folder: names with
  `/`, `..` or nothing in them are refused, control characters in names are shown as `\xNN`. A
  folder listing of more than 5 million entries is stopped, and a file the server sends far past its
  size is not taken.
- **Ctrl+P** opens the system terminal (`$TERMINAL` or `x-terminal-emulator`) in the panel's folder.
  On a server it runs `ssh` into the folder, with the same host key check as RolidSCP (an unknown or
  changed key ends the connection). A saved password is passed by a one-time helper (`SSH_ASKPASS`)
  that answers only the password question of that server, once; with locked passwords you are
  asked for the master password first, otherwise ssh asks itself. Production servers ask before
  the terminal opens. The password never goes into a command line, a file or the log.
- The terminal goes the same way as the panel. For a saved server `ssh` does not read
  `~/.ssh/config` (`-F /dev/null`) and gets every setting from the program: address, port, user, key,
  jump hosts. For a host from `~/.ssh/config` it runs `ssh` with that host's name and the file, but
  the key check of the program comes first on the command line and wins, also for the jump hosts.
- After connecting, the program asks the server for its time (`date -u +%s`, only where the server
  has a shell, at most 5 seconds). When the server's clock is off by more than a minute, the line at
  the bottom says so once, the tab's tooltip shows it, and the copy and move dialogs warn under
  "Overwrite only older": files changed on that server have times that are off by as much. The
  warning can be turned off in **Settings → Server connections**.
- **Ctrl+L** switches the active panel back to the local disk.

## Viewing files (F3)

- **F3** opens the file in the viewer, a window of its own (several can be open at once). It is also
  in the context menu, the File menu and the key bar. The viewer never runs anything and loads nothing
  from outside: HTML, XML and SVG are shown as text.
- Files of any size open at once: only the part on the screen is read. A file on a server is not
  downloaded whole; a file in an archive is unpacked to a temporary file first. Line numbers with
  **~** are estimates until the lines are counted.
- **1**, **2** and **3** switch between text, hexadecimal and image; binary files are shown as hex by
  themselves.
- **W** wraps lines, **N** shows line numbers, **Ctrl+G** goes to a line, a percentage or an offset,
  **Ctrl+Home** and **Ctrl+End** go to the beginning and the end. The Encoding and Highlighting menus
  change the encoding and the language of the syntax highlighting (off for files over 20 MB, see
  **Settings → Settings… → Viewer (F3)**).
- **F** follows the end of a growing file, also on a server; scrolling up pauses it. When the file
  changes, a bar offers to reload it. A lost connection is shown in a bar and the view continues by
  itself when it is back.
- **Ctrl+F** or **F7** finds text (match case, whole words, regular expression); **F3** and
  **Shift+F3** go to the next and the previous hit. The whole file is searched in the background; on
  a server `grep` searches there when it can, otherwise the file is read over SFTP, and the search bar
  says which.
- Select with the mouse or with Shift and the arrows; **Ctrl+C** copies the selection (at most 32 MB).
- Images (JPEG, PNG, GIF also animated, WebP, BMP): **F** fits the picture to the window, **0** shows
  it at 100 %, the wheel zooms, dragging moves it, **R** and **L** rotate the view, the arrows and
  **PgUp**/**PgDn** show the previous and the next image of the folder. An image on a server is
  downloaded only up to 50 MB (adjustable).
- **F4** edits the file as in the panel; **Esc** or **Q** closes the viewer.

## Editing and opening files

- **F4** opens the file in an external editor. A file from a server is uploaded back after every
  save; if it changed on the server in the meantime, you are asked what to do.
- The local copy is kept in a private folder on disk (`~/.local/state/rolidscp/edit`, for you only)
  and deleted when editing ends. An upload that fails for another reason than a lost connection is
  tried again twice, then reported. The time of the last upload is shown with seconds.
- A server without atomic rename gets a changed file in steps (the original is moved aside first).
  If the connection or the program breaks in between, the step is finished or undone at the next
  connection to that server, and you are told which files it concerned.
- **Shift+F4** (also **File → New file…** and the context menu) creates a new file and opens it in the
  external editor. The name under the cursor is offered. On this computer the empty file is created at
  once; on a server it is created by the first save, so closing the editor without saving creates
  nothing. An existing name opens that file for editing.
- **Shift+Enter** or the context menu (right click) offers **Open with…**, permissions
  (**Ctrl+Shift+A**) and copying the name, path or `sftp://` address to the clipboard.
- After a save in the editor (**F4**, **Shift+F4**) the size and the date of a file on this computer are
  updated in the panel.

## Archives

- **Alt+F5** packs the marked items into zip, 7z, tar, tar.gz or tar.zst, optionally with a password
  (zip and 7z).
- **Alt+F9** extracts an archive into the other panel, with protection against dangerous paths and
  archive bombs. **Alt+Shift+F9** tests an archive.
- Packing or extracting stopped by a crash or a kill leaves its unfinished `.filepart` file only
  until the next start of the program, which deletes it.
- **Enter** on an archive opens it as a read-only folder; **F5** copies files out of it.
- Times in a zip are kept to the second and in UTC (as Info-ZIP does), so they are right in another time
  zone too. A zip from a program that writes only the old DOS time (no time zone, even seconds only) is
  read in this computer's time zone.

## Search and checksums

- **Ctrl+F7** (or **Ctrl+F**) searches by name (mask, text or regular expression) and by content.
  On a server the search runs there with `find` and `grep` when possible.
- Checksums (MD5, SHA-1, SHA-256, SHA-512, BLAKE3, CRC32) are in the File menu and the context
  menu; they can be saved in the format of `sha256sum -c`.

## Disk health (SMART)

- The badge in the path row shows the state of the disk: **OK**, **warning** (orange) or **critical**
  (red). Click it for a plain-language explanation and advice.
- The details show the model and serial number, the type (HDD, SSD, NVMe), wear and the estimated
  remaining life, temperature, power-on time, power cycles, unexpected shutdowns, bad and unstable
  sectors, transfer (CRC) errors (usually a cable or a connector) and the data written. All the
  attributes are in the Advanced section.
- The data come from UDisks2 (no administrator rights needed), or from `smartctl` when it runs
  without them. They are read in the background, at most once a day per disk (kept in
  `~/.cache/rolidscp/smart.json`); **Reload** reads the disk again now.
- Reading the health never asks for a password: every request to UDisks2 says not to ask, and without
  the right the reading is simply not shown. While another session is on the screen (for example after
  Ctrl+Alt+F8), nothing is read; the badge keeps its last reading and the disk is read again after you
  come back.
- Warning: SSD wear from 60 %, any bad, unstable or unreadable sectors, a hard disk from 45 °C or an
  SSD from 60 °C. Critical: wear from 95 %, more than 50 bad sectors or a growing number of them, a
  hard disk from 55 °C or an SSD from 75 °C, an NVMe critical warning or low spare space, a failed
  self-test. The temperature is checked every 5 minutes.
- Network file systems, virtual disks and USB adapters without SMART have a grey badge; its tooltip and
  the details say why.
- The badge is a small heart-rate icon: grey when the state is not known, green when the disk is fine,
  orange or red with the most serious reason next to it (for example “Wear 87 %”, “Bad sectors” or
  “61 °C”). Hover over it to see all the reasons. The free-space bar turns orange and red at the
  thresholds of the free space in the path row.

## Settings

- **Settings → Settings…** (**Ctrl+,**) opens the settings in a window of their own. On the left is a
  tree of sections: Appearance (language and dates, font, panels, color scheme, colors by file type, thumbnails),
  Files (copying and moving, archives, drag and drop), Tools (viewer, external editor) and Servers and security
  (server connections, saved passwords).
- Type into the field at the top (**Ctrl+F**) to find a setting in all the sections at once, in
  English or in the language of the window, with or without accents; **Esc** clears the field.
- **Save** saves and closes the window, **Apply** saves and keeps it open, **Cancel** or closing the
  window throws the changes away. Saving changes only what you changed in the window: what was
  changed meanwhile in the menus or in another window of the program stays. The menus keep their
  quick items (speed limit, conflict choices, automatic refresh, external editor); they are the
  same settings.
- The language follows the system by default (`LC_ALL`, `LC_MESSAGES`, `LANG`). It can be chosen in
  Settings and changes at once. Your own translation `~/.config/rolidscp/lang/<language>.po` is used
  instead of the built-in one.

## Color schemes <!-- schemes -->

- **View → Color scheme** or **Settings → Color scheme** chooses how the window looks: **By the system**,
  **Light**, **Dark** or **FAR**. The choice applies at once and is remembered.
- **By the system** follows the preference of the desktop (light or dark, through the desktop portal)
  and changes with it while the program runs. Without a preference or without the portal the scheme is
  light. A new installation starts with By the system; settings from before 0.9.4 stay Light.
- **FAR** has navy panels (#000080) with cyan names, yellow marked files and a cyan cursor (a marked
  file under the cursor gets a dark teal cursor with a yellow name), grey dialogs, cyan menus and a black
  bar at the bottom. Folders are white, programs green, archives magenta, pictures and media orange.
  The tabs are navy with cyan text, the active one cyan with black text, and the color of a tab shows
  only as a thin stripe along its top; your own colors by file type are not used.
- In **Dark** the strip of tabs above a panel is dark with a hint of the tab color; the active tab keeps
  its color, the others are darker, and the active panel is outlined in its tab color.
- A production server keeps its red stripe in every scheme; in FAR its path row is red too.
- The colors of every scheme are checked for contrast: text and hints of dialogs at least 7 : 1, names
  and colored text 4.5 : 1, icons and lines 3 : 1, badges 3 : 1 against the row they lie on. The red
  stripe of a production server is lighter in Dark (#FF5555) so that it stands out on the dark list.

## Holiday look <!-- holiday -->

- From 20 December to 6 January (by the date of this computer) the icon of the program has a golden
  star of Bethlehem with a tail: on the window (title bar, task bar, Alt+Tab), on the RolidSCP button at
  the bottom instead of ⓘ, and in About, which always shows the icon. The date is checked once a minute,
  so the star comes and goes at midnight without a restart.
- **View → Holiday look** or **Settings → Color scheme → Holiday look** turns it off and on; it is on by
  default.
- Where the desktop takes the icon of the installed program instead of the icon of the window, it does
  not change: on Wayland, in the application menu, on launchers and docks, on the AppImage file, and on
  Cinnamon and GNOME often also in the task bar and Alt+Tab.

## Files and log

- Configuration: `~/.config/rolidscp/` (readable only by you).
- **The program started twice:** the two windows work together. Servers, settings and saved
  passwords that one window saves appear in the other within a few seconds, and when both change
  them nothing is lost (where both changed the same thing, the later change counts). Each window
  saves its own tabs; the window closed last decides which tabs open next time. Favorite folders
  added or removed in one window stay so when the other window saves.
- **A damaged settings file** (edited by hand, cut off) does not cost everything in it: what can be
  read is used, the rest is named in the error line, and the file as it was is kept next to it as
  `<name>.damaged`. Going back to an older version and returning keeps the settings (tested back to
  0.8.13); from 0.8.20 on, values that the older version does not know stay in the files.
- Log: `~/.local/state/rolidscp/rolidscp.log` (Help → Open log (login diagnostics)). It never contains
  passwords. Its last line says why the program ended; when it could not be written (a power failure, a
  killed program), the next start says so.
- **The server does not answer, check the network or a firewall**: the name of the server could not
  be looked up, or the server's computer did not answer the connection at all (nothing came back, not
  even a refusal). Usually the network is down, the address is wrong, or a firewall drops the
  connection, also one on this computer (such as OpenSnitch). Every connection you start goes to the
  log with the address it went to and the step it ended in (name lookup, TCP connection, proxy, key
  exchange, login).
- The AppImage can be updated with AppImageUpdate (or `appimageupdatetool
  RolidSCP-<version>-x86_64.AppImage`): it finds the newest release on GitHub and downloads only the
  parts that changed. The new AppImage is saved next to the old one under the name of the release;
  the old one stays.

## Command line

- `rolidscp --version` (or `-V`) prints the version, and the commit it was built from, and ends.
- `rolidscp --help` (or `-h`) prints the options and ends.
- Neither opens a window or creates any file (no log, no settings). Any other option or argument
  prints an error and ends with exit code 2 instead of starting the program.
