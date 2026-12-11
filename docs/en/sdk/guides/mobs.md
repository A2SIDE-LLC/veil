# Entities and Mobs

Mobs are also owned by the server. Health, size and drops are defined in JSON, and **AI such as walking, chasing and attacking is written directly by the mod in a server hook (`ent_hook`).** Instead of vanilla mob AI classes, you combine pathfinding, look and attack functions. The frame is the same `veil_mod!` as for blocks ([blocks.md](blocks.md)).

## Minimal Example

One wandering mob. The appearance (model) is omitted from this example. Models are covered under "Appearance" below.

<!-- snip:mob_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvblock as sb;
use mc189_mod_sdk::srvent::{self as se, ev, Hook};

const WISP: &str = r#"{"name":"wisp","width":0.6,"height":0.9,"health":8,"speed":0.25,"xp":3,"hooks":["tick"],"drops":[{"item":"minecraft:string","chance":0.5}]}"#;

fn common() {
    reg::entity_def(WISP);
}

fn hook(h: &Hook) -> i32 {
    // With no path, walk to a random nearby spot with 1/120 probability
    if h.ev == ev::TICK && se::nav_idle(h.eid) && sb::rand(120) == 0 {
        if let Some((x, y, z)) = se::random_pos(h.eid, 10, 7) {
            se::nav_to(h.eid, x, y, z, 1.0);
        }
    }
    0
}

veil_mod! {
    id: "wisp",
    name: "Will-o'-the-wisp",
    version: "1.0.0",
    description: "A mob that wanders around",
    authors: ["me"],
    groups: ["base", "content", "server"],
    common: common,
    ent_hook: hook,
}
```

`ent_hook` is plugged in after `item_hook`. Inside the server hook, you can spawn with `se::spawn("wisp", x, y, z)` (name only, without a mod id), and a **spawn egg** is automatically created in the mod tab of the creative menu (to disable it, set `"egg": false` in the definition).

## In-table declaration: `decl::Content`

Mobs, like blocks and items, are declared once in the table and their registration (`common`), appearance (`client`), and hook numbers all come out of it. This is the minimal example above rewritten as a table.

<!-- snip:mob_decl -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvblock as sb;
use mc189_mod_sdk::srvent::{self as se, ev, Hook};

const WISP_DEF: &str = r#"{"width":0.6,"height":0.9,"health":8,"speed":0.25,"xp":3,"hooks":["tick"],"drops":[{"item":"minecraft:string","chance":0.5}]}"#;
const CONTENT: Content = Content::new().mobs(&[Mob::new("wisp", WISP_DEF)]);

const WISP: u32 = CONTENT.mob("wisp");

fn hook(h: &Hook) -> i32 {
    if h.ent == WISP && h.ev == ev::TICK && se::nav_idle(h.eid) && sb::rand(120) == 0 {
        if let Some((x, y, z)) = se::random_pos(h.eid, 10, 7) {
            se::nav_to(h.eid, x, y, z, 1.0);
        }
    }
    0
}

veil_mod! {
    id: "wisp_decl",
    name: "Will-o'-the-wisp",
    version: "1.0.0",
    description: "A mob written as a table",
    authors: ["me"],
    groups: ["base", "content", "server"],
    ent_hook: hook,
    content: CONTENT,
}
```

- If there is a model, chain it onto the table: `Mob::new("puff", DEF).model("puff.bbmodel", "puff.png").clips("puff.animation.json", "idle", "walk")`. Size is `.scale(1.5)`. The `content:` field calls both registration and the model, so there is nothing else to write.
- `CONTENT.mob("wisp")` is the hook number `h.ent`. It is the **combined registration order across blocks, items, and mobs**, so if blocks or items are also registered it will not be 0 (see the warning in [blocks.md](blocks.md)).
- The `name` in the definition JSON is filled from the table's name, so don't set it there.

## Definition JSON Fields

`reg::entity_def(json)`, up to 16 KiB. If the hitbox differs by even 0.1, clients disconnect on join, so pass the same JSON on both sides.

| Field | Default | Meaning |
|---|---|---|
| `name` | (required) | `[a-z0-9_./]{1,64}`. The actual name is `mod_id:name` |
| `width`·`height` | 0.6 · 1.8 | Hitbox. Used for both server hit detection and client aiming |
| `eye` | height × 0.85 | Eye height |
| `health` | 20 | 1..1024 |
| `speed` | 0.7 | Movement speed. The speed of `nav_to` is a multiplier applied to this value |
| `follow` | 16 | Pathfinding range |
| `kb_resist` | 0 | Knockback resistance 0..1 |
| `attack` | 2 | Damage used by `se::attack` |
| `xp` | 0 | Experience on death |
| `living_sound`·`hurt_sound`·`death_sound` | "" · `game.neutral.hurt` · `game.neutral.die` | Vanilla sound names. "" = none |
| `talk_interval` | 80 | Interval for living sounds |
| `fire_immune`·`despawn` | false | |
| `hanging` | false | (eng3) Hanging-only — not a living thing, like vanilla paintings and item frames. Breaks from a single punch, arrow or explosion. Without a `hurt` hook the engine removes it and drops `drops`; with one, only HURT arrives and the mod breaks it with `se::remove` or ignores it (SBW mines, EDD). Takes no fire, fall or potion damage, and arrows don't stick in it |
| `drops` | `[]` | `{item, count: n or [min,max], meta, chance}`, up to 8 entries |
| `hooks` | `[]` | `tick` · `hurt` · `death` · `spawn` |
| `egg`·`display` | | Spawn egg colors (`[base, spot]`)/disable, display name |

## Hooks and AI Functions

A hook `Hook { ev, ent, eid, src, by, amount }` has `ev` of `srvent::ev::TICK` (every tick), `HURT`, `DEATH`, `SPAWN`. `ent` is the registration index for this mod's blocks, items, and mobs combined (with a `decl` table, `CONTENT.mob("name")`), and `eid` identifies the mob.

All functions used for AI live in `mc189_mod_sdk::srvent`.

- Pathing: `nav_to`·`nav_to_entity`·`nav_stop`·`nav_idle`, direct walking with `move_to`, `jump`, `random_pos`
- Looking and targeting: `look_at`·`can_see`·`nearest_player`·`target`·`set_target`
- Combat: `attack`·`swing`·`heal`
- State: `info(eid)` (position, health, on ground, ...), `spawn`·`remove`
- **Per-mob mod bytes**: `data_get(eid, &mut buf)`·`data_set(eid, &bytes)`. Stored together with the mob. Keep cooldowns and state machines here. The `mob_basic` example packs the attack cooldown, repath tick, and hit count into 6 bytes.

Time is only available inside hooks; roughly 2 ms per tick is the mod budget. With many mobs, run expensive computations (like target selection) only every few ticks.

<!-- src:mods-examples/mob_basic/src/lib.rs -->
```rust
fn load(eid: i32) -> [u8; DATA_LEN] {
    let mut d = [0u8; DATA_LEN];
    let _ = se::data_get(eid, &mut d);
    d
}

fn bump(d: &mut [u8; DATA_LEN], at: usize) {
    let v = u16::from_le_bytes([d[at], d[at + 1]]).saturating_add(1);
    d[at..at + 2].copy_from_slice(&v.to_le_bytes());
}
```

## Appearance

The model is set on the client with `ent::model_json` (or `ent::model`). Put the Blockbench `.bbmodel`, texture PNG and Bedrock animation JSON in the resource bundle (the `res:` field or `mc189_res!`) and call them by name.

<!-- src:mods-examples/mob_basic/src/lib.rs -->
```rust
mc189_res!(
    "puff.bbmodel" => include_bytes!("puff.bbmodel"),
    "puff.png" => include_bytes!("puff.png"),
    "puff.animation.json" => include_bytes!("puff.animation.json"),
);
// …
fn client() {
    ent::model_json("{\"entity\":\"puff\",\"model\":\"puff.bbmodel\",\"texture\":\"puff.png\",\"clips\":\"puff.animation.json\",\"idle\":\"idle\",\"walk\":\"walk\"}");
}
```

Use only models and art you made yourself ([faq.md](../faq.md)).

## Common pitfalls

- **The mob doesn't move**: `TICK` only arrives if `hooks` contains `"tick"`. Also check that the hook function is wired into the macro with `ent_hook = …`.
- **`nav_to` returns false**: the mob couldn't find a path to that spot. `nav_idle` becomes true on arrival.
- **Don't know what `h.ent` is**: it's not a numeric id but the **combined registration index of blocks, items, and mobs in this mod**. If you only registered one mob, it's 0; with a `decl` table, get it via `CONTENT.mob("name")`.
- **Looks wrong only on the client**: the server decides the position. Client-side visuals are what the model and animation handle.

Reference example: `mob_basic` (targeting, chasing, attacking, wandering, saving).
