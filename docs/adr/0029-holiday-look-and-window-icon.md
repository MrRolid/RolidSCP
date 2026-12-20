# 0029. The window icon drawn by the program, and the holiday look

- Status: Accepted, planned for 0.9.4
- Sources: the owner's assignment and answer to the 0.9.4 question 10;
  `crates/rolid-ui/src/main.rs`; winit 0.30.13 (`set_window_icon` on Wayland does nothing);
  eframe 0.37 (no default icon on Linux)

## Context

Up to 0.9.3 the program set no window icon: on X11 the desktop took the icon of the `.desktop`
file found by the window class `rolidscp`, or none (an AppImage that is not installed).

## Decision

- The program draws its icon itself (the same picture as `packaging/rolidscp.svg`, with tiny-skia)
  and sets it as the window icon.
- **Holiday look** (Settings → Appearance, on by default): from 20 December to 6 January
  inclusive, by the local date, the icon has a golden star of Bethlehem with a tail above it, an
  own drawing. The date is checked once a minute.
- The star is on the window icon, on the RolidSCP pill at the bottom (a small icon instead of ⓘ)
  and in the About dialog, which shows the 64 px icon always.
- The drawing: in the season the picture is 78 % of its size in the bottom left corner, the star
  (eight rays, the four long ones up, down and to the sides, gold from a light middle with a brown
  line around it) stands at its top right and its tail, a narrowing band of light fading out, runs
  to the left above the picture. The window icon is 128 × 128 px; the settings window and the
  viewers are windows of their own and get the same icon.
- **View → Holiday look** and **Settings → Color scheme → Holiday look** (settings key
  `holiday_look_off`, written only when it is off). Switching applies at once.
- Tests never read the clock: the date is set. Builds for development also take
  `ROLIDSCP_DATE=YYYY-MM-DD` for screenshots and manual checks; a release always uses the clock.

## Why

- A window without an icon looks broken in the task bar and Alt+Tab of desktops that use the
  window icon.
- Drawn in code: no files to find at run time, and no other's graphics.

## Consequences

- The icon cannot change where the desktop takes it from the `.desktop` file or the installed
  icon: the application menu, launchers and docks, the AppImage file, Wayland (the compositor uses
  the `app_id`), and on GNOME and Cinnamon often also the task bar and Alt+Tab of an installed
  program.

## What breaks if it is simplified

- **Comparing dates in UTC:** the star comes or goes an hour or more early or late.
- **Checking the date only at the start:** a program running over midnight of 19/20 December or
  6/7 January keeps the wrong icon.

## Open questions

- None.
