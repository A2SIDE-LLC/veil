# mods v6 lane D — server-side access (data · events · mod packets)

Branch `claude/v6d`. Bundle: `server` (`mc_srv_data`, `mc_srv_event`, and the server side of `mc_net`); client-side `mc_net` = `net`.
The same wasm can run on both client and isrv, and the server-side exports are `mc_server_init`, `mc_server_event`, and `mc_net_recv`
(named to avoid clashing with client v1–v4 `mc_event(u32,u32,u32)`). Shared file changes are marked with `---- mods v6 서버 ----` (server).

## 1. `mc_srv_data` — reading/writing server state (bundle `server`, isrv only)

Same rule as `mc_srv_block` (stage 3) and `mc_srv_ent` (stage 5): you see the server **only inside hooks, `mc_server_tick`, and `mc_server_event`**.
Called outside, they return failure values (-1/false/None). If called on the client, linking succeeds but the moment you call one, that mod alone is unloaded (trap). Registration calls (`cmd_register`, `ench_register`) are also allowed in `mc_server_init`.

Writes don't reimplement vanilla code — they call the **vanilla paths**:
damage = `tick::hurt_ex`/`living::hurt_mob` (vanilla `pr.a(ow,float)` attackEntityFrom),
teleport = `/tp` (`CommandTeleport`), merging entity/tile NBT = `/entitydata`·`/blockdata`,
effects = `/effect`, equipment = `/replaceitem`, time/weather/game rules/spawn/score/op/xp = the vanilla commands via **console (op 4)**.
Item/tile/entity data are **binary NBT (root name "")** bytes — items follow the `zx.b(dn)` writeToNBT shape
`{id:"minecraft:…" or "modid:…", Count, Damage, tag}`.

| import | signature | meaning |
|---|---|---|
| `block` | `(x,y,z)->i32` | state = `id<<4|meta`, unloaded chunk -1 |
| `set_block` | `(x,y,z,state,notify)->i32` | vanilla `adm.a(cj,alz,3)` setBlockState — if notify, neighbor updates + S23 |
| `tile_get` | `(x,y,z,ptr,cap)->i32` | tile NBT (full length, -1 if none) |
| `tile_merge` | `(x,y,z,ptr,len)->i32` | `/blockdata` — overwrites keys |
| `near` | `(x,y,z,r,mask,ptr,cap)->i32` | eids within radius r (≤512), nearest first (≤256). mask 1 players 2 mobs 4 others |
| `info` | `(eid,ptr)->i32` | 96-byte table (kind·flags·coords·velocity·yaw/pitch·health·size·hurt_time·fire) |
| `type_name` | `(eid,ptr,cap)->i32` | vanilla `EntityList` name, v5 mobs are `modid:name` |
| `nbt_get` / `nbt_merge` | `(eid,…)` | `writeToNBT` / `/entitydata` (players refused, like vanilla) |
| `spawn` | `(np,nl,x,y,z,tp,tl)->i32` | `/summon name x y z {nbt}` — new eid (0 = failure) |
| `remove` | `(eid)->i32` | `setDead` (not players) |
| `teleport` | `(eid,x,y,z,yaw,pitch)->i32` | `/tp` |
| `motion` | `(eid,mx,my,mz)->i32` | `setVelocity` (players S12) |
| `damage` | `(eid,amount,src,by)->i32` | vanilla `attackEntityFrom` — 1 = applied. src uses the same numbering as `mc_srv_ent`, by = attacker eid (-1) |
| `heal` | `(eid,amount)->i32` | up to max health |
| `effect` | `(eid,id,secs,amp,hide)->i32` | `/effect` (secs 0 = clear) |
| `set_name` | `(eid,ptr,len)->i32` | name tag (empty string = clear) |
| `equip_get`/`equip_set` | `(eid,slot,…)` | equipment 0 hand 1 feet 2 legs 3 chest 4 head, blank = empty NBT |
| `players` | `(ptr,cap)->i32` | eids of players in this dimension |
| `name`/`by_name` | … | name ↔ eid |
| `player` | `(eid,ptr)->i32` | 48 bytes: health·food·saturation·level·xp_bar·xp_total·gamemode·held·op(-1 if not)·dim |
| `slot_get`/`slot_set` | `(eid,slot,…)` | window 0 slots 1..44, **-1 = held slot** |
| `xp_add` / `food` / `gamemode` | … | `/xp` · food/saturation · `/gamemode` |
| `chat` / `actionbar` / `title` / `title_times` | … | S02 JSON (eid -1 = everyone) · S02 action 2 · S45 · S45 times |
| `score` / `team` | … | `/scoreboard players set|add` · `teams join|leave` |
| `op_level` / `op_set` | … | op level (-1 = not op) · `/op`·`/deop` |
| `pdata_get`/`pdata_set` | `(eid,…)` | `Gesshoku.<modid>` in the `playerdata` NBT (≤16 KiB, survives save/load) |
| `ench_register` | `(ptr,len,max)->i32` | mod enchantment (pass the name without the mod id — isrv prepends `modid:`) |
| `ench_add`/`ench_level` | `(eid,slot,ptr,len[,lvl])` | vanilla `zx.a(aci,int)` / mod names go in `tag.Gesshoku.Ench` + an empty `ench` list (glint). Works on v5 items too, slot -1 = held slot |
| `time`/`time_set`/`weather`/`gamerule`/`gamerule_set` | … | world time·weather (0 clear 1 rain 2 thunder)·game rules |
| `spawn_get`/`spawn_set` | … | world spawn (vanilla `/setworldspawn`) |
| `explode` | `(x,y,z,power,grief)->i32` | `adm.e` newExplosion (no owner) |
| `sound`/`particle` | … | S29 (eid -1 = everyone nearby) · S2A |
| `cmd_register` | `(ptr,len,perm)->i32` | `/name` (perm = op level 0..4). Cannot shadow vanilla command names |
| `exec` | `(ptr,len,op,cap)->i32` | runs one vanilla command as console, capturing output (success/failure) |

## 2. `mc_srv_event` — Event Bus (bundle `server`, isrv only)

`subscribe(kind, phases, priority)` (phases = PRE 1 | POST 2) → the isrv calls
`mc_server_event(kind, phase)->i32` at each spot in vanilla code. Inside, read via `get(ptr,cap)` (the event bytes call it twice: first for total length).
In PRE you can use `cancel`, `set_num`, `set_data`, `set_list`, `suggest`. A return of 1 = block. For kinds·phases that cannot be blocked, `cancel` returns -1.

Event bytes (LE): `u16 kind · u8 phase · u8 flags(1 blockable, 2 blocked) · u16 n · u16 0 · f64×n · u32 len+data · u32 count+(i32 x,y,z)×count`.

| kind | Name | nums | Mutable | Block = vanilla rejected |
|---|---|---|---|---|
| 1 | JOIN | eid, data=name | — (POST only) | — |
| 2 | QUIT | eid, data=name | — (POST only) | — |
| 3 | CHAT | eid, data=text | data | Not broadcast |
| 4 | COMMAND | eid, data=line (without `/`) | — | Neither vanilla nor mod commands run |
| 5 | MOVE | eid, fx,fy,fz, tx,ty,tz, yaw, pitch | — | S08 revert (vanilla "moved too quickly") |
| 6 | INTERACT_BLOCK | eid,x,y,z,face,id,count,damage,held slot | — | No right-click action |
| 7 | INTERACT_ENTITY | eid,target,action(0 use 1 hit 2 use-at) | — | Nothing happens |
| 8 | BLOCK_BREAK | eid,x,y,z,state | — | Vanilla `lg.b` tryHarvestBlock false: block intact · no drops · S23 (+ tile S35) |
| 9 | BLOCK_PLACE | eid,x,y,z,state, dx,dy,dz | — | Place cancelled + that slot S23 · held S2F |
| 10 | ENTITY_DAMAGE | eid, 1 player/2 mob, src, by, amount(, health after in POST) | amount(4) | `attackEntityFrom` false (no damage · knockback · sound) |
| 11 | ENTITY_DEATH | eid,1/2,x,y,z, data=type | — (POST only) | — |
| 12 | ENTITY_SPAWN | eid,x,y,z, data=type | — | That mob does not enter the world |
| 13 | ITEM_USE | eid,held slot,id,count,damage | — | Held slot S2F |
| 14 | ITEM_DROP | eid,id,count,damage,whole stack(1) | — | Held slot S2F |
| 15 | ITEM_PICKUP | eid,item eid,id,count,damage | — | Not picked up |
| 16 | INV_CLICK | eid,window,slot,button,mode,action | — | S32 false + full window resync (vanilla desync path) |
| 17 | CHUNK_LOAD | cx,cz, newly created(1) | — (POST only) | — |
| 18 | CHUNK_POPULATE | cx,cz | — (POST only, after decoration) | — |
| 19 | TICK_START | tick | — (POST only) | — |
| 20 | TICK_END | tick | — (POST only) | — |
| 21 | PROJECTILE_HIT | arrow eid, shooter eid, hit eid(-1), bx,by,bz, 1 entity/2 block | — | No hit |
| 22 | EXPLOSION | owner eid, x,y,z, size, grief | grief(5), list | Entire explosion removed (damage · sound · S27) |
| 23 | CMD_RUN | eid, my command number, data=args | — (this mod only) | — |
| 24 | CMD_COMPLETE | eid, my command number, data=typed line | `suggest` | — |
| 25 | NET_RECV | eid, data=bytes | — (this mod only) | — |

`EXPLOSION.list` is the list of blocks to destroy, and `set_list` keeps only a **subset of the original list** (unlike grief 0, entity damage · sound stay intact).

### Ordering · overlap · budget (deterministic)

- Order: **priority ascending → mod id lexicographic → registration sequence**. Independent of file name · load order.
- Blocked events still keep flowing to later subscribers (the `cancelled` flag). Later ones can release it with `cancel(false)`, and the **final state** wins (Bukkit rule).
  POST cannot be blocked (`cancel` = -1).
- Events raised **inside a mod call (hook · tick · event) are not dispatched on the spot**: PRE is skipped and POST is queued, then delivered in order after the outer call ends (no reentrancy, queue cap `PENDING_MAX = 1024`).
- Budget: per the v5 rules, a 2 ms per-tick window per mod, and trap · epoch overruns bill only that mod. On top of that, a **per-kind per-tick cap** (`kind_cap_us`): MOVE 500 µs, CHUNK_LOAD·CHUNK_POPULATE·INV_CLICK·ITEM_PICKUP·PROJECTILE_HIT 1000 µs, everything else 0 (per-tick window only).
  Kinds that exceed the cap are not dispatched to that mod for the rest of that tick (`ev_skipped`).
- Movement events are emitted vanilla-`PlayerMoveEvent`-style, **only when moved more than 1/256 block² or 10°** (so a stationary client cannot starve ticks).

### State left by a blocked event (same as vanilla rejection)

Break → block stays·no item drop·S23(+S35) · place → S23·hand S2F · drop/use → held slot S2F ·
move → S08 rollback · damage → false · container click → S32 false+full resend · projectile → no hit ·
explosion → nothing happens (the explosion does occur if only the block list is emptied) · pickup → not picked up · spawn → does not enter the world.

## 3. `mc_net` — client side ⇄ server side of the same mod (channel `gesshoku:net`)

One packet = `u8 mod id length ‖ mod id ‖ bytes`. One packet ≤ `NET_MAX = 32000` bytes (vanilla C17's 32767 limit minus the header).

- **Server → client**: `send_to(eid, ptr, len)` (`eid -1` = all players in this dimension who have completed the v5 handshake). Per player·mod, up to 16 packets·256 KiB per tick; excess is dropped. Targets are only 月蝕 clients that have completed the v5 handshake (`St::Ready`).
- **Client → server**: C17 `gesshoku:net` → the server looks up the mod id and fires the `NET_RECV` event. Per player·mod, 8 packets·64 KiB per tick.
- **Client side**: `mc_net.send(ptr,len)` opens only after the v5 handshake is done (`NET_OPEN`), 20 packets per second. On receive, exports `mc_net_recv(ptr,len)`.
- Server events use `kind::NET_RECV` in the `event` function; client side uses the macro `net_recv = function`.

## 4. SDK (`mods-sdk`)

New modules `srvdata`·`srvevent` (kind table·`Event::decode`)·`net`. Optional arguments at the end of `mc189_mod_v5!`:

```rust
mc189_mod_v5!(id = "…", …, common = common,
    server_init = init,     // runs only on isrv once — subscriptions·commands·enchantment registration, etc.
    event = on_event,       // fn(&srvevent::Event) -> bool (true = block)
    net_recv = on_packet);  // client: fn(&[u8])
```

`mc_server_init` is called only on isrv right after `mc_common_init` (on the client the export exists but is never called).

## 5. Example `mods-examples/srv_showcase`

- `/home`·`/home set` — mod command registration·tab completion (`/home s` → `set`)·`player_data` (f64 x,y,z)·vanilla `/tp`.
- Regional TNT — empties the block list of `PrimedTnt` explosions within ±24 blocks of world spawn via `set_list` (explosion·entity damage·sounds are vanilla).
- Lifesteal blade `srv_showcase:leech_blade` — v5 item + mod enchantment `srv_showcase:lifesteal` (max 3).
  In the `ENTITY_DAMAGE` POST, the attacker heals 25% of the damage × the held blade's tier via `heal_entity`. If the held blade is a lifesteal blade, tier 2 is added.
- `/ping` — server `send_to` "ping:N" → client `net_recv` replies "pong:N" → server `NET_RECV` reports the round trip in chat.

## 6. Tests

- isrv unit `v5::v6_tests`, 9 tests: ordering (priority→mod id), block/unblock·POST cancel -1, blocked break (one S23·block stays),
  explosion blocking/block trimming, traps·kind limits, mod commands·tab completion·permissions, mc_net round trip·limits, pdata save round trip, no subscription.
- Client `mods::v6_tests`, 5 tests: -1 before NET_OPEN, 20 packets/sec·mod id header, gesshoku:net → mc_net_recv,
  server-only import traps (mc_srv_data·mc_srv_event·mc_net.send_to), send from the same mod is real.
- E2E `server/isrv/tests/v6_server.rs`, 4 tests (real isrv + 47-protocol bots, 25960~25963): /home save·teleport,
  regional TNT inside/outside (ignite 80 ticks), lifesteal blade heal+NBT, mod packet round trip.
- Full: isrv 423 lib + all integration (green), client 832 (+5 ignored), SDK 0/5 ignored, `tools/mods-check.sh` passes.
  v1~v5 registration hashes are verified unchanged by the full v5 test suite passing.

## 7. Bundles & Policy (connected to v6a)

- Bundle names: server-side `server` (`mc_srv_data`, `mc_srv_event`, `mc_net.send_to`), client-side `mc_net` = `net`.
- ---- modgroups (11-26) ---- All three were put into `v6::MODULES` as `server` (including the client's `mc_net.send` — the group `net` is reserved for outside networking `mc_http` and is outside LEGACY, so old mods without groups would be refused at link time). Now using any of these three adds server to "what it uses", and it is not auto-approved (human review).
- The client linker fills server-only imports with **traps**. Actual policy checks (approval, allow-all, hash lists, per-feature permissions) must be attached under these bundle names after merging v6a (`mc_v6`/policy) — this lane only went as far as link rejection and traps.

## 8. Unverified

- Did not measure on a vanilla 1.8.9 client whether S23 is sent twice (helper + original code) when a mod blocks creative item destruction (duplicate S23 looks harmless since both carry the same value, but unverified).
- The explosion cause type name `Bed` is our own name, not a vanilla `EntityList` name (PrimedTnt, MinecartTNT, Fireball, WitherSkull, EnderCrystal are vanilla names).
- Did not verify per-command whether `exec` plaintext output conversion (`cmd_tr::plain`) matches all vanilla messages.
- `tile_get` returns tile NBT in the shape of vanilla `writeToNBT`, but did not exhaustively check whether field names differ from the vanilla ones depending on the tile type.
- The `near` radius of 512 and cap of 256 entities are ABI-determined values (no evidence they match vanilla Bukkit getNearbyEntities values).
- Connection to actual rejection code in policy (v6a) is unverified — see §7 above.
