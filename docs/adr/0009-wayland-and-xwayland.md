# 0009. On Wayland, XWayland only by a setting; native drag and drop waits for eframe

- Status: Accepted (0.9.1)
- Sources: `crates/rolid-ui/src/app/x11_drag.rs` (`Backend`, `backend_for`, `choose`),
  `crates/rolid-config/src/lib.rs` (`x11_on_wayland`), commit 4e6c4ac; release notes 0.9.1;
  roadmap 0.9.1 and 1.0; issue #1

## Context

Issue #1: on Wayland, files cannot be dragged to or from other programs, in either direction.
The window library (winit 0.30, used by eframe) has no drag and drop on Wayland; the program's
own drag out is X11 (XDND through x11rb). winit's next version (0.31) has it, but eframe has not
moved to it, and when it will is not known. Under XWayland dragging works where the desktop
passes drags between X11 and Wayland programs (tested: mutter 48 both ways; KWin 6.3 only in;
weston not at all).

## Decision

- Native Wayland stays the default.
- **Settings → Drag and drop → On Wayland, use X11 (XWayland)**, off by default, read only at
  the start, shows the window through XWayland. The setting says what is lost.
- Programs started from RolidSCP (the editor, a terminal) get the environment unchanged and stay
  on Wayland.
- On native Wayland, the first drag out of the window shows a note in the bottom line with
  "What to do…"; Help → Drag and drop on Wayland explains it, with the window system in use now.
- The log names the window system at every start.
- Native drag and drop on Wayland is planned for 1.0, when eframe moves to winit 0.31. Our own
  Wayland drag and drop code (option B of the analysis, 1200 to 2000 lines) and a patched winit
  were not chosen.

## Why

- XWayland costs the user: text is less sharp at fractional scaling (125 %, 150 %), monitors with
  different scales share one, and **other X11 programs can read what is typed in the window,
  the master password too**. A Wayland window keeps programs apart. For a program holding
  passwords that cannot be the default; the user has to choose it knowing the cost.
- Own Wayland code would be large, need unsafe pointers into winit's connection, differ between
  compositors and be thrown away when eframe moves to winit 0.31.

## Consequences

- On Wayland, by default, no dragging to and from other programs; the note and the help say so.
- With the setting, dragging depends on the desktop's bridge (works in GNOME, only inwards in
  KDE Plasma).
- When eframe on winit 0.31 is out, this record is replaced.

## What breaks if it is simplified

- Turning XWayland on by default "because dragging works": every Wayland user's keyboard,
  the master password included, becomes readable by any X11 program, and text gets blurry at
  fractional scaling, without anyone choosing that.
- Applying the setting without a restart: winit picks the backend when the window is created;
  switching later is not possible.
- Passing the emptied `WAYLAND_DISPLAY` to child programs: the editor and the terminal lose
  Wayland too.
- Deciding "X11" from `DISPLAY` alone: in a Wayland session `DISPLAY` is set for XWayland, and the
  program would start its X11 drag code against a window that is not X11.

## Open questions

- None recorded.
