# mods v3 Content Channel Protocol (B3)

This table is the **standard**. Later, the 189rs-only server will implement this document as-is, and the client (`src/content/`) will also implement it as-is. When changing the table, bump `PROTO_VERSION`.
On normal servers (Zatex etc.) the server never REGISTERs this channel, so **nothing happens** (this is normal).

## 0. Background

- Transport is vanilla plugin messages: S3F (server→client) / C17 (client→server) `CustomPayload`. There are only the 4 channel names below.
- **The client only sends after the server announces via REGISTER** (same rules as v2 `channel_send`: no `MC|*`, 32767 bytes max per packet, 20 per second per mod).
  The REGISTER payload the server sends: `gesshoku:content\0gesshoku:veh\0gesshoku:cosm\0gesshoku:mod` (NUL-separated, only the ones needed).
- All integers are **big-endian** (same as the vanilla PacketBuffer). `varint` = vanilla `writeVarIntToBuffer` (max 5 bytes). `str` = varint length (UTF-8 byte count, max 32767) + bytes. `uuid` = 16 bytes (most significant 8, least significant 8). `slot` = vanilla slot serialization as-is (short id, byte count, short damage, NBT).
- Every message: `u8 type` + body. Unknown type, missing bytes, or exceeding limits → **discard the whole message** (do not disconnect; just log a warning).
- Every list has a limit: 4096 item definitions, 64 tabs, 2048 items per tab, 64 window kinds, 64 vehicle kinds, 256 slots per window definition, 32767 per string.
- The server decides. What the client sends is only **key states, emote requests, and hello**; there is no client→server message that gives items or opens windows.

## 1. `gesshoku:content` — Hello, Items, Tabs, Window Kinds

### C→S
| type | name | body |
|---|---|---|
| 0x00 | `Hello` | `u8 proto`(=1) · `varint n` · n × `str mod_id` (enabled mods using v3 content). The server, upon receiving this, sends the S→C definitions below. The client sends this once right after receiving REGISTER |

### S→C
| type | name | body |
|---|---|---|
| 0x00 | `HelloAck` | `u8 proto` · `str server_name` · `u32 content_rev` (a number the server increments every time definitions change) |
| 0x01 | `ItemDefs` | `u8 mode`(0=add/overwrite, 1=clear all and re-send) · `varint n` · n × ItemDef |
| 0x02 | `TabDefs` | `u8 mode`(0=add/overwrite, 1=clear all and re-send) · `varint n` · n × TabDef |
| 0x03 | `WindowKinds` | `u8 mode` · `varint n` · n × WindowKind |
| 0x04 | `VehicleKinds` | `u8 mode`(0=add/overwrite same kind, 1=clear the existing list and replace all) · `varint n` · n × VehicleKind (§2) |
| 0x05 | `Reset` | No body. Clears all item, tab, window, vehicle, and cosmetic definitions (when the server turns mod content off). The client also clears by itself when disconnected |

**ItemDef**
```
varint  id            4096 ~ 32000. If it collides with a vanilla item id (0~2256), that definition is discarded (data/*.json is not touched)
str     name          namespace:name like "gesshoku:wrench". If two share a name, the later one wins
str     display       Display name (§ format codes allowed)
u8      icon_kind     0=borrow a vanilla item appearance · 1=PNG from the mod bundle (16x16 square) · 2=none (magenta-black checker)
str     icon          if icon_kind 0: "id" or "id:damage" (e.g. "280:0"); if 1: a path inside the mod resource bundle (mc189-res) "assets/wrench.png" (first match in enabled mod load order) or "modid:assets/wrench.png" (that mod only). Only a-z 0-9 _ . / - allowed in the name
u8      max_stack     1~64
u16     max_damage    0 means no durability
u8      lines         Number of lore lines
lines × str           Lore line (below the name in the tooltip, gray)
u8      rarity        0 white · 1 yellow · 2 aqua · 3 pink (vanilla EnumRarity)
```
When this id arrives via S→C SetSlot/WindowItems/EntityEquipment, it is read through the vanilla path; only rendering and tooltips use this table. Ids not in the table are treated as "unknown item" like vanilla.

**TabDef**
```
str     id            "gesshoku:machines"
str     title         Tab name (tooltip)
slot-less icon: varint item_id (vanilla or ItemDef id), u16 damage
varint  n             Item count (≤2048)
n × { varint id, u16 damage }
```
Tabs are appended after the vanilla creative tabs. Up to 12 tabs per screen (6 top, 6 bottom) — if overflowing, Forge-style ◀ ▶ paging (the positions and page variables differ from vanilla GuiContainerCreative, so it is documented as **Forge-style**).

**WindowKind** (if the `windowType` string of S2D OpenWindow equals `kind`, it is a mod window)
```
str     kind          "gesshoku:machine"
i16     width, height Background size
u8      bg_kind       0=auto vanilla inventory slot frame (default gray) · 1=mod PNG
str     bg            PNG path if bg_kind 1
varint  nslots        ≤256
nslots × { i16 x, i16 y }       Slot number = list order (vanilla Container.inventorySlots numbering)
u8      nbars
nbars × { u8 id, i16 x, i16 y, i16 w, i16 h, u8 dir(0→ 1↑ 2← 3↓), u32 argb_fill, u32 argb_back }   Progress bar
u8      ntexts
ntexts × { u8 id, i16 x, i16 y, u32 argb, str default }   Text line
```
Bar/text values arrive via vanilla S31 `WindowProperty(window, property, value)`: property number = `bar.id` (0~127, bar fill 0~1000) or `128+text.id` (integer value; substituted if the text contains `%d`). To replace the whole text string, use the `gesshoku:mod` channel.
**Slot clicks are vanilla C0E as-is** — even when the client knows the window kind, it uses the vanilla `Container.slotClick` path when building click packets. There is no new click message.

## 2. `gesshoku:veh` — Vehicles

The vehicle entity itself is spawned by the server as a **vanilla entity** (e.g. minecart, boat, armor stand). The hitbox, collision, and position sent to the server are exactly those of the vanilla entity. This channel only provides **drawing and prediction info**.

### S→C
| type | name | body |
|---|---|---|
| 0x01 | `Bind` | `varint eid` · `str kind` · `str model` (model name from the mod bundle; default if empty) · `i16 seat_dx,seat_dy,seat_dz` (1/100 block, seat offset) |
| 0x02 | `Unbind` | `varint eid` |
| 0x03 | `State` | `varint eid` · `u32 seq_ack` (the input sequence number the server last processed, 0 if not riding) · `u32 server_tick` · `f64 x,y,z` · `f32 yaw,pitch` · `f32 vx,vy,vz` (blocks/tick) · `u8 flags` (bit0 on ground) · `u8 nextra` · nextra × `f32` (server values like RPM or fuel, interpreted by the mod) |

For `State`, the server sends it **every tick for the vehicle I'm riding**, and every 5 ticks for vehicles ridden by others. It arrives alongside the vanilla entity movement packets (S14/S17/S18), and the client uses it only for render interpolation. `yaw,pitch` is the server-authoritative look direction.

**VehicleKind** (entry of `VehicleKinds`)
```
str     kind
f32     max_speed        blocks/tick (forward)
f32     accel            blocks/tick²
f32     brake            blocks/tick²
f32     drag             velocity multiplier per tick (e.g. 0.98)
f32     turn_rate        degrees/tick (max steering angular velocity)
f32     gravity          blocks/tick² (positive = downward)
f32     step_height      blocks
u8      nextra           number of extra fields in State
u8      cam_mode         0=vanilla third person · 1=chase · 2=driver seat
```
Client prediction (§ Client Prediction) uses only these constants. The vanilla entity's movement and collision constants remain unchanged; the mod uses these constants only to push the **drawn position** forward. Prediction applies position only, and does not predict `yaw` or change the model orientation.

### C→S
| type | name | body |
|---|---|---|
| 0x01 | `Input` | `u32 seq` (starting at 1, in send order) · `i8 forward` (−1 0 1) · `i8 strafe` · `u8 flags` (bit0 jump bit1 sneak) · `u16 extra_keys` (bit = key, below) |

The vanilla C0C `Input` (forward/back, left/right, jump, dismount) **always goes out first, unchanged**, through the vanilla path. The `veh` `Input` is sent separately, **only on ticks where an extra key changed, or once per second**, with the keys as actually held (no synthetic input — only values from real keys). `extra_keys` bits: bit0 boost · bit1 brake · bit2 up · bit3 down · bit4 horn · bit5–15 mod-defined (corresponding to `action` mod key numbers 0–10).

### Client Prediction Rules
- Only when I'm riding the vehicle (the bound eid is my `ridingEntity`). Key input → one tick computed from the constants → pushes the drawn position forward.
- When a server `State` arrives, discard inputs up to `seq_ack` and re-apply the remaining inputs from the server position (replay). If the difference between the predicted position and the server position is **8 blocks or more, snap to the server value**; otherwise reduce it by half the difference each tick.
- Prediction is **not inserted** into position/look sent to the server (C03–C06). Prediction is for rendering, camera, and HUD only.
- `State.yaw,pitch` is stored but not used for predicted rotation. Keep the vanilla interpolated yaw/pitch of the render entity and the server-authoritative boundary intact.

## 3. `gesshoku:cosm` — Cosmetics · HD Skins · Emotes (§4)

### S→C
| type | Name | Body |
|---|---|---|
| 0x01 | `Set` | `uuid player` · `u32 rev`(cosmetic revision for that player) · `varint n` · n × Cosmetic |
| 0x02 | `Clear` | `uuid player` |
| 0x03 | `Emote` | `uuid player` · `str emote_id` · `u32 start_tick`(server tick) · `u8 loop` (0 once · 1 repeat) |
| 0x04 | `EmoteStop` | `uuid player` |
| 0x05 | `AssetChunk` | `str asset` · `u8 total`(1–64 chunks) · `u8 index` · `varint len` · bytes(≤16384). Once all chunks arrive, verify it matches `Cosmetic.hash`(SHA-1 hex, 40 chars); discard on mismatch |
| 0x06 | `Policy` | `u8 flags`(bit0 allow HD skins · bit1 allow OptiFine capes · bit2 allow emotes) — the client only accepts what the server has enabled |

In client mod context, `emote_play(id)` only sends the `EmotePlay` below after counting this player's kind-3 emote entries in the order the server sent them and picking a name. If there is no list or `id` is out of range, it is not sent, and the host does not compute the emote pose.

**Cosmetic**
```
u8      kind          0=attach model (attach) · 1=skin (skin) · 2=cape (cape) · 3=emote list (emotes)
str     id            "gesshoku:wings", "skin" ...
u8      src           0=name inside mod bundle (looked up by id) · 1=sent via AssetChunk (asset name) · 2=URL
str     ref           empty string if src 0, asset name if 1, https URL if 2
str     hash          SHA-1 lowercase hex, 40 chars (required for src 1·2; empty string for src 0)
u8      bone          when kind 0: 0 head 1 body 2 right arm 3 left arm 4 right leg 5 left leg 6 cape slot (ignored otherwise)
i16     ox,oy,oz      1/100 pixel offset (kind 0)
```
- Skins (kind 1): PNG, width and height **multiples of 64** (64–512), width:height = 1:1 or 2:1, file ≤ 2 MiB. Keep the vanilla UV proportions.
- Capes (kind 2): PNG, integer multiples of the 22x17 ratio (22k × 17k, k=1–16).
- Anything violating the above, with a wrong `hash`, or blocked by the server's `Policy` is discarded.
- For `src=Bundle` attaches, replace all `:` in `id` with `/`, then look for the two files at that path in the enabled mods' resource bundles. For example, `gesshoku:wings` maps to `gesshoku/wings.json`(ModelFileV1) and `gesshoku/wings.png`. Each file uses the first match in mod load order, with extensions fixed to `.json` and `.png` respectively. `bone` is 0–6, and `ox,oy,oz`, divided as 1/100 pixels, are added to the bone matrix.
- `src=Bundle` HD skin and cape images use `<':' in id → '/'>.png` from the mod bundle. AssetChunk and URL images use the SHA-1 of their content (`Cosmetic.hash`) as the cache key, sharing identical images. Capes use the same bone and sway calculations as the vanilla `LayerCape`, and their texture is copied into `ctx.capes` as an entity atlas layer. Allowed cape sources exceeding the atlas's 256px limit are downscaled with nearest-neighbor while preserving aspect ratio, and the entire 22×17 logical region is mapped onto the cape surface.
- URLs allow only `https://`, file ≤ 2 MiB, 5-second timeout; nothing is downloaded if the client option "Receive remote cosmetics" is off (off by default).
- OptiFine capes (`Policy.bit1` + option on): `http://s.optifine.net/capes/<name>.png` is fetched through the same lane. **It can be turned off.**

### C→S
| type | Name | Body |
|---|---|---|
| 0x00 | `Query` | `varint n` · n × `uuid` — request the cosmetics of newly seen players (≤64 at a time) |
| 0x01 | `EmotePlay` | `str emote_id` — start my emote (the server broadcasts it to others as `Emote`). Only when the mod calls `emote_play` |
| 0x02 | `Equip` | `varint n` · n × `str cosmetic_id` — my cosmetic selection (server validates) |

## 4. `gesshoku:mod` — Mod ↔ Server Arbitrary Messages (Optional)

Mod-to-mod calls (`call_mod`) are client-internal work independent of the server, so they do not use this channel. This channel is only for mods to exchange bytes they construct directly with the server, routed by `mod_id` (like `channel_send`):

`u8 type=0x01` · `str mod_id` · `varint len` · bytes. Identical for client→server and server→client. The receiving mod reads it via v2 `channel_recv`(event 13).

## 5. Limits the client enforces (fixed by testing)

| Item | Limit |
|---|---|
| Single message | 32767 bytes |
| Number of item/tab/window/vehicle definitions | The numbers in §0 |
| Cosmetic assets | 64 pieces, 2 MiB total, 8 assets fetched at once |
| Data a mod passes via `call_mod` | 16 KiB at a time, call depth 4, 2 ms total call time per tick |
| Server message handling | On disconnect, all definitions and state are cleared |

## 6. Unverified (notes before implementation)

- What the vanilla `bcy.handleOpenWindow` does when an S2D `windowType` is not a vanilla string — check in re/src when implementing and record it in `docs/ko/spec/mods-v3-content-handoff.md`.
- The GuiContainerCreative 12 tab/page variables and the ◀▶ positions are unverified until compared against vanilla. Positions in the current implementation are treated as **Forge-style**.

## 7. B3 confirmed wasm table (only for mc_abi >= 3 — abi.rs `V3_IMPORTS`, event 17)

The **B3 host canonical** names and signatures, matched with the C3 SDK. If a v2-or-lower mod uses them, loading is refused. Calls return a ticket first, and the result is sent via event 17 `ModReply`.

| import | Signature | Meaning |
|---|---|---|
| `veh_key_bind` | `(key u32, bit u32) -> u32` | Binds a `key_register` key to a vehicle's `Input.extra_keys` bit (0–15). The bit is on **only while the key is actually held**. 1 on success, 0 on failure |
| `export_fn` | `(name_ptr, name_len) -> i32` | Registers a function name the mod exposes as an inter-mod API (≤32 entries, 1–64 bytes, no spaces). **0 on success, -1 on failure** (SDK `export`) |
| `call_mod` | `(id_ptr, id_len, name_ptr, name_len, data_ptr, data_len) -> i32` | Calls another mod's function. **Asynchronous**: returns a ticket (≥1) or -1 (rejected: size, name, or call-count limit). The answer arrives via event 17 |
| `call_reply` | `(ptr, len) -> i32` | Stores the reply during `mc_call` handling (≤16 KiB). 1 on success, 0 on size overflow. Out-of-memory-range accesses trap per the general ABI rules |

| export | Signature | Meaning |
|---|---|---|
| `mc_call` | `(name_ptr, name_len, data_ptr, data_len) -> u32` | The host calls a name registered via `export_fn`. The reply is stored via `call_reply`; 0 on success, non-0 on failure |

- Event 17 `ModReply` (no subscription, delivered only to the calling mod): `u32 ticket(LE)` · `u8 code` (0 success · 1 no such mod · 2 no such function · 3 cycle · 4 depth · 5 time budget · 6 too large · 7 failure) · data.
- All mod calls are processed after the current callback finishes. `mc_call` is a separate export invocation on the target mod, and the target does not borrow the caller mod's storage.
- Calling a mod already in the chain is a cycle (3); exceeding a chain of 4 is depth (4); 2 ms per full pump and 16 calls per mod per pump.
- For compatibility, the legacy SDK's `mod_reply` import and event 17 `ModCall` / event 18 `ModReply` are also read. Mods that import `mod_reply` receive replies via event 18; canonical mods receive event 17. New mods use the table's `call_reply` + `mc_call`.
- There are **no** imports that expose emote/cosmetic sending (`EmotePlay`/`Equip`/`Query`) to wasm (packet-forbidden principle). Only the `Query` encoder exists as `content::cosm::query`.
