# Mod SDK Documentation

A mod for 月蝕 (mc189rs) is a **single wasm file**. Build it in Rust targeting `wasm32-unknown-unknown`, drop it in the mod folder, and the game runs it inside a sandbox. This documentation is organized around **what you want to do**.

If this is your first time, start with [quickstart.md](quickstart.md). Three lines — `mc189 mod new` → `cd` → `mc189 mod dev` — and your first mod appears on screen.

## Find by what you want to do

| What you want to do | Document | Macro · ABI |
|---|---|---|
| Draw text, boxes, or cards on screen | [guides/hud.md](guides/hud.md) | `mc189_mod!` |
| Register keys and receive key events | [guides/keys.md](guides/keys.md) | `mc189_mod!` |
| Let users change settings (`settings::Table`) | [guides/settings.md](guides/settings.md) | `mc189_mod!` |
| Create new blocks | [guides/blocks.md](guides/blocks.md) | `mc189_mod_v5!` |
| New items, tools, food, recipes | [guides/items.md](guides/items.md) | `mc189_mod_v5!` |
| Create new mobs | [guides/mobs.md](guides/mobs.md) | `mc189_mod_v5!` |
| Open windows (screens, machine GUIs) | [guides/gui.md](guides/gui.md) | Both |
| Particles, sounds, screen effects, post-processing | [guides/effects.md](guides/effects.md) | `abi = 4` |
| Hats, wings, poses, skins, capes, animations | [guides/models.md](guides/models.md) | `abi = 3` |
| Raise the camera or use zoom | [guides/camera.md](guides/camera.md) | `abi = 2~3` |
| Handle commands, events, and world state on the server | [guides/server.md](guides/server.md) | `mc189_mod_v5!` |
| Exchange data between client and server | [guides/network.md](guides/network.md) | Both |
| Store values | [guides/storage.md](guides/storage.md) | Both |
| Call functions from other mods | [guides/modapi.md](guides/modapi.md) | `abi = 3` |

## Reference

- [tools.md](tools.md): `mc189 mod` command table, templates, hot reload, how to read panic notifications.
- [reference.md](reference.md): Function lists per module. Same content as what `mods-sdk/sdkdoc.rs` extracts from source.
- [abi.md](abi.md): Differences between ABI versions (v1~v7), choosing which one to use now, SDK version table and promises.
- [faq.md](faq.md): Common sticking points, `no_std`, and what can't be built (allowed vs. forbidden).
- The old integrated doc `docs/mods.md` is written in the order of ABI history. It remains the authoritative reference for allowed vs. forbidden (chapter 7).

## About the code snippets

- The code in this document is one of two things. **(1)** Excerpts taken from actual examples in `mods-examples/<name>/src/lib.rs` (verified to match the source, and those examples build). **(2)** Complete mods written for this document (actually built on the build server targeting `wasm32-unknown-unknown` and passed through `tools/mods-check.sh`).
- Parts that could not be verified are marked "Unverified" in the text.
- If the source and this document differ, the source is correct. When the SDK changes, `reference.md` must be regenerated.
