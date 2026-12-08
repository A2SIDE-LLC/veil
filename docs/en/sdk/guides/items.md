# Items

Items, like blocks, are **owned by the server**. Definitions (max count, durability, tools, food) are written in JSON, and behavior is written as hooks. The template is `mc189_mod_v5!` (see "Shape" in [blocks.md](blocks.md)).

## Minimal example: the `decl::Content` table

Items and recipes are written in a single table. This is the `src/lib.rs` created by `mc189 mod new my_item --template item` (one charm, a paper + glowstone dust recipe, spawns particles on right-click. The image `assets/charm.png` is a placeholder image).

<!-- snip:tpl_item -->
```rust
//! my item — item mod scaffold (`mc189 mod new --template item`). The same wasm runs on both client and server.
//! Items and recipes go in the [`CONTENT`] table only once — registration (both sides), images (client), and hook numbers appear together.
#![no_std]
extern crate alloc;

use mc189_mod_sdk::decl::{Content, Item};
use mc189_mod_sdk::srvitem::{ev, Hook};
use mc189_mod_sdk::{mc189_content, mc189_mod_v5, mc189_res, srvblock};

mc189_res!("charm.png" => include_bytes!("../assets/charm.png"));

/// Definition fields are in docs/en/spec/mods-v5.md §13, recipe fields also §13
const CONTENT: Content = Content::new()
    .items(&[Item::new("charm", r#"{"display":"Charm","stack":16,"hooks":["use"],"lore":["Right-click to sparkle"]}"#).texture("charm.png")])
    .recipes(&[r#"{"type":"shapeless","ingredients":["minecraft:paper","minecraft:glowstone_dust"],"result":{"item":"my_item:charm","count":2}}"#]);
mc189_content!(CONTENT);
const CHARM: u32 = CONTENT.item("charm");

fn common() {
    CONTENT.common();
}

fn client() {
    CONTENT.client();
}

/// Server hook — right-click in air: particles around (EnumParticleTypes 10 = magicCrit)
fn on_item(h: &Hook) -> i32 {
    if h.item == CHARM && h.ev == ev::USE {
        if let Some((_, x, y, z)) = srvblock::entity(h.eid) {
            srvblock::particle(10, x as f32, y as f32 + 1.0, z as f32, 0.4, 0.6, 0.4, 0.1, 16);
        }
    }
    0
}

mc189_mod_v5!(id = "my_item", name = "my item", version = "0.1.0", description = "my item", authors = ["me"],
    groups = ["base", "content", "server"], common = common, client = client, item_hook = on_item);
```

- `.items(&[Item::new("name", definition JSON).texture("png")])`, `.recipes(&[recipe JSON, …])`. The `name` in the definition JSON is filled from the table's name, so you don't need to write it.
- Recipe results are written as `"mod_id:name"` (the template fills the mod name in as the id).
- `CONTENT.item("charm")` is the **hook number**. If blocks are registered together, the number is `block count + item index` (combined registration order of blocks, items, and mobs. See the warning in [blocks.md](blocks.md)).
- Registration order is blocks → items → mobs → recipes → creative tabs. `.tabs(&[…])` is the creative tab JSON.

## Item definition JSON fields

`reg::item_def(json)`, up to 16 KiB.

| Field | Default | Meaning |
|---|---|---|
| `name` | (required) | `[a-z0-9_./]{1,64}`. The `modid:` prefix is prepended |
| `display` | Name as-is | Displayed name, 1..64 chars |
| `tool` | none | `{kind, level, speed, damage}`. `kind` = `pickaxe`·`axe`·`shovel`·`sword`, `level` 0..3 (wood·stone·iron·diamond), `speed` default 2.0, `damage` default 0 |
| `food` | none | `{heal 0..20, saturation default 0.6, always}`. With `always`, it can be eaten even when full |
| `stack` | 1 for tools, else 64 | 1..64 |
| `durability` | 0 | 0..32767. 0 means it never wears out |
| `fuel` | 0 | Furnace fuel ticks |
| `hooks` | `[]` | `use` · `hit_entity` · `use_on_block` |
| `lore` | `[]` | Gray tooltip lines, 8 lines × 128 chars |

`tool` and `food` cannot be used together. If a definition is invalid, that mod fails to load. Tool behavior (mining strength, attack damage, durability loss) and eating (32 ticks) follow vanilla formulas exactly.

`reg::item("name")` is a shorthand that registers a plain material item with no fields, by name alone (up to 64, durability 0).

## Recipes

`reg::recipe(json)`. Up to 1024 per mod.

| `type` | Fields |
|---|---|
| `shaped` | `pattern` (1..3 rows, all the same length), `key` (char → ingredient), `result` |
| `shapeless` | `ingredients` (1..9), `result` |
| `smelting` | `input`, `result`, `xp` (furnace) |

Ingredients are `"name"` or `{"item": name, "meta": n}`; results are `"name"` or `{"item", "count" 1..64, "meta"}`. A name without `:` means `minecraft:`. Vanilla and mod items and blocks all work. If a name cannot be resolved, only that recipe is dropped and a log entry is written.

The template's recipe uses `"result":{"item":"my_item:charm"}` because the `modid:` prefix is prepended to item names.

## Hooks

Only hooks listed in `hooks` arrive as `item_hook`. Arguments are `Hook { ev, item, eid, x, y, z, c, damage }`.

| `ev` | Event | Arguments | Return value |
|---|---|---|---|
| `USE` | Right-click in air | `eid`, `damage` | If 1, vanilla use/eating is skipped |
| `HIT_ENTITY` | Attacked an entity | `eid`, `c` = hit eid | Ignored |
| `USE_ON_BLOCK` | Right-clicked a block | `eid`, `x y z`, `c` = face | If 1, treated as handled |

Inside a hook, use `srvitem` (read/wear out/reduce/give held item) and `srvblock` (read/write the world).

<!-- src:mods-examples/items_basic/src/lib.rs -->
```rust
        ev::USE_ON_BLOCK => {
            if srvblock::get(h.x, h.y, h.z).map(|s| s >> 4) != Some(COBBLESTONE) {
                return 0;
            }
            srvblock::set(h.x, h.y, h.z, STONEBRICK << 4);
            srvblock::sound(h.x as f32 + 0.5, h.y as f32 + 0.5, h.z as f32 + 0.5, "dig.stone", 1.0, 0.8);
            srvitem::damage_held(h.eid, 1);
            1
        }
```

The above is a hook that carves cobblestone into stone bricks on right-click and reduces durability by 1. Block state is `id << 4 | meta`.

## Appearance

Call `item::model("name", "texture.png")` in `client`. It borrows vanilla item model transforms (held appearance). Tools use the matching wooden tool's model, everything else uses the apple. Textures are embedded into wasm via `mc189_res!`.

A tab for this mod is automatically created in the creative menu. If you want to split tabs, call `reg::creative_tab(json)` (`id`, `title`, `icon`, `items`, `hide`) from `common`.

## Calling Directly (No Tables)

This path calls `reg::item_def`, `reg::recipe`, and `item::model` directly (`decl` calls these for you instead; mixing them is fine). Hook numbers in `h.item` are **counted automatically in registration order** when you call directly — a combined sequence with blocks and mobs.

<!-- snip:item_min -->
```rust
#![no_std]

use mc189_mod_sdk::srvitem::{ev, Hook};
use mc189_mod_sdk::{item, mc189_mod_v5, mc189_res, reg, srvblock};

mc189_res!("charm.png" => include_bytes!("charm.png"));

const CHARM: &str = r#"{"name":"moon_charm","display":"Moon Charm","stack":16,"hooks":["use"],"lore":["Right-click for a ding"]}"#;
const RECIPE: &str = r#"{"type":"shaped","pattern":["GG","GS"],"key":{"G":"minecraft:glowstone_dust","S":"minecraft:stick"},"result":{"item":"moon_charm:moon_charm"}}"#;

fn common() {
    // Same order on both sides (unconditionally)
    reg::item_def(CHARM);
    reg::recipe(RECIPE);
}

fn client() {
    item::model("moon_charm", "charm.png");
}

fn item_hook(h: &Hook) -> i32 {
    // h.item is the combined registration order of blocks, items, and mobs (this mod has only one item, so 0)
    if h.item == 0 && h.ev == ev::USE {
        if let Some((_, x, y, z)) = srvblock::entity(h.eid) {
            srvblock::sound(x as f32, y as f32, z as f32, "note.pling", 0.6, 1.6);
        }
    }
    0
}

mc189_mod_v5!(
    id = "moon_charm",
    name = "Moon Charm",
    version = "1.0.0",
    description = "An item that plays a sound on right-click",
    authors = ["me"],
    groups = ["base", "content", "server"],
    common = common,
    client = client,
    item_hook = item_hook,
);
```

`item_hook` is inserted after `block_hook` and before `ent_hook` (the argument order is fixed).

## Common Pitfalls

- **`h.item` numbers don't match**: `h.item` is not a numeric id but the **order in which `item_def` was called** (starting from 0). To identify by name, bake the order into a constant or compare against `srvitem::num("name")`.
- **Crafting doesn't work**: check the server log to see whether every character in `key` appears in `pattern` and whether the ingredient names are correct (`v5 조합법을 못 씀`: "cannot use v5 recipe").
- **`item_hook` isn't called**: Check that the name is written in the JSON `hooks` and hooked into the macro.
- **Mod doesn't load**: You used `food` and `tool` together on one item, or a JSON field name is wrong. If a definition is invalid, the entire mod fails to load.

Reference examples: `items_basic` (tools, food, crafting, furnace), `srv_showcase` (sword + enchantments), `creative_tab_demo`.
