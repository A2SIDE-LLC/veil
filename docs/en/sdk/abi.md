# Veil versions and which one to use

A Veil (mod spec) version is what a mod reports for itself through `mc_abi()`. If you use the new `veil_mod!` macro you **don't need to know the version** — see "The macro picks the version" below. The game accepts **1, 2, 3, 4, 5 and 7** (`ABI_VERSIONS` in `tools/mods-check.sh`, `mc189 mod abi`). 6 is not a version number. The features added in v6 are used by version 4 and 5 mods through `groups`.

There are two rules.

1. **Using a function from a higher version than your own makes the load fail.** `mods-check.sh` fails for the same reason. Example: a mod written with the old `mc189_mod!` without `abi` (v1) must not use `ctl::set_zoom` (v2).
2. A higher version can use **all** functions of lower versions as they are. A lower-version mod keeps running on a higher-version game.

## The macro picks the version

With the new `veil_mod!` you don't have to write a version. The macro decides from the fields you write.

| Fields written | Version the macro picks | Why |
|---|---|---|
| Only `main` (client body) | **4** | The lowest version that can use every client feature (HUD, keys, inventory, entities, poses, models, camera, fx, render, anim, ui2, modapi) |
| Any of `content`, `common`, `client`, `server_init`, `server_tick`, `event`, `net_recv`, `*_hook`, `container_*` | **5** | Blocks, items, mobs and server code must be one client+server wasm (the v5 frame). `main` can be used together |
| The above + server body (`body`), mod sounds (`sound`), server pack (`srvpack`) | Write `abi: 7` | The macro cannot see inside function bodies. If you leave it out, `mods-check` and the game tell you "set mc_abi to 7" |

To set the version yourself, write the `abi: N` field (1, 2, 3, 4, 5 or 7). If you want to ship a HUD mod as version 1 like before, write `abi: 1`. A higher version can use all lower-version functions and the game never removes a version it accepts, so leaving it at 4 or 5 costs nothing. If you use a function above your version, `mc189 mod build` and `tools/mods-check.sh` tell you which function belongs to which version and which field to fix.

<!-- snip:veil_hello -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
struct M;
impl Mod for M {
    fn init() -> Self {
        subscribe(sub::HUD);
        M
    }
    fn hud(&mut self, _p: f32, _gw: u32, _gh: u32) {
        hud::text(4.0, 4.0, 0xFFFF_FFFF, true, "안녕");
    }
}

veil_mod! {
    id: "hello",
    name: "Hello",
    version: "0.1.0",
    main: M,        // 판 4 (abi 칸 없음)
}
```

### `veil_mod!` fields

Field order is free. If a name is wrong or written twice, the compile error names that field.

| Field | Meaning |
|---|---|
| `id`, `name`, `version` | **Required**. id is `[a-z0-9_]{1,32}` |
| `description`, `authors` | Empty if omitted |
| `main: Type` | Client body implementing the `Mod` trait (`init`, `tick`, `hud`, `event`, `world`, `input`, `shutdown`) |
| `abi: N` | Set the version directly |
| `groups: [..]` | Permission groups (table below). Required if you use `ui`, `container`, `store` or `gameplay` |
| `caps: [..]`, `depends: [..]`, `side: ".."`, `category: ".."` | Manifest fields as they are |
| `settings: table` | Hub settings table (a `settings::Table` constant or JSON text) — same as `mc189_settings!` |
| `hud_parts: ["id" = "name", …]` | Pieces for the HUD layout editor — same as `mc189_hud_parts!` |
| `res: ["a.png" => include_bytes!(..), …]` | Resource bundle — same as `mc189_res!` |
| `content: table` | A `decl::Content` constant. The macro does registration, models and compile-time checks (you no longer write `mc189_content!`, `CONTENT.common()`, `client()` separately) |
| `common: f`, `client: f` | To plug in an extra registration function (both sides) or model function (client only) |
| `server_init`, `server_tick`, `event`, `net_recv` | Server start, server tick, server event bus, receiving mod packets |
| `block_hook`, `item_hook`, `ent_hook`, `client_te`, `container_hook`, `container_draw` | Block, item, mob, tile-byte and container hooks |

The wasm `veil_mod!` produces has **the same shape** as what the old macros produce (same export names and signatures, same `mc189-mod` JSON fields). Nothing changed on the game side.

## Old way: `mc189_mod!` and `mc189_mod_v5!`

Older mods and most examples are written with the two macros below. **They still work and will not be removed.** Use `veil_mod!` only for new mods.

| What you want | Version | Old macro |
|---|---|---|
| HUD text and boxes, keys, chat, settings, your own state (`player`, `client`) | 1 (omit `abi`) | `mc189_mod!(M, id = …)` |
| Reading inventory, entities, blocks; scoreboard; vanilla item icons; zoom and freelook; mod screens; channels | 2 | `mc189_mod!(M, abi = 2, …)` |
| Bone poses, cosmetic models, skins and capes, camera, resource bundles (`mc189_res!`), content channels, mod-to-mod API | 3 | `abi = 3` |
| Particles, sounds, beams (`fx`), post-processing (`render`), skeletal animation, `ui2`, `groups`, `depends`, `draw3`, input (`input`) | 4 | `abi = 4` (declare groups with `groups`) |
| Blocks, items, mobs, server code, containers, storage, server events, mod packets | 5 | **`mc189_mod_v5!`** (omit `abi` = 5) |
| Server body (`body`: placing, mounting, collision), mod sounds (`sound`), reading server packs (`srvpack`) | 7 | `mc189_mod_v5!(abi = 7, …)` |

Differences between the old and new way:

- The old way has two branches. `mc189_mod!` uses the `Mod` trait; `mc189_mod_v5!` plugs in functions by name without the `Mod` trait. So to put a HUD and blocks in one mod you had to export `mc_tick` and `mc_hud` by hand in the v5 frame. `veil_mod!` takes `main` and `content` together.
- The old macros have a fixed field order (`groups` after `authors`, `depends` last, v5 requires `common`, and so on). `veil_mod!` takes any order and does not need `common`.
- The old way writes `extern crate alloc;` and `use alloc::format;`, `use alloc::string::String;` … after `#![no_std]`. The new way is one line, `use mc189_mod_sdk::prelude::*;`. The old macros can also be used with `prelude`.

## What each version added

### v1

`log`, `subscribe`, `now_ms`, `player`, `client`, `hud::text/rect/text_width`, `chat::show/send`, `config::get/set`, `keys::register/is_down`. Events: chat received, keys, GUI opened, join, leave, title screen. Tick and HUD are `Mod::tick` and `hud`.

### v2

`inv` (inventory, effects, equipment), `ents` (entities), `world` (block reads, world-space lines, boxes, text), `board` (scoreboard, tab list), `ctl` (zoom, freelook, sounds, sending on channels), `ui` (mod screens, vanilla buttons, sliders), `hud::item/image`. Events: packet received (read-only), mod screen draw/mouse/key/close, plugin channel received, settings opened. `Mod::world`. The connected-version query `ver::game()` is also 2 or higher.

### v3

`pose` (bone poses, emotes), `model` (models, attaching cosmetics, skins, entity models), `cam` (camera, looping sounds), `content` (reading server content channels), `modapi` (mod-to-mod API), `res` (resource bundles). All **visual only**.

### v4

`fx`, `render`, `anim`, `caps` (permission features — linked only with permission), `ui2`, `ev` (ExtendVERSION helpers), `draw3`. The manifest gained `groups`, `depends` and `caps`. In `mc189_mod!`, `abi = 4` accepts them.

### v5

`reg`, `block`, `item`, `ent` (registration and models) and on the server side `srv`, `srvblock`, `srvitem`, `srvent`. The frame changes to `mc189_mod_v5!`. The same wasm runs on client and server. The registration hash must match on both sides to connect.

### v6 (no version number; features attached to 5 and 4)

- `ui2`: free drawing. Version 4, `ui` in `groups`.
- `container`, `store`: block windows with slots, key-value storage. Version 5, `container` and `store` in `groups`.
- `srvdata`, `srvevent`, `net`: server state, event bus, mod packets. Version 5, `server` in `groups` (human review).
- `input`: general input primitives (`gameplay` in `groups`, human review).
- `groups` declaration: list the permission groups of the modules you use in the manifest. If you declare it, list **everything you use**. If anything is missing, linking is refused. If you don't declare it, the mod is treated as using only the v1~v5 groups (`base`, `fx`, `render`, `caps`, `content`, `server`). `ui`, `container`, `store`, `gameplay` and `net` must be declared.

### v7

`body` (on the server: placing and mounting entities, checking collision-box overlaps, splitting long work within a budget), `sound` (client: play a mod .ogg once or looped), `srvpack` (reading server mod pack zips). Only `mc189_mod_v5!(abi = 7, …)` can do this. `mc189_mod!` does not accept `abi = 7`. If an `abi = 5` mod uses a v7 function, the load is refused (`mc_abi 를 7 로` — "set mc_abi to 7").

## Import module × version table

For each import module a mod uses: the lowest version and where it runs. Using one with a lower `mc_abi` than this table makes the load fail. Calling a "client" module on the server (Umbra) traps, and calling a "server" module on the client traps (linking succeeds on both sides — the same wasm runs on both).

| Import module | SDK module | Lowest version | Runs on | Group |
|---|---|---|---|---|
| `mc` (v1 functions) | `hud`, `keys`, `chat`, `config`, `player`, `client` | 1 | Client (`mc.log` and `config_get`, `config_set` also on the server) | base |
| `mc` (v2 functions) | `inv`, `ents`, `world`, `board`, `ctl`, `ui`, `ver` | 2 | Client | base |
| `mc` (v3 functions) | `pose`, `model`, `cam`, `content`, `modapi`, `res` | 3 | Client | base |
| `mc_anim` | `animlib` | 1 (all versions) | Client | base |
| `mc_fx`, `mc_render`, `mc_ui2`, `mc_draw3` | `fx`, `render`, `ui2`, `draw3` | **4** | Client | fx, render, ui, render |
| `mc_caps` | `caps` | 4 | Client (linked only with permission and a signature) | caps |
| `mc_reg`, `mc_block`, `mc_item`, `mc_ent` | `reg`, `block`, `item`, `ent` | 5 | Both (registration only inside `common`) | content |
| `mc_srv`, `mc_srv_block`, `mc_srv_item`, `mc_srv_ent`, `mc_srv_data`, `mc_srv_event` | `srv`, `srvblock`, `srvitem`, `srvent`, `srvdata`, `srvevent` | 5 | Server | server |
| `mc_net` | `net` | 5 | Both (`send` on the client, `send_to` on the server) | server |
| `mc_container` | `container` | 5 | Server (traps on the client — window drawing is the `container_draw` field) | container |
| `mc_store` | `store` | 5 | Both (per world on the server, the client's own on the client) | store |
| `mc_srv_body`, `mc_srv_pack` | `body`, `srvpack` | **7** | Server | server |
| `mc_sound` | `sound` | **7** | Client | fx |

- The versions and where they run for `mc_input` (gameplay, human review), `mc_p4`, `mc_srv_anim` and `mc_plugin` (server plugins), which are not in this table, were not checked when this table was written (unverified).
- `draw3` is **version 4** (a v4 module in the client's `src/mods/v4.rs` — it links when `mc_abi >= 4`). The `(v7)` mark in the SDK docs refers to **when** the feature arrived (during the v7 work), not the version you need.
- Version 5 and 7 mods can also use client modules (`hud`, `draw3` …). If you write `main` together with `content` (or server fields) in `veil_mod!`, the HUD and blocks go into one wasm — "the v5 frame has no HUD" applies to the old `mc189_mod_v5!`.
- If a mod-to-mod call (`modapi`) is refused with `E_PERM` (8), the target uses functions from a group the caller doesn't have ([guides/modapi.md](guides/modapi.md), "Permission refusals").

## Permission groups (`groups`)

| Group | Contents |
|---|---|
| `base` | the entire `mc` module (hud, keys, chat, config, inv, ents, world, board, ctl, ui, pose, model, cam, content, modapi, res, anim) |
| `fx` | `fx`, `sound` |
| `render` | `render`, `draw3` |
| `ui` | `ui2` |
| `content` | `reg`, `block`, `item`, `ent`, `p4` |
| `server` | `srv`, `srvblock`, `srvitem`, `srvent`, `srvdata`, `srvevent`, `net` (including the client's `send`), `body`, `srvpack` (human review) |
| `container` | `container` |
| `store` | `store` |
| `caps` | permission features (human review, signing) |
| `gameplay` | `input` (human review) |
| `net` | reserved (no functions yet) |

`srvdata`, `srvevent` and `net` are in the `server` group (source: `MODULES` in `server/isrv/src/v6/mod.rs`). If you declare `groups`, always include `server` — if it's missing, linking is refused. The same goes for a mod that only uses the client-side `net::send`. Old mods that don't declare `groups` (the `srv_showcase` example) keep running because `server` is among the v1~v5 groups. The group `net` is reserved for outside networking (`mc_http`) and is different from the module `net` (`mc_net`).

## SDK version and promises

The version of the SDK crate (`mc189-mod-sdk`) is the value in `mods-sdk/Cargo.toml`, currently **0.5.2**. Macros for v4 and later write this version in the manifest's `sdk` field (previously v4 used `0.4.0` and v5 `0.5.0-pre`, but now they are the same). `mc189 mod abi` shows the same table.

| mc_abi | First SDK | Macro | Contents |
|---|---|---|---|
| 1 | 0.1.0 | `mc189_mod!(T, …)` | HUD, keys, chat, settings, tick |
| 2 | 0.2.0 | `mc189_mod!(T, abi = 2, …)` | + inventory, entities, world drawing, mod screens, channels |
| 3 | 0.3.0 | `mc189_mod!(T, abi = 3, …)` | + poses, models, camera, content channels, mod-to-mod calls |
| 4 | 0.4.0 | `mc189_mod!(T, abi = 4, …, groups = [..])` | + fx, render, anim, ui2, draw3, caps, groups, depends |
| 5 | 0.5.0 | `mc189_mod_v5!(…, common = f)` | One client+server wasm: blocks, items, mobs, recipes, server hooks |
| 7 | 0.5.0 | `mc189_mod_v5!(abi = 7, …)` | v5 + body (`mc_srv_body`), mod sounds (`mc_sound`), server packs (`mc_srv_pack`) |

6 is empty. v6 did not become a Veil version; it went in as the manifest `groups` field.

Imports **added within a version** (the version number stays the same; older games lack the import, so the mod fails to load with "instance failed: unknown import"):

| SDK | Import | SDK function that uses it |
|---|---|---|
| 0.5.2 | `mc_item.model_meta` (i32×5 → i32, client only; on the isrv server it links as a trap) | `item::model_meta`. Mods that never call it still run on older games when built with 0.5.2 |
| 0.5.2 | `mc_reg.item_alias` (i32×2 → i32, both sides; the client only checks it, the server applies it when reading a world) | `reg::item_alias`. Older games report "import `mc_reg.item_alias` is not in the host", and older isrv refuses the mod with the same message |
| 0.5.2 | (not an import) former padding of the 64-byte `mc.player`: @58 `held_slot` · @59 `ext` · @60 `held_damage` | `PlayerV1::held()`. On older games these bytes are 0, so the `ext` flag is 0 → None. The mod still loads on older games |
| 0.5.2 | `mc_container.ent_get_item` · `ent_set_item` (i32×4 → i32, server only; the client links them as traps) | `container::ent::get_item`/`set_item`. Older games and older isrv refuse the mod with "import `mc_container.ent_get_item` is not in the host" |
| 0.5.2 | (not an import) `rules` in an entity container definition (`ent_open_def`) | Older isrv rejects the definition and the window does not open (-1). Older clients cannot read the definition screen and draw the vanilla chest window |
| 0.5.2 | `mc_item.model_bytes` (i32×5 → i32, client only; on the isrv server it links as a trap) | `item::model_bytes`. Older games fail with "instance failed: unknown import" (plus an update notice) |

**Promises**

1. The game never removes a Veil version it accepts. Within a version, imports, events and struct fields are **only added** (names, arguments, meanings and offsets do not change).
2. The SDK version is semver. During 0.x, a **minor** bump means a new Veil version or a breaking change in the Rust API, and a **patch** is fixes and additions. From 1.0, a major bump is a breaking change.
3. Macros for v4 and later write the SDK version in the manifest's `sdk` field.
4. If the game doesn't have the mod's `mc_abi`, the mod is not enabled.
5. The SDK's `compat::HOST_ABIS`, the game's list of accepted versions, and `[package.metadata.mc189] abis` in `mods-sdk/Cargo.toml` must match, and a test checks this.

**"This mod was made with a newer SDK than this game. Please update the game"** means the mod's `mc_abi` is higher than the highest version this game knows. There's nothing to fix in the mod; the game is outdated. The notice also shows the SDK version.

## When a mod doesn't show up

`bash tools/mods-check.sh file.wasm` reads `mc_abi` and tells you whether it matches the highest version among the imports you use. Typical messages (the tool prints them in Korean):

- `v1 모드(mc_abi=1)가 v2 import 'mc.…' 를 쓴다` (a v1 mod (mc_abi=1) uses the v2 import 'mc.…') → with `veil_mod!`, delete the `abi:` field (the macro picks 4); with the old `mc189_mod!`, use `abi = 2` or higher.
- `mc_abi = 5 모드가 v7 import … 를 쓴다` (an mc_abi = 5 mod uses the v7 import …) → `abi: 7` in `veil_mod!`; with the old way, `mc189_mod_v5!(abi = 7, …)`.
- `v5 모드(...)인데 mc_abi() 가 4 다` (a v5 mod (...) but mc_abi() is 4) → the v5 frame (block or server fields) but the version is not 5 or 7. `veil_mod!` blocks such mods at compile time.
- `mc_abi 가 상수 하나를 돌려주는 꼴이 아니다` (mc_abi does not just return one constant) → reported as "unverified" and guessed from the imports. The game makes the actual decision.
