# Items

Items, like blocks, are **owned by the server**. The definition (max stack, durability, tool, food) is written in JSON and behavior is written in hooks. The frame is the `content:` field of the same `veil_mod!` as for blocks (see "Model" in [blocks.md](blocks.md)).

## Minimal example: the `decl::Content` table

Items and recipes are written in a single table. This is the `src/lib.rs` created by `mc189 mod new my_item --template item` (one charm, a paper + glowstone dust recipe, spawns particles on right-click. The image `assets/charm.png` is a placeholder image).

<!-- snip:tpl_item -->
```rust
//! my item — item mod scaffold (`mc189 mod new --template item`). The same wasm runs on both client and server.
//! Items and recipes go in the [`CONTENT`] table only once — registration (both sides), images (client), and hook numbers appear together.
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvitem::{ev, Hook};

/// Definition fields and recipe fields: docs/en/sdk/guides/items.md
const CONTENT: Content = Content::new()
    .items(&[Item::new("charm", r#"{"display":"Charm","stack":16,"hooks":["use"],"lore":["Right-click to sparkle"]}"#).texture("charm.png")])
    .recipes(&[r#"{"type":"shapeless","ingredients":["minecraft:paper","minecraft:glowstone_dust"],"result":{"item":"my_item:charm","count":2}}"#]);
const CHARM: u32 = CONTENT.item("charm");

/// Server hook — right-click in air: particles around (EnumParticleTypes 10 = magicCrit)
fn on_item(h: &Hook) -> i32 {
    if h.item == CHARM && h.ev == ev::USE {
        if let Some((_, x, y, z)) = srvblock::entity(h.eid) {
            srvblock::particle(10, x as f32, y as f32 + 1.0, z as f32, 0.4, 0.6, 0.4, 0.1, 16);
        }
    }
    0
}

veil_mod! {
    id: "my_item",
    name: "my item",
    version: "0.1.0",
    description: "my item",
    authors: ["me"],
    groups: ["base", "content", "server"],
    res: ["charm.png" => include_bytes!("../assets/charm.png")],
    content: CONTENT,
    item_hook: on_item,
}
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
| `display` | the name as is | Display name, 1..64 characters (tooltip, inventory, creative search). If the resource pack has the lang key `item.<modid>:<name>.name`, that comes first — for per-language names see "Display names" in [blocks.md](blocks.md) |
| `tool` | none | `{kind, level, speed, damage}`. `kind` = `pickaxe`·`axe`·`shovel`·`sword`, `level` 0..3 (wood·stone·iron·diamond), `speed` default 2.0, `damage` default 0 |
| `food` | none | `{heal 0..20, saturation default 0.6, always}`. With `always`, it can be eaten even when full |
| `stack` | 1 for tools, else 64 | 1..64 |
| `durability` | 0 | 0..32767. 0 means it never wears out |
| `fuel` | 0 | Furnace fuel ticks |
| `hooks` | `[]` | `use` · `hit_entity` · `use_on_block` · `craft` |
| `lore` | `[]` | Gray tooltip lines, 8 lines × 128 chars |
| `subtypes` | false | (eng4) An item whose damage value is its "kind" (e.g. mines 0, 1, 2). Different damage values don't stack in one slot and it doesn't wear out (vanilla hasSubtypes) |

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
| `CRAFT` (eng3) | A crafting grid whose result is this item matches (every time the result slot fills) | `eid`, `x` = crafting grid width, `y` = result count, `damage` = recipe result damage. Ingredients via `srvitem::craft_slot(i)`, `craft_nbt(i)` | `srvitem::craft_out(Some(d))` = result damage d · `craft_out(None)` = no result · 0 = unchanged |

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

Call `item::model("name", "texture.png")` in `client`. It borrows the vanilla item model transform (how it looks in hand): tools use the wooden tool of the same kind, everything else uses the apple's. Put the texture inside the wasm with the `res:` field (`mc189_res!` in the old way).

A tab for this mod is automatically created in the creative menu. If you want to split tabs, call `reg::creative_tab(json)` (`id`, `title`, `icon`, `items`, `hide`) from `common`.

## Variants (SDK 0.5.2)

One item split by damage value, each variant with its own name, texture and creative-tab slot (like Forge `getHasSubtypes`/`getSubItems`). Use the `variants` field of the item definition JSON. Example: [`item_variants`](../../../../mods-examples/item_variants/src/lib.rs).
In a `decl` table, `Variant` writes it in one line: the definition is registered with `"subtypes":true` and `"variants"`, and variants given `.texture()` get `item::model_meta` in `client`.

```rust
Item::new("signal_lamp", r#"{"display":"Signal lamp"}"#)
    .texture("lamp.png")
    .variants(&[Variant::new(0, "Signal lamp (red)").texture("lamp_red.png"), Variant::new(3, "Signal lamp (off)")])
```

## Calling Directly (No Tables)

This path calls `reg::item_def`, `reg::recipe`, and `item::model` directly (`decl` calls these for you instead; mixing them is fine). Hook numbers in `h.item` are **counted automatically in registration order** when you call directly — a combined sequence with blocks and mobs.

<!-- snip:item_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvitem::{ev, Hook};
use mc189_mod_sdk::item;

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

veil_mod! {
    id: "moon_charm",
    name: "Moon Charm",
    version: "1.0.0",
    description: "An item that makes a sound on right-click",
    authors: ["me"],
    groups: ["base", "content", "server"],
    common: common,
    client: client,
    item_hook: item_hook,
    res: ["charm.png" => include_bytes!("charm.png")],
}
```

`veil_mod!` fields can be in any order (the old `mc189_mod_v5!` required `item_hook` after `block_hook` and before `ent_hook`).

## Common Pitfalls

- **`h.item` numbers don't match**: `h.item` is not the world's numeric id but this mod's **registration index across blocks, items and mobs combined** (from 0) ("Hook number trap" in [blocks.md](blocks.md)). With a table, compare against `CONTENT.item("name")`; if you registered directly, keep the value returned by `reg::item_def`. `srvitem::num("name")` is **this world's item number** (the one used with `give` and `held`), so it won't match `h.item`.
- **Crafting doesn't work**: check the server log to see whether every character in `key` appears in `pattern` and whether the ingredient names are correct (`v5 조합법을 못 씀`: "cannot use v5 recipe").
- **`item_hook` isn't called**: Check that the name is written in the JSON `hooks` and hooked into the macro.
- **Mod doesn't load**: You used `food` and `tool` together on one item, or a JSON field name is wrong. If a definition is invalid, the entire mod fails to load.

Reference examples: `items_basic` (tools, food, crafting, furnace), `srv_showcase` (sword + enchantments), `creative_tab_demo`.
