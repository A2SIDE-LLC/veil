<p align="center"><img src=".github/logo.png" width="120" alt="veil"></p>

<p align="center"><img src="assets/logo.png" alt="Veil" width="256"></p>

[日本語](README.md) | **English**

# Veil

**Veil is the mod ABI and SDK for the Eklise client: a mod is one wasm file (`wasm32-unknown-unknown`) that runs sandboxed on both client and server. This repo has the Rust SDK, the docs and example mods.**

Veil is the **mod specification (ABI)** used by 月蝕 Eklise (a Minecraft 1.8.9 client written in Rust) and the [Umbra](https://github.com/A2SIDE-LLC/umbra) server. A mod is a single wasm file built for `wasm32-unknown-unknown`, which the game runs inside a wasmtime sandbox. This repository contains the SDK (Rust crate `mc189-mod-sdk`), the docs, and example mods. **The client is separate and private**; the Umbra server-side runner lives in the Umbra repository.

> License not decided yet (all rights currently reserved)

## Layout

| Path | Contents |
|---|---|
| `mods-sdk/` | SDK crate, templates (`templates/`), doc generator `sdkdoc.rs`, guide for AI assistants `aiguide.md` |
| `mods-sdk/hosttest/` | Test host (wasmtime) — a tool that runs the SDK against a real host to verify it |
| `docs/en/sdk/` | Docs organized by what you want to do (quickstart, guides, reference, abi, tools, faq) |
| `docs/en/spec/` | ABI design notes and finalized tables (v2, v3, v4, v5, part of v6), overview `mods-overview.md` |
| `docs/ja/`, `docs/ko/` | The same docs in Japanese and the Korean original (index: `docs/README.md`) |
| `mods-examples/` | 9 example mods: `sdkdx_demo`, `settings_demo`, `keystrokes`, `top_hat`, `mod_api_demo/{provider,consumer}`, `zoom_sprint`, `blocks_basic`, `items_basic` |
| `tools/` | `mkmod.sh` (build, check, install), `mods-check.sh` (wasm check) |

## Build

```sh
rustup target add wasm32-unknown-unknown
cd mods-examples/keystrokes
cargo build --release --target wasm32-unknown-unknown
bash ../../tools/mods-check.sh target/wasm32-unknown-unknown/release/keystrokes.wasm
```

Each example is a standalone crate that uses the SDK through the `../../mods-sdk` path. To add a mod to the game, copy the `.wasm` into the mods folder (`~/.config/mc189rs/mods/`). If this is your first time, start with `docs/en/sdk/quickstart.md`.

The `mc189 mod new/dev/build/install/check/hot/abi` commands **are part of the private client binary.** With this repository alone, use `cargo` and `tools/*.sh` as shown above.

## Implementation status

Legend: **Done** · **Partial** · **Not done** · **Unverified** (code and docs exist, but nothing has been checked on an actual game screen). Status is as of the original `merge1112` branch (2026-11-16). "Basis" gives document paths in the original repository; some of those documents also have copies in `docs/en/spec/` and `docs/en/sdk/`.

| Area | Status | Description | Basis |
|---|---|---|---|
| ABI versions | Done | The game accepts versions 1, 2, 3, 4, 5, and 7 (6 is not a version number; v6 features attach to 4 and 5 as `groups`). Within a version things are only added, and versions are never removed. SDK 0.5.0 | docs/en/sdk/abi.md |
| Reading, HUD, keys, chat, settings (v1, v2) | Done | HUD text, boxes, items, and images; key registration; chat; reading inventory, entities, and blocks; scoreboard; mod screens and vanilla buttons; typed settings tables | docs/en/sdk/guides/hud·keys·settings.md, spec/mods-v2-abi.md |
| Rendering, models, effects (v3, v4) | Partial | Bone poses, emotes, cosmetic models, skins, camera, resource packs, post-processing, particles, sounds, animation, 3D meshes (`draw3`), free-form UI (`ui2`). Most visuals and sounds still need checking in a real game (unverified); a few things such as cape physics and camera shake are not implemented | docs/state/mods-abi.md, spec/mods-v3-abi.md, mods-v4*.md |
| Entities, blocks, items (v5) | Done | Blocks, items, mobs, and recipes are registered from JSON definitions; the same wasm runs on both client and server (the registration hashes must match to connect). Server commands, events, mod packets, world state | docs/en/sdk/guides/blocks·items·mobs·server.md, spec/mods-v5.md |
| GUI, storage (v6) | Done | Block screens with slots (`container`), key-value storage (`store`), free-form drawing. Checking the screens in a real game is still pending | docs/en/sdk/guides/gui·storage.md, spec/mods-v6-*.md |
| Networking | Done | Client↔server mod packets (server→client: 16 messages / 256 KiB per tick; client→server: 8 messages / 64 KiB), mod-to-mod API calls (`modapi`) | docs/en/sdk/guides/network·modapi.md |
| Server bodies, sounds (v7) | Partial | Placing, riding, and colliding entities on the server, with budget splitting; mod sounds (.ogg); reading server packs. Built for porting a railway mod, so how well it generalizes is not yet proven | docs/en/sdk/abi.md (originally docs/lanes/mods-v7.md) |
| Permissions, approval | Partial | Mods declare the features they use in `groups`, and imports from groups not listed are rejected at link time. The game side has signing, approval (per hash), server policy, and per-mod tick budgets; groups that affect gameplay (`gameplay`, `caps`) are reviewed by a person. **The approval keys, approval lists, and policy server are not in this repository** (they belong to operations) | docs/en/sdk/abi.md, spec/mods-v4.md (originally mods-v6.md, modapprove.md) |
| SDK tools | Partial | `mc189 mod new/build/install/dev/check/hot/abi` and hot reload (content mods are not swapped while connected). The commands are in the private client. Showing notifications in the game window and building on Windows are unverified | docs/en/sdk/tools.md |
| Stability | Partial | SDK 0.x: a minor version bump may add a new ABI version or break the Rust API. Features around versions 6 and 7, and `net` in `groups` (reserved), may change. Which group `srvdata`, `srvevent`, and `net` belong to in the docs is unverified | docs/en/sdk/abi.md |
| Known gaps | — | Part of the cape texture loader, camera shake, mods controlling where the player looks; on-screen checks of some cross-mod conventions (`p4`); gameplay-type input cannot be used without approval | docs/state/mods-abi.md |

## Good to Know

- `docs/en/spec/` holds design documents taken from the development history, so internal work terms such as "lane" and "integ" and references to documents not in this repository remain. `docs/en/sdk/` and the source code are the reference.
- `mods-sdk/hosttest`: the 6 tests that use the examples in this repository pass (build the examples to wasm first); the 32 tests that need example mods not in this repository are marked `#[ignore]`.

## License

License not decided yet (all rights currently reserved)
