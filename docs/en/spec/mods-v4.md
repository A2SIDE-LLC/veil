# mods v4 — Overview (core · anim · caps lanes)

Status: 2026-10-25 v4-core lane (claude/v4-core) has landed the shared framework and effects (`mc_fx`). v4-anim and v4-caps are in progress concurrently.
Read first: `docs/ko/spec/mods-roadmap.md` (v3.5 effects, v4 animation, §2.5 capabilities), `mods-v3-abi.md` (layout rules unchanged).
Lane details: `mods-v4-core.md` (this lane), `mods-v4-anim.md`, `mods-v4-caps.md`.

## 0. Principles
- **Add-only.** v1·v2·v3 mods run as-is (`mc_abi()` 1·2·3·4). Existing `mc` imports, event numbers, and layouts do not change.
- v4 does not add names to the `mc` module; instead, each feature gets its **own new wasm import module**. That way lanes don't collide on names,
  and linking can be blocked per module (gate 1 of caps).
- `mc_fx` and `mc_anim` cover only what is seen/heard. Anything affecting gameplay is exclusively `mc_caps` (roadmap §2.5, both gates: 月蝕 signature + server permission; without a signature, a mod installed via `--dev-mod` runs only in your own local world).

## 1. Version & loading rules (implemented in v4-core, `src/mods/host.rs` `instantiate` · `src/mods/v4.rs`)
| Rule | Content |
|---|---|
| `mc_abi` | Accepts 1·2·3·4 (`abi::ABI_V4 = 4`). Anything else fails to load |
| v4 module linking | If the mod imports even one module from `MODULES` (`mc_fx` …), the instance is created with the **v4 linker** (v1~v3 linker + all v4 modules). If unused, the v1~v3 linker is used as-is (zero cost) |
| Version check | If a mod importing v4 modules has `mc_abi < 4`, loading is rejected: `mc_abi = 3 모드가 v4 import 모듈 \`mc_fx\` 를 쓴다 — mc_abi 를 4 로` ("an mc_abi = 3 mod uses v4 import module mc_fx — set mc_abi to 4") |
| Gatekeeper | For each v4 module used, `gate(&LinkCtx)` is called **before instantiation**. On Err, loading is rejected (`\`mc_caps\` 링크 거부: …`, "link denied"). `mc_fx` returns `allow` |
| Unknown names | A missing function in a registered module, or an unregistered module (`mc_zzz`), fails wasmtime instantiation |
| `mc` in v4 mods | All `mc` imports from v1~v3 remain available |

`LinkCtx` = `{ info: &ModInfo, origin: &Origin, modules: &[&str] }`, `Origin` = `{ path, sha256(entire wasm), dev }`.
`dev` is always false in v4-core — the `--dev-mod` hookup is v4-caps.

## 2. Manifest (JSON in the `mc189-mod` section, `src/mods/meta.rs`) — added fields
| Field | Type | Meaning | Default |
|---|---|---|---|
| `caps` | array of strings | Requested capabilities (`move`·`hitbox`·`combat`·`world`). Imports of unlisted capabilities are not linked (v4-caps check) | `[]` |
| `sig` | string | Signature file name (relative to the mod folder; empty means `<wasm name>.sig`). Verification is v4-caps | `""` |
| `sdk` | string | mods-sdk version that produced it (SDK macro writes `abi = 4`; currently `0.4.0`) | `""` |

SDK: `mc189_mod!(T, abi = 4, id = …, name = …, version = …, description = …, authors = [...], caps = ["move"])` (`caps` optional).

## 3. v4 import module table
| Module | Lane | Files (host / SDK) | Content | Gatekeeper |
|---|---|---|---|---|
| `mc_fx` | v4-core | `src/mods/fx.rs` / `mods-sdk/src/fx.rs` | Particles · custom sounds (.ogg) · beams · screen tint · shake (`mods-v4-core.md` §3) | None (`allow`) |
| `mc_anim` | v4-anim | `src/mods/anim.rs` / `mods-sdk/src/anim.rs` | Multi-joint skeletons · skinned meshes · animation clips | None (visuals only) |
| `mc_caps` | v4-caps | `src/mods/caps.rs` / `mods-sdk/src/caps.rs` | Capabilities (movement · hitbox · combat · world rules) | Gate 1 (signature · dev mode), runtime Gate 2 (server permission) |
| `mc_render` | v4-render | `src/mods/render.rs` / `mods-sdk/src/render.rs` | Post-processing · shadows · water reflections · block/entity model replacement · dynamic lighting (`mods-v4-render.md`) | None (`allow`, visuals only) |

Shared SDK types: `mods-sdk/src/v4.rs` (`Vec3`·`Argb`·`ok()`·`MAX_TICKS`). Result rules are the same as v2·v3 (0 on success or handle ≥ 0, -1 on failure, trap on out-of-bounds memory).

## 4. How other lanes plug in (registration points)
1. One module in your own file:
   ```rust
   // src/mods/anim.rs
   pub const MODULE: super::v4::V4Module = super::v4::V4Module { name: "mc_anim", link, gate: super::v4::allow };
   fn link(l: &mut wasmtime::Linker<super::host::State>) { l.func_wrap("mc_anim", "…", …).unwrap(); }
   ```
2. Add one line `pub mod anim;` to `src/mods/mod.rs`, and one line `super::anim::MODULE,` to `MODULES` in `src/mods/v4.rs` (a placeholder slot exists as a comment).
3. Per-mod state uses `State::ext::<AnimState>()` (one Default + Send type) — do not add fields to `State` in host.rs.
   Inside imports, get (memory, State) via `super::host::mem_of(&mut c)?`; `mem_str` and `mem_write` are `pub(super)`.
   `State::mod_id()`, `mod_abi()`, `res_bundle()`, `in_init()` are readable. To pull things out on the host side, put `impl Host` in your own file
   and read via `Live::state()`/`state_mut()` (None for dead mods) (e.g. `fx_take` in `fx.rs`).
4. Game-side wiring goes in new files (`src/play/mods_<lane>.rs` + `src/mod_<lane>.rs`), with one call line each in `play.rs`.
5. Add your module's signature table to `V4_MODULES` in `tools/mods-check.sh` (I=i32 J=i64 F=f32 D=f64).
6. The gatekeeper for caps is `gate: caps::gate` — decisions are made from `ctx.info.caps`, `ctx.origin.sha256`, `ctx.origin.dev`, `ctx.info.sig`.

## 5. ABI board
| Board | `mc_abi` | import | Content |
|---|---|---|---|
| v1 | 1 | `mc` (14 V1_IMPORTS) | HUD · chat · keys · settings |
| v2 | 2 | + `mc` v2 | read · draw · one-shot action · mod screen · channel |
| v3 | 3 | + `mc` v3 (V3_IMPORTS) | pose · model · cosmetics · camera · looping sound · content · mod-to-mod |
| v4 | 4 | + `mc_fx` (+ `mc_anim` · `mc_caps`) | effects · animation · capability features |

## 6. Boundaries (locked by tests)
- Enabling `mc_fx` keeps the C03~C06 bytes identical: `src/mod_fx.rs` `fx_모드를_켜도_c03_c06_바이트가_같다` (60 ticks of walking, rotation, jumping, sprinting).
- Effects do not create chat, channel, actions, camera requests, zoom, or holds (same test, `v4_예제_fx_spell_fx_trail`).
- If a v1~v3 mod uses v4 modules, loading is rejected (`v4_모드만_v4_import_모듈을_링크한다`).
