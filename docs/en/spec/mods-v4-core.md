# mods v4-core — shared frame + effects `mc_fx` (claude/v4-core)

The overall picture is in `mods-v4.md`. This document covers the v4-core lane: design, ABI function table, and remaining work.

## 1. What was done
- Accepted `ABI_V4 = 4`, registered the v4 import module table (`src/mods/v4.rs` `MODULES`), v4 linker only for v4 mods, instance-wide gate (`gate`), and on load `Origin{path, sha256, dev}`.
- Manifest add-only fields `caps`, `sig`, `sdk` (`src/mods/meta.rs`).
- `State::ext::<T>()` per-lane state slot + `pub(super)` helpers (`mem_of`, `mem_str`, `mem_write`, `State::mod_id/mod_abi/res_bundle/in_init`, `Live::state/state_mut`).
- Roadmap "v3.5 effects" realized as `mc_fx`: particles (vanilla kinds + color, size, lifetime), bundled custom `.ogg` sounds, beams (trails), screen tint, screen shake.
- SDK 0.4.0 (`abi = 4` macro, `caps`, `SDK_VERSION`, `fx`, `v4` module, `fx::Trail`), examples `fx_spell` and `fx_trail`, hosttest and mods-check v4.

## 2. State slot (`State::ext`)
- `HashMap<TypeId, Box<dyn Any + Send>>`. `ext::<T: Default + Send>()` creates it if missing; `ext_ref::<T>()` returns None if missing (zero cost for mods that don't use it).
- When a mod is unloaded or reloaded, the State disappears along with it.

## 3. `mc_fx` function table (host `src/mods/fx.rs`, SDK `mods-sdk/src/fx.rs`)
Can be called anytime (tick, HUD, world, event). Invalid values or exceeding a limit fail only that call with -1. Out-of-bounds memory traps.

| Function (wasm signature) | Result / meaning |
|---|---|
| `particle(name_ptr i32, name_len i32, x f64, y f64, z f64, vx f32, vy f32, vz f32, count i32, speed f32) -> i32` | Vanilla particle. Name is an S2A name string (EnumParticleTypes, `pkt::known_particle`). count 1 = `v` is the velocity as-is (S2A count 0); count 2..=64 = `v` is gaussian spread and `speed` is gaussian speed (S2A count n). Success = count, failure -1 |
| `particle_ex(name…, x, y, z, vx, vy, vz, argb u32, scale f32, life i32) -> i32` | Same, plus color (0 = vanilla), size scale (0 = vanilla, 0.1..=8), and lifetime ticks (0 = vanilla, ≤200). Success 0 |
| `sound(name_ptr, name_len, x f64, y f64, z f64, vol f32, pitch f32, flags u32) -> i32` | `.ogg` from the mod bundle `mc189-res`. flags bit0 = no position (self only). Volume clamped to 0..1, pitch to 0.5..2. Category "player", attenuation 16 blocks. Success 0; missing resource or per-second limit -1 |
| `beam(x0, y0, z0, x1, y1, z1 f64, argb u32, width f32, ticks i32) -> i32` | A line that persists for ticks (1..=200) with alpha linearly fading to 0. Same path as mod lines (`r.mod_lines`) = depth test enabled. Width 1..10 px. Success 0 |
| `screen_tint(argb u32, ticks i32) -> i32` | Full-screen tint; alpha fades over ticks. ticks ≤ 0 or alpha 0 turns it off. Drawn above vanilla HUD and below mod HUD. If multiple mods, the darkest wins |
| `shake(strength f32, ticks i32) -> i32` | Shakes **only the rendering camera**. 0..1; 1 = up to 4 pixels (1/4 block) per direction, with the same phase as v3 camera_set shake: `sin(2πt·1.7)` and `cos(2πt·2.3)`. If multiple mods, the largest wins |

Limits (per mod): particles **2000**/second (sum of counts), **64** per call, sounds **20**/second, beams **256** concurrent, length **200** ticks (10 s), name 64 bytes.

### Game-side application (`src/mod_fx.rs` pure functions + `src/play/mods_fx.rs`)
- Particles follow `pkt::spawn_particle` exactly = the vanilla RenderGlobal.spawnParticle(bfr.b) **16-block distance cull and particles option** (if reduced, at least 1/3 spawn; if minimal, none spawn). Reference position = the viewed entity's feet (`self.feet`). Then `spawn_pkt_particle` (same path as S2A).
- Sounds: `Sound::play_custom(key, bytes, at, vol, pitch)` → sound worker `Req::Custom`. Keyed `modfx:<mod>:<name>:<hash>`; decoded once (lewton) and cached. On reload, if the bytes change, the key changes too.
- Beams are appended after the `mods::world` result line list; screen tint goes on the HUD, and shake is applied to the rendering camera only after `third_person_camera` (and after v3 camera_set).
- Bundled `.ogg`: host `res.rs` only checks the `OggS` header (decoding happens on first play). v1–v3 mods may include bundles but have no imports to use them.

## 4. Boundary tests
| Test | What it pins down |
|---|---|
| `mod_fx::tests::fx_모드를_켜도_c03_c06_바이트가_같다` | Over 60 ticks (walk, rotate, jump, sprint), onUpdateWalkingPlayer selection and `encode_cmd` bytes are identical with and without the effects mod. Chat, channels, actions, camera, zoom, hold, and prerender are empty |
| `mod_fx::tests::파티클은_정품_s2a_길을_탄다` | count 1 velocity as-is, color, scale, lifetime; discarded beyond 16 blocks; 0 particles with the minimal option; count 10 spawns 10 |
| `mods::tests::v4_모드만_v4_import_모듈을_링크한다` | Loads v1, v2, v3, v4, v4 (no module); rejects v3+mc_fx; fails on unknown functions/modules |
| `mods::tests::v4_fx_검사와_꺼내기` | -1 cases (unknown name, count 65, missing sound, NaN); draining empties; beams, tint, and shake disappear over time |
| `mods::tests::v4_예제_fx_spell_fx_trail` | Loads the real example wasm like the v1 and v3 examples and verifies per-key/per-tick output |
| `mods::tests::v4_매니페스트_필드는_더하기만` | Old JSON has empty values; new fields are read |

## 5. Examples
- `mods-examples/fx_spell` — R: a lightning beam 2.5 blocks ahead, 3·flame 24·zap.ogg·purple flash·shake, followed by a spreading reddust ring for 12 ticks.
- `mods-examples/fx_trail` — toggled with G; a light orb circling me + an `fx::Trail` tail + chime.ogg once per revolution.
- Sounds were synthesized directly with ffmpeg `aevalsrc` (22050 Hz mono Vorbis). For screenshots see SHOTS-TODO "v4 fx_spell"·"v4 fx_trail".

## 6. Remaining work · Unverified
- (Unverified) Screen: whether beam alpha fade·screen tint position·shake magnitude·tinted reddust colors look as intended (SHOTS-TODO).
- (Unverified) Sound: zap/chime playback and positional attenuation on real hardware (headless testing covers decoding only).
- `particle_ex` colors are fixed once at spawn. Vanilla particles that change color with age (flame, etc.) follow the vanilla tick rules afterward.
- No custom-texture particles (mod PNG sprites) — extending the particle shader's atlas is required (along with the render lane).
- Screen effects are color overlay only. Post-processing like blur or chromatic aberration belongs to the v4 render (shader) stage.
- No repeating custom sounds (.ogg loops like engine hum) — v3 `sound_loop` accepts vanilla names only. `sound_loop_ex` is a candidate if needed.
- The `--dev-mod` flag, signature verification, and server permission are v4-caps.

## 7. Shared file edit locations (where merge conflicts may appear)
- `src/mods/abi.rs` — one line for `ABI_V4` (if another lane added the same line, keep only one).
- `src/mods/host.rs` — `State.ext` field·initialization, `State`/`Live` helpers, `Host.linker_v4`, `Origin` in the `prepare` tuple, the front of `instantiate` (v4 check)·module check, `mem_*` `pub(super)`.
- `src/mods/mod.rs` — `pub mod fx;` `pub mod v4;`.
- `src/mods/meta.rs` — three slots. `src/mods/res.rs` — `.ogg`. `src/mods/tests.rs` — abi rejection test 4→5, v4 tests at the end.
- `src/pkt.rs` `known_particle`, `src/particles.rs` `last_mut`, `src/sound.rs` `Req::Custom`·`play_custom`.
- `src/play.rs` — `mod mods_fx;`, plus one line each for shake·beam·`mods_fx()`·screen color calls. `src/main.rs` — `mod mod_fx;`.
- `mods-sdk/src/lib.rs` macros (abi = 4 arms, three·`[extra]` in `@body`), `Cargo.toml` 0.4.0, example Cargo.lock SDK version.
- `tools/mods-check.sh` — `V4_MODULES`·`ABI_VERSIONS`·`.ogg`.

## 8. Handoff
- Branch `claude/v4-core` (base 2624831). Do not push — the coordinator merges.
- Tests: full `cargo test --release -j3` on the main body + 18 `mods-sdk` tests + 37 `mods-sdk/hosttest` tests. The two main-body example tests (`examples_load_tick_hud_world`·`v4_예제_fx_spell_fx_trail`) require pre-building the examples in `target/mod-examples/...` (in each example folder run `CARGO_TARGET_DIR=<repo>/target/mod-examples cargo build --target wasm32-unknown-unknown --release`),
  and hosttest must be built into each example folder's `target/` (`mod_api_demo` has separate `provider`·`consumer` folders).
- The anim·caps lanes add one line + their own file to `MODULES` following the order in §4 (mods-v4.md). Add rows to the `V4_MODULES` table in `mods-check.sh`.
