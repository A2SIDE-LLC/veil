# Server mods (Umbra)

Code that runs on the 月蝕 server Umbra (internal name isrv). Adding commands, **intercepting events** such as chat, blocks and damage, reading and writing player and world state, explosions, summoning and messages live here. The frame is the server fields of `veil_mod!` (`server_init`, `event`, `server_tick`), and the same `.wasm` runs on both client and server (on the client, calling server functions traps, so call server functions only inside server hooks).

- Server mods run only on Umbra. They are off on Paper and vanilla servers.
- In singleplayer, the built-in server opens the client's mods folder. A dedicated server takes folders via `serve <world folder> … --mods <mod folder>` (`server/isrv/examples/serve.rs`).
- To use them on public servers, 月蝕 human review is required ([faq.md](../faq.md)). On your own computer and on servers that allow them, they run right away.

## Template

<!-- snip:srv_cmd -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::srvdata as sd;

/// isrv only, once. Register commands and subscribe to events here.
fn server_init() {
    // name is [a-z0-9_]{1,32}, cannot shadow vanilla command names. perm 0 = everyone
    let _ = sd::register_command("hello", 0);
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &Event) -> bool {
    match e.kind {
        // Commands arrive without subscription: int(0) = caller eid, int(1) = my command id, text() = argument line
        kind::CMD_RUN => {
            let who = sd::player_name(e.int(0)).unwrap_or_default();
            let _ = sd::tell(e.int(0), &format!("Hello {who}, args: {}", e.text()));
        }
        kind::JOIN => {
            let _ = sd::tell(e.int(0), "Welcome");
        }
        _ => {}
    }
    false // returning true blocks the event (in PRE events)
}

veil_mod! {
    id: "hello_srv",
    name: "Server Greeting",
    version: "1.0.0",
    description: "A /hello command and a join greeting",
    authors: ["me"],
    server_init: server_init,
    event: event,
}
```

### Template: `mc189 mod new my_srv --template server`

It stores the command number and reads arguments (using the number returned by `register_command` to tell whether it's our command). It also counts which number each connection is.

<!-- snip:tpl_server -->
```rust
//! my srv — server mod template (`mc189 mod new --template server`): one command + one event. Runs on Umbra (including the built-in single-player server).
#![no_std]
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{self as se, kind, Event as ServerEvent};

static HELLO: AtomicU32 = AtomicU32::new(u32::MAX);
static JOINS: AtomicU32 = AtomicU32::new(0);

fn server_init() {
    if let Some(n) = srvdata::register_command("hello", 0) {
        HELLO.store(n as u32, Ordering::Relaxed);
    }
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &ServerEvent) -> bool {
    match e.kind {
        kind::CMD_RUN if e.int(1) as u32 == HELLO.load(Ordering::Relaxed) => {
            let args = se::args(e);
            let who = args.first().map(|s| s.as_str()).unwrap_or("world");
            let _ = srvdata::tell(e.int(0), &format!("Hello, {who}!"));
        }
        kind::JOIN => {
            let n = JOINS.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = srvdata::tell(e.int(0), &format!("Welcome — you are join number {n} on this server (try typing /hello)"));
        }
        _ => {}
    }
    false
}

// With server fields the version is 5. If there are no blocks or items to register, you can leave out common
veil_mod! {
    id: "my_srv",
    name: "my srv",
    version: "0.1.0",
    description: "my srv",
    authors: ["me"],
    groups: ["base", "server"],
    server_init: server_init,
    event: event,
}
```

`veil_mod!` fields can be in any order and you only write the ones you need. With even one server field it becomes version 5, and if there are no blocks or items to register you can leave out `common`. (The old `mc189_mod_v5!` had a fixed order `common`, `client`, `server_tick`, `block_hook`, `client_te`, `item_hook`, `ent_hook`, `server_init`, `event`, `net_recv`, `container_hook`, `container_draw` and required `common`.)

## Event bus `srvevent`

`se::subscribe(kind, phase, priority)`. Phase is `se::PRE` (before it happens, can be blocked) or `se::POST` (after it happened). Kinds without `PRE` only receive POST.

- Event number slots: `e.int(k)` / `e.num(k)`, text via `e.text()`. Slot order is fixed per kind and documented in `[ ]` in the `srvevent::kind::*` descriptions in [reference.md](../reference.md). For example, `CHAT` = `[eid]` + text, `ENTITY_DAMAGE` = `[eid, 1 player/2 mob, cause, attacker eid, damage, …]`.
- **Blocking**: return `true` from the `event` function or call `se::cancel(true)`. When blocked, the result looks as if vanilla rejected it (block breaking leaves the block intact, movement is rolled back, …). POST cannot be blocked.
- **Editing**: only slots marked with ✎ in the table can be changed via `set_num`·`set_text`·`set_list` (CHAT text, damage amount, explosion block list).
- Order: by ascending priority, ties broken by mod id. Events raised inside hooks or events are not dispatched in place; they are queued and delivered after the outer call finishes.
- Budget: about 2 ms per mod per tick window. MOVE has its own cap of 500 µs, and chunk load, window click, pickup and projectile 1 ms each. Movement events are only created when moving more than 1/256 block² or 10°. Detailed rules in "Tick budget rules" below.
- **Window click `INV_CLICK`** can be blocked in PRE. If blocked, the server refuses the click and resends the whole window to the client (the same shape as a vanilla click refusal, `server/isrv/src/container/mod.rs`).
- **World save `WORLD_SAVE`** (29, POST only) — arrives right **before** an autosave (900 ticks), `/save-all` and server shutdown. Number field `[flush]`: 1 means a save that writes all the way to disk before finishing (shutdown, `/save-all flush`). Values written to `store` inside this event are included in this save. On hosts up to 0.46.17, subscribing to this kind returns -1.

## Commands

`sd::register_command("name", permission)` returns a number, and `CMD_RUN` arrives without a subscription. Arguments are split on spaces via `se::args(e)`. Tab completion: `se::suggest("candidate")` in `CMD_COMPLETE`. Permission is op level 0..4.

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
        kind::CMD_COMPLETE => {
            // `/home s` → set
            let t = e.text();
            if (t.starts_with("home ") || t == "home") && "home set".starts_with(t) {
                se::suggest("set");
            }
        }
```

## Reading and writing state `srvdata`

Calls into vanilla code paths (same effects as vanilla `/tp`·`/effect`·`/summon`). Main groups:

| What you want to do | Functions |
|---|---|
| Blocks | `block_at`·`set_block_at`·`tile`·`tile_set` |
| Finding·reading entities | `near_entities`·`entity`·`entity_type`·`entity_nbt`·`player_list`·`player_name`·`player_by_name` |
| Modifying entities | `summon`·`kill_silent`·`teleport_to`·`set_motion`·`hurt`·`heal_entity`·`potion`·`custom_name`·`equipment`·`set_equipment` |
| Players | `player_info`·`slot`·`set_slot`·`add_xp`·`set_food`·`set_gamemode` |
| Talking | `tell`·`action_bar`·`show_title`·`set_title_times` (`text_json`·`tell_json` are JSON chat) |
| Scores and teams | `score_set`·`score_add`·`score_get`·`team_join`·`team_of`·`same_team` (reading from sbwengine 11) |
| Player storage | `player_data`·`set_player_data` (16 KiB per mod, round-trips to disk) |
| Enchantments | `register_enchant`·`enchant`·`enchant_level` |
| World | `world_time`·`set_world_time`·`set_weather`·`game_rule`·`set_game_rule`·`world_spawn`·`set_world_spawn`·`explosion`·`play_sound`·`particles` |
| Running vanilla commands | `run_command("tp @a 0 70 0")` → `Result<String, String>` |

Item, entity, and tile data are binary NBT bytes.

### Time of day: `world_time()`

`srvdata::world_time()` is the vanilla `WorldInfo` **time of day** (DayTime, in ticks). `/time set` changes it, and it stops when `doDaylightCycle false`. It doesn't wrap to 0 when a day passes but keeps growing, so use **`rem_euclid(24000)`** to get the time within today. 20 ticks = 1 second, one day = 24000 ticks = 20 minutes.

| Time of day | In vanilla |
|---|---|
| 0 | Sunrise (`/time set day` is 1000) |
| 6000 | Noon |
| 12000 | Sunset begins |
| 13000 | Night (`/time set night`) |
| 18000 | Midnight |
| 23000 | Dawn begins |

Where "night" starts is up to the mod (in vanilla you can sleep in a bed roughly at 12541..23458). If you need a clock that always counts up by 1, like a cooldown, use the world age `srvblock::time()` instead of `world_time` (worlds with `world_time` frozen at 0 are common).

<!-- snip:srv_moon -->
```rust
#![no_std]
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{kind, Event};

static MOON: AtomicU32 = AtomicU32::new(u32::MAX);

fn server_init() {
    if let Some(n) = srvdata::register_command("moon", 0) {
        MOON.store(n as u32, Ordering::Relaxed);
    }
}

fn event(e: &Event) -> bool {
    if e.kind == kind::CMD_RUN && e.int(1) as u32 == MOON.load(Ordering::Relaxed) {
        let t = srvdata::world_time().rem_euclid(24_000); // time within the day
        let msg = if (13_000..23_000).contains(&t) {
            let s = (23_000 - t) / 20; // 20 ticks = 1 second
            format!("{}m {}s until sunrise", s / 60, s % 60)
        } else {
            let s = (13_000 - t).rem_euclid(24_000) / 20;
            format!("{}m {}s until night", s / 60, s % 60)
        };
        let _ = srvdata::tell(e.int(0), &msg);
    }
    false
}

veil_mod! {
    id: "srv_moon",
    name: "Night Left",
    version: "1.0.0",
    groups: ["base", "server"],
    server_init: server_init,
    event: event,
}
```

Values checked in the game: in a new world (time of day about 80) "10m 46s until night"; after `/time set 18000`, "4m 10s until sunrise".

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
fn home(eid: i32, args: &str) {
    if args.trim() == "set" {
        let Some(me) = sd::entity(eid) else { return };
        let mut b = [0u8; HOME_LEN];
        b[0..8].copy_from_slice(&me.x.to_le_bytes());
        b[8..16].copy_from_slice(&me.y.to_le_bytes());
        b[16..24].copy_from_slice(&me.z.to_le_bytes());
        if sd::set_player_data(eid, &b) {
            let _ = sd::tell(eid, &format!("home saved: {:.1} {:.1} {:.1}", me.x, me.y, me.z));
        }
        return;
    }
```

## Tick budget rules

Umbra measures time per mod. The time is **server-thread CPU time** (wall-clock time lost to load doesn't count). Source: `server/isrv/src/v5/run.rs`, `v7/mod.rs`.

| What | Value | When exceeded |
|---|---|---|
| Tick window budget (sum of hooks, events and `server_tick` for one mod during one tick) | default **2 ms** | The rest of that tick's hooks and events don't go to that mod (hooks act as if they got 0) |
| Savings | Unused time is saved up, cap = budget × 10 | An over-budget tick is paid from the savings. A tick where the savings run out is an "over tick" |
| Consecutive over ticks | **20 ticks** (`STRIKES_MAX`) | The mod is unloaded. Resets to 0 as soon as one tick is within budget |
| Deadline for a single call (epoch) | the larger of 6 ms and budget×3 | Only that call is cut (fails). 3 times in 10 seconds or 10 times in 10 minutes unloads it |
| Per-event-kind cap (per mod per tick) | MOVE 500 µs · CHUNK_LOAD·CHUNK_POPULATE·INV_CLICK·ITEM_PICKUP·PROJECTILE_HIT 1 ms | For the rest of that tick, only that kind stops going to that mod |
| Trap (`unreachable`, bad memory, client-only functions) | — | Unloaded immediately. The server tick keeps running |

Version 7 mods can see the µs left in this window (savings included) with `body::budget_left_us()` and split work accordingly (`body::Jobs`).

**How server owners change it** (`server.properties`):

```
v5.tick_budget_ms=2              # default for all mods (ms)
v6.tick_budget_ms.<modid>=8      # only this mod (clamped to 0.05..50 ms). The deadline also changes to max(6, ceil(ms)×3) ms
```

A mod can't ask for a bigger budget. Heavy mods write "set `v6.tick_budget_ms.<id>` to N ms" in their instructions and let the server owner decide. There is no rule like "grace period only while measuring" (EK-06, a candidate new feature).

## `config::get`/`set` on the server

Most client functions trap when called on the server. `config::get` and `config::set` are an exception and exist on the server too (EK-10; trap on hosts up to 0.46.17). The server values are in a **different file** from the client settings: `<world>/gesshoku/<modid>/config.json` (a single JSON object, written by hand by the server owner).

- `get(key)`: text values are returned as is; other JSON such as numbers and booleans are returned as JSON text. `None` if the file or key is missing. The file is read once on the first call (it is read again when the server restarts).
- `set(key, value)`: keys up to 256 bytes, values up to 1024 bytes. Written to the file immediately (temp file + rename). The value is stored as text.
- The same wasm reads the client settings on the client and this file on the server (in places such as an item's `use_on_block` hook). If you want the two to match, the server owner writes the same values.

## Server tick and long-running work

`server_tick: function` is called by Umbra every tick (budget 2 ms). Split work that can't finish in one tick. Version 7 (`abi: 7`) has `body::Jobs`, which splits work while watching the remaining budget. The `body` module, which places and mounts entities and handles collisions directly (`set_pos`, `mount`, `overlap` …), is also the server side of abi 7 (example `rtm`). The code for this part was not checked (unverified).

Reading mount relations: `body::rider(vehicle)` gives the rider, and `body::vehicle(eid)` gives the vehicle that entity is riding (players, mobs and vanilla entities alike; `None` if none). `vehicle` was added in EK-01 and doesn't exist on hosts up to 0.46.17 — mods that call it won't link on old servers.

## Common pitfalls

- **Server functions only return -1/None**: called outside hooks, `server_tick`, or `event`. Only registration calls (`register_command`, `register_enchant`) are allowed in `server_init`.
- **The mod is turned off on the client**: a server function was called from a client path (`client`, client tick). Since the same wasm runs on both sides, put server code only in server-only functions.
- **Subscribed but events don't arrive**: check that you subscribed in `server_init`, that the `event: …` field is in `veil_mod!`, and that you didn't subscribe to a POST-only kind as PRE.
- **The mod was unloaded on the server**: budget overrun or a trap. The reason is recorded in the server log.
- **What to write in `groups` / "사람 심사 필요 — 그룹 `server`" (human review needed — group `server`) from `mod check`**: `srvdata`, `srvevent` and `net` are in the `server` group ([abi.md](../abi.md), "Permission groups"). Write `["base", "server"]` in `groups` like the template (linking is refused if it's missing). Mods using server functions are reviewed by a human when uploaded for public servers ([faq.md](../faq.md)) — not being auto-approved is normal.
- **The command doesn't work ("Unknown command")**: `register_command` only works inside `server_init`. Keep the returned number and compare it with `e.int(1)` of `CMD_RUN` (with two or more commands, tell them apart by this number).

Reference examples: `srv_showcase` (commands, regional TNT, enchantments, mod packets), `blocks_logic`, `mob_basic`.
