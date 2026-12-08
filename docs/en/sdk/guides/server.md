# Server mods (isrv)

This is code that runs on the 月蝕 server, isrv. It covers adding commands, **event interception** such as chat, blocks, and damage, reading and writing player and world state, and explosions, summons, and messages. The template is `mc189_mod_v5!` and the same `.wasm` runs on both the client and server (calling server functions traps on the client, so only call server functions inside server hooks).

- Server mods run only on isrv. They are disabled on Paper and vanilla servers.
- In singleplayer, the built-in server opens the client's mods folder. A dedicated server takes folders via `serve <world folder> … --mods <mod folder>` (`server/isrv/examples/serve.rs`).
- Running on public servers requires 月蝕 human review ([faq.md](../faq.md)). It runs immediately on your own machine and on permitted servers.

## Template

<!-- snip:srv_cmd -->
```rust
#![no_std]

extern crate alloc;

use alloc::format;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::{mc189_mod_v5, srvdata as sd};

fn common() {}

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

mc189_mod_v5!(
    id = "hello_srv",
    name = "Server Greeting",
    version = "1.0.0",
    description = "/hello command and join greeting",
    authors = ["me"],
    common = common,
    server_init = server_init,
    event = event,
);
```

### Template: `mc189 mod new my_srv --template server`

It stores the command number and reads arguments (using the number returned by `register_command` to tell whether it's our command). It also counts which number each connection is.

<!-- snip:tpl_server -->
```rust
//! my srv — server mod template (`mc189 mod new --template server`): one command + one event. Runs on isrv (including the single built-in server).
#![no_std]
extern crate alloc;

use alloc::format;
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::srvdata as sd;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::mc189_mod_v5;

static HELLO: AtomicU32 = AtomicU32::new(u32::MAX);
static JOINS: AtomicU32 = AtomicU32::new(0);

/// common must exist even if there are no blocks/items to register (same order on both sides — an empty function if none)
fn common() {}

fn server_init() {
    if let Some(n) = sd::register_command("hello", 0) {
        HELLO.store(n as u32, Ordering::Relaxed);
    }
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &Event) -> bool {
    match e.kind {
        kind::CMD_RUN if e.int(1) as u32 == HELLO.load(Ordering::Relaxed) => {
            let args = se::args(e);
            let who = args.first().map(|s| s.as_str()).unwrap_or("world");
            let _ = sd::tell(e.int(0), &format!("Hello, {who}!"));
        }
        kind::JOIN => {
            let n = JOINS.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = sd::tell(e.int(0), &format!("Welcome — you are player #{n} on this server (try /hello)"));
        }
        _ => {}
    }
    false
}

mc189_mod_v5!(id = "my_srv", name = "my srv", version = "0.1.0", description = "my srv", authors = ["me"],
    groups = ["base", "server"], common = common, server_init = server_init, event = event);
```

Macro argument order: `common`, `client`, `server_tick`, `block_hook`, `client_te`, `item_hook`, `ent_hook`, `server_init`, `event`, `net_recv`, `container_hook`, `container_draw`. **In this exact order**, using only what you need. `common` is required (an empty function if there's nothing to register).

## Event bus `srvevent`

`se::subscribe(kind, phase, priority)`. Phase is `se::PRE` (before it happens, can be blocked) or `se::POST` (after it happened). Kinds without `PRE` only receive POST.

- Event number slots: `e.int(k)` / `e.num(k)`, text via `e.text()`. Slot order is fixed per kind and documented in `[ ]` in the `srvevent::kind::*` descriptions in [reference.md](../reference.md). For example, `CHAT` = `[eid]` + text, `ENTITY_DAMAGE` = `[eid, 1 player/2 mob, cause, attacker eid, damage, …]`.
- **Blocking**: return `true` from the `event` function or call `se::cancel(true)`. When blocked, the result looks as if vanilla rejected it (block breaking leaves the block intact, movement is rolled back, …). POST cannot be blocked.
- **Editing**: only slots marked with ✎ in the table can be changed via `set_num`·`set_text`·`set_list` (CHAT text, damage amount, explosion block list).
- Order: by ascending priority, ties broken by mod id. Events raised inside hooks or events are not dispatched in place; they are queued and delivered after the outer call finishes.
- Budget: about 2 ms per mod per tick window. MOVE has a 500 µs limit, and chunk load, window click, pickup, and projectile each have a separate 1 ms cap. Movement events are only raised when moved by more than 1/256 block² or 10°.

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
| Scores·teams | `score_set`·`score_add`·`score_get`·`team_join` |
| Player storage | `player_data`·`set_player_data` (16 KiB per mod, round-trips to disk) |
| Enchantments | `register_enchant`·`enchant`·`enchant_level` |
| World | `world_time`·`set_world_time`·`set_weather`·`game_rule`·`set_game_rule`·`world_spawn`·`set_world_spawn`·`explosion`·`play_sound`·`particles` |
| Running vanilla commands | `run_command("tp @a 0 70 0")` → `Result<String, String>` |

Item, entity, and tile data are binary NBT bytes.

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

## Server tick and long-running work

`server_tick = function` is called by isrv every tick (budget: 2 ms). Split work that cannot finish in a single tick. `abi = 7` provides `body::Jobs`, which divides up work while checking the remaining budget. The `body` module (`set_pos`, `mount`, `overlap` …), which places entities directly, mounts them, and handles collisions, is also on the server side of abi 7 (example: `rtm`). The code for this part has not been verified (unverified).

## Common pitfalls

- **Server functions only return -1/None**: called outside hooks, `server_tick`, or `event`. Only registration calls (`register_command`, `register_enchant`) are allowed in `server_init`.
- **The mod is turned off on the client**: a server function was called from a client path (`client`, client tick). Since the same wasm runs on both sides, put server code only in server-only functions.
- **Subscribed but no events arrive**: check whether you subscribed in `server_init`, whether `event = …` is plugged into the macro, and whether you subscribed with PRE to a kind that only has POST.
- **The mod was unloaded on the server**: budget overrun or a trap. The reason is recorded in the server log.

Reference examples: `srv_showcase` (commands, regional TNT, enchantments, mod packets), `blocks_logic`, `mob_basic`.
