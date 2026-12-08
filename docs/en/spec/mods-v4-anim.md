# mods v4 — Animation (multi-joint skeleton, skinned mesh, clip blending, first-person body)

Lane: v4-anim (branch `claude/v4-anim`, base 2624831). Roadmap: `docs/ko/spec/mods-roadmap.md` "v4 Animation".
v1–v3 run unchanged — v4 animation imports are **only available to mods with `mc_abi() == 4`**, and mods on 1·2·3 are refused at load.
It only changes **what is visible**: it does not touch hitboxes, collisions, movement, or position/look sent to the server (C03–C06) (§5 tests).

## 1. Structure

| File | Contents |
|---|---|
| `src/mods/anim/mod.rs` | Core (pure code): `Skeleton`·`Bone` (parent always comes first, bind pose `Xf`), `Mesh` (4 joint slots per vertex·weights sum to 1, joint slot = (bone, inverse bind)), `Track`·`Clip`·`Layer`, `blend`, `apply_offsets`, CPU `skin`, `load`·`load_clips` |
| `src/mods/anim/gltf.rs` | glTF 2.0 binary (.glb) parser (written from scratch using only the spec) |
| `src/mods/anim/bb.rs` | Blockbench .bbmodel · Bedrock .animation.json parser (written from scratch using only the public file formats) |
| `src/mods/anim/host.rs` | 17 imports, per-mod `ModAnim` (model·actor slots), `Actor` (4 slots·crossfade), game entry points `begin_frame`·`on`·`for_entity` |
| `src/mod_anim_draw.rs` | Actor → world-space vertices → `mod_model_gpu::push_m3d` (same queue·shader·lightmap as 3D skins) |
| `mods-sdk/src/anim.rs` | SDK wrappers `Model`·`Clip`·`Actor`, `body::{HIDE_VANILLA, FIRST_PERSON}` |
| `mods-examples/anim_tail` | Example: a 3-segment tail (hand-made bbmodel·animation.json·png) |

Skinning is done on the **CPU**. Reason: the existing mod model and 3D skin (m3d) paths already work by "queueing world-space vertices every frame", so
no new shader or pipeline is needed, and the existing limits (32768 vertices·32768 triangles per model, per-frame quad limit `MAX_QUADS`) apply as-is.
GPU skinning (bone matrices in uniforms) is deferred to (§6) if it turns out to be slow on crowded servers.

### Coordinates
- **Actor space** = in blocks, +Y up, origin at feet, front is **+Z** (glTF convention). `AnimModel::root` maps file space → actor space.
  - glb: root = identity (1 = 1 block).
  - bbmodel: front is north (−Z), pixels → root = Ry(180°)·S(1/16).
- Body placement: body matrix `T(rel)·Ry(180 − body yaw)` (same front −Z frame as vanilla RendererLivingEntity) · Ry(180°) · root.
- Vanilla bone placement: `Biped::bone_mat` (vanilla model space, y down·front −Z) · T(off/16) · Rz·Ry·Rx (degrees) · S(scale) · **Rx(180°)** · root.
  (S(−1,−1,1)·Ry(180°) = Rx(180°). Test `actor_space_maps_front_up_into_game_frames`)

### Interpolation·blending rules
- Segment interpolation = the interpolation of the segment's **leading key**. Like Blockbench: if the leading key is linear and the trailing one is catmullrom, use catmullrom.
- linear: position·scale·Euler are linear, **quaternion rotation uses slerp** (shortest side). step: value of the leading key. glTF CUBICSPLINE: Hermite (values [in, v, out], tangents × segment length), rotations are normalized. catmullrom: uniform CR, ends repeat the end keys.
- Loop wraps `t mod length` (end time = start); Once·Hold stop at the end. When a Once is started via `actor_play`, it automatically fades out with that fade time after finishing.
- Blending (`blend`): for each weight 0..1 layer, compute that clip's pose (bones·channels without tracks use the rest pose), then
  blend in sequence with the accumulated Σw — rotation `q ← slerp(q, qᵢ, wᵢ/Σw)`, position·scale linear. **With two layers this is exact slerp.** With three or more, results differ slightly by order.
  If Σw < 1, the result is blended with the rest pose by the Σw ratio (so a fade-in starts from the rest pose). Mismatched clips, zero, and NaN layers are skipped.
- Crossfade (`actor_play(fade)`): all existing layers get target 0, the new layer goes 0 → 1, both at 1/fade per second. Fully-faded layers are dropped. If all 4 slots are full, the lightest slot is reused.
- Time advances at `begin_frame` — the start of entity rendering — using real elapsed seconds, capped at **0.25s** at once (`MAX_DT`).

### Blockbench Key Signatures (unverified parts included)
- Bone rest pose: group origin (absolute pixels) · rotation (degrees, Rz·Ry·Rx). Local position = origin − parent origin, inverse bind = T(−origin) (cube vertices are absolute pixels before baking). A cube's own rotation is baked into the vertices when read.
- Keys (bbmodel `animators` · Bedrock `bones`) are reported in **Bedrock sign**: rotation = rest euler + (−x, −y, z), position = rest position + (−x, y, z) pixels, scale = multiply.
  This relies on the recollection that Blockbench stores keys in Bedrock sign, so **comparison against the Blockbench display is unverified** (SHOTS-TODO `v4-anim-tail`). If wrong, only the `key_rot`·`key_pos` lines in `bb.rs` need fixing.
- Attaching a Bedrock clip to a glb skeleton: rotation = rest quaternion · euler(key), position = rest position + key/16.
- Key values must be numbers or numeric strings only. Molang expression components in bbmodel are set to 0 (scale 1) and counted in logs; Molang expressions in Bedrock files are rejected.
- Bezier is treated as linear (handles ignored). Face `rotation` of 0/90/180/270 rotates the UV. Box UV only for old files without faces (Blockbench unwrap order east·north·west·south / up·down — unverified).

## 2. Accepted Files and Limits

| Item | Limit |
|---|---|
| Single file (glb·bbmodel·animation.json) | 4 MiB |
| Bones | 128 (bbmodel includes `__root`) |
| Vertices / triangles | 32768 / 32768 |
| Joint slots (skin total) | 256 |
| Clips per model / total keys per clip | 64 / 65536 |
| Anim models / actors per mod | 16 / 64 |
| Layers per actor | 4 |

- glb: a single BIN chunk (outer `uri` buffers rejected), sparse accessors rejected, morph targets (weights channels) skipped, embedded images ignored (images go through `image_load`), non-triangle primitives skipped. Meshes without a skin attach to their own node. If NORMAL is missing, face normals are averaged. JOINTS_0/WEIGHTS_0 are normalized to sum 1.
- bbmodel: only elements with no `type` or type cube (mesh·locator skipped). `visibility:false`·`export:false` are excluded. `texture: null` faces are dropped. The new format (outliner holds only uuids, body in `groups`) is also read.
- You can put `.glb`·`.bbmodel`·`.animation.json` in the resource bundle `mc189-res` (add host `res.rs` checks). **SDK `mc189_res!` naming rules still support only .png·.json** — examples load from memory with `include_bytes!` (§6).

## 3. ABI (module `mc`, `mc_abi() == 4` only)

| import (wasm signature) | Result |
|---|---|
| `anim_load(ptr i32, len i32, tex i32) -> i32` | glb if the header is `glTF`, otherwise bbmodel. `tex` = `image_load` handle. Model handle ≥0, failure -1 |
| `res_anim(name_ptr, name_len, tex) -> i32` | `.glb`·`.bbmodel` from the resource bundle |
| `anim_free(h)` | Frees the model + deletes its actors. Unknown handles ignored |
| `anim_clips_add(h, ptr, len) -> i32` | Attaches clips from another file (animation.json·bbmodel·glb) by **bone name**. Returns count attached, failure -1 |
| `anim_clip_find(h, name_ptr, name_len) -> i32` | Clip number (name ≤64 bytes), -1 if absent |
| `anim_clip_len(h, clip) -> f32` | Length (seconds), -1 if invalid |
| `anim_bone_find(h, name_ptr, name_len) -> i32` | Bone number, -1 if absent |
| `actor_new(h) -> i32` / `actor_free(a)` | Create·destroy an actor |
| `actor_layer(a, slot, clip, time f32, weight f32, speed f32) -> i32` | Direct layer write (slot 0..3, clip -1 = empty, weight 0..1, speed −8..8 — 0 freezes time). 0 / -1 |
| `actor_play(a, clip, fade f32, flags) -> i32` | Crossfade (fade 0..10 seconds). flags bit0 = restart even the same clip. Slot written / -1 |
| `actor_time(a, slot) -> f32` | Layer time (empty slot -1) |
| `actor_bone(a, bone, rx, ry, rz, px, py, pz) -> i32` | Bone override: after blending, multiply the rotation (radians, Z·Y·X) and add the position (pixels). All zeros = clear |
| `actor_attach(a, entity, bone, ox, oy, oz, rx, ry, rz, scale) -> i32` | Attaches to a player vanilla bone 0..=11 (v3 bone numbers). Position pixels · rotation degrees · scale 0.1..4 |
| `actor_body(a, entity, flags) -> i32` | Entity body slot (players·mobs). flags bit0 hide vanilla body, bit1 also in first person (own player). Other bits -1 |
| `actor_fp_hide(a, bone, on) -> i32` | Hides this bone and everything below it in first person (heaviest bone basis, per triangle) |
| `actor_detach(a)` | Releases the slot |

- Pointers outside memory trap (the mod is disabled); values out of range return -1 (v3 rules as-is).
- One actor occupies one slot (the last of attach and body wins).
- `actor_body` + bit0 skips rendering the vanilla body·overlay layers·armor·cape·held items entirely (`draw_living` returns immediately).
- First-person body (bit1): in first person, where vanilla does not render your own body, only the actor is drawn with the same body matrices (world pass, depth-tested). The vanilla first-person arm (hand pass) still renders, so the two may overlap — the mod can hide arm bones via `actor_fp_hide` or leave them. Hide the head, since the camera is inside it.
- The host does not query per entity if no attached actors exist (`on()` single atomic value).

SDK: `mc189_mod!(T, abi = 4, …)`, `mc189_mod_sdk::anim::{Model, Clip, Actor, body}`.

## 4. Game hookup (shared file edits — expected merge conflict points)

| File | Edit |
|---|---|
| `src/mods/abi.rs` | One line: `pub const ABI_V4: u32 = 4;` (same line as v4-core) |
| `src/mods/host.rs` | Accept the 5 items in `instantiate` with `ABI_V4` + reject with "v4 imports are 4-only"; `State.anim` field and initial value; make `mem_of` `pub(super)`; add `anim::host::link` to `linker`; at the end, the accessors `impl State` (image_count·image·mod_id·bundle_get) and `impl Host` (each_state·each_state_mut) |
| `src/mods/mod.rs` | `pub mod anim;` |
| `src/mods/res.rs` | Bundle extensions `.animation.json`, `.glb`, `.bbmodel` |
| `src/mods/tests.rs` | In `abi_and_exports_rejected`, rejected item count 4 → 5 |
| `src/main.rs` | `mod mod_anim_draw;` |
| `src/entity.rs` | `begin_frame` call (after m3d begin_frame), first-person body (right before skipping my own body), body spot in `draw_living` (after m3d), player bone spot (after v3 push_attached), function `anim_first_person` |
| `mods-sdk/src/lib.rs` | `pub mod anim;`, `ABI_VERSION_V4`, macro `abi = 4` line (overlaps v4-core) |

## 5. Tests (`cargo test --release`)
- Parser: `glb_reads_skeleton_mesh_and_clips`, `glb_unskinned_mesh_follows_its_node_and_normals_fill`, `glb_rejects_bad_files`(items·out-of-range accessors·uri·loops·bone count·JOINTS out of range·size), `bbmodel_reads_groups_cubes_and_animations`(face winding·UV normalization·locator skipping), `bbmodel_new_format_groups_and_errors`, `bedrock_animation_json_binds_by_bone_name`(including attaching glb clips to a bbmodel). All test files are built in code (`Glb` builder and `BB` constants in `tests.rs`).
- Math: `linear_rotation_is_slerp_and_skins`(0.5s = exactly 45°, vertex (−√½, 1+√½, 0)), `step_and_cubic_interpolation`(Hermite tangent 0 → 1.15625), `blend_two_to_four_layers`(50/50 at 45°, 1:3 at 67.5°, three layers at 60°, sum 0.5 → 45°), `bbmodel_keys_add_to_rest_with_bedrock_signs`, catmullrom 22.5°, `crossfade_moves_weight_and_drops_old_layer`(0.5/0.5 at 0.25s, Once auto-drop, lightest slot), `bone_offsets_and_first_person_hide`.
- Skinning (headless): `skinning_rest_is_bind_pose`, vertex positions in the math tests above, `example_anim_tail_loads`(36 triangles, tail end actor −Z).
- Host: `v4_anim_imports_load_play_and_place`(wat mod: handles·invalid image -1·clip attach·find·length·two actors·body/bone spots·scale clamping·hide table), `v4_anim_imports_need_abi_4`.
- **Visual-only**: `visual_only_packets` — run the same 120-tick physics trajectory once without a mod, once with the anim mod streaming/posing/skinning actors every tick, and verify C03–C06 `encode_cmd` bytes match and no mod output (chat·channels·actions·sounds).
- Draw coordinates: `mod_anim_draw::tests::actor_space_maps_front_up_into_game_frames`.

## 6. Remaining work
- All visual checks (SHOTS-TODO `v4-anim-tail`): tail position·direction, Blockbench key signs, first-person body, mob body spots.
- Add `.glb`·`.bbmodel` to the SDK `mc189_res!` naming rules (only the host accepts them for now).
- Vanilla bone spots for mobs (bipeds like zombies) — currently player only (same scope as v3 attach). Body spots already work for mobs.
- No red tint·invisibility·glowing bones (mod actors are always alpha 1, block lightmap).
- GPU skinning (re-evaluate CPU cost with many actors). Currently pose blending + vertex transform per frame per actor.
- glb: sparse·multiple buffers·embedded images·morph targets·KHR extensions. bbmodel: mesh elements, bezier handles, both key pre/post (currently data_points[0]).
- Server: showing the same animations to others (like the v3 §4 cosmetics channel) — outside this lane.

## 7. Handoff
- Commits: `1f37916`(core·parser·imports·drawing·tests), `89844a1`(SDK·abi=4 macro·example), plus commits for this document and SHOTS-TODO.
- Places that will overlap with v4-core at merge time: `abi.rs` ABI_V4, the `host.rs` instantiate item-acceptance line, SDK `lib.rs` ABI_VERSION_V4·macro line, and the rejected item count in `tests.rs`. When v4-core's common item checks land, move the anim-side "v4 imports are 4-only" check into that framework and merge `anim::host::IMPORTS` into the v4 import list.
- Building the example wasm: `cd mods-examples/anim_tail && CARGO_TARGET_DIR=<repo>/target/mod-examples cargo build --release --target wasm32-unknown-unknown` (tools/mkmod.sh copies to ~/.config/mc189rs/mods, so don't use it for tests).
- `mods::tests::examples_load_tick_hud_world` passes only if all 11 examples are built in target/mod-examples (built and verified in this lane). `v3_call_mod_roundtrip_and_errors` occasionally fails under heavy load due to the 2ms time budget (R5) — it passes when run alone (unrelated to this lane's changes; a pre-existing time-dependent test).
