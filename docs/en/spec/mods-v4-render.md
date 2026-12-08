# mods v4-render — Post-processing, Shadows, Model Replacement, Dynamic Lighting (claude/v4-render)

Baseline integ `d3bb01a`. Overall picture in `mods-v4.md`, roadmap "v4 render".
This lane is the **renderer core**, so the first principle is to never change the default picture.

## 0. Principle — when off, pixels are exactly the same as now

- If no post-processing effect is enabled, `Renderer::post` is `None`. The scene is drawn **directly to the surface** as before.
  No color texture or composite pass is created, and depth is never read.
- If shadows are off, no shadow texture, shader variants, or pipelines are created.
- With no mods present, the mesher does a single atomic read of `mod_render::block_variant` (`ANY=false`).
  Entities likewise do a single atomic read of `ENT_ANY`.
- There are only two ways to enable things: the `mc_render` import of a v4 mod, or a user shader pack (`MC189RS_SHADER_PACK`).
- Everything is **visual-only**. Hitboxes, collision, physics, and the C03~C06 bytes sent to the server stay unchanged (pinned by tests).
- OptiFine/Iris **GLSL is not supported** (unverified). Only our WGSL pack format is accepted.

## 1. Post-processing pipeline (`src/render_post.rs`, `src/post.wgsl`)

```
scene (color+depth) ──> [bright extraction (½ resolution)] ──> [horizontal blur] ──> [vertical blur]
      │                                                              │
      └────────────────────> [composite: fog→water→dynamic lighting→bloom→color grading→vignette] ──> screen
                                                                        (HUD is then drawn to the screen without post-processing)
```

- Scene color uses the same format as the surface (non-sRGB); depth is read from the existing `Depth32Float` (reverse-Z, near=1) with `TEXTURE_BINDING` added.
- Effects: `bloom` (threshold·intensity·softness), `vignette` (intensity·softness), `lut` (16³ 3D LUT + saturation·contrast·brightness),
  `fog` (distance-based fog color), `water` (screen-space water reflection approximation), `dyn_light` (reconstructs world coordinates from depth, additive only),
  `shadow` (§2 below).
- HUD is drawn to the screen after compositing — bloom and vignette do not blur HUD text.
- On resize, only the textures are recreated. When an effect is turned off, its textures are kept but not reused (memory only).
- Water reflection treats the water surface as the plane `y = water_level` and blends screen color along the reflected direction for pixels below the surface.
  No exact water surface detection, occlusion, or normals (unverified). Mods/packs set `water_level` (default 62).
- Dynamic lighting has no occlusion (shadows) — it can brighten through walls (unverified).

## 2. Shadow map (`src/render_shadow.rs`)

- One 2048² `Depth32Float` map in the sun/moon direction. Direction is approximated from vanilla `celestialAngle`
  (0 = sunrise east, 0.25 = noon; exact vanilla angle is unverified).
- Opaque and cutout sections of visible terrain are drawn once more with the same indirect draw buffer.
  The shadow pass has no fragment stage → **cutout leaves cast full-box shadows without checking alpha** (unverified).
  Entities, hand, and particles cast no shadows (unverified).
- Terrain shaders in the main pass use a **variant module** with the markers (`//@@SHADOW_*@@`) in `shader.wgsl` substituted.
  Only in the variant do the world-coordinate varying and the group 1 binding exist; a 3×3 PCF multiplies into the `shade()` result.
  When off, the original shader module and pipeline are used as-is.
- `shadow_strength` uniform (0..1, default 0.65).

## 3. `mc_render` ABI (`src/mods/render.rs`)

Only mods with `mc_abi = 4` are linked. No gatekeeper (`allow`) — it only changes what is visible.
Result rules are the same as v2/v3: 0 on success, -1 on failure, trap on out-of-bounds memory access.

| Function (wasm signature) | Result · meaning |
|---|---|
| `post_pass(name_ptr i32, name_len i32, on i32) -> i32` | Turn built-in effects on/off. Names: `bloom`·`vignette`·`lut`·`fog`·`water`·`dyn_light`·`shadow`. Unknown name -1 |
| `post_uniform(name_ptr i32, name_len i32, v f32) -> i32` | Set a uniform (out-of-range values are clamped). Names are in the §4 table. Unknown name·NaN -1 |
| `post_enabled() -> i32` | 1 if any effect is on |
| `block_model_override(id i32, meta i32, model_ptr i32, model_len i32, tex_ptr i32, tex_len i32) -> i32` | Replace the **visible model** of block `id:meta` with ModelFileV1 JSON. `meta = -1` = the entire id. `tex` = atlas texture name. Max 64 per mod |
| `entity_model_override(kind i32, model_ptr i32, model_len i32, tex i32) -> i32` | Replace an entity kind's body with a v3 ModelFileV1 + `image_load` handle. Max 64 per mod |
| `entity_anim_override(kind i32, anim i32) -> i32` | Replace an entity kind's body with the **resting pose** of a v4 anim model (`anim_load` handle) |
| `dyn_light(x f64, y f64, z f64, argb u32, radius f32, ticks i32) -> i32` | Spawn a dynamic light for ticks (1..=200). Radius 0.1..=32, `Argb(0)` = white. 32 per mod |

- Entity kind numbers: `-1` player, `0..=255` Spawn Mob type, `1000+` Spawn Object type.
- Block model texture names accept `blocks/stone`, `minecraft:blocks/stone`, and `textures/blocks/stone.png`
  (if the name is not in the atlas, only that request is skipped).
- Block models are baked by the terrain mesher as a distinct `Variant` for that block only. Blocks with `render != 3`, such as liquids and tile entities, are not targets.
  When a model changes, all loaded chunks are rebuilt (only when the request changes).
- Model space conventions (ModelFileV1): pixels, Y down, front +Z, pivot at rotation origin. Blocks are centered at the origin, and
  `from [-8,-8,-8] size [16,16,16]` is exactly 1 block. Face brightness and direction are determined by face normals, and culling is disabled.
- Replacement changes **rendering only**. Hitboxes, collision, liquid checks, and server-side checks are unchanged.
- The texture must be a **sheet** of the ModelFileV1 `tex` size (e.g. a 16³ cube = 64×32). If the atlas has no such sheet,
  only part of the existing 16×16 block texture is shown. Packing resource-bundle PNGs as an atlas layer is still TODO.
  If a cube is fully discarded due to UV unwrapping, that request is ignored and the original block is rendered.

## 4. Uniform table

| Name | Default | Range | Meaning |
|---|---:|---|---|
| `bloom_strength` | 0.8 | 0..4 | Bloom add strength |
| `bloom_threshold` | 0.72 | 0..1 | Bright-area threshold |
| `bloom_knee` | 0.12 | 0.001..0.5 | Soft width of the threshold |
| `vignette_strength` | 0.55 | 0..1 | Edge darkening |
| `vignette_softness` | 0.55 | 0.05..1 | Vignette width |
| `lut_mix` | 1.0 | 0..1 | LUT blend |
| `saturation` | 1.0 | 0..2 | Saturation |
| `contrast` | 1.0 | 0.25..2 | Contrast |
| `brightness` | 0.0 | -0.5..0.5 | Brightness |
| `fog_strength` | 0.5 | 0..1 | Post-process fog strength |
| `fog_start` / `fog_end` | 48 / 128 | ≥0 | Fog start·end (blocks) |
| `water_strength` | 0.45 | 0..1 | Water reflection strength |
| `water_level` | 62.0 | -64..512 | Water surface height |
| `water_ripple` | 0.02 | 0..0.2 | Wave wobble |
| `light_strength` | 1.0 | 0..4 | Dynamic light strength |
| `shadow_strength` | 0.65 | 0..1 | Shadow strength |

## 5. Shader Pack Format (Ours)

One folder + `pack.json` + `.wgsl` + optional `lut.rgba`. Enable it with the environment variable `MC189RS_SHADER_PACK=<folder>`.
`pack.json`:

```json
{
  "name": "Example Pack",
  "version": 1,
  "enable": ["bloom", "vignette", "lut"],
  "uniforms": { "bloom_strength": 0.9, "lut_mix": 0.6 },
  "passes": {
    "bright": "bright.wgsl",
    "composite": "composite.wgsl"
  },
  "lut": "lut.rgba"
}
```

- `enable`: names of effects to enable (see §4 list). `uniforms`: uniform name→value.
- `passes`: optional. You can override `bright` (bright-pass extraction + horizontal/vertical blur) and `composite` (compositing).
  Files must be **complete WGSL modules** and must define both `vs_post` and the entry point for the corresponding stage.
  Overriding `bright` requires `fs_bright`, `fs_blur_h`, and `fs_blur_v`; `composite` requires `fs_composite`.
  Bindings are the same as `src/post.wgsl`: group0 binding0 uniform, 1 scene color, 2 depth, 3 sampler, 4 LUT 3D, 5 bloom, 6 depth sampler.
- `lut`: 16×16×16 RGBA8 = 131072 bytes of raw data (`.rgba`). If absent, an identity LUT is used.
- On load, files are validated first with `naga`. If a file is invalid, the entire pack is skipped and only a one-line warning is emitted.
- **OptiFine/Iris GLSL (.fsh/.vsh in the shaders/ folder) is not read** — unverified and unsupported.

## 6. Performance

- Off state: 0 post-processing textures, 0 shadow textures, 0 shader variants. The frame path is the same as before.
  With no mod, one atomic read per mesher/entity.
- On state (measured: RTX 2080 Vulkan, 1280×720, **no world, sky only**, `cargo test --release -- --ignored bench_post_cost --nocapture`):
  off 0.10ms, all on (bloom · vignette · LUT · fog · water · 8 dynamic lights · shadows) 0.21ms/frame.
  With world terrain present, the shadow pass adds cost proportional to the number of visible sections (this test has 0 terrain — real-world cost unverified).
- The post-processing composite bind group is currently recreated every frame (could be reduced further by caching it only when the depth view changes — remaining work).

## 7. Tests

| Test | What it pins down |
|---|---|
| `render::tests::post_off_is_pixel_stable_and_on_draws` | With post-processing off, two frames are pixel-identical (default screen unchanged); when on, the screen changes; GPU pipeline valid |
| `render::tests::world_border_pass_validates` | No regression in the existing render path |
| `shader_check::wgsl_shaders_validate` | `post.wgsl` and shadow variant WGSL validated with naga |
| `render_post::tests::*` | Default all off, names and ranges, identity LUT |
| `render_shadow::tests::*` | Marker substitution, light direction is a unit vector |
| `mod_render::tests::렌더_모드를_켜도_c03_c06_바이트가_같다` | C03–C06 bytes identical while walking, rotating, jumping, and sprinting for 60 ticks; no chat, channels, actions, camera, zoom, or hold |
| `mod_render::tests::모델을_블록_공간_육면체로_굽는다` | ModelFileV1 → Variant with 6 faces, block space 0..1, uv 0..16 |
| hosttest `render_glow_는_키로_블룸_비네트_LUT_를_켜고_끈다` | The example toggles on/off by key and sets uniforms |
| `tools/mods-check.sh` | Checks `mc_render` signature and 4 ABI items (example render_glow passes) |

## 8. Unverified

- Screen: whether bloom intensity/threshold, vignette width, LUT colors, and fog colors look good (to be checked on a dev PC via SHOTS-TODO).
- Shadows: direction/bias/PCF size, cutout leaf shadows, no entity shadows, shadow boundary shimmer.
- Water reflections: surface detection is a planar approximation, so stair-step and occlusion errors are possible.
- Dynamic lights: no occlusion, held torch position is approximated (0.35 blocks in front of the camera), burning entity detection uses meta bit0 of 0.
- Shader packs: not validated with real user packs. The `bright` override interface is documented only.
- Performance: shadow cost in real scenes with world terrain is unmeasured.

## 9. Remaining Work

- Post-processing bind group cache (depth view pointer), shadow map texel snapping (shimmer), cutout shadow fragments.
- Add normals/occlusion (depth comparison) to water reflections, automatic water surface height (from biomes/water blocks).
- Resource pack PNG textures for block model replacement (additional atlas layers) — currently only existing atlas names.
- Model replacement removal import (`block_model_clear`) and priority (multiple mods).
- Post-processing effect state is global. If multiple mods enable the same effect, the last call wins; the convention is that a mod turns it off itself when going down (`shutdown`) — per-mod ownership and automatic release are remaining work.
- There is no import for mods to **add new WGSL passes** — currently only toggling built-in effects and overriding `passes` in shader packs.
- Screen verification (SHOTS-TODO) and real pack examples.

## 10. Shared File Edit Locations (Where to Expect Merge Conflicts)

- `src/render.rs` — `Renderer` fields (post/post_pack/shader_terrain/shadow/shadow_globals/shadow_world_bind), `Env.dyn_lights`,
  depth usage, post-processing targets/shadow pass/compositing/post restore inside `render()`, 2 tests + bench.
- `src/shader.wgsl` — only the 4 marker comments (`@@SHADOW_GLOBALS@@`·`@@VOUT_EXTRA@@`·`@@VS_EXTRA@@`·`@@SHADE_EXTRA@@`). The base module is unchanged.
- `src/mesh.rs` — one `let var` spot in `mesh_block` (cfg mods).
- `src/entity.rs` — one `push_entity_kind` call in `living_model`.
- `src/play.rs` — `dyn_lights` in `env()`, the `dyn_lights()` function, first lines of `apply_render_mods()`/`mods_frame`, re-application in `apply_packs`.
- `src/mods/mod.rs` — `pub mod render;`·`render_reqs`·`render_lights`, `dirty()` in `after_load`/`leave`.
- `src/mods/v4.rs` — one `MODULES` line. `src/mods/render.rs` is a new file.
- `src/main.rs` — `mod render_post;`·`mod render_shadow;`·`mod mod_render;`.
- `src/prof.rs` — one slot for `Sec::RPost` (N 24→25).
- `src/shader_check.rs` — two lines for post/shadow checks. `Cargo.toml` — `naga` dependency (dev → regular).
- `tools/mods-check.sh` — `V4_MODULES` `mc_render` table.
- `mods-sdk/src/lib.rs` — one line `pub mod render;`. `mods-sdk/hosttest` — Host fields, stubs, tests.

## 11. Handoff

- Branch `claude/v4-render` (based on `d3bb01a`), do not push — the coordinator merges.
- Build/test: `CARGO_TARGET_DIR=<build cache folder> nice cargo build --release -j3`,
  `cargo test --release -j3`. For the example, run in `mods-examples/render_glow`:
  `cargo build --target wasm32-unknown-unknown --release`; hosttest reads that example's `target/` folder.
- Default screen invariance: `post_off_is_pixel_stable_and_on_draws` plus existing `rend_golden` and `shader_check` pass.
- Real screen verification: the "v4 render" entry in `SHOTS-TODO.md`.
