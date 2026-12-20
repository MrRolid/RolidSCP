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
- Production server: in FAR a stripe `#FF5555` and a red path row `#AA0000`/`#FFFFFF`; in light and
  dark the stripe of today.

## Why

- One palette makes every scheme complete: a color written in place shows up wrong in the others.
- People who used the program keep what they had; new ones get what their desktop uses.
- Yellow on the classic cyan cursor has a contrast of 2.69 : 1, under the 4.5 : 1 of names on the
  cursor; the darker `#006D77` keeps yellow at 5.7 : 1.
- `#D21E1E` on dark blue is 3.0 : 1; a production server must not be missed.

## Consequences

- A test checks the contrast of every pair of every scheme (text in dialogs at least 7 : 1, names
  on the cursor and marked names at least 4.5 : 1).
- The terminal (Ctrl+P) is another program; its colors are not ours.

## What breaks if it is simplified

- **A color written in place:** one scheme gets text that cannot be read.
- **Tinting the FAR list by the tab color:** the scheme is no longer FAR and contrasts are lost.
- **The classic yellow on cyan:** marked names under the cursor cannot be read.

## Open questions

- None.
