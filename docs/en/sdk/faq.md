# Common Blockers

## Build

**`std` not found / no `format!`, `String`, `Vec`**
Mods are `#![no_std]`. Two lines at the top are enough.

```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
```

`prelude` gives you `format!`, `vec!`, `String`, `Vec`, `Box`, `ToString` and `ToOwned`. You don't need `extern crate alloc;` (you may still write it like the old examples — using both doesn't clash). For things not in `prelude` (`BTreeMap`, etc.), write `extern crate alloc;` and `use alloc::collections::BTreeMap;`.

**No `f32::sin`, `cos`, `sqrt`, `powf`, `floor`, `round`**
`no_std` lacks these float methods (`abs`, `min`, `max`, `clamp` work). Instead use: `pose::sin`/`cos`/`sqrt` (f32), `ui2::ease::*`, or write your own approximation (the 7th-order Taylor series in the `fx_spell` example). Formatting like `{:.1}` works.

**`can't find crate for std` / target errors**
`rustup target add wasm32-unknown-unknown`. Build with `cargo build --target wasm32-unknown-unknown --release`.

**cargo tries to pull in a parent workspace**
`Cargo.toml` needs an empty `[workspace]` line. All examples have it.

**`veil_mod!: 칸 \`…\` 를 못 읽었다` error** (could not read field `…`)
A field name is wrong, the same field is written twice, or the value has the wrong shape. Text is `"…"`, lists are `["…", …]`, and functions, types and constants are written by name only (`main: M,`, `block_hook: on_block,`). The available fields are in [abi.md](abi.md), "`veil_mod!` fields".

**`veil_mod!: … abi 5 나 7 이다` / `할 일이 없다` error** (… must be abi 5 or 7 / nothing to do)
You used block, item or server fields but wrote `abi: 1..4`, or there is neither `main` nor any server field. Delete the `abi:` field and the macro picks the right version.

**Error about mismatched `mc189_mod!`/`mc189_mod_v5!` arguments (old way)**
The old macros have a fixed argument order (`mc189_mod_v5!` is `id, name, version, description, authors, groups, side, common, client, server_tick, block_hook, client_te, item_hook, ent_hook, server_init, event, net_recv, container_hook, container_draw`). For `mc189_mod!` with `abi = 4`, the order of `caps`, `groups`, and `depends` is also fixed (`groups` after `authors`, `depends` last). If the order is a bother, move to `veil_mod!` — the field names are the same (`:` instead of `=`) and the order is free. Don't put `"` or `\` inside strings in the macro.

**You want to use `static mut`**
Don't. Keep client state in fields of the `main:` type (the mod struct). Server-field functions (`server_tick`, `event`, hooks) have no struct, so use `core::sync::atomic` or `store`.

**`Event` `match` compiles but breaks later**
New `Event` variants keep getting added, so always include `_ => {}`.

## Loading and Execution

**Mod doesn't appear in the list / red "Load failed"**
1. Start with `bash tools/mods-check.sh <file>.wasm`. It shows mod info, exports, ABI version, and imports.
2. Check whether that id is in `disabled.json`, and whether `state.json` says `{"enabled": false}` (enable it in the Mods screen).
3. Check the ABI version ([abi.md](abi.md)). Make sure `groups` lists every group you use.

**Fixed it but still old behavior**
With `mc189 mod dev` on, changes apply automatically on save ([tools.md](tools.md)). Otherwise use "Reload" in the Mods screen. If still the same, clear the compile cache (`rm -rf ~/.cache/mc189rs/mods/`).

**Mod turned off by itself**
Start by reading the reason shown in the notification. For panics, it looks like `패닉(file:line:col: message)으로 — function (export 안)` (see "Reading panic notifications" in [tools.md](tools.md)). If no function name appears, use `strip = "debuginfo"`; if the message is static text, use the `panic-message` feature. Other causes: exceeding the time limit (usually 5–6 ms per call, 100 ms for `init`) or memory limit (64 MiB), or a trap. The reason appears in chat and in the `[mod:<id>]` log. Don't create new `Vec`/`String` every frame in `hud`, `world`, or `ScreenDraw`. Read APIs such as `ents::entities` and `world::blocks` once per tick and keep the result.

**`keys::register` was called outside `init` and the mod was turned off**
It only works inside `init`.

**`ctl::action` returns false**
You're not inside a real key-press event handler, or that press was already consumed once.

**`world::blocks` returns -1/None**
The region exceeded 64 on a side or a height of 256. Each call takes about 3.4 ms, so don't read the maximum region every frame.

## Server · Content

**On connect: "mod version differs from the server"**
The client and server wasm (sha256) differ, or the `common` registration differs between the two. Do not branch on conditions inside `common`.

**Server functions do nothing / return -1**
Called outside hooks, `server_tick`, or `event`. Only registration calls work in `server_init`.

**Blocks and items don't show on a normal server (Paper etc.)**
This is expected. Veil v5 content is Umbra-only. Veil v1–v4 mods that only change visuals run anywhere.

## Allowed and Forbidden

The principle is: **do not build features that give a gameplay advantage.** What's forbidden isn't "functions you must not call" — it's **functions that simply don't exist.** The authoritative document is [rules.md](rules.md). Summary:

1. **Sending arbitrary packets directly** — doesn't exist. What exists: `chat::send` (like a human typing, 1 per second), `ctl::action` (one key press = one action), and `channel_send` only on channels opened by the server. Receiving is read-only.
2. **Automatic clicking, aiming, or movement without real key input** — doesn't exist. `set_hold` (toggle sprint/sneak) and `freelook` (screen camera only) do exist.
3. **Drawing through blocks** — doesn't exist. `world::line`, `bbox`, and `text` always perform depth testing.

Changing hit-detection values such as reach, hitbox size, or speed, widening FOV (zoom only), and reading entities outside the render range don't exist either. Read APIs read blocks and entities behind walls too, so don't build mods that display read values on the HUD to act as ore finders or radars. Make models and assets yourself (copyright, [rules.md](rules.md) 7).

## For Use on Public Servers (Review)

- Auto-approved: mods that use only the `base`, `fx`, `render`, `ui`, and `store` groups and don't use `chat::send`, `ctl::channel_send`, or `ctl::freelook`.
- Requires human review: the `content`, `server` (including the server functions `srvdata`, `srvevent` and mod packets `net` — functions such as command execution, op and explosions live here) and `container` groups; input/send functions (`set_hold`, `action`, `freelook`, `chat::send`, `channel_send`); `caps`; `gameplay`.
- Mods you make yourself run immediately in singleplayer and on servers that allow them.

## Where to Read More

- Design background and tables: `docs/en/spec/mods-v5.md` (block/item/mob JSON), `mods-v6-container.md`, `mods-v6-server.md`, `mods-v6-ui.md`, `mods-v7.md`.
- Examples: `mods-examples/`. To check what you've built: `tools/mods-check.sh`; to install: `tools/mkmod.sh`.
