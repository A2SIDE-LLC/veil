# Models, Cosmetics, and Poses

Attach hats, wings, and tails to players, change arm and leg poses, and swap skins and capes. All of this is **render-only**. Hitboxes, collision, physics, and the position and view sent to the server remain exactly as in vanilla, so it cannot grant any advantage or disadvantage in gameplay. Cosmetics visible to others go through the server channel (`gesshoku:cosm`). On its own, a mod only changes things on **my screen**.

This needs version 3 or higher. With only `main` in `veil_mod!`, the macro picks 4 and you can use every feature in this chapter (in the old way, `mc189_mod!(…, abi = 3, …)`).

## At a Glance

| What you want to do | What you use |
|---|---|
| Attach a model to a bone (hat, wings) | Build with `model::Model` and `Cube`, then `load` → `model::attach(entity, bone, model, Place{..})` |
| Change arm/leg angles | Subscribe to `sub::POSE` → call `pose::set(bone, Bone{..})` inside `Event::Pose(p)` |
| Start an emote | `pose::emote_play(id)` + overriding the pose above |
| Replace my skin/cape | `model::skin_override(skin::SKIN / skin::CAPE, Some(tex))` |
| Server mount/pet models | `model::entity_model(type number, Some(model))` |
| Blockbench skeleton animations | `anim::Model` and `Actor` (abi 4) |

## Attaching Models

A model is a list of cubes (`ModelFileV1`). Build it in code, or put a `.json` file in the resource bundle (the `res:` field of `veil_mod!`, `mc189_res!` in the old way) and read it with `res::model`. For textures, put a PNG in `mc189_res!` and get a handle with `res::image("hat.png")`. Units are **pixels** (1/16 block).

Below is a mod that puts a hat on top of the head.

<!-- snip:model_hat -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::model::{self, attach, detach, Cube, Model, Place};
use mc189_mod_sdk::pose::bone;

struct Hat {
    model: Option<i32>,
    /// (my entity, attach handle)
    att: Option<(i32, i32)>,
}

/// One brim + one crown
fn hat_model() -> Model {
    let mut m = Model::new(32, 32);
    m.cube(Cube::new([-5.0, -9.0, -5.0], [10.0, 1.0, 10.0], [0, 0]));
    m.cube(Cube::new([-3.5, -15.0, -3.5], [7.0, 6.0, 7.0], [0, 12]));
    m
}

impl Mod for Hat {
    fn init() -> Self {
        subscribe(sub::TICK);
        let model = res::image("hat.png").and_then(|tex| hat_model().load(tex));
        Hat { model, att: None }
    }

    fn tick(&mut self) {
        let me = ents::self_id();
        if self.att.map(|a| a.0) != me {
            if let Some((_, h)) = self.att.take() {
                detach(h);
            }
            if let (Some(me), Some(m)) = (me, self.model) {
                // Attaching to the head bone makes it follow head rotation and sneaking as-is
                self.att = attach(me, bone::HEAD, m, Place::default()).map(|h| (me, h));
            }
        }
    }

    fn shutdown(&mut self) {
        if let Some((_, h)) = self.att.take() {
            detach(h);
        }
        if let Some(m) = self.model.take() {
            model::free(m);
        }
    }
}

veil_mod! {
    id: "hat",
    name: "Hat",
    version: "1.0.0",
    description: "A hat on your head (visual only)",
    authors: ["me"],
    main: Hat,
    res: ["hat.png" => include_bytes!("hat.png")],
}
```

- `Place { offset, rot, scale }`: position in pixels, rotation in **degrees**, `scale` is clamped to 0.1..=4. `Place::default()` is in place, no rotation, scale 1.
- `ents::self_id()` is your own entity ID. It can change before/after connecting, so compare it each tick.
- Bone IDs: `bone::HEAD BODY RIGHT_ARM LEFT_ARM RIGHT_LEG LEFT_LEG` (0..5), outer layer `…_OVERLAY`(6..11), `CAPE`(12). 6–12 are player-only.
- Freeing a model (`model::free`) also detaches everything attached to it. Clean up in `shutdown` when the mod is disabled.
- Limits: 2048 model cubes, 256 KiB JSON, 256 simultaneous attachments. 16384 attached cubes are drawn per frame across all mods combined, and **if that is exceeded, no attached models are drawn at all for that frame**. Don't use hundreds of cubes.

For things that flap every frame, like wings, re-attach in the `Pose` event (example: `wings`). There are similar examples: `top_hat` (put on with a key, take off) and `anim_tail`.

## Pose Override and Emotes

When you subscribe to `sub::POSE`, after the vanilla game computes all arm and leg angles, `Event::Pose(p)` arrives **right before drawing** for each entity (the nearest 64 to the camera). `pose::set` only works **inside** this event. Up to 12 calls per event; outside it returns -1.

- Rotation is in **radians**, position in pixels. (`attach` uses degrees for rotation — easy to mix up.)
- Usually you filter out cases where `p.entity` is not you, and change only your own pose.
- Use `p.age` (ageInTicks), `p.limb_swing_amount` (how much walking), `p.has(Pose::FLAG_SNEAK)`, etc. to drive the motion.
- `pose::biped(&p)` recomputes the vanilla walking pose. Start from that and modify only the arms, for example.

<!-- src:mods-examples/emote_wave/src/lib.rs -->
```rust
pub fn wave_arm(base: Bone, t: f32) -> Bone {
    let up = if t < 4.0 { t / 4.0 } else { 1.0 };
    Bone { rot: [base.rot[0] * (1.0 - up) - 2.8 * up, 0.0, 0.25 + 0.35 * sin(t * 0.8)], pos: base.pos }
}
// …
        let arm = wave_arm(biped(&p)[bone::RIGHT_ARM as usize], t);
        pose::set(bone::RIGHT_ARM, arm);
        pose::set(bone::RIGHT_ARM_OVERLAY, arm);
```

`no_std` has no `f32::sin`, so use `pose::sin` / `pose::cos`. `pose::emote_play(id)` starts one of your emotes (id 0..=15; ends after 40 ticks or when you move). The emote motion itself is drawn by the mod in `Pose`, as above.

## Skins and Capes

`model::skin_override(skin::CAPE, Some(tex))` changes **your own** cape. With `None` it reverts to vanilla (be sure to revert when the mod is disabled). The skin uses `skin::SKIN`. Each texture is at most 512×512.

<!-- src:mods-examples/cape_custom/src/lib.rs -->
```rust
impl CapeCustom {
    fn apply(&self) {
        skin_override(skin::CAPE, if self.on { self.tex } else { None });
    }
}
```

If the cape image has a 22:17 ratio, it is treated as an image containing only the cape region and the UV is stretched; otherwise it is treated as the vanilla 64×32 layout (or a multiple of it). Don't use other players' skin PNGs. If the cape option is turned off, it isn't visible.

## Blockbench Animations

The `anim` module builds skeletal animation from `.bbmodel` (or `.glb`) and Bedrock `.animation.json` clips. Load the model, create an `Actor` and attach it to the player's vanilla bones, and it moves with the body. Switch with `Actor::play(clip, fade seconds, restart)`, and blend two clips with `layer`. It is version 4 (the `veil_mod!` default). Example: `anim_tail` (a tail on the body, idle·wag·run).

<!-- src:mods-examples/anim_tail/src/lib.rs -->
```rust
        let model = hud::image_load(PNG).and_then(|t| Model::load(BB, t));
        let mut clips = [None; 3];
        let mut actor = None;
        if let Some(m) = model {
            m.add_clips(ANIM);
            clips = [m.clip("idle"), m.clip("wag"), m.clip("run")];
            actor = Actor::new(m);
        }
```

## Common Pitfalls

- **`pose::set` returns -1**: You called it outside `Event::Pose` handling, used bones 6..12 on a mob, or exceeded 12 in one event.
- **Attached model sometimes invisible**: You exceeded 16384 attachment cubes per frame.
- **Model is flipped or misaligned**: Check the rotation units (attach uses degrees, pose uses radians) and the model's cube pivot. The vanilla head box is at (-4, -8, -4) with size 8×8×8.
- **`res::image` returns None**: the name differs from `mc189_res!` or it isn't a PNG. Images from `image_load` are limited to 16 per mod (`docs/en/spec/mods-overview.md` says 64 for mods using `ui2`, but this was not confirmed in the source; unverified).
- **Skin/cape replacement not visible to others**: Mods only change your own screen. To be visible to others, a server cosmetics channel is required.

See also examples: `top_hat`, `wings`, `emote_wave`, `cape_custom`, `hd_skin`, `smooth_anim`, `anim_tail`.
