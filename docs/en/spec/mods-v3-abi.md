# mods v3 — Confirmed ABI Table (A3 Model·Animation → C3 SDK·B3 Content·D3 Docs)

Status: **Confirmed (2026-10-18, first commit of claude/mods-v3-model)**. This fixes the names in `docs/ko/spec/mods-v3.md` §2 down to signatures, offsets, and limits. If this table and mods-v3.md differ, **this table takes precedence**. The v2 table (`mods-v2-abi.md`) and layout rules are followed as-is (little-endian, same order as `#[repr(C)]`, no padding, out buffers take the needed byte count as a negative value).

**Unverified screens and retail comparisons are marked "unverified".** Connected imports must match this table all the way through host, SDK, and render calls.

## 0. Version & Loading Rules
- A mod's `mc_abi()` returns **3** (v3 module). 1 and 2 are still accepted.
- v1 mods cannot use v2 or v3 imports. v2 mods cannot use v3 imports (the existing `instantiate` rejection rule is simply widened).
- A mod that uses no v3 features costs the v3 host 0 (one branch).
- Out-of-memory-range access traps (that mod is disabled). Out-of-value-range inputs (e.g. an invalid bone number) return -1.

## 1. Struct Layouts

### PoseV3 — 32 bytes (data of event kind 16)
| Offset | Type | Meaning |
|---|---|---|
| 0 | i32 | entity id |
| 4 | u16 | kind (same as EntityV2: player 0xFFFF, mob = spawn type) |
| 6 | u16 | flags (bits below) |
| 8 | f32 | limbSwing (retail parameter as-is) |
| 12 | f32 | limbSwingAmount |
| 16 | f32 | ageInTicks |
| 20 | f32 | headYaw (degrees, retail netHeadYaw) |
| 24 | f32 | headPitch (degrees) |
| 28 | f32 | swingProgress (0..1, arm swing progress) |

flags bits: bit0 sneaking, bit1 sprinting, bit2 on ground, bit3 swinging, bit4 using an item (bow draw, eating, blocking), bit5 cape visible (the "Cape" option + bit 0 of that player's skin part), bit6 slim-arm (Alex) model (sbwengine; 0 on older engines). Remaining bits are 0.

### PoseV3 engine bone tail — 220 bytes after the 32 bytes (sanim, 2026-11-30)
If the event data is longer than 32 bytes, the rest is this tail. **Old mods and old SDKs read only the first 32 bytes, so they keep working**; old hosts don't attach the tail (the new SDK's `pose::vanilla` and `walk_part` then approximate with `pose::biped`).
It is the result of the vanilla `ModelBiped/ModelPlayer.setRotationAngles` the engine actually applied that frame, so it includes the held item (rotX·0.5 − π/10), sword blocking, bow aiming, riding pose, 1.12 gliding and 1.16 crouching/swimming — `pose::biped` doesn't know these.

| Offset (from tail start) | Type | Meaning |
|---|---|---|
| 0 | u32 | version = 1 (don't read if different) |
| 4 | f32×3×6 | rotation of bones 0..=5 (radians) |
| 76 | f32×3×6 | pivots of bones 0..=5 (absolute, pixels — don't put them in the `pose_set` position; the offset is the difference from this value) |
| 148 | f32×3×6 | the walk-swing share of the rotation = setRotationAngles (walking as is) − (limbSwingAmount 0). 0 while a liveliness animation handles walking |

Host rules (sanim): if a mod gives only the inner bones (0..=5) and not their outer layers (6..=11), the outer layers follow the inner ones (copyModelAngles + position). If the body (1) changes, the cape follows by the same amount (the same rule as emotes following the body). Held items and the skull on the head follow the position offsets of the arms and head.

### EmoteV3 — data of event kind 19
| Offset | Type | Meaning |
|---|---|---|
| 0 | i32 | entity id |
| 4 | u32 | emote start tick sent by the server |
| 8 | u8 | loop (0 once, 1 repeat) |
| 9 | u8 | UTF-8 name length (0..=255) |
| 10 | bytes | emote name from the kind 3 cosmetics list |

The host does not keep pose tables or time calculations. The mod stores only the name and start tick from this event and decides the pose to draw in `pose_override`.

### ModelFileV1 — Model File (JSON, input to `model_load`)
```json
{"v":1,"tex":[64,32],"cubes":[{"from":[-4,-8,-4],"size":[8,8,8],"uv":[0,0],"pivot":[0,0,0],"rot":[0,0,0],"mirror":false}]}
```
- Units: **pixels (1/16 of a block)** — same as vanilla ModelBox / rotationPoint. `from` is the coordinate relative to the bone, `pivot` is the rotation center, and `rot` is in **degrees** (converted to radians when read).
- `tex` is the texture size this model uses (width × height, 1..=512). If a face drawn from `uv` and `size` extends beyond `tex`, that face is discarded.
- Limits: at most **2048** cubes, each `size` dimension 0..=256, JSON at most **256 KiB**. Blockbench JSON is **not accepted in v3** (its format is large; a later task).
- Why the cube-list approach: it only requires attaching multiple boxes to a single bone, and maps 1:1 to vanilla `ModelRenderer`.

### Resource Bundle — wasm custom section `mc189-res`
| Item | Value |
|---|---|
| Section format | `u32 count`, then per entry: `u8 name length`, `name` (ASCII, 1..=64, `a-z 0-9 _ . / -`), `u32 length`, `bytes` |
| Allowed types | `.png` extensions (textures, skins, capes) or `.json` (ModelFileV1). Sounds are not bundled (vanilla names only, §3 `sound_loop`) |
| Count | At most **64** entries |
| Total size | At most **8 MiB** per mod (entire section) |
| Texture size | Each 512×512 or less (same as v2 `image_load`) |
| Load/unload | Reloading a mod re-reads the bundle and old handles become invalid (`-1`). Unloading a mod releases everything |

## 2. Model & Animation API (import module `mc`)

| Function (wasm signature) | Result |
|---|---|
| `pose_set(bone i32, rx f32, ry f32, rz f32, px f32, py f32, pz f32) -> i32` | **Only during pose_override event handling.** Rotation rx·ry·rz (radians), position px·py·pz = **an offset added to the vanilla pivot (rotationPoint)** (pixels, 1/16 block, 0 = vanilla pivot as is — putting the absolute pivot (-5,2,0) adds it twice; doc corrected in sbwengine). 0 on success, -1 if called outside or the bone index is invalid. If the same bone is called multiple times, the last value wins |
| `model_load(ptr i32, len i32, tex i32) -> i32` | Reads **ModelFileV1 JSON bytes from memory** (same way v2 `image_load` reads a PNG from memory). `tex` is a handle returned by v2 `image_load`. Handle on success (≥0), -1 on failure |
| `model_free(h i32)` | Frees a model (if attached cosmetics remain, they are detached too). Unknown handles are ignored |
| `attach(entity i32, bone i32, model i32, ox f32, oy f32, oz f32, rx f32, ry f32, rz f32, scale f32) -> i32` | Attaches a model to an entity's bone. `ox..oz` position (pixels), `rx..rz` rotation (degrees), `scale` factor (clamped to 0.1..=4). Attach handle on success (≥0), -1 on failure. The attached model also follows that bone's pose |
| `detach(h i32)` | Detaches. Unknown handles are ignored |
| `skin_override(kind i32, tex i32) -> i32` | kind 0 = skin, 1 = cape. `tex` = an `image_load` handle, `-1` = restore vanilla. **In v3, only your own player** (other players' skins are behind §4 server channel, not implemented). 0 on success, -1 on failure |
| `entity_model(kind i32, model i32) -> i32` | Sets the model used to draw a custom entity type (ordinal; numbering rules in §8). If `model` is `-1`, it is detached. 0 on success, -1 on failure |
| `camera_set(mode i32, ox f32, oy f32, oz f32, shake f32) -> i32` | Changes only the render camera (C05 view remains unchanged). mode 0 = vanilla third-person based offset, 1 = follow the vehicle, 2 = driver's seat. `ox..oz` in pixels, `shake` 0..1. **Must be called every frame to persist** (if not called, that frame uses the vanilla camera). 0 on success, -1 for an unknown mode |
| `sound_loop(name_ptr i32, name_len i32, entity i32, vol f32, pitch f32) -> i32` | Looping sound at the entity's position. Name rules are the same as v2 `sound_play`. Volume clamped to 0..1, pitch to 0.5..2. **Must be called every frame to continue** (missing one frame stops it). At most 4 per mod. Loop handle on success (≥0), -1 on failure |
| `sound_loop_stop(h i32)` | Stops a looping sound |
| `emote_play(id i32) -> i32` | Plays an emote on your own character (0..=15). Plays for 40 ticks and then ends automatically. Ends immediately if you move. The number is an ordinal into the server-provided kind 3 emote name list; if the list or the ordinal does not exist, the C→S `gesshoku:cosm` EmotePlay packet is not sent |

### Limits (enforced by the host; exceeding them silently drops the call and returns `-1`)
- Targets of the `pose_override` event per frame: **the 64 nearest entities** (players and humanoid mobs only — those using vanilla `ModelBiped`. Other mobs do not receive poses in v3).
- `pose_set` calls per entity: **at most 12** per event (equal to the bone count).
- `attach`: **256** concurrently, with the per-model cube total within the §1 limit.
- Total cubes drawn per frame: **16384** across all mods. If exceeded, attached models are not drawn that frame (vanilla models are still drawn).

## 3. Bone indices (`bone` in `pose_set` and `attach`)

| Index | Bone | Vanilla mapping (1.8.9 ModelBiped / ModelPlayer) |
|---|---|---|
| 0 | head | `bipedHead` |
| 1 | body | `bipedBody` |
| 2 | right_arm | `bipedRightArm` |
| 3 | left_arm | `bipedLeftArm` |
| 4 | right_leg | `bipedRightLeg` |
| 5 | left_leg | `bipedLeftLeg` |
| 6 | head_overlay | `bipedHeadwear` (hat layer, **player only**) |
| 7 | body_overlay | `bipedBodyWear` (outerwear layer, **player only**) |
| 8 | right_arm_overlay | right arm outerwear layer (**player only**) |
| 9 | left_arm_overlay | left arm outerwear layer (**player only**) |
| 10 | right_leg_overlay | right leg outerwear layer (**player only**) |
| 11 | left_leg_overlay | left leg outerwear layer (**player only**) |
| 12 | cape | Cape (the position where vanilla LayerCape attaches to the body, **player only**) |

- Indices 0..5 also exist on vanilla biped mobs (zombies, skeletons, etc.). 6..12 are player-only; using them on a mob returns -1.
- Vanilla comparison: the cape body-part enum is vanilla `wo`'s `a(0,"cape")` (value 1); loaders that take skin/cape/model names together use `bdc`. The exact obfuscated names of the outerwear layer fields are **unconfirmed** (resolve by opening `ModelPlayer` during the A3 implementation turn).

## 4. Event kinds and subscription bits (added in v2)

| Subscription bit | Event kind | Data |
|---|---|---|
| bit11 `SUB_POSE` | 16 `pose_override` | `PoseV3` (32 bytes). Arrives after vanilla `setRotationAngles` finishes, right before the entity is drawn. `pose_set` only takes effect inside the call |
| bit12 `SUB_EMOTE` | 19 `Emote` | `EmoteV3` (per-entity emote name, start tick, repeat flag). Arrives before drawing an entity that has server `gesshoku:cosm` 0x03 state |
| (no subscription) | 17–18 | B3 mod calls/responses |

- `sub_bit(16)` = `Some(SUB_POSE)`. Does not overlap with the screen events (10–12, 14, 15). Mods subscribed to bit 11 receive pose events only.
- Events cannot be cancelled (`cancellable = false`). Draw order matches vanilla.

## 5. Boundaries (added in v3 — to be pinned down by testing)
1. **Visual only.** `pose_set`, `attach`, `skin_override`, `entity_model`, `camera_set`, `sound_loop` are draw-only. They do not affect hitboxes, collision, physics, position sent to the server, or look direction (C03–C06). Test: C03 and C05 bytes must be identical with cosmetic/animation mods enabled.
2. **Camera is render-only.** `camera_set` changes only the render matrices. Aim and look-direction transmission remain vanilla.
3. **No arbitrary packet sending.** Only `emote_play` sends a name via the server-defined `gesshoku:cosm` EmotePlay (0x01); there are no other packet/channel send imports.
4. **Own skin only.** `skin_override` applies only to the local player. Other players' appearance can change only when the server says so (unimplemented).
5. **Shader and block/entity model replacement is not in this table.** Keep design notes only in `mods-v3.md`; A3 makes the call on implementation and defers it.

## 6. Unimplemented / unconfirmed list (A3 implements and fills in)
- (Wired) `pose_set`, `model_load`, `model_free`, `attach`, `detach`, `skin_override`, `entity_model`, `camera_set`, `sound_loop`, `sound_loop_stop`, `emote_play`, subscription bits 11/12, events 16/19.
- (Wired) Reading the resource bundle `mc189-res`; allowing `mc_abi` 3.
- (Unconfirmed) LayerCape chasingPos drift formula (needs comparison with vanilla `EntityPlayer` onUpdate), sneaking cape angle.
- (Wired, visuals unconfirmed) HD skins directly sample the vanilla model's 0..1 normalized UVs, preserving the 64×64 layout even in high-resolution textures.
- (Unconfirmed) Pixel-basis alignment of "model files" with vanilla `ModelRenderer` (visually verify that a cube drawn at the same position as a vanilla model box matches).
- (Unconfirmed) Obfuscated names of outerwear layer fields (§3).

## 7. B3 Column (Content & Cross-Mod Calls) — canonical per B3 doc `mods-v3-protocol.md` §7

| import | signature | meaning |
|---|---|---|
| `veh_key_bind` | `(key u32, bit u32) -> u32` | Binds a key made with `key_register` to a bit (0–15) of the vehicle `Input.extra_keys`. The bit is set only while that key is actually pressed. Returns 1 on success |
| `export_fn` | `(name_ptr, name_len) -> i32` | Function name to expose as an API to other mods (≤32 entries, 1–64 bytes, no spaces). Returns 0 on success, -1 on failure |
| `call_mod` | `(mod_ptr, mod_len, fn_ptr, fn_len, data_ptr, data_len) -> i32` | Call another mod's function. Returns an async ticket (≥1) or -1. The reply arrives via event 17 `ModReply` |
| `call_reply` | `(ptr, len) -> i32` | Set a reply inside `mc_call` handling (≤16 KiB). Returns 1 on success, 0 on failure |

- New export: `mc_call(name_ptr, name_len, data_ptr, data_len) -> u32`. Called with names registered via `export_fn`; return 0 on success. Set the reply with `call_reply`.
- Event 17 `ModReply` (no subscription, delivered only to the calling mod): `u32 ticket(LE)` · `u8 code`(0 success · 1 missing mod · 2 missing function · 3 cycle · 4 depth · 5 time budget · 6 too large · 7 failure) · data.
- The host does not lend memory across stores and processes calls after the callback. It enforces cycles, depth 4, 2 ms total pump budget, and 16 calls per mod.
- Existing SDK compatibility: mods using the `mod_reply` import continue to receive event 17 `ModCall` and event 18 `ModReply`. New mods use `call_reply` + `mc_call` + event 17 `ModReply`.

## 8. C3 Proposals (Adoption Status)

| proposal | decision |
|---|---|
| `attach_set(h, …)` (change only the pose of an attached model) | **Rejected.** `detach` + `attach` achieves the same thing. Frequent per-frame calls would complicate the limit (256) and cost calculation |
| `self_id() -> i32` (my entity id, -1 if none) | **Adopted.** v3+. You are absent from the game entity list (`entities`), so this is the only way to know |
| PoseV3 flags "self" bit | **Rejected.** flags carry pose info only; "self" is queried via `self_id` (adding a bit would cause a discrepancy with C3) |
| `camera_set` mode 1 (follow vehicle) · 2 (driver seat) | **Currently rejected with -1** (0·1·2 in the §2 table is the goal). The game has no vehicle/driver-seat camera yet, so reporting success would be a lie. Only mode 0 is accepted. The table will be revived once implemented |
| `camera_set` position basis | In mode 0, `ox..oz` are **view-relative**: x right · y up · z forward, 16 pixels = 1 block. Applied after the vanilla third-person adjustment (`third_person_camera`). Aim, line of sight, and packets are unchanged |
| `camera_set` shake (`shake`) | **Wired up.** Applied view-relative in right·up directions after the mode 0 adjustment; `shake=1` means at most 1 pixel (1/16 block) per direction, with phase fixed to `sin(2πt×1.7)`·`cos(2πt×2.3)` of the interpolated client tick. Only the camera matrix changes; C05/C06 are untouched |
| `attach` rendering | **Adopted (players only).** Attached models are rendered using bone matrices from `Biped::bone_mat`, layered in order of position (pixels) · rotation (degrees, Z·Y·X) · scale (`src/mod_model_gpu.rs`). Only bones 0..=11 (12 cape is None). Not yet rendered on mobs. The same face shading and block lightmaps as the vanilla entity shader are applied. Cube basis is bone-relative pixels (same convention as vanilla ModelBox) — needs on-screen verification |
| `skin_override` rendering | **Adopted (own body · first-person arm).** Your entity's body·arms·legs·outerwear·cape are drawn with the mod's texture; HD skins use normalized UVs as-is, preserving the 64×64 layout. The first-person arm uses the same hand projection and lightmap path. Hit flicker is unverified |
| `entity_model` | **Adopted (not visually verified).** The eid's B3 `Bind` string is mapped to an index in the `VehicleKinds` list, and the model from `Host::entity_models` is drawn over the vanilla body matrix. The order is the B3 list receive order; `Bind` does not carry the index directly |
| Mod model rendering cap | 16384 quads per frame (`MAX_QUADS`). Excess quads are discarded — a safety net separate from the 256-quad attach limit |
