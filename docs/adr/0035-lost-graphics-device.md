# 0035. A lost graphics device is made again while the program runs

- Status: Accepted (0.9.5)
- Sources: the owner's report (a panic of 0.9.4 after Ctrl+Alt+F7 and Ctrl+Alt+F8, NVIDIA, X11);
  `vendor/egui-wgpu` (`src/recover.rs`), `crates/rolid-ui/src/graphics.rs`,
  `crates/rolid-ui/tests/device_loss.rs`; egui-wgpu 0.37.0, 0.38.1 and the main branch
  (2026-12-23)

## Context

With two graphical sessions on one computer, RolidSCP in the session in the background sometimes ended
after a switch: "Failed to create staging buffer for index data" at `renderer.rs:1033` of egui-wgpu.
A test that makes the wgpu device invalid while the program runs ends with the same panic at the same
line. That the driver loses the device at the switch fits everything in the report, but it was not
seen directly: the test computer has no NVIDIA card.

egui-wgpu makes its device once and keeps it private. After a loss it does not make another one; it
panics while uploading the next frame, and the panic takes the transfers and connections along.
Version 0.38.1 and the main branch have the same code.

## Decision

- **Our copy of egui-wgpu** makes everything again: instance, adapter, device, renderer, surfaces of
  all windows and the textures. The state of the program lives above it and is not touched.
- The pixels of the textures are kept in memory, to be uploaded again.
- No drawing code can end the program: a panic there counts as a lost device, and errors of wgpu,
  which panic by default, too.
- **Attempts**: at once, then after 0.25, 0.5, 1, 2 and 5 s, then every 10 s. A software renderer in
  place of a real card is taken only after 10 attempts.
- **Giving up** after 120 s without a picture, counted only while the user is in this session (logind
  says so) and not while a new device works, also when it is lost again and again. Then the running operations are canceled as by Cancel (part files stay), at most 15 s are
  waited for them, edits that were not uploaded stay for the next start, the reason goes to the log
  and the program ends with code 1.
- The graphics interface, the card and the driver are in the log at the start and after every
  recovery.

## The other choices

| | Reliability | Work | Upkeep |
|---|---|---|---|
| **Restoring while the program runs, in our copy of egui-wgpu** (chosen) | high: windows and dialogs stay; tested with Vulkan and OpenGL | 5 steps: copy the crate; follow the loss; keep the pixels; make all again; give up in order | about 400 lines to carry over with every new egui, until upstream does it |
| Our change of egui-wgpu that only does not panic | low: no crash, but the window stays black and has to be started again | 2 steps: copy the crate; skip the frame | about 20 lines to carry over |
| Restoring without changing egui-wgpu | none: the device is private to eframe, which owns the state of the program and drops it with a panic; all of it would have to live elsewhere | 10 steps or more: move jobs, links, tabs and dialogs out; restart eframe; join them again | a structure of the program that serves only this |
| Drawing with OpenGL (egui_glow) | unknown: OpenGL can lose its context too, eframe does not recover from that, and there was no NVIDIA card to test it with | 3 steps: switch the renderer; check fonts and colors; test the cards | another renderer; the present one only as a second choice |

A newer egui-wgpu alone does not help, see above.

## Other places that would panic

In egui-wgpu 0.37.0 after a loss: the staging buffers of the vertices and of the indices
(`renderer.rs`), every error wgpu reports without a handler (it panics by default: creating textures,
buffers, bind groups, submitting), getting the next picture of a surface, configuring a surface at a
resize, and the "surface isn't supported by this adapter" of a new window. All of them run inside the
guard now. The `expect` calls about the order of calls stay; they cannot be reached by a loss, as the
renderer is made anew with its textures.

## Consequences

- An update of egui means carrying the change over (`vendor/egui-wgpu/RolidSCP.md`).
- Textures take their size once more in memory: a few MB for the texts, up to 200 MB while the
  viewer shows a very big picture.
- eframe keeps the first, lost device until the end; its memory on the card is freed.

## What breaks if it is simplified

- **Only replacing the panic with a return:** the window stays black and nothing brings it back.
- **Not keeping the pixels:** the window comes back without texts and icons.
- **Keeping the dead device when the driver panics while it is dropped** (seen with lavapipe when the
  device was lost in the middle of a frame): it was taken for the new one, and the window stayed black
  until the program gave up. Everything leaves the painter first and is dropped piece by piece.
- **Counting the time in the background too:** a night in the other session ends the transfers.
- **Ending as by closing the window:** closing deletes the temporary copies of edits; an edit that was
  not uploaded would be lost.

## Open questions

- The switch between two sessions on NVIDIA has to be tried by the owner. Answered (2026-12-23): done
  with a development package, the program went on. One computer and one driver.
