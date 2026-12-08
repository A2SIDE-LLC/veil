# Camera

Changes only the rendering camera. Aim, view direction, and the position sent to the server (C05 etc.) remain vanilla, so rotating the camera does not change your aim.

## Zoom and Freelook (v2)

| Function | Meaning |
|---|---|
| `ctl::set_zoom(mul)` | FOV multiplier. Only accepts 0.1..1.0 (zoom in only; it cannot widen the view). Persists every frame, so pass `1.0` to turn it off |
| `ctl::freelook(on)` | Rotates only the camera independently. The view direction sent to the server stays unchanged |

For the full shape using zoom and freelook keys, see the `zoom_sprint` excerpt in [keys.md](keys.md). Enable it only while the key is held, and restore `1.0` on release. You must also restore when disabling the mod, or the screen stays zoomed.

## Offset and Shake (v3)

`cam::camera_set(mode, [x, y, z], shake)` adds a **correction on top of the vanilla third-person view**. Offset is in pixels, `shake` is 0..1.

- The current host only accepts `mode::VANILLA`(0) (check `camera_set` in `src/mods/host.rs`). `FOLLOW` and `SEAT` return -1.
- **You must call it every frame to keep it applied.** Frames without a call use the vanilla camera. That's why it is called from `world(partial)` (`sub::WORLD`), not `hud`. The host clears the camera just before `mc_world`.
- The offset is applied to the render matrix. For `shake`, the host only stores the value and does not use it in rendering yet (as of 6.7 in `docs/mods.md`; not re-verified in this document). For screen shake, use `fx::camera_shake(strength, ticks)` ([effects.md](effects.md)).

<!-- snip:cam_min -->
```rust
#![no_std]
extern crate alloc;

use mc189_mod_sdk::cam::{self, mode};
use mc189_mod_sdk::{mc189_mod, sub, subscribe, Mod};

struct Lift;

impl Mod for Lift {
    fn init() -> Self {
        subscribe(sub::WORLD);
        Lift
    }

    // Must be called every frame to persist
    fn world(&mut self, _partial: f32) {
        // 8 pixels up from the vanilla view
        cam::camera_set(mode::VANILLA, [0.0, 8.0, 0.0], 0.0);
    }
}

mc189_mod!(Lift, abi = 3, id = "cam_lift", name = "Camera Lift", version = "1.0.0",
           description = "Raises the rendering camera slightly", authors = ["me"]);
```

## Repeating Sounds

A repeating sound that follows an entity is `cam::sound_loop(name, eid, volume, pitch)` (vanilla sound name, volume 0..1, pitch 0.5..2). This too must be called **every frame** to continue, and stops if a frame is missed. Up to 4 per mod. To stop it, call `sound_loop_stop(handle)`.

For an example of attaching camera and engine sound when riding a vehicle, see `world` in `vehicle_demo`.

<!-- src:mods-examples/vehicle_demo/src/lib.rs -->
```rust
    fn world(&mut self, _partial: f32) {
        let Some((s, _)) = &self.ride else { return };
        let frac = (s.speed_bps() / self.max_speed_bps).clamp(0.0, 1.0);
        // Draw camera only: one block above the vanilla viewpoint (the vanilla third-person spot if in third person), with slight shake as speed increases (the host does not render the shake yet).
        // The A3 host only accepts mode 0 (VANILLA) — FOLLOW and SEAT stay -1 until the game gets a vehicle camera (mods-v3-abi.md §8).
        cam::camera_set(mode::VANILLA, [0.0, 16.0, 0.0], frac * 0.3);
        cam::sound_loop(ENGINE, s.eid, 0.3 + 0.5 * frac, 0.6 + 1.2 * frac);
    }
```

`sound::loop_on` in abi 7 does not need to be called again every frame (end of [effects.md](effects.md)).

## Common Pitfalls

- **The camera moves for one frame then reverts**: you didn't call it every frame. Call it in `world`.
- **`camera_set` returns -1**: `mode` is not 0, or a value is NaN.
- **Zoom is still active after turning it off**: you didn't call `set_zoom(1.0)`. Call it in `shutdown` too.
- **You want to rotate the viewpoint to adjust aim**: not possible. It's designed so that cannot be done ([faq.md](../faq.md)).
