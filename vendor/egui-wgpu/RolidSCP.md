# egui-wgpu 0.37.0 with recovery after a lost graphics device

A copy of [egui-wgpu](https://crates.io/crates/egui-wgpu) 0.37.0 (MIT OR Apache-2.0, by Emil
Ernerfeldt and the egui contributors) with changes of RolidSCP. Why:
[ADR 0035](../../docs/adr/0035-lost-graphics-device.md).

What differs from upstream (every place is marked `RolidSCP`):

- `src/recover.rs` is new: why a device was lost, the pauses between attempts, the pixels of the
  textures.
- `src/winit.rs`: `ensure_surface` makes the instance, the device and the surfaces again; painting and
  resizing never panic; `release` gives up a lost device even when dropping it panics (debug builds
  can make it panic for the test, `ROLIDSCP_TEST_DROP_PANIC`).
- `src/renderer.rs`: `update_buffers` returns `None` instead of a panic.
- `src/lib.rs`: errors of the device are followed from its first moment; `on_graphics` in
  `WgpuConfiguration`.
- `Cargo.toml`: `pollster`.

## Updating egui

1. Unpack the new version of egui-wgpu from crates.io next to this folder.
2. Unpack 0.37.0 too; `diff -ru` between it and this folder is our change. Apply it to the new version.
3. Does upstream recover from a lost device by itself now? Then drop this folder and the
   `[patch.crates-io]` in the `Cargo.toml` of the workspace.
4. `cargo test -p egui-wgpu --features winit` and `cargo test -p rolidscp --test device_loss` decide, either way.
