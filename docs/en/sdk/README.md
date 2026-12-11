# Veil Mod SDK Documentation

A mod for 月蝕 (mc189rs) is a **single wasm file**. Build it in Rust targeting `wasm32-unknown-unknown`, drop it in the mod folder, and the game runs it inside a sandbox. This documentation is organized around **what you want to do**.

> **These are not Java Edition mods.** Forge, Fabric, Quilt, Bukkit, Spigot and Paper plugins, Java (`.java`) and Gradle are not used, and they do not run on 月蝕. The only language is Rust (`#![no_std]`, `mc189_mod_sdk`). When you ask an AI to write a mod, include this line too and it will produce far less stray Java code.

If this is your first time, start with [quickstart.md](quickstart.md). Three lines — `mc189 mod new` → `cd` → `mc189 mod dev` — and your first mod appears on screen. 日本語: [../../ja/sdk/README.md](../../ja/sdk/README.md) · 한국어 (original): [../../ko/sdk/README.md](../../ko/sdk/README.md).

To test your mod on ordinary servers, see [devkey.md](devkey.md) (developer keys).

## Names

| Name | Meaning |
|---|---|
| **月蝕** (Gesshoku, English **Eklise**) | The name for this game (client), server and launcher together. Used in the window title, the launcher and promotion |
| **mc189** / **mc189rs** | The repository and executable name of the same thing. It is a 1:1 Rust port of the Minecraft 1.8.9 client, hence the name. Commands are `mc189 …` |
| **Veil** | The spec (ABI) through which mods attach to the game and server. ABI versions `mc_abi` 1, 2, 3, 4, 5 and 7 exist ([abi.md](abi.md)) |
| **Umbra** | The 月蝕 server. Its in-repo name is **isrv** (`server/isrv`). Single player also runs Umbra internally. Blocks, items, mobs and server code run here |
| `mc189-mod-sdk` | This SDK crate. `mc189_mod_sdk` in code |
| `veil_mod!` | The macro that declares a mod (the new way; one macro does everything) |
| `mc189_mod!`, `mc189_mod_v5!` | The two old macros. They still work ([abi.md](abi.md), "Old way") |
| **gesshoku** | Romanization of 月蝕. It remains in plugin channel names (`gesshoku:content`, etc.) |

## Find by what you want to do

Everything is done with the same macro, `veil_mod!`. The right column shows the field you write in `veil_mod!` and the ABI version the macro picks.

| What you want to do | Document | Field · ABI |
|---|---|---|
| Draw text, boxes, or cards on screen | [guides/hud.md](guides/hud.md) | `main` · 4 |
| Register keys and receive key events | [guides/keys.md](guides/keys.md) | `main` · 4 |
| Let users change settings (`settings::Table`) | [guides/settings.md](guides/settings.md) | `settings` · 4 |
| Create new blocks | [guides/blocks.md](guides/blocks.md) | `content`, `block_hook` · 5 |
| New items, tools, food, recipes | [guides/items.md](guides/items.md) | `content`, `item_hook` · 5 |
| Create new mobs | [guides/mobs.md](guides/mobs.md) | `content`, `ent_hook` · 5 |
| Open windows (screens, machine GUIs) | [guides/gui.md](guides/gui.md) | `main` or `container_*` |
| Particles, sounds, screen effects, post-processing | [guides/effects.md](guides/effects.md) | `main` · 4 |
| Hats, wings, poses, skins, capes, animations | [guides/models.md](guides/models.md) | `main` · 4 (3 is enough) |
| Raise the camera or use zoom | [guides/camera.md](guides/camera.md) | `main` · 4 |
| Handle commands, events, and world state on the server | [guides/server.md](guides/server.md) | `server_init`, `event` · 5 |
| Exchange data between client and server | [guides/network.md](guides/network.md) | `net_recv` + server fields · 5 |
| Store values | [guides/storage.md](guides/storage.md) | Both |
| Call functions from other mods | [guides/modapi.md](guides/modapi.md) | `main` · 4 |
| HUD and blocks (or server commands) in one mod | [abi.md](abi.md) | `main` + `content` (server fields) · 5 |

Examples are in `mods-examples/` (this repository has 9; see the "Layout" table in the repository README). The examples written the new way (`veil_mod!`) — `easy_hud`, `easy_block`, `easy_server` — are not in this repository yet.

## Reference

- [tools.md](tools.md): `mc189 mod` command table, templates, hot reload, how to read panic notifications.
- [reference.md](reference.md): Function lists per module. Same content as what `mods-sdk/sdkdoc.rs` extracts from source.
- [abi.md](abi.md): ABI versions (v1~v7) and how the macro picks one, the old macros, the SDK version table and promises.
- [rules.md](rules.md): **What is allowed and forbidden, and why** (the authoritative document).
- [faq.md](faq.md): Common sticking points, `no_std`, reading error messages.
- The old integrated doc `docs/en/spec/mods-overview.md` is a low-level record (import names, struct offsets) written in the order of ABI history. You don't need it to build new mods.

## MCP tools for building mods with AI (`eklise-mods`)

The launcher's local MCP server (`gesshoku mcp`) provides the tools below so that AI tools can build and test mods only inside a project (mods that change hit detection or input are not built).

| Tool | What it does |
|---|---|
| `read_guide` | Mod-building guide, docs index, and the full summary table with `topic="sdk"` |
| `list_sdk_files` · `read_sdk_file` | Browse the SDK source shipped with the launcher |
| `list_examples` · `read_example` | List example mods and read their source |
| `list_projects` · `create_project` | List mod projects, create a new one |
| `list_files` · `read_file` · `write_file` · `delete_file` | Read, write and delete files inside the project (`src/**.rs`, `assets/**`, `README.md`) |
| `build` · `build_errors` · `permissions` | Offline `wasm32` build, error check, permission group summary |
| `preview` | Points to the launcher's "Check in game" |
| `install` | Installs the built mod into the "My mods" folder (unapproved) |
| `run_test` | Builds and installs the mod, starts the game **headless** in a single-player world, and returns whether it loaded, the mod log/errors and screenshots (path and MCP image) (`id`, `world?`, `secs?` default 20 max 120, `shots?`) |
| `toolchain` | Checks whether `cargo` and `wasm32-unknown-unknown` are installed |

## About the code snippets

- The code in this document is one of two things. **(1)** Excerpts from actual examples in `mods-examples/<name>/src/lib.rs` (marked `<!-- src:… -->`; those examples are built by `tools/sdk-check.sh` in the original repository — that tool is not in this repository). **(2)** Complete mods written for this document (marked `<!-- snip:… -->`; `tools/sdk-snips.py` in the original repository (not in this repository) builds all of them for `wasm32-unknown-unknown` and passes them through `tools/mods-check.sh`).
- Parts that could not be verified are marked "Unverified" in the text.
- If the source and this document differ, the source is correct. When the SDK changes, `reference.md` must be regenerated.
