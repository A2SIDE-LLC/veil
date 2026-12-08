# ABI Versions and Which One to Use

A mod states its version with `mc_abi()`. The game accepts **1·2·3·4·5·7** (`ABI_VERSIONS` in `tools/mods-check.sh`, `mc189 mod abi`). 6 is not a version number. Features added in v6 are used by version 4 and 5 mods through `groups`.

Two rules.

1. **Using a function from a version higher than your own gets the mod rejected at load.** `mods-check.sh` fails for the same reason. Example: a mod without `abi` (v1) must not use `ctl::set_zoom` (v2).
2. A higher version can use **all** lower-version functions as they are. A lower-version mod also runs as-is on a higher-version game.

## Choosing the Version to Use Now

Match it to the highest feature you need.

| What you want | Version | Macro |
|---|---|---|
| HUD text·boxes, keys, chat, config, own state (`player`·`client`) | 1 (`abi` omitted) | `mc189_mod!(M, id = …)` |
| Inventory·entity·block reading, scoreboard, vanilla item rendering, zoom·freelook, mod screen, channels | 2 | `mc189_mod!(M, abi = 2, …)` |
| Bone pose, cosmetic models, skins·capes, camera, resource packs (`mc189_res!`), content channel, mod-to-mod API | 3 | `abi = 3` |
| Particles·sounds·beams (`fx`), post-processing (`render`), skeleton animation, `ui2`, `groups`, `depends`, `draw3`, input (`input`) | 4 | `abi = 4` (declare the groups you use in `groups`) |
| Blocks·items·mobs·server code·containers·storage·server events·mod packets | 5 | **`mc189_mod_v5!`** (`abi` omitted = 5) |
| Server body (`body`: placing, riding, collision)·mod sounds (`sound`)·server pack reading (`srvpack`) | 7 | `mc189_mod_v5!(abi = 7, …)` |

If you want HUD and server code together in one mod, build it with the v5 template. The v5 template has no `Mod` trait; functions are attached by name. The `rtm` example uses client code (keys·world) and server code together this way. If you only need a single HUD, `mc189_mod!` is simpler.

## What Each Version Adds

### v1

`log`·`subscribe`·`now_ms`·`player`·`client`, `hud::text/rect/text_width`, `chat::show/send`, `config::get/set`, `keys::register/is_down`. Events: receiving chat·keys·GUI opened·join·leave·title screen. Ticks·HUD are `Mod::tick`·`hud`.

### v2

`inv` (inventory·effects·equipment)·`ents` (entities)·`world` (block reading·world-space lines·boxes·text)·`version` (scoreboard·tab)·`ctl` (zoom·freelook·sounds·sending channels)·`ui` (mod screen·vanilla buttons·sliders)·`hud::item/image`. Events: packet receiving (read-only)·mod screen draw/mouse/keys/close·plugin channel receiving·config opened. `Mod::world`. The join version `ver::game()` is also 2 or higher.

### v3

`pose` (bone pose·emotes)·`model` (models·attaching cosmetics·skins·entity models)·`cam` (camera·repeating sounds)·`content` (reading server content channels)·`modapi` (mod-to-mod API)·`res` (resource packs). All of these are **visual only**.

### v4

`fx`·`render`·`anim`·`caps` (permission features — linking requires approval)·`ui2`·`ev` (ExtendVERSION helper)·`draw3`. `groups`·`depends`·`caps` were added to the manifest. `abi = 4` in `mc189_mod!` accepts these.

### v5

`reg`·`block`·`item`·`ent` (registration and appearance) plus server-side `srv`·`srvblock`·`srvitem`·`srvent`. The macro changes to `mc189_mod_v5!`. The same wasm runs on both client and server. The registration hash must match on both sides to connect.

### v6 (no version number; features that attach to 5 and 4)

- `ui2`: free drawing. Version 4, add `ui` to `groups`.
- `container`·`store`: block GUIs with slots, key-value storage. Version 5, add `container`·`store` to `groups`.
- `srvdata`·`srvevent`·`net`: server state, event bus, mod packets. Version 5.
- `input`: raw input primitives (`gameplay` in `groups`, human review).
- `groups` declaration: write the permission groups of the modules you use in the manifest. If you declare it, you must list **everything you use**. If something is missing, the link is rejected. If omitted, you are assumed to use only the v1–v5 groups (`base`·`fx`·`render`·`caps`·`content`·`server`). `ui`·`container`·`store`·`gameplay`·`net` must be listed.

### v7

`body` (server: spawning entities, riding, overlap queries on collision boxes, splitting long tasks within a budget)·`sound` (client: mod .ogg one-shot/looping)·`srvpack` (reading server mod pack zips). Only `mc189_mod_v5!(abi = 7, …)` is allowed. `mc189_mod!` does not accept `abi = 7`. If an `abi = 5` mod uses v7 functions, the load is rejected (`mc_abi 를 7 로`: set mc_abi to 7).

## Permission groups (`groups`)

| Group | Contents |
|---|---|
| `base` | the entire `mc` module (hud·keys·chat·config·inv·ents·world·version·ctl·ui·pose·model·cam·content·modapi·res·anim) |
| `fx` | `fx`, `sound` |
| `render` | `render`, `draw3` |
| `ui` | `ui2` |
| `content` | `reg`·`block`·`item`·`ent`·`p4` |
| `server` | `srv`·`srvblock`·`srvitem`·`srvent`·`body`·`srvpack` (plus `srvdata`·`srvevent`·`net` on the server side) |
| `container` | `container` |
| `store` | `store` |
| `caps` | permission features (human review, signing) |
| `gameplay` | `input` (human review) |
| `net` | reserved (no functions yet) |

Which group `srvdata`·`srvevent`·`net` belong to is not listed in the source (in `MODULES` of `server/isrv/src/v6/mod.rs`). The `srv_showcase` example runs without declaring `groups`. I could not confirm what to add for these three when declaring `groups` (unverified). To be safe, also list `server`.

## SDK versions and promises

The SDK crate (`mc189-mod-sdk`) version is the value in `mods-sdk/Cargo.toml`, currently **0.5.0**. v4+ macros write this version in the manifest's `sdk` field (previously v4 used `0.4.0` and v5 used `0.5.0-pre`, but they are now the same). `mc189 mod abi` shows the same table.

| mc_abi | First SDK | Macro | Contents |
|---|---|---|---|
| 1 | 0.1.0 | `mc189_mod!(T, …)` | HUD·keys·chat·config·ticks |
| 2 | 0.2.0 | `mc189_mod!(T, abi = 2, …)` | + inventory·entities·world drawing·mod screens·channels |
| 3 | 0.3.0 | `mc189_mod!(T, abi = 3, …)` | + pose·model·camera·content channel·mod-to-mod calls |
| 4 | 0.4.0 | `mc189_mod!(T, abi = 4, …, groups = [..])` | + fx·render·anim·ui2·caps, groups·depends |
| 5 | 0.5.0 | `mc189_mod_v5!(…, common = f)` | one wasm for client+server: blocks·items·mobs·recipes·server hooks |
| 7 | 0.5.0 | `mc189_mod_v5!(abi = 7, …)` | v5 + body (`mc_srv_body`)·mod sounds (`mc_sound`)·draw3 |

6 is empty. v6 went in not as an ABI version but as the manifest's `groups` field.

**Promises**

1. The game does not remove ABI versions it has received. Within the same version, imports, events, and struct fields are **only added** (names, arguments, meanings, and offsets are never changed).
2. The SDK version follows semver. During 0.x, a bump of **minor** means a new ABI version or a breaking Rust API change, and **patch** means fixes or additions. From 1.0, a major bump is a breaking change.
3. v4+ macros write the SDK version in the manifest's `sdk` field.
4. If the mod's `mc_abi` is not known to the game, it will not be enabled.
5. The SDK's `compat::HOST_ABIS`, the game's list of accepted versions, and `[package.metadata.mc189] abis` in `mods-sdk/Cargo.toml` must all match, and tests verify this.

**"This mod was built with a newer SDK than this game. Please update your game"** means the mod's `mc_abi` is greater than the highest version this game knows. The game is on an old version; the mod is not the thing to fix. The notification also shows the SDK version.

## When a Mod Doesn't Show Up

`bash tools/mods-check.sh file.wasm` reads `mc_abi` and tells you whether it matches the highest version among the imports the mod uses. Typical messages (the tool prints them in Korean):

- `v1 모드(mc_abi=1)가 v2 import 'mc.…' 를 쓴다` (a v1 mod (mc_abi=1) uses the v2 import 'mc.…') → raise `abi`.
- `mc_abi = 4 모드가 v7 import … 를 쓴다` (an mc_abi = 4 mod uses the v7 import …) → use the v5 template with `abi = 7`.
- `v5 모드(...)인데 mc_abi() 가 4 다` (a v5 mod (...) but mc_abi() is 4) → it uses `mc189_mod_v5!`, but abi is neither 5 nor 7.
- `mc_abi 가 상수 하나를 돌려주는 꼴이 아니다` (mc_abi does not just return a constant) → reported as "unverified" and guessed from the imports. The game makes the real decision.
