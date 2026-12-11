# Effects and Sound

**Changes only what you see and hear.** Particles, sounds, beams, screen tint, screen shake, and post-processing live here. It does not touch packets sent to the server, your position and view, or hitboxes and physics.

## What to Use

| What you want | Function | abi |
|---|---|---|
| Vanilla particles (flame, heart, magic...) | `fx::particles`, `fx::particle1`, `fx::particle_tinted` | 4 |
| One vanilla sound (local only) | `ctl::sound("random.orb", volume, pitch)` | 2 |
| Your own sound files (.ogg) | Put them in the resource bundle (`res:` field) and use `fx::sound_at` · `fx::sound_ui` | 4 |
| Beams, sword trails | `fx::beam_line`, `fx::Trail` | 4 |
| Screen flash, shake | `fx::tint`, `fx::camera_shake` | 4 |
| Bloom, vignette, color grading, fog, dynamic lighting | `render::set_pass` / `set_uniform` / `light` | 4 |
| Server-played sounds, looping sounds following an entity | `body::sound` (server), `sound::loop_on` (client) | 7 |

`fx` and `render` are version 4 (with only `main` in `veil_mod!`, it's 4). A version 4 mod that does not declare `groups` uses `fx` and `render` implicitly. The moment you declare `groups`, you must list **all** the groups you use (`fx`, `render`).

## Minimal Example

Particles + sound + screen flash on a single key press.

<!-- snip:fx_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::v4::{Argb, Vec3};

struct Burst {
    key: keys::KeyId,
    was_down: bool,
}

impl Mod for Burst {
    fn init() -> Self {
        subscribe(sub::TICK);
        Burst { key: keys::register("Bang", 19), was_down: false } // 19 = R
    }

    fn tick(&mut self) {
        let down = keys::is_down(self.key);
        if down && !self.was_down {
            let p = player();
            let at = Vec3::new(p.x, p.y + 1.0, p.z);
            // Effect functions return Err when the limit (per second) is exceeded. It's safe to ignore.
            let _ = fx::particles("flame", at, [0.3, 0.5, 0.3], 24, 0.05);
            let _ = fx::particles("heart", at, [0.4, 0.4, 0.4], 4, 0.0);
            fx::tint(Argb(0x40FF_C0FF), 6);
            ctl::sound("random.orb", 1.0, 1.2);
        }
        self.was_down = down;
    }
}

veil_mod! {
    id: "burst",
    name: "Pop",
    version: "1.0.0",
    description: "Particles and a sound on one key press",
    authors: ["me"],
    main: Burst,
}
```

Particle names are the vanilla S2A names (`flame` `crit` `magicCrit` `reddust` `spell` `portal` `heart` ...). When `count == 1`, `vel` is the velocity; for multiple particles, `vel` is the spread (Gaussian radius) and `speed` is the velocity magnitude. Like vanilla, they are not rendered beyond 16 blocks or when the "Particles: Minimal" setting is on.

Limits: 2000 particles per second (64 at once), 20 sounds per second, 256 simultaneous beams, length 200 ticks. If exceeded, only that call returns `Err(())`.

## My Sound Files

Use only `.ogg` files you made yourself ([faq.md](../faq.md)). Put them inside the mod as a resource bundle (`res: ["zap.ogg" => include_bytes!("zap.ogg")]` in `veil_mod!`, or `mc189_res!` as below in the old way) and call them by name.

<!-- src:mods-examples/fx_spell/src/lib.rs -->
```rust
mc189_mod_sdk::mc189_res!("zap.ogg" => include_bytes!("zap.ogg"));
// …
        let _ = fx::sound_at("zap.ogg", at, 0.9, 1.0);
        fx::tint(Argb(0x60A040FF), 6);
        fx::camera_shake(0.6, 8);
        // Lightning beams striking down from the sky (three forks)
        for (i, dx) in [-0.2f64, 0.0, 0.25].iter().enumerate() {
            let top = at.add(Vec3::new(*dx, 6.0, 0.15 * i as f64));
            let _ = fx::beam_line(top, at, Argb(0xFFD8C8FF), 3.0, 8);
        }
        let _ = fx::particles("flame", at, [0.15, 0.6, 0.15], 24, 0.02);
```

Volume is clamped to 0..1 and pitch to 0.5..2. Bundle limits: 8 MiB, 512 entries, names up to 64 characters (one resource bundle per mod — either the `res:` field or `mc189_res!`, not both).

In `no_std`, `f64::sin`/`cos` are unavailable. For loops and spiral shapes, approximate them yourself as in the `fx_spell` example, or use `pose::sin`/`pose::cos` (f32).

## Sword Trails

Create `fx::Trail::new(color, width, ticks)`, then add points with `push(point)`. Consecutive points are connected with a beam. Use `cut()` to break the line. See the `fx_trail` example.

## Post-Processing

Enable effects with `render::set_pass(render::pass::BLOOM, true)` and tune values with `render::set_uniform(render::uniform::BLOOM_STRENGTH, 0.9)`. Available effects: `BLOOM`, `VIGNETTE`, `LUT`, `FOG`, `WATER`, `DYN_LIGHT`, `SHADOW`. **When unloading your mod, disable the effects you enabled in `shutdown`.**

<!-- src:mods-examples/render_glow/src/lib.rs -->
```rust
    fn apply(&self) {
        let _ = render::set_pass(render::pass::BLOOM, self.on);
        let _ = render::set_pass(render::pass::VIGNETTE, self.on);
        let _ = render::set_pass(render::pass::LUT, self.on);
        if self.on {
            let _ = render::set_uniform(render::uniform::BLOOM_STRENGTH, 0.9);
            let _ = render::set_uniform(render::uniform::BLOOM_THRESHOLD, 0.62);
            let _ = render::set_uniform(render::uniform::VIGNETTE_STRENGTH, 0.5);
            let _ = render::set_uniform(render::uniform::LUT_MIX, 0.65);
            let _ = render::set_uniform(render::uniform::SATURATION, 1.15);
            let _ = render::set_uniform(render::uniform::CONTRAST, 1.05);
        }
    }
```

A single dynamic light: `render::light(at, color, radius, ticks)`.

## abi 7 sound (v5 template)

`mc_sound` (client) and `body::sound` (server) are linked only for `mc_abi() == 7` mods. You get this version by writing `abi: 7` in `veil_mod!` (in the old way only `mc189_mod_v5!(abi = 7, …)` works; `mc189_mod!` does not accept abi 7). The macro can't see function bodies, so it never picks 7 on its own. Sound names are the `.ogg` names in the mod's bundle; a loop starts with `sound::loop_on(name, eid, volume, pitch)` and keeps playing until you stop it with `Loop::stop()`. You don't need to call it again every frame. Example: `mods-examples/rtm`. The code on this line was not compile-checked for this document (unverified).

## Common pitfalls

- **Using `fx` in a version 3 or lower mod makes the load fail**: with `veil_mod!`, delete the `abi:` field (it picks 4). In the old way, `abi = 4`.
- **Particles are not visible**: they are outside 16 blocks, or the particle setting is "Minimal". Also check that the coordinates are in the same unit (blocks) as your position (`player()`).
- **No sound**: `ctl::sound` takes vanilla sound names (`random.orb`, etc.). Your own .ogg uses `fx::sound_at`. The name must match the resource bundle name including the extension.
- **Err keeps appearing**: you exceeded the per-second limit. Do not spawn many per frame; throttle to tick granularity.

Reference examples: `fx_spell`, `fx_trail`, `render_glow`.
