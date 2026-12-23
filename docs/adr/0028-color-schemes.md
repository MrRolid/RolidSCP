# 0028. Color schemes: by the system, light, dark and FAR, on one palette

- Status: Accepted, planned for 0.9.4
- Sources: the owner's answers to the 0.9.4 questions 6–9; `crates/rolid-ui/src/look.rs`,
  `crates/rolid-ui/src/app.rs` (`App::new` sets the light theme), `crates/rolid-ui/src/pane/views.rs`

## Context

Up to 0.9.3 the program always started in the light theme (`set_theme(Light)` since 0.8.13).
Parts of the code had dark variants, which no user could reach and nobody tested. About 75 colors
were written in place.

## Decision

- Settings → Appearance → **Color scheme**: **By the system**, **Light**, **Dark**, **FAR**.
- Existing settings without the choice keep **Light**; a new installation starts **By the system**.
- **By the system** reads `color-scheme` of `org.freedesktop.appearance` through the desktop portal
  over D-Bus (winit gives nothing on X11), outside the thread of the window, and follows its
  changes; unknown means light.
- Every color comes from one palette per scheme; nothing is written in place.
- **FAR** (clean room: only the look of the classic dual-panel managers of DOS, no code or graphics
  of others): panels `#000080`, names `#55FFFF`, other columns `#2AC8C8`, folders `#FFFFFF`,
  marked `#FFFF55`, executable `#55FF55`, archives `#FF55FF`, images and media `#FFB86C`, lines
  `#00AAAA`; cursor row `#00AAAA` with black names, on a marked item `#006D77` with the name
  `#FFFF55`; path row of the active panel `#00AAAA`/`#000000`; dialogs `#C0C0C0` with text `#000000`
  and hints `#303030`; fields and buttons `#00AAAA`/`#000000`; menus `#00AAAA`/`#000000`, the
  chosen item `#000000`/`#FFFFFF`; progress `#00AAAA` on `#000080`; danger `#AA0000`/`#FFFFFF`,
  warning `#AA5500`/`#FFFFFF`.
- In FAR the tab color does not tint the list (only the tab shows it), and own colors of file
  types are not used.
- Production server: in FAR a stripe `#FF5555` and a red path row `#AA0000`/`#FFFFFF`; in light the
  stripe of today, in dark `#FF5555` (the red of light was 2.0–2.2 : 1 on the dark lists; owner, after
  the first build of 0.9.4).
- Tabs (owner, after the first build): in dark the strip of tabs and the frame of a panel are the dark
  window with 10 % of the tab color, the active tab keeps its color, the others get 35 % of it on the
  dark window, and the active panel is outlined in its tab color. In FAR the tabs are navy `#000080`
  with cyan `#55FFFF` text (a cyan line around), the active one `#00AAAA` with black text, and the tab
  color is a 4 px stripe along the top with a line in the tab text color under it; an own tab color
  that is seen neither on the tab nor on that line (3 : 1) is brought towards white or black. The FAR
  tabs keep room for the stripe above the text at every text size (padding 6 px, the tabs 6 px higher
  than in the other schemes; at 14 pt the text came within 1 px of the stripe, at 20 pt under it). Tab text
  is at least 4.5 : 1 in every scheme (black or white where the soft black is not).
- Badges in the path row (free space, disk health; owner, after the first build): the fill at least
  3 : 1 against the row it lies on and the text 4.5 : 1, in every scheme; an outline is not enough.
  Each level has its colors and turned ones, the first whose fill is seen on the row is drawn. Low:
  amber `#FFCC33`/`#2B1A00`, turned `#2B1A00`/`#FFCC33` (light and dark; `#F59E0B` of 0.9.3 was 2.5 : 1
  on strong path rows); FAR `#FFAA00`/`#000000`, turned `#000000`/`#FFAA00`. Very low: `#C62828`/white,
  turned white/`#C62828` (light and dark); FAR white/`#AA0000`, turned `#800000`/white (the approved
  `#AA0000` fill is under 3 : 1 on the navy, the cyan and the red row).

- What opens over the window (0.9.5): drop-down lists, tooltips and dialogs have the surface of the
  dialogs and take their colors **inside**, menus have their own surface. In the list of the folders
  on the path the chosen row is the cursor row of FAR, cyan with black.
- Inactive texts and icons are at least 3 : 1 (WCAG asks for nothing): 62 % of the text color in
  light, 70 % in FAR; an inactive icon has the text color, not its action color.
- No tooltip of the window shows while a list over it is open; the items of the list keep theirs.

## Why

- One palette makes every scheme complete: a color written in place shows up wrong in the others.
- People who used the program keep what they had; new ones get what their desktop uses.
- Yellow on the classic cyan cursor has a contrast of 2.69 : 1, under the 4.5 : 1 of names on the
  cursor; the darker `#006D77` keeps yellow at 5.7 : 1.
- `#D21E1E` on dark blue is 3.0 : 1; a production server must not be missed.
- A pastel strip shone in the dark window (owner, live); a tab color on a FAR tab is a stripe, so the
  tabs belong to the scheme and the color still tells the tabs apart.

## Consequences

- A test checks the contrast of every pair of every scheme (text in dialogs at least 7 : 1, names
  on the cursor and marked names at least 4.5 : 1).
- Since 0.9.5 a test opens every list, menu and dialog in each scheme, goes over every item with the
  pointer and compares the text drawn with what is drawn under it (`app/popup_tests.rs`); a dialog or list that is not opened there makes it fail. The check
  of 0.9.4 opened no list, had no pointer and skipped inactive items, so it missed a tree of the path
  drawn in the colors of the navy panel on a grey surface (1.1 – 1.5 : 1).
- The terminal (Ctrl+P) is another program; its colors are not ours.

## What breaks if it is simplified

- **A color written in place:** one scheme gets text that cannot be read.
- **Tinting the FAR list by the tab color:** the scheme is no longer FAR and contrasts are lost.
- **The classic yellow on cyan:** marked names under the cursor cannot be read.

- **Taking a color before a popup opens and drawing with it inside:** it belongs to another surface.

## Open questions

- None.
