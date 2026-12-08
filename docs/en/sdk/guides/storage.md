# Storage

There are four places where a mod can store values. They differ in size and owner.

| What | Where | Functions |
|---|---|---|
| User settings (a single string value, up to 1 KiB) | Mod folder `<id>.json` | `config::get`·`config::set` |
| Byte blobs (world-wide state, quests·scoreboards·disks) | Key-value store | `store::get`·`set`·`del`·`keys` |
| Per-player mod data (server) | Player data `Gesshoku.<modid>` | `srvdata::player_data`·`set_player_data` (16 KiB) |
| Per-entity mod bytes / bytes of a machine block | Mob·tile NBT entry | `srvent::data_get/data_set`, `srvblock::te_get/te_set` |

## Settings: `config`

Values are strings. Parse them when reading, and provide defaults when absent. Saving happens when the host exits, disables the mod, or reloads. For the pattern used together with the settings screen, see [settings.md](settings.md).

## Key-value store: `store`

`"store"` must be present in `groups`. Keys are byte strings of 1..128 bytes, values up to 256 KiB, 4 MiB total, and up to 16384 keys. Exceeding writes return `Err` and nothing is changed.

- **Called on the server (isrv), it is stored per world** (`<world>/gesshoku-store/<modid>.kv`, saved along with the world).
- **Called on the client, it is stored on this machine per mod** at `<mod folder>/<modid>.kv`. (Based on source comments. The client side was not actually run for this document. Unverified.)
- `store::keys(prefix)` returns keys starting with the prefix in sorted order. Name keys like `b"smelted"`, or group them like `b"p/<name>/…"`.

The usage pattern is taken from the world-wide counter in the `moon_furnace` example.

<!-- src:mods-examples/moon_furnace/src/lib.rs -->
```rust
    let n = store::get(b"smelted").and_then(|v| v.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap()))).unwrap_or(0) + 1;
    let _ = store::set(b"smelted", &n.to_le_bytes());
```

Below is a minimal version verified to compile. It writes a value counted every server tick to the store.

<!-- snip:store_min -->
```rust
#![no_std]

use mc189_mod_sdk::{mc189_mod_v5, store};

fn common() {}

fn tick() {
    let n = store::get(b"ticks")
        .and_then(|v| v.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap())))
        .unwrap_or(0)
        + 1;
    // Returns Err if over the limit. Even on failure the mod is not disabled.
    let _ = store::set(b"ticks", &n.to_le_bytes());
}

mc189_mod_v5!(
    id = "tick_count",
    name = "Tick Counter",
    version = "1.0.0",
    description = "Stores the server tick count in the world",
    authors = ["me"],
    groups = ["base", "store"],
    common = common,
    server_tick = tick,
);
```

(The intent is not to write to disk every tick; this only shows the call pattern. For frequently changing values, keep them in memory and write occasionally.)

## Player Data

Server functions `sd::set_player_data(eid, bytes)` stores a player's mod data and `sd::player_data(eid)` reads it (16 KiB per mod). Storing `/home` positions is an example (excerpt from [server.md](server.md)).

## Mob & Block Data

Mobs are stored along with the mob via `srvent::data_set(eid, bytes)`; tile blocks are stored via `srvblock::te_set(x, y, z, bytes)` (64 KiB for the server) and `te_sync` (for the client, 30 KiB, sent immediately). The block definition must have `"tile": true`.

## Files

The server provides `srv::file_read` and `file_write`. These work only inside the world folder under `gesshoku/<mod id>/`, with names matching `[a-z0-9_.-]`, depth 4, and up to 4 MiB. Client mods cannot touch files.

## Common pitfalls

- **`store::set` returns Err**: a key, value, or total limit was exceeded. Check with `store::used()` and `quota()`.
- **Link rejected (`mc_store` group)**: add `"store"` to `groups`.
- **Config disappears**: the mod called only `config::set` and then crashed abnormally. Don't save important values only when they change; also write them in `shutdown`.
- **World deleted but values remain / vice versa**: server storage moves with the world. Client storage persists on the computer.
