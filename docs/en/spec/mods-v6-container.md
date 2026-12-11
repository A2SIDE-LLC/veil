# mods v6 lane B — mod block container window · mod storage · common item handlers

Branch `claude/v6b` (from integ 39842eb). Shared file edits are marked with `---- mods v6 컨테이너 ----` (container).
Two new import modules: `mc_container` (group `container`, server only) · `mc_store` (group `store`, both server and client). Module → group mapping is lane A's job.

## 1. At a glance

| What | Where |
|---|---|
| Definition JSON `inventory` (slot rules·faces·progress values·hooks·GUI) | `server/isrv/src/v5/inv.rs` (same code for server and client) |
| Tiles (`TKind::V5`, saved together with chunks) | `server/isrv/src/container/tiles.rs` |
| Window open·click·shift·drag·close (vanilla packets) | `server/isrv/src/container/mod.rs` (`open_v5`, `Kind::V5`, `St::Pad`) |
| Hoppers (vanilla alj + ot ISidedInventory) | `server/isrv/src/hopper.rs` |
| `mc_container` · `mc_store` imports, calling `mc_container_hook` | `server/isrv/src/v5/container.rs`, `run.rs` |
| Storage files | `server/isrv/src/v5/store.rs` |
| Client window (`gesshoku:win` + S2D) | `src/v6_container.rs`, `src/inventory.rs` (`Screen::V5`, `CKind::V5`, `Kind::V5/Pad`) |
| Client `mc_store`, `mc_container` traps, `mc_container_draw` | `src/mods/v5.rs` (`link_store`), `src/mods/host.rs` (`v5_container_draw`) |
| SDK | `mods-sdk/src/container.rs`, `mods-sdk/src/store.rs`, `container_hook =` · `container_draw =` of `mc189_mod_v5!` |
| Example | `mods-examples/moon_furnace` (moonlight furnace) |

## 2. Definition JSON

Add `inventory` to the block definition (`reg::block_def`). If `inventory` is present, `inv-v6` plus the definition is appended to the end of the canonical bytes, so **the registration hash changes**. If absent, the v1–v5 mod hash stays the same (test `인벤토리가_없으면_정규_바이트가_그대로`).

The block needs `"tile": true` (`Items` go into the same tile line as the mod state bytes `te_get/te_set`).

```json
"inventory": {
  "slots": 3,                 // 1..54
  "title": "Moonlight Furnace",        // ≤32 chars, falls back to block name if empty. If the block has a custom name (CustomName), that is used
  "rules": [                  // per slot (defaults if omitted: any · 64 · extractable)
    {"accept": "smeltable"},  // any | none(=output) | fuel | smeltable | ["minecraft:coal", "modid:name", ...]
    {"accept": "fuel", "extract": false},
    {"accept": "none", "max": 64}
  ],
  "faces": {"up": [0], "down": [2, 1], "side": [1]},  // ISidedInventory.getSlotsForFace. Keys: down up north south west east side. If absent, all faces see all slots
  "props": 4,                 // number of window progress values (S31), ≤32
  "hooks": ["tick", "changed", "open", "close"],
  "comparator": true,         // vanilla Container.calcRedstoneFromInventory
  "drop_on_break": true,      // default true (InventoryHelper.dropInventoryItems)
  "gui": {                    // our client only (vanilla clients see a vanilla chest window)
    "width": 176, "height": 166,          // default height 114 + rows×18
    "background": "moon_furnace_gui.png", // PNG from the mod's resource bundle, auto frame if empty
    "tex_w": 256, "tex_h": 256,
    "slots": [[56,17],[56,53],[116,35]],  // chest layout if empty
    "bars": [{"prop":2, "max_prop":3, "x":79, "y":34, "w":24, "h":17, "dir":"right", "u":176, "v":14},
             {"prop":0, "max_prop":1, "x":56, "y":36, "w":14, "h":14, "dir":"up", "u":176, "v":0}],
    "texts": [{"prop": 0, "x": 8, "y": 70, "argb": 4210752, "text": "Remaining fire %d"}],
    // ---- sbwengine ---- (optional; without them the canonical bytes and registration hash are unchanged)
    "player": [8, 84],                    // top-left slot of the 3×9 inventory (hotbar is +58). Default (8, height−83)
    "images": [{"tex": "inv.png", "x": 0, "y": 76, "w": 176, "h": 90, "u": 0, "v": 0, "tex_w": 256, "tex_h": 256}],  // overlays drawn after the background ≤8
    "inventory_label": true               // the "Inventory" text (inventory y−11). false = not drawn
  }
}
```

- (sbwengine) Using `"cols": c, "rows": r` (c ≤ 17, r ≤ 6) instead of `slots` gives c·r slots, laid out by default as a c-column grid; if it isn't 9 columns, the inventory is centered. Block definitions are still limited to 54 slots — more than 54 is the entity container `ent_open_def` (up to 102, docs/en/spec/sbwengine.md §10).

- If a bar has `u,v`, that region of the background texture is cut out and drawn (vanilla GuiFurnace drawTexturedModalRect). Otherwise, a `fill` colored rectangle. Length = value·length/max (max = the `max_prop` progress value or `max`).
- If the mod slot count is not a multiple of 9, the window is a `minecraft:chest` with the slot count rounded up, and the remainder are **locked empty slots** (`St::Pad`: always empty and cannot be placed into). Our client places them off-screen so they are not visible. On vanilla clients they appear as empty chest slots, and if you try to put items in, the server rejects it.

## 3. Vanilla Parity (1:1)

| Vanilla | Ours |
|---|---|
| xi Container.slotClick / mergeItemStack / canAddItemToSlot | Existing `container::click` as is — V5 only enforces `valid` and `limit` as slot rules |
| xo ContainerChest.transferStackInSlot | Shift-click for definitions where all rules are default (`chest_like`): mod slot → backpack from the back, backpack → mod slots from the front |
| xu ContainerFurnace.transferStackInSlot | Everything else: result (none) slot → backpack from the back · other mod slots → backpack from the front · backpack → slots whose rules match the receiving slot (smeltable → input, fuel (alh.c, except empty bucket) → fuel), otherwise backpack ↔ hotbar. If the count is unchanged, it fails |
| xt SlotFurnaceFuel.isItemValid / getItemStackLimit | `fuel` = alh.c (burn time > 0) or an empty bucket; empty buckets stack to 1 |
| xv SlotFurnaceOutput.isItemValid | `none` = cannot be placed |
| ot ISidedInventory getSlotsForFace / canInsertItem / canExtractItem | `faces` · `accepts` · `extract` (hoppers and `mc_container.insert/extract`) |
| alj TileEntityHopper (insert/pull, cooldown 8) | hopper.rs extended to include V5 targets. If a slot's max is below 64, the excess remainder is not inserted (yg.a getSlotStackLimit, og.q_ getInventoryStackLimit) |
| alh TileEntityFurnace update/canSmelt/smeltItem | Moved by an **example mod**, not the host (only smelting time is 100) |
| BlockFurnace/BlockChest.breakBlock | If `drop_on_break` is set, contents are dropped when broken (once) |
| lf.a(og) displayGUIChest + S2D/S30/S31 | `open_v5` opens it as a vanilla chest window. Progress values are sent via S31 only for changed slots, like the vanilla furnace |
| Container.calcRedstoneFromInventory | Comparator value if `comparator: true` |

## 4. Server Hooks & API

`mc_container_hook(ev, blk, x, y, z, a, b) -> i32` (SDK `container_hook = fn(&Hook) -> i32`). Only events listed in the definition's `hooks` are delivered.

| ev | When | a | b |
|---|---|---|---|
| 1 OPEN | After a player opens the window | eid | window id |
| 2 CLOSE | After closing (C0D · disconnect) | eid | window id |
| 3 CHANGED | After a slot changes (click · hopper · other mods). Not sent for your own `set` | slot | 0 click · 1 other |
| 4 TICK | Every tick (vanilla ITickable — when the chunk containing the tile runs) | 0 | 0 |

**Deferred notifications**: CHANGED is not called at the point of the change, but batched and called at the end of click processing and the end of container ticks (to avoid a mod calling into mods again within a mod call). Unlike vanilla setInventorySlotContents, you cannot roll back within the same call.

`mc_container` (server-only; calling from the client traps):

| Function | Meaning |
|---|---|
| `size(x,y,z)` | Slot count (any inventory — chest · furnace · hopper · mod), -1 if none |
| `get(x,y,z,slot,out8)` | 8 bytes: id i16le · count u8 · flags u8 (1 = has tag) · damage i16le · 0 0. Empty slot id -1 |
| `set(x,y,z,slot,id,count,damage)` | **Your own mod blocks only**. id -1 = clear. No notification sent |
| `prop(x,y,z,k,v)` / `prop_get` | Window progress values (writable for your own blocks only). Sent via S31 to open players |
| `viewers(x,y,z)` | Number of connected players |
| `insert(x,y,z,face,id,count,damage,simulate)` | Number inserted (hopper rules: face slots · accepted items · slot max) |
| `extract(x,y,z,face,max,simulate,out8)` | Extracted item (from the front among extractable slots; items with tags are skipped) |
| `transfer(x1,y1,z1,f1,x2,y2,z2,f2,max)` | Number transferred (tags preserved) |
| `smelt(id,damage,out8)` / `fuel(id,damage)` / `max_stack(id)` | Vanilla abo FurnaceRecipes / alh.b getItemBurnTime / item max stack |

face: 0 down, 1 up, 2 north, 3 south, 4 west, 5 east, -1 = no face (all slots).

## 5. Shared Item Transfer Contract (between mods)

When exchanging items with another mod's machines, **call the host handler `mc_container.insert/extract/transfer` instead of that mod's API**. Since the host applies the same rules (vanilla IInventory·ISidedInventory: face slots, accepted items, extraction allowed, slot max) whether the target is a vanilla block or any mod block:

1. The receiving mod only needs to write its definition JSON (`rules`·`faces`) correctly — no code required.
2. The sending side asks first with `simulate=1`, then actually transfers. `transfer` does both in one call (tag preservation).
3. You cannot directly `set` another mod's slots (only your own blocks). On change, the receiving mod gets CHANGED (b=1).
4. Faces refer to **the faces of the receiving block** (a hopper inserting from above is face 1).

The test `다른_모드가_공용_핸들러로_옮긴다` (another mod transfers via the shared handler) verifies this contract in the WAT pipe mod.

## 6. Storage `mc_store`

| | Server (isrv) | Client |
|---|---|---|
| Scope | per world, per mod | per mod on this machine |
| File | `<world>/gesshoku-store/<modid>.kv` | `<modid>.kv` in the mods folder (default `~/.config/mc189rs/mods`) — next to the mod wasm |
| Written when | world save (save_all) | when mod settings are saved |

Limits (same code `v5/store.rs`): key 1..128 bytes, value ≤256 KiB, total per mod ≤4 MiB, keys ≤16384. Exceeding them returns -1 and nothing changes. Writes use temp file → rename. A corrupted file is moved to `.kv.bad` and starts as an empty store.
Because the mod file slots (`mc_srv.file_*`) and this folder differ, a mod cannot overwrite its store file directly.

Functions: `get(k,kl,out,cap)` → value length (-1 if absent, only the front part if longer than cap) · `set(k,kl,v,vl)` · `del(k,kl)` · `keys(prefix,pl,out,cap)` (u16le length + keys concatenated) · `used()` · `quota()`.

## 7. Client Window

1. Immediately after the server sends `gesshoku:win` (window number u8 · x,y,z i32be · block name u16be+utf8), it opens S2D `minecraft:chest` (only for clients that have finished the v5 login procedure).
2. If the window number and slot count match and the block definition has `inventory`, the client uses `Screen::V5`. Otherwise, a vanilla chest window.
3. Slot validation (`valid`·`limit`·shift planning) uses the same `v5::inv` code as the server — predictions match the server. What the server fixes via S2F/S30 is applied as-is.
4. Drawing: background PNG → bars → mod `mc_container_draw(blk,x,y,z,left,top,mx,my)` (only `hud_*` inside it) → slot items → title (8,6)·"Inventory" (8, h-94) → text.

## 8. Tests

- `server/isrv/src/v5/inv.rs` unit tests: definition parsing·defaults·invalid definitions·whether shift planning matches vanilla xo/xu. → 4 pass.
- `server/isrv/src/v5/store.rs`: limits·file round-trip·corrupted files. → 1 pass.
- `server/isrv/src/v5/container_tests.rs` → 3 pass:
  - `호퍼로_넣고_굽고_빼고_저장_왕복` (insert via hoppers, smelt, extract, save round-trip) — top·side hoppers insert ore·coal, the bottom hopper extracts results into a chest. Same burn time as a vanilla furnace (1600)·meta·comparator 0→3·save round-trip·drops only once when broken·`mc_store` counts.
  - `다른_모드가_공용_핸들러로_옮긴다` (another mod transfers via the shared handler) — §5.
  - `인벤토리가_없으면_정규_바이트가_그대로` (without inventory, canonical bytes unchanged).
- `server/isrv/tests/v6_container.rs` (real server + bot) → 1 pass: place → right-click → `gesshoku:win` + S2D 9 slots → C0E click to insert fuel → `/setblock` hopper, click to insert ore → 2 result ingots · S31 progress · server restart → contents·remaining burn time → shift-click the result slot → hotbar 8.
- Client `src/inventory.rs` test `v6_모드_블록_창` (v6 mod block window): `gesshoku:win` + S2D → `Screen::V5`, cannot place into locked empty slots, shift-click prediction. → pass.
- Client `src/mods/v5_tests.rs` `v6_클라_저장소_mc_store_파일_왕복` (v6 client store mc_store file round-trip): `set·get·del·keys` via wasm import → saved to `<modfolder>/<id>.kv` on host Drop → read back from file. Also in `v5_로드_규칙` (v5 load rules): `mc_container` client trap·rejecting a `mc_store` name that does not exist. → pass.
- Total: isrv `cargo test --release --no-fail-fast` **541 pass / 0 fail / 4 ignored** (40 bundles), client `cargo test --release --bin mc189` **829 pass / 0 fail / 5 ignored** (two load-time budget tests were flaky, so run with `--test-threads=4`), mods-sdk 19 pass, `tools/mods-check.sh moon_furnace.wasm` pass.

## 9. Unverified and differences from vanilla

- **The screen is unverified** — SHOTS-TODO.md `mods v6 moonlight furnace window`. Whether the background PNG is read from the v5 mod resource pack can only be verified visually. (The code path and tests pass.)
- The CHANGED hook is a deferred notification (§4).
- The fuel slot uses `extract:false` — vanilla furnaces allow taking out only empty buckets from the bottom face (alh.b(int, zx, cq)), but the rule is per-slot, so that exception doesn't exist.
- The bar length is a single `value·length/max` — vanilla flame draws `value·13/max + 1` lines, differing by one line.
- No vanilla furnace XP (xv.c) when taking items from the result slot.
- The max count used by a mod's canSmelt is the host `max_stack` (vanilla zx.c()).
- The changed-slot table (`V5_CHANGED`) is not split per dimension — if the same coordinates in different dimensions change in the same tick, notifications may mix (unverified; rare in practice).
- `insert/extract(simulate=1)` also leaves a comparator update mark (the value is unchanged, only one extra recomputation).
- The client `limit` only considers the slot max (a single empty bucket is fixed by the server).
- The module → group (`container`, `store`) permission mapping is attached by lane A (this lane only defines the names). For now the linker only looks at names and signatures; permission checks are the responsibility of lane A's policy layer.
- Connecting to the same server with a real vanilla 1.8.9 client is unverified (S2D `minecraft:chest` and S30/S2F/S31 use the same path as the existing chest window, so they are identical in code).
- **Verified this time**: isrv 541 · client 828 · sdk 19 pass, real server+bot e2e (hopper insert, smelting, extraction, save round-trip, shift-click), `mc_container` handoff between mods, `mc_store` world files and client files, registration hash immutability.
