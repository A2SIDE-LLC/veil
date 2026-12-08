# Common Blockers

## Build

**`std` not found / no `format!`, `String`, `Vec`**
Mods run as `#![no_std]` + `extern crate alloc;`. Import what you use.

```rust
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
```

`vec!` also needs `use alloc::vec;`. `String::from` and `to_string` need `ToString` (`use alloc::string::ToString;`).

**No `f32::sin`, `cos`, `sqrt`, `powf`, `floor`, `round`**
`no_std` lacks these float methods (`abs`, `min`, `max`, `clamp` work). Instead use: `pose::sin`/`cos`/`sqrt` (f32), `ui2::ease::*`, or write your own approximation (the 7th-order Taylor series in the `fx_spell` example). Formatting like `{:.1}` works.

**`can't find crate for std` / target errors**
`rustup target add wasm32-unknown-unknown`. Build with `cargo build --target wasm32-unknown-unknown --release`.

**cargo tries to pull in a parent workspace**
`Cargo.toml` needs an empty `[workspace]` line. All examples have it.

**Error about mismatched `mc189_mod!`/`mc189_mod_v5!` arguments**
The argument order is fixed (`mc189_mod_v5!` is `id, name, version, description, authors, groups, side, common, client, server_tick, block_hook, client_te, item_hook, ent_hook, server_init, event, net_recv, container_hook, container_draw`). For `mc189_mod!` with `abi = 4`, the order of `caps`, `groups`, and `depends` is also fixed (`groups` after `authors`, `depends` last). Don't put `"` or `\` inside strings in the macro.

**You want to use `static mut`**
Don't. Keep state in mod struct fields. If there's no struct, as in the v5 template, use `core::sync::atomic` or `store`.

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
This is expected. v5 content is isrv-only. Mods for v1–v4 that only change visuals run anywhere.

## Allowed and Forbidden

The principle of this project is: **do not build features that give a gameplay advantage.** What's forbidden isn't "functions you must not call" — it's **functions that simply don't exist.** If a wasm imports a nonexistent function, the game refuses to load it, and `mods-check.sh` fails too. For the full description and rationale, `docs/mods.md` **Chapter 7 "Allowed and Forbidden, and Why"** is the authority (unchanged). Only a summary follows.

Three things that don't exist:

1. **Sending arbitrary packets directly.** What exists: `chat::send` (like a human typing, 1 per second), `ctl::action` (one key press = one action), and `channel_send` only on channels opened by the server. Receiving is read-only.
2. **Automatic clicking, aiming, or movement without real key input.** Autoclickers, aimbots, and auto-place cannot be built. `set_hold` (toggle sprint/sneak) and `freelook` (screen camera only) do exist.
3. **Drawing through blocks.** `world::line`, `bbox`, and `text` always perform depth testing.

Other things that don't exist: changing physics or hit-detection values such as reach, hitbox size, or speed; widening FOV (zoom only); reading entities outside the render range.

The API can't block everything, so this is left to creators. Read APIs read blocks and entities behind walls too. Don't build mods that display read values on the HUD to act as ore finders or radars.

**The same principle applies from v3 onward.** Models, animations, cameras, and sounds are render-only; hitboxes, collisions, and positions sent to the server are exactly the vanilla ones. Content (items, GUIs, vehicles, blocks, mobs) is **defined and judged by the server.**

**Copyright.** Copying ideas (the kind of thing) is fine. Make models, textures, sounds, and text **yourself.** Don't include PNGs, models, or sounds from other mods, games, or clients, and don't bundle vanilla Minecraft assets (borrow vanilla visuals and sounds by name only). Don't use someone else's skin PNG in `skin_override`.

## For Use on Public Servers (Review)

- Auto-approved: mods that use only the `base`, `fx`, `render`, `ui`, and `store` groups and don't use `chat::send`, `ctl::channel_send`, or `ctl::freelook`.
- Requires human review: the `content`, `server`, `container` groups; input/send functions (`set_hold`, `action`, `freelook`, `chat::send`, `channel_send`); `caps`; `gameplay`.
- Mods you make yourself run immediately in singleplayer and on servers that allow them.

## Where to Read More

- Design background and tables: `docs/en/spec/mods-v5.md` (block/item/mob JSON), `mods-v6-container.md`, `mods-v6-server.md`, `mods-v6-ui.md`, `mods-v7.md`.
- Examples: `mods-examples/`. To check what you've built: `tools/mods-check.sh`; to install: `tools/mkmod.sh`.
