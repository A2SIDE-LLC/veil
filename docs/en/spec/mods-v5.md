# mods v5 — New Blocks, Items, Mobs, Dimensions (Java-Mod Style) · Design Doc

Status: 2026-11-06 **Stage 1 implementation** (claude/v5, §10) · **Stage 2 static block implementation** (claude/v5b, §11). Stage 3 onward is planning only. shino confirmed: **"Go Java-style"** — like Forge/Fabric, **the same mod runs on both client and server**.
Read first: `mods-roadmap.md` (§2 v5 line, §4 order), `mods-v4.md` (per-module add-only rules), `docs/state/rust-server.md` (isrv status).

## 0. Decisions and Principles
- **The same wasm on both sides.** A single mod file (`.wasm`) contains common, client, and server code together. The client (mc189) and server (isrv) open the same file with the same wasmtime.
  In singleplayer, the built-in isrv opens the same mods folder → same structure as Forge's "integrated server".
- **v5 content is isrv-only.** On Paper and vanilla servers, v5 modules are turned off and only v1~v4 mods (visual-only ones) run. We will not build a Paper bridge plugin
  (the ItemsAdder-style borrowing of block states can't change collision shapes, so it doesn't fit v5's goals). If it ever becomes necessary, design it separately then.
- **The server is in charge.** Block behavior, mob AI, drops, and crafting results are decided by the server (isrv). The client only predicts and renders using the same definitions.
- **Collision and shapes are data, not code.** Per-block-state collision boxes are defined solely by a table (list of AABBs) provided at registration. Since both sides read the same table,
  movement prediction and server-side checks are bit-identical (the basis for zero anti-cheat false positives).
- **add-only.** `mc_abi = 5`. v1~v4 mods run unchanged. v5 features are added as **new import modules**, like v4.
- **Name-based ids.** All v5 blocks, items, entities, and dimensions are `modid:name`. Numeric ids are assigned by the server per world and communicated to the client at connection.
  Same direction as future multiversion (1.13+ naming scheme).
- v1~v4 boundaries unchanged: no direct packet sending, no automated input, no drawing through walls. Changing gameplay rules client-side alone still requires `mc_caps` only.

## 1. Mod Bundle Structure
| Part | Runs on | Does |
|---|---|---|
| `mc_common_init` (export) | Both | Registration: blocks, items, entities, dimensions, recipes, tags. **Both sides must produce identical results** — the host compares a hash of registration results |
| `mc_client_init` (export, if present) | Client only | Models, textures, animations, sounds, sky/fog, GUI |
| `mc_server_init` (export, if present) | isrv only | Block behavior, tile entities, mob AI, worldgen hooks, commands |
- Client-side import modules are linked only on the client, server-side import modules only in isrv (splitting at link time instead of Forge's `@SideOnly`).
  Calling a server import from a client code path traps due to the missing link → only that mod is unloaded.
- Additional manifest (`mc189-mod` section) fields: `side` (`both`, `client`, `server`; default `both`), `requires` (other mod ids and version ranges), `id_hint` (optional).

## 2. Registry and Numeric Ids
- Blocks: protocol 47 chunks encode each cell as `id << 4 | meta` (u16) → block ids 0..4095. Vanilla uses 0..197.
  **v5 blocks are assigned from 256..4095** by the server (the vanilla gaps 198..255 are not used — they would collide with 1.12 blocks 198..255).
  Block item id = block number, so **vanilla item ids 256..=453 (through 1.12.2), spare 454..=511, and discs 2256..=2267 are skipped → first block in a new world is 512** (§17).
- Items: assigned from the spare range of vanilla item ids (i16), **4096..31999**. Block items match their block id (vanilla rule).
- Entities: S0F mob types are u8, which is not enough → the "carrier entity" approach in §5.
- Fixed per world: numbers assigned at first registration are saved in `level.dat` as `Gesshoku.Registry` (name→number). On next load, the same numbers are reused.
  If a mod is removed, its block is kept not as an empty slot but as an **"unknown block" placeholder**, preserving data (Forge-style missing mapping handling). Reinstalling the mod revives it.
- At connection: the server sends over the plugin channel `gesshoku:reg` (mod list: id, version, sha256) + (name→number table). The client re-maps its own registration results to those numbers.

## 3. Connection Sequence (Fills the Role of the Forge Handshake)
1. Right after login success, the client sends `REGISTER gesshoku:reg` (the client brand `gesshoku` is already sent).
2. Server → mod list. The client checks whether files with matching sha256 exist in its mods folder/cache.
3. If not, download:
   - **月蝕-signed mods**: downloaded directly by sha256 from the 月蝕 distribution server (private). (Signature verified → cache.) No prompt.
   - **Unsigned mods**: downloaded from the server (`gesshoku:modfetch`), but like resource packs, a **"This server is sending N mods — Accept/Decline"** screen is shown. Declining disconnects.
   - wasm is sandboxed with no file or network access. Still, it's someone else's code, so unsigned ones must always prompt.
   - **My mod with the same id but a different sha256** (v5swap, 2026-11-26 — even with the same version number, e.g. the author rebuilt without bumping it):
     instead of disconnecting, **swap in the server's version for this connection only**. The server version is obtained the same way as a missing mod (cache `<sha>.wasm` → 月蝕-signed (no prompt) →
     Accept/Decline screen). The accept screen shows it separately as `id: my version X → switch to server version Y` (with the same number, `(same version number, different content)`), and
     declining disconnects with `Mod versions differ from server: id — same version number (X) but different content. Declined to download the server version, so disconnected`
     (with different numbers, `id (server Y, mine X)`).
     - Implementation: `Host::add_session_mod`, which loads the server version, sees my version of the same id (enabled or held), puts that id in `swapped`, and calls `apply_gate` —
       the host's `v6_decide` puts that id in the held slot (Held) with the reason `using server version …` **before** the policy decision (the policy/approval decision `policy.rs` is unchanged;
       the server version still goes through the existing session mod decision and signature check). When the connection ends (`drop_session_mods` = leave, disconnect, server change), the server version is unloaded,
       `swapped` is cleared and `apply_gate` runs → my version is loaded back. The wasm in the mods folder is not touched (saving settings when holding my version is the same as other holds).
     - Mods screen: next to that mod, "Using server version" (not red); it is not counted in "N mods held on this server" or the connection notice card.
     - The server (isrv) does not change: if the registry hash differs it disconnects as before — once the client swaps in the server version, the hashes match.
4. Receive the registry and re-map → on mismatch (`mc_common_init` hash differs), disconnect and show "Mod versions differ from server: xxx".
   (Same sha but only the registry hash differs — there is nothing to swap, so it just disconnects.)
5. When done, the server starts sending chunks (the registry must arrive first to render the v5 numbers in chunks).
- **If a vanilla client joins a v5 mod server**: server setting `v5.vanilla_clients = refuse|fallback`. Default `refuse` ("This server requires the 月蝕 client").
  With `fallback`, each block is replaced by the `fallback` (e.g. `minecraft:stone`) recorded at registration — collision shapes may differ, so that server's movement checks should be lenient.

## 4. Blocks
| Field (registration data) | Meaning |
|---|---|
| `name` | `mod id:name` |
| `states` | State properties (up to 16 = 4-bit meta). e.g. `facing`(4), `powered`(2) |
| `collision` | Per-state AABB list (0..1 units, up to 16). Empty = passable |
| `outline` | Selection box (falls back to collision) |
| `hardness`·`resistance`·`tool`·`harvest_level` | Mining time (vanilla formula as-is)·blast resistance·tool |
| `light`·`opacity`·`translucent` | Light emission 0..15·light blocking·transparent |
| `sound` | Vanilla sound group name or mod sound |
| `drops` | Drop table (data) or server hook |
| `fallback` | Substitute block for the vanilla client |
| `item_display` | (sbwengine) block item display — `{"gui": {"rotation": [30,-135,0], "translation": [0,0,0], "scale": [0.3,0.3,0.3]}, "ground": …, "fixed": …}` (keys thirdperson·firstperson·head·gui·ground·fixed; only the given keys override the vanilla stone display) |
- Client: models (ModelFileV1·bbmodel·glb — same reader as v4) and textures go in as **extra atlas layers** (finishing what v4-render left off). Baked into chunk meshing.
- Server hooks (`mc_srv_block`): `on_place`·`on_break`·`on_use`·`on_neighbor`·`random_tick`·`scheduled_tick`·`on_entity_inside`·redstone power input/output.
- Tile entities: the mod defines the NBT, and isrv saves it together with the chunk. Only what needs to go to the client is sent via `gesshoku:te`.

## 5. Items·Mobs·Dimensions
- **Items**: registration data (max stack·durability·tool type·food values) + server hooks (`on_use`·`on_hit_entity`·`on_use_on_block`) + client model·texture.
  Recipes·furnace·brewing are registered as data (JSON) and fed into the isrv vanilla crafting engine.
- **Mobs**: the server spawns a "carrier entity" (a fixed vanilla type, e.g. an invisible armor stand) and announces `entity eid → mod entity name` via `gesshoku:ent`.
  Our client renders it with the v4 `mc_anim` model. AI runs in server hooks (`mc_srv_ent`: tick·damage·death); pathfinding·line of sight·movement physics are exposed as helpers from the isrv mob code.
  Hitbox comes from registration data (width·height) — same on both sides.
- **Dimensions**: protocol 47 only has dimension IDs -1·0·1 → a new dimension is sent as one of the three sky types, and `gesshoku:dim` announces its name·sky·fog·light curve.
  World generation hooks attach to isrv-worldgen.

## 6. Server-side sandbox (isrv)
- Same wasmtime configuration as the client (epoch interruption·memory limit). Plus a **per-tick time budget** (default 2 ms per mod; if exceeded, remaining calls for that tick are skipped; if it keeps happening, the mod is unloaded + server log).
- If a mod traps, only that mod is unloaded and the world keeps running. Its blocks remain as placeholders (§2).
- Files = only `gesshoku/<mod id>/` inside the world folder; no network access.

## 7. Milestones
| Milestone | Content | Done criteria |
|---|---|---|
| 0 | **Fill in isrv vanilla gaps** (starting 2026-11-05) | Feature-gap table vs vanilla server is empty or only "intentionally excluded" remains |
| 1 | Mod bundles·`mc_common_init`·registry tables·`level.dat` saving·login flow·mod download screen | Single·multiplayer login with an empty-registration mod; test hash-mismatch disconnect |
| 2 | Static blocks (model·texture layers·collision·mining·drops·light) | Collision parity test (§8) passes, screenshots |
| 3 | Block behavior·tile entities·redstone | Example: one pipe·one machine |
| 4 | Items·crafting·furnace | Example: new tools·food |
| 5 | Mobs (carrier entity·AI hooks·model) | Example: one mob, save/load round-trip |
| 6 | Dimensions·sky·world generation hooks | Example dimension |
| 7 | SDK·docs·example mod bundle, 月蝕 signature download site | mods-sdk 0.5 |

## 8. Testing
- **Determinism match**: run the same mod through client physics (`src/physics`) and isrv `player_phys`, feed thousands of ticks of random inputs on both sides, and check positions match bit-for-bit.
- Registry: save round-trip after adding/removing/re-adding a mod — numbers stay stable, placeholders, data preserved.
- Join: hash mismatch, missing mod (signed/unsigned), rejection, vanilla client refuse/fallback.
- Sandbox: infinite loops, memory overuse, and trapped mods must not stop the world.
- Tests run against 127.0.0.1 local only.

## 9. Decisions to make (shino)
- Whether to block unsigned mod downloads entirely (currently not: prompt and download).
- Whether vanilla client default stays `refuse`.
- Default per-mod server tick budget.
- When to switch the default singleplayer server from vanilla (Java) to isrv (v5 requires isrv to run in singleplayer).

## 10. Stage 1 implementation (2026-11-06, claude/v5)
### Where
| What | File |
|---|---|
| Shared (client·isrv): manifest v5 fields, version range, registry hash, export scan | `server/isrv/src/v5/mod.rs` (`mc189_isrv::v5`) |
| World number table `level.dat` `Gesshoku.Registry` | `server/isrv/src/v5/table.rs` |
| Join messages `gesshoku:reg`·`gesshoku:modfetch` format | `server/isrv/src/v5/wire.rs` (format table at the top of the file) |
| isrv wasm executor (epoch·64 MiB·tick budget·files) | `server/isrv/src/v5/run.rs` (feature `mods`, on by default) |
| isrv integration (world open·join procedure·vanilla refuse·chunk holdback) | `server/isrv/src/v5/srv.rs`, a few call lines in `server.rs`, `Options.mods_dir`, `serve --mods folder` |
| Client host (v5 linker·`mc_reg`·`mc_srv` traps·ordering) | `src/mods/v5.rs`, `src/mods/host.rs` (`instantiate`, the `impl Host` v5 dispatch at the end) |
| Client join procedure | `src/v5_join.rs`, `src/pkt.rs` (interception before `on_payload`), `src/play.rs` (download screen·disconnect reasons), `src/pkt_gui.rs` `ModPromptScreen` |
| Singleplayer | `src/single.rs` `preferred_kind`·`v5_mods`, `src/single_rust.rs` `start` |
| SDK·examples·checks | `mods-sdk/src/reg.rs`·`srv.rs`·`mc189_mod_v5!`, `mods-examples/reg_empty`, `tools/mods-check.sh` |

### Import table (stage 1)
| Module | Functions (I=i32) | Where | Meaning |
|---|---|---|---|
| `mc_reg` | `block(II)->I`·`item(II)->I` | both, only inside `mc_common_init` (outside returns -1) | register a name `[a-z0-9_./]{1,64}`; the returned value = the index within this mod |
| `mc_srv` | `log(II)->I`·`file_read(IIII)->I`·`file_write(IIII)->I` | isrv only (trap on client) | logging (16 lines per tick), files under `gesshoku/<mod-id>/` (each segment `[a-z0-9_.-]`, depth 4, 4 MiB) |
export: `mc_abi`(=5)·`memory`·`mc_alloc`·`mc_common_init` required; `mc_client_init`·`mc_server_init`·`mc_server_tick`·`mc_init` optional.
On the server, client modules (`mc`·`mc_fx`·`mc_anim`·`mc_render`·`mc_caps`) link as traps, and on the client `mc_srv` links as a trap. Any other module or name fails to load.

### Differences from the plan · decisions
- **Detecting the 月蝕 client**: the plan said "the client already sends brand gesshoku", but our client's brand is `vanilla` (net.rs, unchanged).
  Instead, when the server sends S3F `REGISTER gesshoku:reg\0gesshoku:modfetch`, our client replies with C17 `REGISTER`.
  If there is no reply within 200 ticks (10 s), it is treated as a vanilla client and `refuse`d. `fallback` is a placeholder only — it logs and disconnects like refuse.
- **Ordering**: the server sends the join sequence as-is (S01·brand·position·inventory …) and appends REGISTER + Hello at the end. Only **chunks** are held back until Ready
  (`PlayerV5::holds_chunks`). The registry always goes before the first chunk (tested).
- **Hash in Ready**: the client sends per-mod registry hashes in Ready and the server re-checks them (disconnects on mismatch too). The message on both sides is
  "mod version differs from the server: id". If the client has a mod with the **same id but a different sha256**, it refuses to download and disconnects immediately (with the version shown).
- **requires**: an `{"id": "version range"}` object or a `["id", "id@range"]` array. Ranges: `>=1.0,<2`·`^1.2`·`=1.0`·`*`. If unsatisfied, only that mod fails to load (cascade).
- **id_hint**: `{"name": number}` — when assigning initial numbers, a number is used if it is free and within range. Already-assigned numbers are not changed.
- **Number table storage format**: a single compound `Data.Gesshoku.Registry` of `{"mod-id:name": Int}`. Blocks (256..4095) and items (4096..31999) do not overlap, so the kind is known from the number. If the table is empty and the world never had the key, it is not written (vanilla world's level.dat stays untouched).
- **Placeholders**: numbers belonging to a missing mod are not removed from the table (shown as `missing` in Hello), and those slots in chunks are left with their numbers.
  Only worlds that have a number table preserve 256..4095 on chunk read (`World.v5_keep`); worlds without it clear them to air as before (bit-level — tested).
- **Tick budget**: if a mod's `mc_server_tick` call exceeds 2 ms (`v5.tick_budget_ms`) for 20 consecutive ticks, it is unloaded. Infinite loops are cut off by the epoch deadline (6 ms, the larger of budget×3) and unloaded immediately. In stage 1 there is only one call per tick, so "skip remaining calls in that tick" does not apply.
  An unloaded mod's registrations remain in the join list and number table as-is (block data preserved).
- **Downloading signed mods**: the server passes `<wasm>.sig` next to the mod (or the manifest's `sig`) in Hello, and the client re-verifies it with `caps::verify_mod_sig` against trusted keys (it does not trust the server's word). Stage 1 looks only at `<sha256>.wasm` in the `MC189RS_V5_SIGNED_SRC` folder instead of eklise —
  if absent, it prompts as if the mod were unsigned. Downloaded mods are cached at `~/.cache/mc189rs/v5mods/<sha256>.wasm` (sha re-checked on read).
- **Downloaded mods**: not placed into the mods folder; they are loaded only for that session (`Host::add_session_mod`, unloaded on leaving, not written to config files).
- **Singleplayer**: if `MC189RS_SERVER_KIND` was not chosen and the mods folder contains v5 mods, it opens with isrv (accelerating the §9 "default singleplayer server" decision only when v5 mods exist). If java/paper is chosen explicitly, a log says v5 is disabled. The built-in isrv opens the same mods folder as the client (`mods_dir()`).
- **side = server** mods are not loaded on the client (shown as a "server-only" failure in the mods screen) and are not put in the Hello list (numbers are still assigned).
- Download screen text: "This server is sending N mods" + description + list (5 lines, "and N more" if more) + "Download" "Reject" (Esc = reject). Appearance mimics the real GuiYesNo (awy).

### Tests (all on 127.0.0.1)
- isrv `tests/v5.rs`(25990–25995): multi-connection·registry-before-chunks·no chunks before Ready / hash mismatch disconnect / vanilla refuse and server without v5 unchanged /
  receiving an unsigned mod (chunk assembly·sha)·refusal disconnect / remove·different mod·re-add save round-trip (fixed ids·placeholders·slot preservation·clears as before when no id) /
  trap·infinite-loop mods don't stop ticks. `v5::run` unit: load rejection rules·traps·infinite loops·client import trap·budget of 20 ticks·file paths.
- Client `src/mods/v5_tests.rs`(25996–25998): client host and isrv runner registry hash bits match (test mod·`reg_empty` example), load rules
  (mc_init selection·abi 4 rejection·`mc_srv` called from client path fails only that mod·side=server), connection procedure (same mod·different build·accept/refuse·corrupt·cache·
  月蝕 signature (new key for testing)·asks when signed by someone else's key), real net code + same-process isrv (`single_rust::options` path) end-to-end, 4 cases.
- Headless real binary (serve 25999 + `mc189 play --headless`): accept → received → Ready → chunks 1369, refuse → "mod download refused",
  same id different file → "mod version differs from server: reg_empty (server 1.0.0, mine 1.0.0)" (mod build differs from server).

### Unverified
- Title → singleplayer window path (same-process isrv + same mods folder) hasn't been tried in a window — SHOTS-TODO "v5 mods in singleplayer" (v5 mods in singleplayer). The test emulates the same path with `single_rust::options`.
- Receive screen visuals (SHOTS-TODO "mod receive screen").
- When chunks actually have v5 id (256+) blocks, our client's rendering·physics: not checked since there's no way to place blocks in stage 1. On the isrv side, tables read with `id & 255`, so a v5 block
  may behave like the vanilla block with the same id&255 — fix alongside stage 2 when adding v5 block rows (collision·light·hardness).
- Real eklise signature receiving (none yet, placeholder only).

## 11. Stage 2 implementation — static blocks (2026-11-06, claude/v5b)
### Where
- isrv: `server/isrv/src/v5/block.rs`(reads definition JSON·canonical bytes·boxes·tool table·drops·placement meta·`BlockSet`·per-thread install),
  `block.rs`(row/item ≥ 256 → v5 row or `UNKNOWN`), `mob/blocks.rs`(collision v5 branch — isrv physics is this one for players too), `dig.rs`·`drops.rs`·
  `place.rs`·`cmd_build.rs`·`cmd_item.rs`·`cmd_tr.rs`(give message names)·`proto.rs`(doesn't prepend `minecraft:` to namespaced names)·`server.rs`(install).
- Client: `src/v5_blocks.rs`(install after connection Done·patch mesher table·bake shapes·block item models), `src/mods/v5.rs`(`mc_block.model`·`mc_reg.block_def` link),
  `src/physics/blocks.rs`(collision v5 branch), `src/mod_render.rs`(v5 branch at the front of block_variant), `src/assets.rs`(`push_layer_png`, v5 layers·item models at end of load),
  `src/item.rs`(model_name·display_name v5 branch), `src/play.rs`(`v5_enter`·dig counting), `src/pkt.rs`(`v5_done`), `src/sound.rs`.
- SDK: `mods-sdk/src/reg.rs` `block_def(json)`, `mods-sdk/src/block.rs` `model(name, meta, model, tex)`, a `client = function` slot in `mc189_mod_v5!`.
- Example: `mods-examples/blocks_basic` — `ledge`(state 8: 4 directions × top/bottom slab + backrest, facing4_half, pickaxe level 0)·`moon_lamp`(light 15, glass sound).

### Block definition JSON (`mc_reg.block_def`, up to 64 KiB)
| Field | Default | Meaning |
|---|---|---|
| `name` | (required) | name within the mod `[a-z0-9_./]{1,64}` |
| `states` | 1 | 1..16 (meta) |
| `collision` | full block | list of boxes `[[x0,y0,z0,x1,y1,z1], …]` (all states) or `{"meta": list, …}` (missing states = full block). 0..1, up to 16. Empty list = passable |
| `outline` | box wrapping collision | one box (all states) or `{"meta": box}` |
| `hardness`·`resistance` | 1.5·hardness×5 | -1 = unbreakable |
| `push` | normal | (engfix) piston reaction normal·destroy·block (vanilla Material mobility). With normal, the canonical bytes are unchanged |
| `fire_spread`·`flammability` | 0·0 | (engfix) vanilla BlockFire setFireInfo values. Hook `caught_fire` (ev 10) = burned away by fire |
| `tool`·`harvest_level` | pickaxe·-1 | pickaxe/axe/shovel/sword/shears/none, harvest_level -1..3 (-1 = drops even by hand) |
| `light`·`opacity`·`translucent` | 0·(255 if full block and not transparent, else 0)·false | |
| `sound` | stone | vanilla sound group name (stone/wood/gravel/grass/metal/glass/cloth/sand/snow/ladder/anvil/slime) |
| `place` | fixed | fixed · facing4 · half · facing4_half |
| `drops` | `[{"item":"self"}]` | `{"item": "self"/"minecraft:name"/"modid:name", "count": N or [min,max], "meta", "chance"}` up to 8 rows. No drops if harvest_level isn't met |
| `fallback` | none | placeholder only (no vanilla client substitution yet) |
- The canonical bytes (`canon`) go into the registry hash `blocks-v2` field, so both sides confirm identical definitions at connection. `mc_reg.block(name)` is the definition with the defaults above.

### import table (stage 2 additions)
| Module | Function | Where | Meaning |
|---|---|---|---|
| `mc_reg` | `block_def(II)->I` | both, inside `mc_common_init` | register block from JSON definition, index (-1 on failure) |
| `mc_block` | `model(IIIIIII)->I` | client, inside `mc_client_init` (server traps) | (name, meta or -1, model file, texture file) — files from the `mc189_res!` bundle. 1 = done |
| `mc_block` | `res_put(IIII)->I` | client, inside `mc_client_init` (server traps) | ---- rtmorig ---- (name, PNG bytes) — replaces or adds one PNG in this mod's resource bundle for this run (original image read from the user's pack). Before `model`. 0 = done (docs/ko/spec/rtm-orig.md) |

### Differences from the plan · decisions
- **Block IDs skip vanilla item ids**: block item id = block id, so 256..=431 and 2256..=2267 are unused. First block is **432** (stage 1 expectation 256 corrected to 432).
  → 11-15 §17 corrected to **512** to also skip 1.12.2 items (432.. collides with 1.12's chorus fruit, spectral arrows, shields…).
- **isrv `& 255` fix**: values ≥256 go on the v5 line; missing or out-of-range numbers become `UNKNOWN` (like air, known=false). The client mesher fixes it by walking the v5 raw copy of RawInfo.
- **Placeholder** (mod has a missing id): full cube, unbreakable, no drop, stone shape with a missing texture. The plan only mentioned a "missing block" graphic.
- **Neighbor-dependent blocks** (fences, panes, redstone wire etc. with vanilla neighbor shapes) treat v5 blocks as air — handled in stage 3 hooks.
- **Break overlay** uses the full-cube shape as is.
- **Silk touch and fortune** are not yet applied to v5 drops.
- **fallback**: just the slot (vanilla clients refuse as in stage 1).
- **Block item graphics**: the block shape (meta 0) is added to the item model using the display transform of the vanilla stone item. Name is `modid:name` as-is since there is no translation table (client tooltip, server give message).
- The example textures (`ledge.png` 64×48, `lamp.png`) were generated directly with python to align UVs per pixel (not menimg).

### Tests (all on 127.0.0.1)
- isrv: 7 `v5::block` unit tests, `dig::tests::v5_블록_캐기_시간_드롭_빛` (relative hardness · delayed break 5 ticks · drops · empty drop barehanded · name lookup · placement meta · light 15/14/13 · known=false after removal), 6 in `tests/v5.rs`.
- Client `v5_phys_tests`: **collision match** — upload the same `blocks_basic` definitions to client Host and isrv Runner, check the registration hash matches, then run 4 seeds × 1500 ticks of random input (jump · held directions 8–20 ticks) on a 48×48 field (16% ledge with 8 states · 4% lamp) through client `physics::Player` and isrv `mob::phys::Body`; position, velocity bits, on-ground, and collision match every tick
  (1182/6000 ticks touched a v5 block). **Control**: removing the server-side bundle causes divergence. **Light**: client relight gives lamp 15, neighbors 14, 13.
- Headless E2E (unshare -rn, serve 25990 + `mc189 play --headless`, `MC189RS_V5_AUTO=accept`): receives the mod from the server → id table 432/433 → `/setblock blocks_basic:ledge N`, `moon_lamp`, and `/give` succeed;
  screenshots confirm the 8-state shapes, textures, and lamp block light (F3 `7 block` = 15 − distance 8). Screenshots in `.scratch/v5b-*.png` (not committed).

### Unverified
- In-window: selection box shape, break sound and break particles, 3D held block item, inventory tooltip — SHOTS-TODO "mods v5 stage 2".
- The full end-to-end path of a real player placing/breaking v5 blocks on a server (packet path) was not exercised headless — only isrv unit tests (place/dig) and /setblock.
- Save round-trip: saving/reloading v5 block cells in chunks is covered by the stage 1 tests (id pinning · cell preservation); not re-run separately for stage 2 blocks.
- glb/bbmodel block shapes exist only as code, no examples or tests (only ModelFileV1 is tested).

### Files overlapping other lanes
- perf lane (render/chunk meshing): `src/mod_render.rs` (first 4 lines of block_variant), `src/assets.rs` (end of load · `push_layer_png`), `src/play.rs` (one line inside apply_packs · v5_enter), `src/physics/blocks.rs` (top of add_boxes).
  `src/mesh.rs`, `src/render.rs`, `src/net.rs`, and relay are untouched.

## 12. Stage 3 implementation — block behavior, tile entities, redstone (2026-11-06, claude/v5c)
### Where
- isrv: `server/isrv/src/v5/logic.rs` (firing hooks [`fire`] · scheduling · tile entities · reading power/comparator values · `block_changed`),
  `v5/srvblock.rs` (import module `mc_srv_block`, feature `mods`), `v5/run.rs` (`mc_block_hook` export · `call_hook` · `tick_with` · budget window),
  `v5/block.rs` (definition fields `hooks` · `power_source` · `comparator` · `tile`, `hook` ids, `neighbor_full`), `v5/srv.rs` (`owner` table · `pending` · `busy`),
  `v5/logic_tests.rs` (unit), `tests/v5_logic.rs` (real server + bot), `v5/testkit.rs` `example_wasm` (builds the example for tests).
- v5 branches inserted into vanilla code paths (all marked `---- mods v5 3단계 ----` (stage 3), skipped when no v5 blocks exist):
  `tick.rs` (breakBlock/onBlockAdded in set_block·set_block_quiet, neighbor_changed, world_tick scheduled ticks, onBlockActivated·onBlockPlacedBy in place,
  onBlockHarvested in break_block), `redstone.rs` (update_consumer), `redstone_power.rs` (can_provide_power·weak_power·strong_power_from),
  `redstone_diode.rs` (has_override·override_value), `randtick.rs` (ticks_randomly·random_tick), `player_env.rs` (after_move doBlockCollisions),
  `tileticks.rs` (v5 name write/read), `tile.rs` (remove keeps v5 tiles · sends `gesshoku:te` with chunks), `mob/blocks.rs` (fences·walls·panes).
- Client: `src/mods/v5.rs` (`mc_srv_block` trap link · `decode_te`), `src/mods/host.rs` `v5_te` (→ `mc_client_te`), `src/mods/mod.rs` `v5_te`,
  `src/pkt.rs` (on_payload `gesshoku:te`), `src/physics/blocks.rs` (fences·walls·panes), `src/v5_blocks.rs` (disable `mat_solid` for transparent full cubes).
- SDK: `mods-sdk/src/srvblock.rs`, `block_hook = func` and `client_te = func` in `mc189_mod_v5!`. `mc_srv_block` table added to `tools/mods-check.sh`.
- Example: `mods-examples/blocks_logic` — `lamp`/`lamp_lit` · `dial` · `counter` · `breaker` (the 16×16 textures were generated directly with python).

### Definition JSON fields (stage 3 additions)
| Field | Default | Meaning |
|---|---|---|
| `hooks` | `[]` | Event names to receive: `added`, `removed`, `use`, `neighbor`, `random_tick`, `scheduled_tick`, `entity_inside`, `placed_by`, `harvested` |
| `power_source` | false | Vanilla canProvidePower — dust attaches to it; even if a full cube, it is not a normal cube (power does not pass through the block). Output is the `power_out` value |
| `comparator` | false | Vanilla hasComparatorInputOverride — comparators read the `comparator_out` value |
| `tile` | false | Tile entity (allows `te_set` and `te_sync`) |
- If all four are empty, the registry byte is the same as stage 2 (stage 2 block and registration hash unchanged). If any is present, `logic-v3` ‖ hooks u16be ‖ flags u8 is appended at the end.

### Hooks (export `mc_block_hook(ev, blk, x, y, z, meta, a, b) -> i32`, optional)
| ev | Name | Vanilla | a / b | Call site |
|---|---|---|---|---|
| 1 | added | afh.c onBlockAdded | old state | tick::set_block / set_block_quiet (when the block **type** changes, before neighbor notification — vanilla Chunk.setBlockState) |
| 2 | removed | afh.b breakBlock | new state | Same site, after which the v5 tile is removed (BlockContainer.breakBlock) |
| 3 | use | afh.a onBlockActivated | player eid / clicked face | tick::place, with crouch and empty-hand rules as in vanilla, before vanilla activate. If 1 is returned, placement does not proceed |
| 4 | neighbor | afh.a onNeighborBlockChange | 0 | tick::neighbor_changed + redstone::update_consumer (around dust and sources) |
| 5 | random_tick | afh.b randomTick | | randtick (also counted toward the section `ticks` count) |
| 6 | scheduled_tick | afh.b updateTick | | world_tick scheduled tick (only when the block in that cell is the scheduled block, le.a(boolean)) |
| 7 | entity_inside | afh.a onEntityCollidedWithBlock | eid | player_env::after_move (pk.Q, box shrunk by 0.001) — **players only** |
| 8 | placed_by | afh.a onBlockPlacedBy | eid / face | Immediately after set_block in tick::place |
| 9 | harvested | afh.a onBlockHarvested | eid | tick::break_block, right before breaking |
- `blk` = the ordinal the mod received via `reg::block_def`. Only the return value of use is inspected.
- **Nested calls**: if a hook changes the world and wakes another v5 hook (same wasm cannot be reentered), it is queued and called in order after the outer hook finishes.
  Vanilla block reactions (dust, pistons, etc.) happen immediately in place — the only ordering difference from vanilla is v5→v5 chains. Up to 1024 per outer call (excess is dropped and logged).
- Budget and traps: same rules as stage 1. Budget window = hook and tick calls from the previous `mc_server_tick` through the current one. If 2 ms is fully used within the window, remaining hooks are skipped (0);
  if a tick overruns the window 20 times in a row, it is torn down. If a single call exceeds 6 ms (epoch) or traps, teardown is immediate — the block remains in the world; only the hook stops working.

### import `mc_srv_block` (isrv only — clients trap. The server is visible only inside hooks and `mc_server_tick`; outside, returns -1)
| Function | Meaning |
|---|---|
| `get(x,y,z)->I` · `set(x,y,z,raw)->I` · `set_quiet(x,y,z,raw)->I` | Read raw state / setBlockState 3 (neighbor notification) / 2 (no notification). Only states in the vanilla table and live v5 states |
| `schedule(x,y,z,delay,prio)->I` | Schedule a tick on the block currently in that cell (updateBlockTick, prio −3..3) — stored as TileTicks |
| `powered(x,y,z)` · `power_in(x,y,z)` · `side_power(x,y,z,side)` | adm.z isBlockPowered · adm.A max of six faces · adm.c(pos.offset(side), side) |
| `power_out(x,y,z,weak,strong,mask)` | Per-face output (mask bit k = toward the cq k cell). On change, notify (site) + notify of strongly-power-changed face cells + dust update |
| `comparator_out(x,y,z,v)` | Comparator value 0..15; on change, updateComparatorOutputLevel |
| `te_get(x,y,z,ptr,cap)->len` · `te_set(x,y,z,ptr,len)` · `te_sync(x,y,z,ptr,len)` | Tile server bytes (64 KiB) / client bytes (30 KiB, sent immediately) |
| `sound(x,y,z f32, name, vol, pitch)` · `particle(id, x,y,z, dx,dy,dz, speed, count)` | S29 / S2A (particles 0..41, excluding data-carrying 36..38, distance² 256) |
| `drop_item(x,y,z f32, item, count, meta)` · `break_block(x,y,z,drop)` | spawnAsEntity / destroyBlock (unbreakable block -1) |
| `entity(eid, ptr)` | 32 bytes: type i32 (1 player, 2 mob, 3 item, etc.), 0, x, y, z f64 — nothing else is provided |
| `rand(n)` · `time()->i64` · `num(name ptr,len)` | World RNG (same JRand as isrv random ticks) / world time / my block name → its number in this world |

### Tile entities
- One `TileEntities` line per chunk: `{id:"gesshoku:te", x,y,z, B: block name, D: server bytes, K: client bytes, W·S: per-face weak·strong 6 bytes, C: comparator}`.
  The isrv chunk save/load just carries it along. If `B` differs from the block in that cell, treat it as absent (leftover after the block changed to something else); on write, empty it and write fresh.
- `tile::remove` (removing a vanilla tile) leaves the v5 tile in place and deletes it after the `removed` hook once the block type has changed — so the hook can read the final value.
- Client: S3F `gesshoku:te` = x·y·z i32be ‖ block name (u16be+utf8) ‖ K. Sent on `te_sync` to all players who have finished v5 verification, and per chunk when the chunk is sent.
  The client calls that block's mod's export `mc_client_te(blk, x, y, z, ptr, len)` (drops it if missing; if it traps, only that mod is shut down).
- **Chest-style inventories (design only, not this time)**: add a `V5 { slots: N }` variant to the Tile kind in isrv `container::tiles`, with a definition field `inventory: {slots, title}` →
  on right-click (when `use` returns 0) the isrv opens a vanilla chest window (S2D `minecraft:chest`, multiple of 9) and manages the slots directly (C0E click rules are the isrv chest code).
  Storage is a vanilla `Items` list on the same tile line; comparator value is the vanilla calcRedstoneFromInventory. Mods get `inv_get/inv_set(x,y,z,slot)` imports and an
  `inventory_changed` hook. Hoppers/droppers pushing and pulling just hook into the vanilla IInventory path — pipes are built on top of this.

### Example `blocks_logic` (end state, "one pipe, one machine")
- (a) `lamp`/`lamp_lit`: vanilla ajr BlockRedstoneLight as is — two blocks (light 0/15); onBlockAdded·onNeighborBlockChange turn on immediately (set_quiet = flag 2),
  turning off schedules a tick of 4 → updateTick turns it off if still unpowered. A lit lamp drops an unlit lamp.
- (b) `dial`: state cycles 0→3→0 on each right-click, weak power of state×5 on all faces (`power_source`), lever sound.
- (c) `counter`: u32 in the tile, +1 every scheduled tick of 20, comparator value = value % 16, sent to the client via `te_sync`, right-click = 0.
- (d) `breaker` (machine): vanilla agg dispenser signal rules — when isBlockPowered (at its own cell or above) rises, set triggered (bit 4) and schedule a tick of 4; then destroyBlock the cell in front.
  Item pipes are deferred until the chest-style inventory design above (needs item entity pickup·container imports).

### Remaining stage-2 items
- **Fences·walls·glass panes ↔ v5**: vanilla agt/akn canConnectTo (`material.isOpaque && isFullCube`), aiq canPaneConnectToBlock (`isFullBlock`) — for v5 all three use
  `opaque_cube()` (full cell and not transparent). isrv·client physics add_boxes and the client mesher (RawInfo: full opaque v5 uses the stone copy; full transparent cells have `mat_solid` off) share the same rule.
- **Save round-trip**: unit (write chunk, empty, re-read — blocks·tile D·TileTicks `blocks_logic:counter`) and end-to-end (shut down the server and reopen — numbers·dial state·counter values carry over).
- **Player packet flow**: bot does C10 creative cell → C08 place → C08 right-click (use) → `/gamemode 0` → C07 0·2 dig (bare hand, 9 ticks) → dropped entity; creative C07 0 breaks instantly.

### Differences from the plan·decisions made
- The hook is not an import but a single **export** (`mc_block_hook`) — because isrv is the caller. The side the server provides is the import module `mc_srv_block`.
- Redstone output is a **stored value**, not a callback (vanilla getWeakPower). This avoids calling back into wasm during a dust update. So blocks whose output changes on the fly
  depending on surroundings (like vanilla dust) must recompute in the neighbor hook and write `power_out`.
- Overlapping v5 hooks are queued (above). Vanilla blocks go through immediately as before.
- `entity_inside` fires only for players (mob·item entity doBlockCollisions paths not yet).
- `neighbor`'s a (the notified block) is always 0, since isrv neighbor_changed doesn't know the source.
- Vanilla client `fallback` is still cell-only.

### Tests (all on 127.0.0.1)
- isrv `v5::logic_tests`, 8 tests: lamp (vanilla lever → v5 lamp·vanilla lamp with the same on/off column per tick, re-power while turning off, placed next to power, light 15→14) ·
  dial (vanilla dust strength = state×5, vanilla piston push/pull) · counter (every 20 ticks, vanilla comparator output, 17%16, right-click 0, save round-trip, tile deleted on break) ·
  breaker (vanilla redstone block, 4-tick delay, drops, doesn't re-break, triggered cleared) · fence 85·iron bars 101·wall 139 ↔ full/transparent/half v5 cells (control: stone·air) ·
  trap·infinite-loop hooks (that mod only, within 500 ms) · chain of blocks waking each other (breaks, world keeps going) · hook outside returns -1.
- isrv `tests/v5_logic.rs` (25980·25981): the "player packet flow" above + reopening the server.
- Client `v5_tests::v5_3단계_블록_동작_모드_클라`: the example loads into the client (8 shapes)·registration hash matches isrv·`mc_client_te` delivery·trap shuts down only that mod·calling `mc_srv_block` on the client path fails.
- Full suite: isrv `cargo test --release` (unshare -rn) 502 passed·0 failed (38 bundles) · client `cargo test --release --bin mc189` 813 passed
  (3 tests that require pre-building the example wasm into `target/mod-examples` pass after building; `sound::tests::ticker_switches_menu_game` fails on first run and
  passes on rerun — a file this lane didn't touch, treated as a timing-sensitive test) · mods-sdk 19 passed · `tools/mods-check.sh` passed.
- Headless E2E (unshare -rn, serve 25982 + `mc189 play --headless --still`, `MC189RS_V5_AUTO=accept`, scenes via `/setblock`): screenshot `.scratch/v5c-scene.png` (not committed).
  What's visible — both the vanilla lamp and v5 lamp on either side of a vanilla lever are lit; a v5 lamp without power is off (adjacent dust off); next to a v5 dial (state 2), vanilla dust is lit and a vanilla sticky piston
  pushes a stone block with the arm extended; vanilla comparator·dust in front of the counter are lit; fences·iron bars attach toward the v5 blocks. Client log: `gesshoku:te 38 bytes → mod 1` (counter number every second).
  Piston head·pushed stone position verified via server `/testforblock`. Note: when building the scene, if the block in front of the piston is placed later than the piston, the piston pushes into empty space first and the
  head covers it (same as vanilla behavior, not a bug).
- Unverified (shots): whether dust renders with an "attached shape" toward v5 power (client mesher mesh.rs is a perf-lane file and wasn't touched — the dust next to the dial in the screenshot is dot-shaped),
  sound (click), counter number rendering (the example only receives the value) — SHOTS-TODO "mods v5 stage 3".

## 13. Stage 4 implementation — items, crafting, furnace (2026-11-07, claude/v5d)
### Where
- isrv: `server/isrv/src/v5/item.rs` (reading definitions and recipe JSON, canonical bytes, `ItemSet` = number table + definitions + interpreted recipes, thread install `install/with/def/row/tool/food`,
  vanilla tool comparison `tool_vs_block`), `v5/srvitem.rs` (import module `mc_srv_item`·calling hooks, feature `mods`), `v5/run.rs` (`mc_item_hook` export·`call_item_hook`,
  `mc_reg.item_def/recipe`), `v5/mod.rs` (`Reg.items/recipes`·hash), `v5/srv.rs` (`items`·`item_owner`), `v5/item_tests.rs` (unit tests).
- v5 branches inserted into vanilla spots (all marked with `---- mods v5 4단계 ----` (stage 4) comment, skipped if no v5 items):
  `block.rs` (item table·item_by_name), `craft.rs` (find·remaining·smelt·info), `dig.rs` (tool·tool_wear), `drops.rs` (pick_level·is_shovel),
  `items.rs` (food·attack_damage·use_item·use_on_block hooks at the top), `mob/living.rs`·`tick.rs` (hit_entity hook for attacks, sword·tool wear), `v5/block.rs` (tool for mining v5 blocks).
- Client: `src/v5_items.rs` (connection bundle·baking textures), `src/mods/v5.rs` (`link_items`: `mc_reg.item_def/recipe`, client-only `mc_item.model`, `mc_srv_item` trap),
  `src/mods/host.rs`·`mod.rs` `v5_item_vis`, `src/item.rs` (max count·durability·model name·name·tooltip lore lines·F3+H durability/registry name),
  `src/assets.rs` (append), `src/play.rs` (v5_enter·mining strength tool_strength), `src/act/item_use.rs` (sword blocking·eating), `src/pkt.rs` (leave on disconnect).
- SDK: `mods-sdk/src/reg.rs` (`item_def`·`recipe`), `mods-sdk/src/item.rs` (`model`), `mods-sdk/src/srvitem.rs`, and in `mc189_mod_v5!` add `item_hook = function`.
  Add `mc_item`·`mc_srv_item` and the new `mc_reg` functions to `tools/mods-check.sh`.
- Example: `mods-examples/items_basic` — `moon_shard` (material)·`moon_pickaxe` (new tool)·`moon_bun` (new food) + 3 recipes (the 16×16 textures are generated directly with python).

### Item definition JSON (`mc_reg.item_def`, up to 16 KiB)
`mc_reg.item(name)` (stage 1) is as-is a "shape-only material" (max 64, durability 0). `item_def` is an item with values attached, in the same number slot (4096..31999).
| Field | Default | Meaning (vanilla) |
|---|---|---|
| `name` | (required) | `[a-z0-9_./]{1,64}`, prefixed with `modid:` |
| `tool` | none | `{kind, level, speed, damage}` — kind `pickaxe`(aag)·`axe`(yl)·`shovel`(aaq)·`sword`(aay), level 0..3 (zw.a d(): wood·stone·iron·diamond), speed default 2.0 (material efficiency), damage default 0 (material c()) |
| `food` | none | `{heal 0..20, saturation default 0.6, always}` (zs(int, float, boolean) — always = can eat even when full) |
| `stack` | 1 for tools, otherwise 64 | 1..64 (zw.h maxStackSize) |
| `durability` | 0 | 0..32767 (zw.d setMaxDamage) — 0 means no wear |
| `fuel` | 0 | furnace fuel ticks (aks.b getItemBurnTime) |
| `hooks` | `[]` | `use`·`hit_entity`·`use_on_block`·(eng3) `craft` — when a recipe whose result is this item matches, the mod sets the result damage value (from the ingredients' damage values and NBT) or removes the result (vanilla xq/xy onCraftMatrixChanged result slot) |
| `display` | name as-is | 1..64 characters (visible name, shown as-is without translation key) |
| `lore` | `[]` | up to 8 lines × 128 characters, gray tooltip lines |
| `subtypes` | false | (eng4) subtypes (zw.k getHasSubtypes): the damage value is a "kind" — Shift-move (xi.a mergeItemStack) and client merging don't merge different damage values, F3+H tooltip `#id/damage`, not damageable (zw.m isDamageable = max durability > 0 && !hasSubtypes — no durability bar, Durability line, wear or anvil repair). The creative tab list uses the tab definition's (item, damage) as is |
- tool and food cannot be combined (a single vanilla item class). If a definition is invalid, that mod fails to load.
- **Tool behavior matches vanilla exactly**: for each block, "has effect" matches the blocks where the same-kind vanilla wooden tool is effective (dump of dig_table: if the wooden tool value == 2.0, it has effect) →
  for that block, strength = speed, otherwise 1.0. Swords use vanilla sword values (cobweb 15, plants·vines·leaves·pumpkin 1.5). canHarvestBlock matches a vanilla tool of the same tier
  (pickaxe: obsidian == 3, diamond·emerald·gold ≥ 2, iron·lapis ≥ 1 — aag.b). Wear: za.a onBlockDestroyed (1 if hardness ≠ 0), sword aay 2.
  Attack damage = 1 + kind base (sword 4·axe 3·pickaxe 2·shovel 1) + damage (attribute modifier of za/aay). The test `도구는_정품_도구와_같다` ("tools match vanilla tools") compares 4 kinds × 5 materials × 256 blocks against the dump.
- **Eating follows vanilla zs exactly**: 32 ticks, `heal` and `heal×saturation×2` saturation (zr.a), decrements by one. Start condition = wn.j(always || hunger < 20).
- **Number stability**: the stage 1 number table (`Gesshoku.Registry`) keeps handling it. If a mod is removed, a placeholder remains (max 64, not tool·food, name only) — inventory items are not deleted, and re-adding the mod gives the same numbers.

### Recipe JSON (`mc_reg.recipe`, 1024 per mod, up to 16 KiB)
| type | Fields | Vanilla |
|---|---|---|
| `shaped` | `pattern` (1..3 rows, all same length 1..3, blank = empty slot), `key` (char → ingredient), `result` | abt.a(zx, Object...) — width = row length, ingredients that are blocks get meta 32767 (any), items get 0. Mirrored shapes also match (abr) |
| `shapeless` | `ingredients` (1..9), `result` | abt.b — ingredient meta 0 (blocks and items alike) |
| `smelting` | `input`, `result`, `xp` | abo.a — input meta 32767 |
- Ingredient = `"name"` or `{"item": name, "meta": n}`; result = `"name"` or `{"item", "count" 1..64, "meta"}`. If the name has no `:`, `minecraft:` is assumed. Vanilla items·blocks·v5 items·v5 blocks all work.
- **Attached to the vanilla engine**: appended after the vanilla recipe table in isrv craft.rs (the Forge GameRegistry.addRecipe slot — vanilla ones match first). Number = vanilla count + k.
  For the furnace table, v5 is used only if not present in vanilla. A recipe whose names cannot be resolved drops only that line and is logged (`v5 조합법을 못 씀`, "cannot use v5 recipe") — the mod itself keeps running.
- The client does not interpret recipes (the result slot is sent by the server; the vanilla client does the same). Definition bytes are included in the registry hash.

### Registration hash
- If there are **no item definitions (`item_def`) and no recipes at all, the hash formula is identical to stage 3** (mods written with only `item(name)` in stages 1–3 keep their hash — see test `등록_해시는_아이템이_있을_때만_바뀐다`).
  If present, append `items-v4` ‖ (all item canonical bytes) ‖ `recipes-v4` ‖ (recipe canonical bytes, in registration order).

### Hooks (export `mc_item_hook(ev, item, eid, x, y, z, c, damage) -> i32`, optional, isrv only)
| ev | name | vanilla hook site | args | return value |
|---|---|---|---|---|
| 1 | use | zw.a(zx, adm, wn) onItemRightClick — start of items::use_item | eid, damage | if 1, vanilla use/eating is not performed |
| 2 | hit_entity | zw.a(zx, pr, pr) hitEntity — after hitting, before vanilla durability loss | eid, c = hit eid | ignored |
| 3 | use_on_block | zw.a(zx, wn, adm, cj, cq, ...) onItemUse — start of items::use_on_block | eid, x·y·z, c = face | if 1, handled (no placing) |
- `item` = the order in which that mod called `item_def`. Budget, trap, epoch, and rollback rules are the same as the stage 3 block hooks. `mc_srv_block` can also be used inside the hook, and the block hook lane is cleared after it.

### import `mc_srv_item` (isrv only — traps on the client; only inside the hook, -1 outside)
| function | meaning |
|---|---|
| `held(eid, ptr)->I` | Held slot, 8 bytes: id i16le·count u8·0·damage i16le·0·0; id -1 if empty-handed |
| `damage_held(eid, n)->I` | zx.a(int, pr) damageItem — no damage in creative; on breaking, stat.breakItem and clear the slot; sends the slot |
| `consume_held(eid, n)->I` | Reduce count (unchanged in creative); returns remaining count |
| `give(eid, item, count, meta)->I` | Put into inventory (wm.a addItemStackToInventory); anything that does not fit is dropped at the player's feet |
| `num(name ptr, len)->I` | Registered name → item number in this world |

### Client
- On connection (`v5_join` Done), builds and installs an `ItemSet` from the server's number table + own mod definitions — max stack size·durability bar·name·tooltip·mining strength (prediction)·eating (32-tick pose·sound·particles)·sword blocking are all visible.
- Visuals: `mc_item.model(name, texture PNG)` (from `mc_client_init`) → adds an atlas layer as in stage 2 + bakes with the vanilla ItemModelGenerator (bgp: front/back planes + pixel border).
  First-person·third-person·GUI transforms are borrowed from vanilla models — tools use the same type of wooden tool (`wooden_pickaxe` …), everything else `apple`.

### Deviations from the plan · decisions
- Food and tools are vanilla classes only (4 tool types; hoe, bow, armor, and potion-effect foods are not yet supported — add more kinds if needed).
- v5 items cannot be enchanted (isrv info: enchantability 0). Anvil repair follows vanilla rules if durability > 0.
- Recipes are interpreted only on the server side; vanilla 1.8.9 has no recipe book or NEI either.

### Tests
- isrv `v5::item::tests` 5 tests (definition parsing·canonical bytes·recipe parsing·vanilla default meta·tool = diff against vanilla tool dump) + `v5::item_tests` 7 tests
  (hash unchanged·example numbers/tables/remove and re-add·crafting (pickaxe·bread·insufficient·vanilla wooden pickaxe)·furnace full 200 ticks·mining formula/drops/durability/attack damage·eating·example hook·WAT hook/trap/-1 outside hook).
- Client `v5_tests::v5_4단계_아이템_모드_클라`: example appears on the client (3 visuals)·registration hash matches isrv·max stack/durability/food in the join bundle·`mc_srv_item` fails on the client.
- Client `v5_items::tests` 2 tests: generated model face count (vanilla bgp merges same-line borders into one piece)·join bundle query/leave.
- Full (build server, unshare -rn): isrv `cargo test --release` 521 pass·1 fail (`mt_save::server_autosave_tick_900` — save worker timing test, fails under build server load,
  passes 2/2 when run separately, file outside this lane) · client `cargo test --release --bin mc189` 826 pass (once `v3_call_mod_roundtrip_and_errors`·`v3_call_cycle_is_blocked`
  failed with R5 under load, passes on rerun — v3 call budget tests, not touched by this lane) · mods-sdk 19 pass · `tools/mods-check.sh items_basic.wasm` pass.
- Unverified: with a real connection (bot packets C08/C0E·headless client), no E2E that runs crafting result slot·eating·hooks end to end — unit tests have loaded the same wasm onto both the isrv server struct and the client host.
- Unverified (screenshots): inventory·hotbar visuals, held item rendering, tooltip, durability bar, eating pose — SHOTS-TODO "mods v5 stage 4".

### Unverified / differs from vanilla (outside this lane, not fixed)
- isrv starts eating even in creative mode (vanilla wn.j returns false when disableDamage is set); no random.burp sound when eating finishes; the client doesn't check canEat.
- isrv has no server-side sword blocking (damage halving) — vanilla sword and v5 sword are the same.
- Attack attribute tooltip line ("+5 Attack Damage") is still not drawn for vanilla items either.

## 14. Stage 5 implementation — mobs (2026-11-07, claude/v5e)
### Where
- isrv: `server/isrv/src/v5/ent.rs` (definitions `EntDef`, bundle `EntSet`, mob state `V5Mob`, save, carrier packets, `spawn`/`summon_cmd`, hook invocation),
  `v5/srvent.rs` (import module `mc_srv_ent`, feature `mods`), `v5/run.rs` (`mc_reg.entity_def`, `mc_ent_hook` export, `call_ent_hook`),
  `v5/mod.rs` (`Kind::Entity` 32000..32767, `Reg.ents`, `ents-v5` hash slot), `v5/srv.rs` (`V5.ents`, entities in the owner table), `v5/logic.rs` `drain_pending`,
  `v5/ent_tests.rs` (unit tests), `tests/v5_ent.rs` (real server + bot).
- v5 branches inserted into vanilla mob code (all marked `---- mods v5 5단계 ----` (stage 5), skipped when no v5 mob exists): `mob/kinds.rs` (`Kind::V5` — not in ALL),
  `mob/mod.rs` (`Extra::V5`, eye height, size, hooks before/after `mob::tick`), `mob/living.rs` (attack_base → hurt event and hurt sound, on_death → death event, drop_few → defined drops,
  xp, talk, living sounds, fire immunity, despawn, death message name), `mob/track.rs` (on first tracking, `gesshoku:ent` + S0E 78, metadata = carrier_meta),
  `mob/store.rs` (tag read/write), `cmd_item.rs` (very front of /summon), `server.rs` (`ent::install` on the thread).
- Client: `src/v5_ents.rs` (new file: number table → bundles, model upload, `gesshoku:ent` pairing, renderer learning), `src/mods/v5.rs` (`mc_ent.model`, `entity_def`, `mc_srv_ent` trap),
  `src/entity.rs` (armor stand 78 + if v5 pair, treat as a creature: interpolation, hurt/death ticks, limbs, registered size and eye height, draw branch), `src/mod_anim_draw.rs` `push_body_red`,
  `src/pkt.rs` (channel, leave on disconnect), `src/play.rs` (enter in v5_enter).
- SDK: `mods-sdk/src/srvent.rs` (`mc_srv_ent` wrapper, `ev`, `src`, `Hook`, `Info`), `mods-sdk/src/ent.rs` (`mc_ent.model`), `reg::entity_def`,
  `ent_hook = function` in `mc189_mod_v5!`, `.glb` and `.bbmodel` added to `res` name rules (the client loader already accepted them). `mc_srv_ent` and `mc_ent` tables in `tools/mods-check.sh`, resources `.bbmodel`, `.glb`, `.animation.json`.
- Example: `mods-examples/mob_basic` — mob `puff` (model, clip, and texture created directly; texture painted with python).

### Entity definition JSON (`mc_reg.entity_def`, up to 16 KiB, inside `mc_common_init`)
| Field | Default (vanilla) | Meaning |
|---|---|---|
| `name` | (required) | `[a-z0-9_./]{1,64}`, real name `modid:name` |
| `width`·`height` | 0.6·1.8 (pk.<init> setSize) | Hitbox 0.1..4 · 0.1..8 — used by server collision, taking damage, and client aiming alike |
| `eye` | height×0.85 (pk.aS) | Eye height (line of sight, pathfinder sight, client name tag) |
| `health` | 20 (pr.aX maxHealth) | 1..1024 |
| `speed` | 0.7 (pr.aX movementSpeed) | Movement speed attribute — the `nav_to` speed is a multiplier applied to this (same meaning as vanilla PathNavigate) |
| `follow` | 16 (ps.aX followRange) | Pathfinding range |
| `kb_resist` | 0 | knockbackResistance 0..1 |
| `attack` | 2 (vv.aX attackDamage) | The value used by `mc_srv_ent.attack` (including effects, same calculation as vv.r) |
| `xp` | 0 (ps.b_) | Experience on death |
| `living_sound`·`hurt_sound`·`death_sound` | ""·`game.neutral.hurt`·`game.neutral.die` (ps.z·pr.bo·pr.bp) | Vanilla sound names, "" = none |
| `talk_interval` | 80 (ps.w) | Interval between living sounds |
| `fire_immune`·`despawn` | false | pk.ab / ps.C canDespawn |
| `hanging` | false | (eng3) hanging only (vanilla un EntityHanging): a non-living entity — breaks on one hit from a fist, arrow, explosion, lightning, falling block or the void (without a `hurt` hook the engine removes it and drops; with one, only a HURT event — the mod breaks it with `remove` or ignores it). Takes no damage from fire, lava, water, falling, potions or itself; arrows don't stick and it doesn't catch fire; no `death` hook. A fist, like vanilla wn.f → un.l(pk), deals 0 damage and costs no hunger or durability |
| `drops` | `[]` | `{item, count: n or [min,max], meta, chance}`, up to 8 rows — item is a `minecraft:name` or a v5 block/item `modid:name` (after merging with stage 4). On drop, looked up by this world number; unknown names and placeholder items of missing mods are skipped |
| `hooks` | `[]` | `tick`·`hurt`·`death`·`spawn` |
- The canonical bytes (name, size, attributes, sounds, flags, hooks, drops) go in the `ents-v5` slot of the registration hash — **only mods with entities** get that slot. Stage 1–3 mod hashes are unchanged
  (the test `엔티티_없는_등록_해시는_그대로` computes the stage 2 expression separately and compares). Even a 0.1 difference in hitbox causes a disconnect on join (both sides must match).
- Number table: `Kind::Entity` = 32000..32767 (after blocks 256..4095 and items 4096..31999). Stored together in level.dat `Gesshoku.Registry`; if a mod is missing, placeholders are used.

### Carry entity — invisible armor stand (S0E 78)
- The S0F mob type in protocol 47 is u8, and the vanilla client does not create an entity for unknown IDs → mod mobs cannot be sent directly. So we borrow one vanilla type.
- **Why the armor stand (um, object 78)**: ① It is an EntityLivingBase, so on the vanilla client health · hurt metadata · S19 status 2/3 · S12 velocity · S18/S15–17 movement all go through
  ② When metadata 0 flag 0x20 (invisible), the vanilla bjl RendererLivingEntity.a(renderModel) skips drawing the body because `!ax()` is false (only spectators get 0.15 translucent — vanilla rule as-is), and the armor/hand layers of the big stand renderer are empty because there is no equipment — the vanilla client sees nothing odd
  ③ No AI or sounds on the client (um does not override bo/bp, so pr defaults apply; the client only plays sounds from server S29) ④ The vanilla lh.c sends armor stands as S0E (fk(pk, 78), data 0), so we do the same.
  Alternatives: bat / silverfish (S0F, visible mobs so the vanilla client sees a weird shape), item entity (not a living being — no health or damage) → armor stand.
- Metadata only in slots the armor stand (um.h) has: pk 0–4 · pr 6–9 · um 10 (=0). **We do NOT send ps 15 (NoAI byte)** — the armor stand registers 15 as Rotations (a rotation list), so
  if a byte arrives the vanilla client disconnects with a ClassCastException. Always set 0x20 on the 0 flag.
- Order: on first tracking, to players who have finished the v5 handshake (St::Ready), send S3F `gesshoku:ent` = eid i32be ‖ id u16be ‖ name (u16be+utf8), **then** S0E.
  Our client already knows the pairing when S0E arrives, so from the start it creates a mod mob instead of an armor stand (size = registered width·height, re-centered).
- The vanilla client (only present when running as a server-only mod) receives only the armor stand: invisible, and the targeting box is the vanilla stand's 0.5×1.975 (unconfirmed — below).

### Hooks (export `mc_ent_hook(ev, ent, eid, src, by, amount: f32) -> i32`, optional)
| ev | name | vanilla site | src / by / amount |
|---|---|---|---|
| 1 | tick | task (tasks) site of ps.bK updateEntityActionState | — |
| 2 | hurt | when pr.a(ow, float) attackEntityFrom returns true (damage blocked by invulnerability ticks does not arrive) | cause id · attacker eid (-1) · damage (before armor) |
| 3 | death | pr.a(ow) onDeath (defined drops already dropped) | cause · attacker |
| 4 | spawn | when first entering the world via `mc_srv_ent.spawn` · /summon (not when loaded from a save) | — |
- `ent` = the index this mod received via `reg::entity_def`. Return values are not read yet. Cause ids: 0 other · 1 player · 2 mob · 3 arrow · 4 explosion · 5 fire · 6 lava · 7 drowning · 8 fall · 9 void · 10 magic · 11 wall contact.
- **When called**: before mob ticks in `mob::tick` (`before_mobs`: accumulated spawn/hurt/death events → tick hook) · after mob ticks (`after_mobs`: events generated in that tick).
  hurt·death occur in the middle of isrv mob code (while holding the mob list), so wasm is not called there; instead events are queued in the mob's `events` (up to 64 per mob) and then dispatched —
  this is **notification**, not blocking (damage cannot be canceled or modified; not unconfirmed: this is by design). After the tick hook, isrv runs pathing, movement, look, jumping, and physics (moveEntityWithHeading) in the same tick.
- Budget · traps: same window and rules as the 3-stage block hooks (`call_ent_hook` computes the same as `call_hook`). A block hook triggered by breaking blocks inside an entity hook is queued on the line and drained afterward
  (`drain_pending`). Entity hooks are not re-entered from within a hook (`busy`). Mobs of an unloaded mod remain as bodies only and live on via vanilla mob code (damage · physics · saving).

### import `mc_srv_ent` (isrv only — traps on the client. Only inside hooks and `mc_server_tick`; returns -1 otherwise)
Movement functions work only on **living mobs registered by this mod** (-1 for vanilla mobs or other mods' mobs). Reads (`info` · `can_see` targets) accept any entity.
Helpers all call the isrv mob code directly (the same code as vanilla mobs, not re-implemented):
| function | vanilla | meaning |
|---|---|---|
| `spawn(name ptr,len, x,y,z f64)->eid` | ps constructor + adm.d spawnEntityInWorld | one of my mobs (yaw = rand×360, chunk must be loaded) |
| `remove(eid)` | pk.J setDead | no drops · no XP |
| `info(eid, ptr)` | — | 64 bytes LE: type (1 player 2 mob 3 other) · my index (-1) · x·y·z f64 · yaw · pitch · health · max · width · height f32 · flags (1 on ground 2 in water 4 alive 8 creative/spectator) · hurtTime |
| `nav_to(eid,x,y,z,speed)->1/0` · `nav_to_entity(eid,t,speed)` | sw.a tryMoveToXYZ / tryMoveToEntityLiving | pathfinding (isrv `mob::path`) |
| `nav_stop` · `nav_idle` | sw.n clearPathEntity / sw.m noPath | |
| `move_to(eid,x,y,z,speed)` | qq.a EntityMoveHelper.setMoveTo | straight movement without pathing |
| `look_at(eid,x,y,z,dyaw,dpitch)` | qp.a EntityLookHelper.setLookPosition | |
| `jump(eid)` | qo.a EntityJumpHelper.setJumping | |
| `can_see(eid,t)` | ta.a EntitySenses.canSee (pr.t cache) | |
| `nearest_player(eid,range)` | adm.a(pk,double) | only living survival players (range<0 = unlimited) |
| `target` · `set_target(eid,t)` | ps.u / ps.d(pr) | |
| `attack(eid,t)` | vv.r attackEntityAsMob | defined attack + effects — range check is the caller's job (vanilla rl does it too) |
| `swing(eid)` | server side of pr.bw | S0B action 0 |
| `data_get(eid,ptr,cap)->len` · `data_set(eid,ptr,len)` | — | mod bytes 4 KiB, saved in D |
| `heal(eid,amount)` | pr.h heal | |
| `random_pos(eid,xz,y,ptr)->1/0` | tc.a(py,int,int) findRandomTarget | x·y·z f64 (what EntityAIWander rz uses) |

### Saving
- A single line in the chunk `Entities`: `{id:"gesshoku:ent", E:"modid:name", D: mod bytes, …vanilla entity fields (Pos·Motion·Rotation·Health·HurtTime·DeathTime·UUID·Attributes etc., passed through store::write as-is)}`.
  On read, the number is looked up again via **E (name) → this world's number table** — since the number isn't saved, it can never go stale (the number table itself is fixed).
- World missing the mod: `is_live_tag` is false → not spawned as a mob, left as-is in the chunk list (it survives saving). Reinstall the mod and it comes back to life.
  A vanilla server sees an id not in its EntityList and skips it on read (logged) — open it on a vanilla server and it disappears (same limitation as block placeholders).

### Client drawing
- Shape: `mc_ent.model(json)` (inside `mc_client_init`) — `{"entity","model":".bbmodel|.glb","texture":".png","clips"?:".animation.json","idle"?,"walk"?,"death"?,"scale"?}`.
  Uses the v4 mc_anim loaders (`mods::anim::load`·`load_clips`) as-is. Paired with the number table and uploaded on connection close (`v5_enter`).
- Armor stand (78) + v5 pair is treated by entity.rs **as a creature**: interpolation·hurtTime/deathTime·limbSwing (vanilla pr.l on the client side), size = registered width·height, eye height = from the definition.
  Drawing: idle·walk blended by limbSwingAmount (0..1) (our rule), red flash when hurt (the vanilla RendererLivingEntity hurt color — passed via vertex alpha, same method as m3d),
  death clip when dead; if absent, vanilla rotateCorpse (falls over sideways 90° based on deathTime, sqrt curve).

### Example `mob_basic` (end-to-end "one mob, save round-trip")
- `puff`: 0.6×0.9, health 8, speed 0.25, attack 2, XP 3, drops slimeball 0..2·string 50%, hooks tick·hurt·spawn.
- The tick hook ports two vanilla tasks: **rl** EntityAIAttackOnCollide.e — look at target (30,30), if visible re-path every 4+rand(7) ticks (distance² >1024 +10, >256 +5, path fail +15),
  if distance² ≤ (width×2)²+target width and cooldown 0, attack with a 20-tick cooldown / **rz** EntityAIWander — if no path, with 1/120 chance move to a tc.a(10,7) position.
  Target = nearest survival player not visible within 8 blocks (a trimmed-down EntityAINearestAttackableTarget).
- Mod bytes 6: [0] attack cooldown · [1] path re-find tick · [2..4] times hurt · [4..6] times hit — the save round-trip test checks these values.

### Deviations from the proposal · decisions
- The tick hook occupies the vanilla updateEntityActionState task slot, but is called **pooled before all mob ticks** (wasm can't be called while borrowing the mob list). So within the same tick,
  ordering among mobs (vanilla: per-mob AI → movement) becomes "all mod-mob AI → all mob movement" — AI that reads other mobs' positions may differ from vanilla by one mob.
- hurt·death are notifications (above). There is no way to override attackEntityFrom to change damage like a vanilla subclass.
- The AI task lists (tasks·targetTasks) are empty — vanilla task pieces (rl·rz etc.) are not imported; only helpers are exposed. The example demonstrates rl·rz on the mod side.
- Drops come from the definition table only (no looting bonus·no rare drops, incremented regardless of recentlyHit). v5 item names resolve via `block::item_by_name` (stage 4 finds v5 items too).
- Registration hash: after `blocks-v2`, stage 4's `items-v4`·`recipes-v4` (only when item definitions·recipes exist), then `ents-v5` (only when entities exist). The three rules hash separately, so stage 1–3 mods are unchanged, and item-only mods keep the same stage-4 hash.

### Tests (all on 127.0.0.1)
Build·tests were run on the build server (`nice -n 19`, MemoryMax=16G, `unshare -rn` network isolation). Results after the integ (stage 4) merge:
- isrv `v5::ent_tests` 9 tests (definition defaults·bad definitions, hash unchanged with no entities, numbering·hooks·save round-trip, tag remains when mod removed, transport packet, trap·infinite-loop isolation, pathfinding helpers, vanilla drops, mod item drops)
- isrv `tests/v5_ent.rs` 2 tests (ports 25970~25972): real server+bot, summon→`gesshoku:ent`→S0E 78 (not S0F)→C02 attack→S1A state 2→save (D times-hurt 1)→restart same number→remove mod leaves tag→re-add brings it back to life. Vanilla bot receives only the armor stand with meta 15·no `gesshoku:ent`, no disconnect.
- isrv total 533 pass / 0 fail (39 bundles), SDK 19 pass, client `--bin mc189` 827 pass / 0 fail (including `v5_5단계_몹_모드_클라`).
- Headless end-to-end (build server GTX 750, Vulkan): serve example + `mob_basic.wasm` + `mc189 play --headless`. Client log "[v5] 1 entity (1 shape)"·"gesshoku:ent 22 bytes → mod mob". At first the mob didn't render — `Ent::invisible()` read the transport armor stand's 0x20 as-is and was skipped in the draw hook. After fixing v5-mapped armor stands to ignore 0x20, the top of the purple mob appeared. Terrain (Roofed Forest) blocked a full-body screenshot → SHOTS-TODO.
- Once before the merge, `render::tests::end_sky_box_drawn_dark_and_overworld_not` failed once under parallel execution (passes when run alone; a file this lane never touched). Passed in the final run.

### Unverified
- In a vanilla client (server-only mod) the aiming·hitting box for the armor stand is 0.5×1.975 — differs from the registered hitbox (server-side checks use registered values). Not checked in a vanilla client window.
- Whether removing armor stand meta 15 prevents vanilla client disconnects was verified only against vanilla code (um.h·pz registration) and bots (protocol level) — not checked with a real vanilla 1.8.9 client.
- Death message names use the registered name (`mob_basic:puff`) as-is (no translation key).
- No EntityMob-side rules (despawn on peaceful·light-level spawn·natural spawning) — mobs appear only via /summon·`spawn`.
- Client walk blend weight (limbSwingAmount as-is) is our rule; red is passed via vertex alpha (same assumption as m3d) — window verification SHOTS-TODO "mods v5 stage 5".
- Rides·leashes·name tag attachment·mod-mob push details unverified.
- There is no way to make mod mobs truly invisible (transport armor stands are always 0x20; our client ignores 0x20 on v5 armor stands). Invisibility potion effect unverified.
- Whether mod mobs render correctly full-body in our client (shape·texture·walking·red flash) was seen only from the top in headless — full body unverified.

## 16. Creative Tabs & Spawn Eggs (2026-11-15, ctab)
Just as Forge creates a tab for each mod in the creative window, isrv creates tabs via v5 mod registration and sends them. The client-side tab/◀ ▶ drawing (`src/content/tabs.rs`·`src/inventory.rs`) already existed since v3; what was missing was that **isrv didn't send TabDefs**.

### Where
- isrv `server/isrv/src/v5/ctab.rs` (new file: tab partitioning JSON·tab creation·TabDefs bytes·sending), `v5/srv.rs` (build `V5.tabs` when opening a world, send right after Ready, swallow C17 `gesshoku:content`),
  `v5/mod.rs` (`Reg.tabs`·`add_tab`, `creative_tab` in `REG_IMPORTS`), `v5/run.rs` (import), `v5/ent.rs` (`egg`·`display`), `spawn_egg.rs`·`dispenser.rs` (mod mob eggs).
- Client `src/mods/v5.rs` (import — validation and storage only), `src/v5_ents.rs` `egg`, `src/item.rs` (egg colors·names), `src/inventory.rs` (3 test lookups), `src/play.rs` `--test ctab`.
- SDK `mods-sdk/src/reg.rs` `creative_tab`, `tools/mods-check.sh`. Example RTM: tab `RTM` (icon: powered rail, hides rail body blocks), rolling stock `egg: false` (trains spawn only as powered rail items on rails — RTM train_tick immediately deletes vehicles spawned from items). Egg test uses mob_basic (auto tab, default-colored puff egg).

### What is sent
- When opening a world, for each mod visible to the client (`side` ≠ server): blocks → (block id, 0) · items → (id, 0) · entities → spawn egg (383, entity id). In registration order, meta 0 only (vanilla getSubBlocks default).
- Immediately after connection confirmation (Ready), S3F `REGISTER gesshoku:content` → `gesshoku:content` 0x02 TabDefs (first one mode 1 = full replace; over 30000 bytes, switches to mode 0 and continues). Limits: 64 tabs·2048 per tab (same as client).
- Toggling a mod (singleplayer reopens the world) builds a new table per new connection. On disconnect the client clears it itself. The content Hello the client replies to REGISTER with is received and discarded by isrv.
- `ctab::resend_all` was added for when running mod state changes, but nothing calls it now (isrv has no toggle for running mods. Even mods trapped into a derelict state keep their items, so tabs stay as they are).

### Tab partitioning `mc_reg.creative_tab(json) -> index` (only inside `mc_common_init`, -1 outside, 16 per mod, 16 KiB)
| Field | Default | Meaning |
|---|---|---|
| `id` | (required) | `[a-z0-9_./]{1,64}`, actual tab id `modid:id` (auto tab id is `modid`) |
| `title` | manifest `name` | 1..64 chars |
| `icon` | first entry of the tab | one name |
| `items` | none = everything not taken by another tab of this mod | name list — this mod's names·`modid:name` (other mods' too)·`minecraft:name`; entity names become their eggs |
| `hide` | `[]` | names to exclude when `items` is absent (technical blocks) |
- If never called, one auto tab. It is **not** included in the registration hash (display only — test `탭은_등록_해시를_안_바꾼다`). Unresolvable names are dropped with an isrv log, only for that entry.

### Spawn eggs
- Same slot as vanilla aax (ItemMonsterPlacer): spawn egg 383 + damage = **this world's entity id** (32000..32767, fixed by the id table). No new item ids are used, so the registration hash and id table are unchanged.
- New `entity_def` fields (both outside the hash): `egg` = absent/true (two colors chosen from the FNV hash of the name) · `false` (no egg — doesn't appear in tabs either, like vanilla giant·dragon·wither) · `[base, spot]` (0xRRGGBB integer or `"#rrggbb"`), `display` = display name (defaults to registration name).
- Client rendering: name = like vanilla aax.a(zx): "Spawn" (item.monsterPlacer, meta 0 line) + " " + `display`, colors = like aax.a(zx, int): pass 0 base·1 spot.
- Use (isrv `spawn_egg.rs`, compared against vanilla aax.a onItemUse): at the center of the block beyond the clicked face (top face + y+0.5 for fences·nether fences) call `v5::ent::spawn` (yaw = rand×360, spawn hook),
  named eggs get CustomName, **if not creative, decrement by one**. Using on a mob spawner does nothing (vanilla spawners can't create mod mobs — vanilla writes a pm.b name into the slot). The dispenser follows the same path.
- Vanilla aax's air right-click (spawn on water, onItemRightClick) doesn't exist in isrv even for vanilla eggs — mod eggs don't have it either.

### C10 (creative slot)
- isrv `server.rs` 0x10 already only accepts **creative** as per vanilla lm.a, and `block::item` knows v5 block·item ids — nothing needed fixing. Spawn eggs pass through as vanilla 383.
  The test `tests/v5_ctab.rs` (RTM + mob_basic) verifies on a real server: mod item C10 → `/clear` succeeds, egg C10 → C08 spawn, survival C10 ignored·egg decremented.

### Unverified·differences from vanilla
- Vanilla lm.a's itemDropThreshold (200 limit for dropping out of the window) doesn't exist in isrv (predates this lane).
- RTM's original creative tab layout (tab names·hiding) was not compared with the original — hiding rail body blocks was our judgment call.
- Whether RTM's original has train eggs was not compared with the original (assumed absent, hence `egg: false`).

## 17. Mod IDs Colliding with 1.12 Vanilla Item IDs (2026-11-15, modid)
### Symptoms
When connecting with 1.12.2, the mod block slots in the "RTM" and "RTM Rail" creative tabs appeared as chorus fruit, popped chorus fruit, beetroot soup, dragon's breath, spectral arrow, tipped arrow, lingering potion, shield, elytra, totem of undying, shulker shell…

### Cause (code review)
- isrv `v5/block.rs` `VANILLA_ITEMS = [(256, 431), (2256, 2267)]` — block IDs were only skipped up to **1.8.9 vanilla items**, so v5 blocks started at **432** (`v5/table.rs` `assign`).
- Block item id = block id, so v5 block items 432..=453 shared the same numbers as 1.12 vanilla items (aip registry 432 chorus_fruit … 453 knowledge_book, `data/items1122.json`).
- On the 1.12 path both look up the vanilla table first: client `src/item.rs` `model_name`/`display_name`/`color` checks `ver::v1122::items/names` before v5, and isrv `block::item` also checks `v1122::item::row` before v5 (comment says "collision, so check first").
- v5 items (4096..) and entities (32000..) do not collide with vanilla. The v5 block slot itself (256..) also does not collide with 1.12 vanilla blocks (0..255) — the only collision was **block item IDs**.

### Fixes
- (a) `VANILLA_ITEMS = [(256, 511), (2256, 2267)]`, `FIRST_FREE = 512`. The mod id hint (`id_hint`) uses the same check, so hints in 432..511 are ignored.
- Migration of old worlds (`v5/table.rs`): `Table::from_level` moves blocks whose numbers are no longer valid under the current rules from the loaded number table (old 432..511) to the smallest free IDs, and
  records them in `level.dat` as `Gesshoku.Moved { "432": 512, … }` (not deleted). isrv `World.v5_moved` → `Chunk::from_nbt_v5` replaces old-ID slots with new IDs when reading a chunk and marks that chunk dirty, so the next save writes the new IDs.
  Old IDs can never become block IDs again, so repeated reads are idempotent. Item stacks, pistons (`blockId`), and falling blocks (`Block`) are stored by **name**, so nothing to migrate there.
- (b) Client-side defense `ver::v1122::items::v5_owned`: if the ID is a v5 block ID of the current server, skip the 1.12 table (`def`/`display_name`/`color`) — mod visuals still appear even when connected to a server still running the old isrv (on that server, vanilla 1.12 items with the same IDs appear as mod blocks — fixed only by updating the server).

### ID range table (mod IDs = world number table, common to numeric-id versions)
| Range | Use |
|---|---|
| 0..=197 / 0..=255 | Vanilla blocks (1.8.9 / 1.12.2 — 198..255 are 1.12's observer, shulker box, concrete, etc.). Not used by v5 |
| 256..=453 | Vanilla items (1.7.10 ..=422, 1.8.9 ..=431, 1.12.2 ..=453). Not used by v5 blocks |
| 454..=511 | Reserved (not used by v5 blocks) |
| **512..=4095** (excluding 2256..=2267) | **v5 blocks** (= that block's item ID). Fits in the 1.12 chunk palette's global 13 bits (4096 blocks × meta 16) |
| 2256..=2267 | Vanilla music discs |
| **4096..=31999** | **v5 items** |
| **32000..=32767** | **v5 entities** (eggs are 383 + damage value) |

### When attaching 1.13 ~ 1.16.5 (1.16.5 was done in content1165 — see "1.16.5 content" below)
From the 1.13 flattening, blocks and items have no numeric id/meta (block state ids and item protocol ids differ per registration order). At that point, keep the world number table (name→internal id) as is, and
for that version's path, **build a separate internal id → that version's protocol id table per connection** and send it (Forge-style appending mod names after the vanilla registry ends). Non-collision between internal ids and vanilla numeric ids is a problem only up to 1.12.2; on 1.13+ collisions cannot occur.

### 1.16.5 status (2026-11-26, v1165fix)
- The connection procedure also works over the 1.16.5 wire: isrv `v1165::wire` maps S3F `REGISTER`↔pk `minecraft:register` and C17↔sm namespaced channels (`gesshoku:*`) with the body unchanged,
  and the client `ver::v1165::proto` also maps received `minecraft:register`/`minecraft:brand` to the 1.8 names and outgoing `REGISTER` to `minecraft:register`.
  Before the fix both sides dropped these channels, so the Hello/REGISTER replies never went out and, holding chunks (`holds_chunks`), it disconnected after 10 seconds with "This server requires the 月蝕 client".
- **Content mods (mods that register blocks, items, entities, recipes or tabs) can't be used on 1.16.5 yet**: the wire has no v5 id → 1.16 state/item/entity id table, so
  `v1165::tables::state16` sends mod blocks as air (0) and `item16` sends mod items as None (inside the server they are unchanged, so collision and mining disagree).
  So single-player 1.16.5 worlds open with `v5.content = off` (src/single_rust.rs options), and isrv does not load content mods or mods that require them (`Runner::drop_content`);
  on joining it shows in chat "In 1.16.5 worlds, N content mods (…) are turned off". v5 mods without content (only using gesshoku:net, etc.) stay on.
  The number table is kept, so mod blocks saved in that world remain as "missing block" placeholders. Dedicated 1.16.5 servers don't turn them off and only warn in the startup log (can be turned off with `v5.content=off`).

### 1.16.5 content (2026-11-26, content1165 — docs/ko/spec/content1165.md)
- The v1165fix "single-player 1.16.5 content mods off + notice" and the dedicated server warning were removed. The 1.16.5 wire moves v5 ids **after the end of the vanilla ids**
  (`server/isrv/src/v1165/v5map.rs`, same arithmetic on server and client): block state 17112 + (raw − 4096), block registry 763 + (id − 256), item 976 + (number − 256) (eggs use the entity number).
- Number ranges in 1.16.5 worlds: blocks **1024..3072** (avoiding the client engine's new 1.16 blocks 256..926 and the server extension 3072..), items **..29999** (client new 1.16 items 30000..). Old numbers are moved with `Moved`, and `Moved` is now kept whichever version opens the world.
- `v5.content = off` remains as an admin option (nothing turns it on automatically).

### Testing
- Unit: `v5::block` ID checks, `v5::table` `번호_고정과_자리표시` (512/513/514), `힌트와_종류_바뀜` (ignores 440 hint), `옛_세계_번호_옮기기` (432→512, 433→513, Moved round-trip, no double migration).
- Integration `tests/v5.rs` `옛_규칙_세계의_432번_블록은_512로_옮겨진다`: old number table (432) + chunk slot 432 → open server → Hello 512, chunk received by bot 512, level.dat Moved, saved chunk 512.
- isrv lib 616/624 (parallel); re-running the 8 failures one line at a time leaves only `램프는_정품_램프와_같은_지연으로_켜지고_꺼진다`, which also fails on the pre-fix merge1112 (unrelated to this change).
  Integration v5_ctab 11, v5 7, v1122 1 pass; client `v1122` 37 pass.
- Headless (rtm + mob_basic, `play --single … --test ctab` / `--test ctab12`, 960x540): all 44 slots of the 1.12.2 / 1.8.9 / 1.7.10 "RTM" tabs show the same mod names and IDs (519.., 4164..),
  1.12.2 "RTM Rail" 79 slots (markers 512.., rails 4096..). On 1.12 vanilla tabs (`ctab12` — /gamemode 1 even in singleplayer, prints the 432..453 rows), in all three cases — mod on, mod off, **Paper 1.12.2 vanilla server** —
  the 108 rows for spectral arrow, tipped arrow, splash/lingering potion, dragon's breath, shield, totem of undying match down to the letters, and shield C10 → hotbar/offhand.
  The build server's GTX750 (1GB) hits wgpu Out of Memory after adding RTM visuals, so headless (windowless) capture was done on the dev PC using the build server's build binary.

### Unverified · Limitations
- Before the fix, modded block item stacks with IDs 432..453 saved in a world stored with **1.12 isrv** may have been **saved under vanilla names** such as `minecraft:shield`, because the isrv `block::item` checks the vanilla 1.12 line first — they are indistinguishable from real shields, so they are not migrated.
- If a mod wrote block **numbers** directly into its own storage (v6 store, etc.), they are not migrated (the contract is that mods ask for numbers by name).
