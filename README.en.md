<p align="center"><img src="assets/logo.png" alt="Veil" width="256"></p>

[日本語](README.md) | **English** | [한국어](README.ko.md)

# Veil

**Veil is the mod ABI and SDK for the Eklise client: a mod is one wasm file (`wasm32-unknown-unknown`) that runs sandboxed on both client and server. This repo has the Rust SDK, the docs and example mods.**

月蝕 Eklise is a Minecraft 1.8.9 client written in Rust, and the [Umbra](https://github.com/A2SIDE-LLC/umbra) server uses the same spec. The sandbox is wasmtime and the SDK is the Rust crate `mc189-mod-sdk`. **The client is separate and private**; the Umbra server-side runner lives in the Umbra repository.

> License: MIT or Apache-2.0. See [License](#license).

## Layout

| Path | Contents |
|---|---|
| `mods-sdk/` | SDK crate, templates (`templates/`), doc generator `sdkdoc.rs`, guide for AI assistants `aiguide.md` |
| `mods-sdk/hosttest/` | Test host (wasmtime) — a tool that runs the SDK against a real host to verify it |
| `docs/en/sdk/` | Docs organized by what you want to do (quickstart, guides, reference, abi, tools, faq), what is allowed and forbidden `rules.md`, developer keys `devkey.md` |
| `docs/en/spec/` | ABI design notes and finalized tables (v2, v3, v4, v5, part of v6), overview `mods-overview.md` |
| `docs/ja/`, `docs/ko/` | The same docs in Japanese and the Korean original (index: `docs/README.md`) |
| `mods-examples/` | 10 example mods (all written with the old macros `mc189_mod!`/`mc189_mod_v5!`): `sdkdx_demo`, `settings_demo`, `keystrokes`, `top_hat`, `mod_api_demo/{provider,consumer}`, `zoom_sprint`, `blocks_basic`, `items_basic`, `item_variants` |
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

Legend: **Done** · **Partial** · **Not done** · **Unverified** (code and docs exist, but nothing has been checked on an actual game screen). Status is as of `merge1112` (198ba35d, 2026-12-11) in the original repository. "Basis" gives document paths in the original repository; some of those documents also have copies in `docs/en/spec/` and `docs/en/sdk/`. `docs/state/mods-abi.md` is a document as of 2026-10-26 and does not include later changes (treat rows based on it as unverified).

| Area | Status | Description | Basis |
|---|---|---|---|
| ABI versions | Done | The game accepts versions 1, 2, 3, 4, 5, and 7 (6 is not a version number; v6 features attach to 4 and 5 as `groups`). Within a version things are only added, and versions are never removed. SDK 0.5.2 | docs/en/sdk/abi.md |
| Mod declaration macro | Done | The new macro `veil_mod!` declares HUD, block, and server code in one place and picks the version (4 or 5) from the fields you fill in. Start with the single line `use mc189_mod_sdk::prelude::*;`. The wasm it produces has the same shape as the old macros', and the old `mc189_mod!`/`mc189_mod_v5!` still work. The 10 examples in this repository are still written with the old macros | docs/en/sdk/abi.md, quickstart.md |
| Reading, HUD, keys, chat, settings (v1, v2) | Done | HUD text, boxes, items, and images; key registration; chat; reading inventory, entities, and blocks; scoreboard; mod screens and vanilla buttons; typed settings tables | docs/en/sdk/guides/hud·keys·settings.md, spec/mods-v2-abi.md |
| Rendering, models, effects (v3, v4) | Partial | Bone poses, emotes, cosmetic models, skins, camera, resource packs, post-processing, particles, sounds, animation (including `animlib`), 3D meshes (`draw3`, version 4), free-form UI (`ui2`). Most visuals and sounds still need checking in a real game (unverified); a few things such as cape physics and camera shake are not implemented (per a document as of 2026-10-26; later state unverified) | docs/state/mods-abi.md, spec/mods-v3-abi.md, mods-v4*.md |
| Entities, blocks, items (v5) | Done | Blocks, items, mobs, and recipes are registered from JSON definitions; the same wasm runs on both client and server (the registration hashes must match to connect; your own mod with the same id but different content is swapped for the server's version for that connection). Server commands, events, mod packets, world state | docs/en/sdk/guides/blocks·items·mobs·server.md, spec/mods-v5.md |
| GUI, storage (v6) | Done | Block screens with slots (`container`), key-value storage (`store`), free-form drawing. Checking the screens in a real game is still pending | docs/en/sdk/guides/gui·storage.md, spec/mods-v6-*.md |
| Networking | Done | Client↔server mod packets (server→client: 16 messages / 256 KiB per tick; client→server: 8 messages / 64 KiB), mod-to-mod API calls (`modapi`; refused with `E_PERM` (8) when outside permissions; public functions via `mc189_public!`) | docs/en/sdk/guides/network·modapi.md |
| Server bodies, sounds (v7) | Partial | Placing, riding, and colliding entities on the server, with budget splitting; mod sounds (.ogg); reading server packs. Built for porting a railway mod, so how well it generalizes is not yet proven | docs/en/sdk/abi.md (originally docs/lanes/mods-v7.md) |
| Permissions, approval | Partial | Mods declare the features they use in `groups`, and imports from groups not listed are rejected at link time. The game side has signing, approval (per hash), server policy, and per-mod tick budgets; groups that affect gameplay (`gameplay`, `caps`) and `server` are reviewed by a person. Developer keys let you test a mod in progress on ordinary servers (issued by operations). **The approval keys, approval lists, policy server, and developer key issuing are not in this repository** (they belong to operations). `rules.md` is the reference for what is allowed and forbidden | docs/en/sdk/abi.md·rules.md·devkey.md, spec/mods-v4.md (originally mods-v6.md, modapprove.md) |
| SDK tools | Partial | `mc189 mod new/build/install/dev/check/hot/abi` and hot reload (content mods are not swapped while connected). The commands are in the private client. Showing notifications in the game window and building on Windows are unverified | docs/en/sdk/tools.md |
| Stability | Partial | SDK 0.x: a minor version bump may add a new ABI version or break the Rust API. Features around versions 6 and 7, and `net` in `groups` (reserved), may change. `srvdata`, `srvevent`, and `net` (mod packets) are now in the `server` group (human review). The version and side of `mc_input`, `mc_p4`, `mc_srv_anim`, and `mc_plugin` (server plugins) are unverified in the docs too | docs/en/sdk/abi.md |
| Known gaps | — | Part of the cape texture loader, camera shake, mods controlling where the player looks; on-screen checks of some cross-mod conventions (`p4`); gameplay-type input cannot be used without approval (per a document as of 2026-10-26; later state unverified) | docs/state/mods-abi.md |

## Good to know

- `docs/en/spec/` holds design documents taken from the development history (originally `docs/lanes/`), so internal work terms such as "lane" and "integ" and references to documents not in this repository remain. `docs/en/sdk/` and the source code are the reference.
- `mods-sdk/hosttest`: the 6 tests that use the examples in this repository pass (build the examples to wasm first); the 33 tests that need example mods not in this repository are marked `#[ignore]`.

## License

Licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

- Mods built with this SDK may use any license, including proprietary ones.
- The Veil and Eklise names and logos (`assets/`) are all rights reserved by A2SIDE LLC.
- See [NOTICE.md](NOTICE.md) for details.

---

<p align="center">
  <sub>Developed by</sub><br>
  <a href="https://a2side.com"><img src="assets/a2side.png" alt="A2SIDE" width="200"></a>
</p>
