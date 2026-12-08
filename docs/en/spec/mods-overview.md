> **New documentation is at [`docs/en/sdk/`](../sdk/README.md).** This file is an old unified document written in edition history order (v1→v2→v3), and is missing v4 and later (server, blocks, UI, etc.). For new work or looking things up by task, see `docs/en/sdk/`; this file is kept as a reference under the criteria of Chapter 7, "Allowed and Forbidden."

# Building mc189rs Mods (Guide for Mod Authors)

> This document is a guide for people who make mods. Design background is in `docs/ko/spec/mods.md`(v1) and `docs/ko/spec/mods-v2.md`(v2).
> The authoritative references for layout and signatures are `docs/en/spec/mods-v2-abi.md` (v2 confirmed table), `docs/en/spec/mods-v3-abi.md` (v3 model/animation), and `docs/en/spec/mods-v3-protocol.md` (v3 content channel). If this document disagrees, the tables win. v3 design background is in `docs/ko/spec/mods-v3.md`.
> "(...to fill in once confirmed)" denotes details a lane has not yet decided. They are left blank rather than invented.

## 1. What Is a Mod

A mod is **a single wasm file**. It is a WebAssembly module built for `wasm32-unknown-unknown`, and the game runs this module inside a sandbox.

- A mod cannot kill the game or freely use files or the network. The only things it can use are the ABI functions in this document.
- The ABI has two editions, chosen by the value the mod's `mc_abi()` returns.
  - **v1** (`mc_abi() == 1`): HUD drawing, chat, keys, own player state (§4).
  - **v2** (`mc_abi() == 2`): everything in v1 + inventory, effects, scoreboard, tab, block and entity reading, item/image/world-space drawing, "one key press = one action" input, a mod settings screen, plugin channels (§5).
  - **v3** (`mc_abi() == 3`): everything in v2 + bone poses, emotes, cosmetic models, HD skins, custom entity models, camera, looping sounds (**changes visuals only**), plus item/tab/window/vehicle content that runs together with our dedicated server (**the server is authoritative**) (§6). Implemented in the integ host, SDK, and examples.
  - A v1 mod also runs unchanged on v2 and v3. **If a mod uses imports from an edition higher than its own `mc_abi()`, loading is refused** (v1 vs v2/v3, v2 vs v3).
- Mods are designed so that **they cannot provide gameplay advantages**. See §7 for what is missing and why.
- With no mods at all (or with the mod loader turned off), game behavior is identical to vanilla 1.8.9, and the extra cost is a single branch.

## 2. Install · Enable · Disable

### 2.1 Mod Folder

The first match in the following order is used.

1. The folder in the `MC189RS_MODS_DIR` environment variable, if set
2. `mods/` in the same folder as the options.txt that `MC189RS_OPTIONS` points to
3. Default: `~/.config/mc189rs/mods/`

Put `.wasm` files in this folder. File names can be anything. A mod's identifier is the `id` inside the mod, not the file name.
Draw order and event order across multiple mods follow **file name order**.

### 2.2 The "Mods" Screen

Open it with the "Mods" button on the title screen or in the pause menu.

- Each row has an on/off toggle. Pressing "Reload" applies it immediately; otherwise it applies from the next launch.
- Top-left "Mod loader: on/off": turning it off unloads all mods and runs pure vanilla. The setting persists across launches.
- Top-right "Reload" (hot reload): re-scans the folder and reloads changed mods. The game watches the folder every second, and when a file changes it shows a yellow "Mods changed" indicator. It does not apply changes automatically.
  - On reload, **all mods restart from `mc_shutdown` → new instance → `mc_init`.** Unchanged mods included.
  - Compilation runs in the background meanwhile, and old mods keep running during that time.
- Mods that fail to load appear in red as "Load failed: reason". The remaining mods keep loading.
- v2: each row gets a "Settings" button; pressing it sends an `open_settings` event to that mod (§5.7, not yet implemented — §5.9).

### 2.3 Files in the mod folder

| File | Format | Meaning |
|---|---|---|
| `disabled.json` | JSON string array of disabled mod ids, sorted by name. Example: `["chat_time", "keystrokes"]` | Mods turned off in the "Mods" screen. If missing or unreadable, an empty list (all enabled) |
| `state.json` | `{"enabled": true}` or `{"enabled": false}` | Whether the mod loader is on/off |
| `keys.json` | `{"modid:keyname": keycode, …}` | Keys changed by the user in the "Mods" category of the controls screen. If a mod disappears and reappears, this value is still used |
| `<id>.json` | JSON object of key → string values | That mod's settings (`config_get`/`config_set`). All values are stored as strings |

Config files are saved on exit, when the loader is turned off, on reload, and when a mod is disabled due to an error.

### 2.4 Mod metadata (custom section `mc189-mod`)

Mod metadata is embedded as JSON in the custom section `mc189-mod` inside the wasm. The SDK's `mc189_mod!` generates it.

```json
{"id":"keystrokes","name":"Keystrokes","version":"1.0.0","description":"Displays WASD and mouse keys","authors":["shino"]}
```

- `id`: only `[a-z0-9_]{1,32}` is allowed. If two mods have the same id, the later one is not loaded.
- `name`, `version`: shown in the mod list. If the name is empty, the id is used.
- `description`, `authors`: optional.

## 3. Building with Rust

1. Add the target: `rustup target add wasm32-unknown-unknown`
2. Create a new library crate. `Cargo.toml`:

   ```toml
   [package]
   name = "my_mod"
   version = "1.0.0"
   edition = "2021"

   [workspace]                # separate from other workspaces

   [lib]
   crate-type = ["cdylib"]

   [dependencies]
   mc189-mod-sdk = { path = "<repo>/mods-sdk" }

   [profile.release]          # reduce size (same as the examples)
   opt-level = "z"
   lto = true
   codegen-units = 1
   panic = "abort"
   strip = "debuginfo"
   ```

3. Implement the `Mod` trait and declare the mod metadata and entry point with `mc189_mod!`. The SDK is `no_std` + `alloc`.

   ```rust
   #![no_std]
   extern crate alloc;

   use alloc::format;
   use mc189_mod_sdk::{client, hud, mc189_mod, sub, subscribe, Mod};

   struct FpsCps;

   impl Mod for FpsCps {
       fn init() -> Self {
           subscribe(sub::HUD);          // register events to receive in init
           FpsCps
       }
       fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
           let c = client();
           hud::text(2.0, 2.0, 0xFFFF_FFFF, true, &format!("FPS: {}", c.fps));
       }
   }

   mc189_mod!(FpsCps, id = "fps_cps", name = "FPS/CPS", version = "1.0.0",
              description = "FPS display", authors = ["shino"]);
   ```

   - `Mod` methods: `init() -> Self` (required), `tick`, `hud(partial, gw, gh)`, `event(ev) -> bool` (true = cancel), `shutdown`.
   - `mc189_mod!` creates the `mc_abi`·`mc_alloc`·`mc_init`·`mc_tick`·`mc_hud`·`mc_event`·`mc_shutdown` exports and the `mc189-mod` section.
   - Do not put `"` or `\` in strings inside the macro; they go into JSON as-is.
   - Key registration (`keys::register`) can only be done **inside `init`**. Calling it outside turns the mod off.
   - **v2 mods**: write `abi = 2` first, as in `mc189_mod!(MyMod, abi = 2, id = …, …)`. Then `mc_abi()==2` and a `mc_world(partial: f32)` export is generated, so `Mod::world(&mut self, partial)` gets called. If `abi` is omitted, it's the same v1 as before.
   - v2 wrapper modules: `inv::{inventory, effects, equipment}`, `ents::{entities, name}`, `world::{block, blocks, height, line, bbox, text}`, `board::{scoreboard, tab, strip_codes}`, `ctl::{set_zoom, set_hold, freelook, action, channel_send, sound}`, `ui::{open, button, slider}`, `hud::{item, image_load, image}`, and a small JSON reader `json`. Screen, packet, and channel events arrive as `Event::{PacketIn, ScreenDraw, ScreenMouse, ScreenKey, ScreenClose, OpenSettings, ChannelRecv}`.
   - Since `Event` variants keep growing, always include `_ =>` in your `match`.

4. Build: `cargo build --target wasm32-unknown-unknown --release`
5. Check: `bash tools/mods-check.sh target/wasm32-unknown-unknown/release/<name>.wasm`
6. Install: `bash tools/mkmod.sh <example name or crate path>` does build·check·copy in one step. The copy destination is `${MC189RS_MODS_DIR:-~/.config/mc189rs/mods}/<crate name>.wasm`. You can also copy manually. See §8 for example names.

## 4. ABI v1

All integers are little-endian. Strings are UTF-8, and `(ptr: u32, len: u32)` points into the mod's linear memory.

### 4.1 Functions exported by the mod (exports)

| Name | Signature | Required | Meaning |
|---|---|---|---|
| `memory` | memory | yes | Linear memory the host reads from and writes to |
| `mc_abi` | `() -> u32` | yes | ABI version `1` or `2`. Any other value is rejected at load |
| `mc_alloc` | `(len: u32) -> u32` | yes | Returns a buffer where the host writes event data |
| `mc_init` | `()` | yes | Called once right after load. Do key registration, config reads, and subscriptions here |
| `mc_tick` | `()` | | Every 20 Hz client tick (only when subscribed) |
| `mc_hud` | `(partial: f32, gw: u32, gh: u32)` | | When drawing the HUD. Not called when hidden via F1 or when a screen is open |
| `mc_event` | `(kind: u32, ptr: u32, len: u32) -> u32` | | Event. Return value bit0 = cancel (only effective for cancellable events) |
| `mc_shutdown` | `()` | | Just before shutdown·mod disable·reload |
| `mc_world` | `(partial: f32)` | | **v2 only.** During world-space rendering (§5.4). Called only for mods with subscribe bit9 set |

If an optional export **exists but its signature is wrong, the load is rejected**. It is not silently ignored.

Events with data always follow the sequence `mc_alloc(len)` → host writes → `mc_event(kind, ptr, len)`. Events with 0 bytes of data are `mc_event(kind, 0, 0)` without `mc_alloc`. The SDK reuses a single event buffer, so it is **valid only until the next `mc_alloc`**.

### 4.2 Host functions (imports, module name `mc`)

| Name | Signature | Meaning |
|---|---|---|
| `log` | `(ptr, len)` | Logs to stderr as `[mod:<id>] …` |
| `subscribe` | `(mask: u32)` | Bits for events to receive (§4.3, §5.6) |
| `hud_text` | `(x: f32, y: f32, argb: u32, shadow: u32, ptr, len) -> f32` | Draw text. **Returns the drawn width** (not the end x) |
| `hud_rect` | `(x0, y0, x1, y1: f32, argb: u32)` | Filled rectangle |
| `text_width` | `(ptr, len) -> f32` | Text width (GUI pixels) |
| `player` | `(out_ptr, out_len) -> u32` | Your player `PlayerV1` (64 bytes). Returns the number of bytes written |
| `client` | `(out_ptr, out_len) -> u32` | `ClientV1` (32 bytes) |
| `key_register` | `(name_ptr, name_len, default_lwjgl: i32) -> u32` | Adds a key to the "Mods" category in the controls screen and returns its id. **Only inside `mc_init`** |
| `key_down` | `(id) -> u32` | Whether that key is currently pressed |
| `chat_show` | `(ptr, len)` | A line visible only in your chat window (color codes allowed, max 4096 bytes per line). Does not trigger `chat_recv` again |
| `chat_send` | `(ptr, len)` | Sends chat·commands to the server. The same packet as if a human typed it. **Once per second** per mod, trimmed of surrounding whitespace, up to 100 characters. Discarded if it contains `§`·control characters or is empty |
| `config_get` | `(key_ptr, key_len, out_ptr, out_len) -> i32` | Config value. Returns the total byte length of the value (truncated to fit `out` if longer). -1 if not found |
| `config_set` | `(key_ptr, key_len, val_ptr, val_len)` | Writes a config value (file is saved per §2.3) |
| `now_ms` | `() -> u64` | Unix epoch milliseconds (UTC wall clock) |

**`PlayerV1`** (64 bytes): `x, y, z: f64` @0/8/16 (interpolated feet position), `yaw, pitch: f32` @24/28 (vanilla rotationYaw/Pitch, degrees, yaw not wrapped), `health, max_health: f32` @32/36, `food: i32` @40, `xp_level: i32` @44, `xp_progress: f32` @48, `gamemode, on_ground, sprinting, sneaking: u8` @52..56, `held_item_id: i16` @56 (-1 for empty hand), the rest is padding.

**`ClientV1`** (32 bytes): `fps u32` @0, `cps_left u32` @4, `cps_right u32` @8, `ping_ms i32` @12 (-1 if unknown), `gui_scale u32` @16, `server_addr_len u32` @20, `flags u32` @24 (bit0 in world, bit1 GUI open, bit2 multiplayer, bit3 HUD layout editor open — normally hidden HUDs should be drawn now too so they appear as editor elements, bit4 third-person view — RTM-B), `_reserved u32` @28.

### 4.3 Events (v1)

| kind | Subscribe bit | Name | Data | Notes |
|---|---|---|---|---|
| — | bit0 | tick | — | `mc_tick` call |
| — | bit1 | hud | — | `mc_hud` call |
| 2 | bit2 | chat_recv | Plain UTF-8 with `§` color codes intact | Can be cancelled. **Stops at the first mod that cancels it**; later mods do not receive that chat. Action bar messages are not delivered |
| 3 | bit3 | key | `code: i32, down: u8` (5 bytes) | Only when no screen is open. Mouse buttons: code -100 (left) · -99 (right) · -98 (middle) |
| 4 | bit4 | gui_open | Screen name UTF-8 | Only when opened or changed (not when closed). Names: mods, resourcepacks, options, achievements, stats, game_over, pause, inventory, chat, sign, book, disconnected, credits, demo, confirm_link, resourcepack_prompt, download_terrain |
| 5 | bit5 | join | Server address | On every Join Game packet |
| 6 | bit6 | leave | — | Disconnect or game end (once, if a join occurred) |
| 7 | bit7 | title_screen | — | Every time the title screen opens |

When a screen opens, the host releases all held mod keys.

## 5. ABI v2

v2 is **purely additive** over v1. The imports below can only be used by mods with `mc_abi() == 2`.

### 5.1 Common Rules

- All values are little-endian. Structs follow the offsets below exactly, with no padding in between.
- Functions that take an out buffer have the signature `(out_ptr: i32, out_len: i32) -> i32`.
  - On success, returns the **number of bytes written (≥ 0)**.
  - If the buffer is too small, returns the **required byte count as a negative number**. E.g., -40 means 40 bytes are needed. Grow the buffer by that amount and call again.
  - If a pointer is outside the memory range, a trap occurs and that mod is shut down.

### 5.2 Structs

**`ItemV2`** (8 bytes)

| Offset | Type | Meaning |
|---|---|---|
| 0 | i16 | Item id (0 for empty slot) |
| 2 | u8 | Count (0 for empty slot) |
| 3 | u8 | Has enchant 1/0 |
| 4 | i16 | Durability (damage/meta) |
| 6 | i16 | Max durability (0 if unknown) |

**`EffectV2`** (8 bytes): `id u8` @0, `amplifier u8` @1, `duration_ticks i32` @2 (remaining ticks), `ambient u8` @6, `particles u8` @7.

**`EntityV2`** (52 bytes)

| Offset | Type | Meaning |
|---|---|---|
| 0 | i32 | Entity id |
| 4 | u16 | kind: player `0xFFFF`, mob = spawn type, object = `0x8000 \| type` |
| 6 | u16 | flags: bit0 on fire, bit1 sneaking, bit2 sprinting, bit3 invisible, bit4 on ground |
| 8·16·24 | f64 | x, y (feet), z |
| 32·36·40 | f32 | yaw, pitch, head_yaw (degrees) |
| 44 | f32 | health (-1 if unknown) |
| 48 | f32 | max_health (-1 if unknown) |

### 5.3 Reading

| Function | Result |
|---|---|
| `inventory(out, len) -> i32` | My inventory slots 0..44 × `ItemV2` = 360 bytes, window 0 slot order |
| `effects(out, len) -> i32` | Array of my potion effects as `EffectV2`. Count = return value / 8 |
| `scoreboard(out, len) -> i32` | Sidebar JSON: `{"title":"§…","lines":[{"text":"§…","score":n}]}`. Vanilla display strings with team prefix/suffix attached |
| `tab(out, len) -> i32` | Tab list JSON: `{"header":"…","footer":"…","players":[{"name":"…","display":"§…","ping":n,"gamemode":n}]}` |
| `block(x, y, z: i32) -> i32` | Block `id<<4 \| meta` in a loaded chunk. -1 if the chunk is absent |
| `blocks(x0,y0,z0, x1,y1,z1: i32, out, len) -> i32` | u16 array of a box region. End coordinates inclusive. Order: y outermost, z middle, x innermost (x fastest). Max 64 per side, max y 256; -1 if exceeded. Bytes needed = slot count × 2 |
| `height(x, z: i32) -> i32` | y of the highest opaque block in that column. -1 if none |
| `entities(out, len) -> i32` | Array of `EntityV2` entities **within the range our client renders**. Count = return value / 52 |
| `entity_name(id: i32, out, len) -> i32` | Display name UTF-8 (may include `§`). -1 if none |
| `entity_equip(id: i32, out, len) -> i32` | 5 equipment `ItemV2` = 40 bytes. Order: **hand, boots, leggings, chestplate, helmet**. Empty slot if unknown |

### 5.4 Drawing · Resources

| Function | Result |
|---|---|
| `hud_item(x, y, id, damage, count, ench: i32)` | Vanilla item drawing (RenderItem.renderItemAndEffectIntoGUI + count/durability bar renderItemOverlays, same path as the hotbar). Only inside `mc_hud`·screen drawing, 256 per frame. `ench` is accepted but the glint is not yet in the game, so it is not drawn |
| `image_load(png_ptr, len: i32) -> i32` | Turns a PNG held by the mod into a texture. Handle (0 or above) or -1 on failure. **16 images per mod, each at most 512×512, PNG at most 2MB.** Slots are returned when the mod is unloaded or reloaded |
| `hud_image(h, x, y, w, h: i32, u0, v0, u1, v1: f32, argb: u32)` | Draws that texture on the HUD (uv 0..1 = the whole image). Only inside `mc_hud`·screen drawing |
| `world_line(x0,y0,z0, x1,y1,z1: f64, argb: u32, width: f32)` | World-space line — **depth test on**. Thickness 1..10 px (screen space). Lines and boxes combined, 8192 per frame |
| `world_box(x0,y0,z0, x1,y1,z1: f64, argb: u32)` | World-space box outline, 12 edges — **depth test on**, 1px (F3+B renderDebugBoundingBox thickness) |
| `world_text(x, y, z: f64, argb: u32, ptr, len: i32)` | World-space name tag — **depth test on**. Same billboard·scale·0.25 black background as vanilla renderLivingLabel, `§` color codes. 512 per frame, 256 bytes per line. No wall-faded panel variant |
| `sound_play(name_ptr, len: i32, vol, pitch: f32)` | Vanilla sound audible only to me (no position, e.g. `random.orb`). Name is alphanumeric·`._:-/` up to 64 bytes. Volume clamped to 0..1, pitch to 0.5..2. 20 per second |

`world_*` is drawn **only inside `mc_world`**. `mc_world` is invoked only for mods that have subscription bit9 on. What happens (ignored or trapped) when `world_*` is called outside `mc_world` or `hud_*` outside the HUD is unconfirmed.

### 5.5 Control

| Function | Rules |
|---|---|
| `set_zoom(mul: f32)` | FOV multiplier 0.1..1.0. **Only narrowing (zoom)**, no widening. Maintained every frame |
| `set_hold(kind, on: i32)` | kind 0 toggle sprint, 1 toggle sneak. Treated exactly as if a person were holding that key down (vanilla KeyBinding.pressed) |
| `freelook(on: i32)` | Rotates the camera only. The look direction (C05) sent to the server stays the same |
| `action(kind, arg: i32) -> i32` | Succeeds (1) **only while processing a real key press event (kind 3, down=1), once per that press**. Otherwise -1. kind 0 hotbar slot selection (arg 0..8), 1 use item (one right-click), 2 drop item (Q), 3 open inventory, 4 open HUD layout editor (月蝕 extension — only this one is accepted even during click·key processing of a mod screen, and the open mod screen is closed). **No attack·movement·look rotation** |
| `channel_send(name_ptr, name_len, data_ptr, data_len)` | Plugin channel (C17). **No return value.** Rules in §5.8 |

- "Key press" includes presses of mouse buttons (code -100·-99·-98), since they arrive via the same key event path.
- The one-per-press limit is counted **per mod**. With a single press, mod A and mod B can each call once.
- The host updates the pressed state of that mod key (`key_down`) **before** sending the key event. So inside the event you may use `key_down` to determine "newly pressed".

### 5.6 Events (added in v2)

| Sub bit | kind | Name | Data |
|---|---|---|---|
| bit8 | 8 | packet_in | `id u8` + raw body. Server→client packet, **read-only**, cannot be cancelled |
| bit9 | 9 | world | None. Fired when `mc_world` is called |
| bit10 | 13 | channel_recv | Channel name length `u16` + name + data |
| (no subscription) | 10 | screen_draw | `gw u32, gh u32, mx i32, my i32, partial f32` (20 bytes) |
| (no subscription) | 11 | screen_mouse | `button i32, down u8, x i32, y i32` (13 bytes) |
| (no subscription) | 12 | screen_key | `code i32, char u32` (8 bytes, 0 if no character) |
| (no subscription) | 14 | screen_close | None (closed via Esc) |
| (no subscription) | 15 | open_settings | None ("Settings" button in the "Mods" list) |

Screen events 10, 11, 12 are only delivered while that mod's screen is open.

- screen_mouse 13-byte offsets: 0 button, 4 down, 5 x, 9 y (unaligned).
- **Screen events (10, 11, 12, 14, 15) are not sent via subscription bits.** They go only to the mod that opened the screen (10, 11, 12, 14) and the mod whose "Settings" was clicked (15). Subscription bit 10 is only for `channel_recv`.

### 5.7 Mod Settings Screen

1. The user clicks "Settings" for a mod in the "Mods" list → the mod receives `open_settings`(15).
2. The mod calls `screen_open(id: u32)` → the host opens the mod screen. Like a real GuiScreen, the background is darkened.
3. While open, draw on every `screen_draw`(10). Inside, you can use `hud_*`, `hud_item`, `hud_image`, `ui_button`, `ui_slider`.
   - `ui_button(x, y, w, h: i32, ptr, len: i32) -> i32`: Looks like a real GuiButton (widgets.png). Returns 1 if the mouse is over it, otherwise 0. Drawn with height 20.
   - `ui_slider(x, y, w, h: i32, ptr, len: i32, value: f32) -> f32`: Looks like a real GuiSlider. If the handle is being dragged, returns the new value computed from that frame's mouse `(mx-(x+4))/(w-8)` (0..1); otherwise clamps the received value to 0..1 and returns it.
   - Click handling is determined by the mod itself in `screen_mouse`(11). If pressed over a button, the host plays the real click sound (gui.button.press).
4. Esc is closed by the host, which sends `screen_close`(14). Settings can be saved here with `config_set`.

- `screen_open(id: u32)`:
  - `id` is a screen number chosen by the mod. The host passes it through unchanged.
  - Only accepted **while processing human input**: key down (kind 3, down=1), `open_settings`(15), mouse/keys inside a mod screen. Ignored if called from ticks or HUD. This prevents mods from stealing input on their own.
  - If opened during gameplay, a shell screen appears and returns to the game when closed. If opened from the "Mods" list, it draws inside that screen.
- While a mod screen is open, the mod's HUD (`mc_hud`) is not drawn.

### 5.8 Plugin Channels

- Receiving: subscribe bit10 → `channel_recv`(13).
- Sending: `channel_send`. All of the following rules must be followed.
  - Can only send on channels **announced by the server via `REGISTER`**.
  - Up to **20 per second** per mod.
  - Real channels starting with `MC|` are forbidden (e.g. `MC|BEdit`, `MC|BSign`, `MC|ItemName` would be forgeries mimicking real behavior).
- Data must be at most 32767 bytes.
- Violating calls are **silently discarded** and a `channel_send 거부` ("channel_send rejected") entry is written to the log. There is no way to tell from the return value.
- **The game does not actually send C17 yet (unwired).** The host buffers allowed requests, but there is no send path on the game side. Receiving REGISTER/UNREGISTER is wired up.

### 5.9 Implementation status (as of integ e1fa71b)

Follows `docs/en/spec/mods-v2-abi.md` §7 and `mods-v2-host-handoff.md` rev 6. All 25 v2 imports **link successfully.** Therefore all 11 v2 examples (3 v1 · 8 v2) load.

| Bundle | Status |
|---|---|
| §5.2 layout, all of §5.3 read | Implemented |
| All of §5.4 draw·resources, `mc_world` | Implemented |
| §5.7 screen (`screen_open`·`ui_*`·events 10–15·"Settings" button) | Implemented |
| `action`, `set_zoom`·`set_hold`·`freelook` | Implemented (zoom hooks FOV, hold hooks movement input, freelook hooks the camera) |
| `packet_in`·`world`·`channel_recv` events, REGISTER/UNREGISTER receive | Implemented |
| `channel_send` | Limit checks implemented. **Game-side C17 send not wired up** (§5.8) |

## 6. ABI v3 — Visuals and server content

v3 has two tracks.

- **Model·animation** (§6.2–§6.8): bone poses, emotes, cosmetics (attached models), HD skins, custom entity models, camera, looping sounds. **Changes visuals only.**
- **Content** (§6.9–§6.11): items·creative tabs·mod windows·vehicles·inter-mod API. Runs in tandem with our dedicated server. **The server makes the rulings; client mods only do drawing·prediction·key passthrough.**

There are two reference documents. If this document disagrees, those are correct.

- Model·animation: `docs/en/spec/mods-v3-abi.md` (A3, b2e49ad)
- Content channel: `docs/en/spec/mods-v3-protocol.md` (B3, 61b07c8)

> As of the current integ, the A3·B3·C3 changes are merged. The v3 host links 13 A3 and 4 B3 imports, 17 in total. The 11 actual example wasm builds are built to `target/mod-examples` and loaded in host tests.

### 6.1 Common rules

- `mc_abi()` returns **3**. v1·v2 mods run as before.
- If a v1 mod uses v2·v3 imports, or a v2 mod uses v3 imports, loading is refused. `tools/mods-check.sh` also fails.
- Layout rules are the same as v2: little-endian, `#[repr(C)]` order·no padding, if the out buffer is insufficient, the required byte count as a negative number.
- Pointing outside the memory bounds is a trap (only that mod is turned off). If a value is out of range (e.g. a wrong bone number), it is -1.
- If no mod uses v3 features, the v3 cost is a single branch.
- If a v3 mod's v3 import **wasm signature** differs from the host's, linking fails. `tools/mods-check.sh` also checks v3 import signatures (v1·v2 are name-only).
- SDK (C3 `claude/mods-v3-sdk` 05b3bee): `mc189_mod!(MyMod, abi = 3, id = …, …)` makes `mc_abi()==3` and generates the `mc_world` export. Omitting `abi` gives v1, `abi = 2` gives v2 as before.

  | Module | Contents | Host imports |
  |---|---|---|
  | `pose` | Bone number constants 0..12, `Pose`(PoseV3 read·`FLAG_*`·`is_player`), `Bone{rot,pos}`, `set`, `emote_play`, `sin`/`cos` matching the real MathHelper table, `biped(&Pose)` recomputing the real ModelBiped walking pose | `pose_set`, `emote_play` |
  | `model` | `Cube`·`Model`(ModelFileV1 helper `to_json`), `load`·`free`, `Place`·`attach`·`detach`, `skin::{SKIN,CAPE}`·`skin_override`(None = back to real), `entity_model`(None = detach) | `model_load`, `model_free`, `attach`, `detach`, `skin_override`, `entity_model` |
  | `cam` | `mode::{VANILLA,FOLLOW,SEAT}`·`camera_set`, `sound_loop`·`sound_loop_stop` | `camera_set`, `sound_loop`, `sound_loop_stop` |
  | `content` | `gesshoku:*` channel names, big-endian `Reader`/`Out`, `read_content`·`read_veh`·`read_mod_frame` (§6.10) | None (reads bytes received via v2 `channel_recv`) |
  | `modapi` | `export`·`reply`·`call`, `Event::ModCall`·`Event::ModReply` | `export_fn`, `mod_reply`, `call_mod` |

  - Events are `sub::POSE`(bit11) · `kind::POSE`(16) · `Event::Pose(pose::Pose)`.
  - The SDK also has `res::image`·`res::model`(§6.9)·`veh_key_bind` wrappers.

### 6.2 Bone Pose (pose_override)

Enable subscription bit **bit11 `SUB_POSE`** and you receive event **kind 16 `pose_override`**.

- When: after the vanilla `setRotationAngles` runs, just before drawing that entity.
- Who: the **64 players** closest to the camera. The current game connection only has players.
- Cannot be canceled. Draw order matches vanilla.

Data `PoseV3` (32 bytes):

| Offset | Type | Meaning |
|---|---|---|
| 0 | i32 | entity id |
| 4 | u16 | kind (players 0xFFFF, mobs = spawn type. Same as v2 `EntityV2`) |
| 6 | u16 | flags: bit0 sneaking · bit1 reserved (currently 0) · bit2 on ground · bit3 swinging · bit4 item in use (bow · eating · blocking) · bit5 cape visible |
| 8 | f32 | limbSwing (vanilla argument as-is) |
| 12 | f32 | limbSwingAmount |
| 16 | f32 | ageInTicks |
| 20 | f32 | headYaw (degrees) |
| 24 | f32 | headPitch (degrees) |
| 28 | f32 | swingProgress (0..1) |

Inside the event, change bones with `pose_set(bone, rx, ry, rz, px, py, pz) -> i32`.

- Rotation is in **radians**, position in **pixels** (1/16 block).
- Returns 0 on success. Returns -1 if outside the event or the bone number is wrong.
- Up to **12 calls** per event. If the same bone is called multiple times, the last value wins.

Bone numbers:

| Number | Bone | Vanilla |
|---|---|---|
| 0 | head | `bipedHead` |
| 1 | body | `bipedBody` |
| 2 / 3 | right_arm / left_arm | `bipedRightArm` / `bipedLeftArm` |
| 4 / 5 | right_leg / left_leg | `bipedRightLeg` / `bipedLeftLeg` |
| 6 | head_overlay (hat layer) | `bipedHeadwear` |
| 7 | body_overlay (outerwear layer) | `ModelPlayer.jacket` |
| 8~11 | right arm · left arm · right leg · left leg outerwear layers | `rsleeve` / `lsleeve` / `rpants` / `lpants` |
| 12 | cape | vanilla LayerCape position |

- 0–5 also exist on biped mobs. **6–12 are player-only**; using them on a mob returns -1.

### 6.3 Emotes

`emote_play(id) -> i32`: makes my character play an emote.

- `id` is 0..=15. Returns -1 for unknown ids.
- Plays for **40 ticks**, then ends automatically. Ends immediately if you move.
- `id` is the index into the server emote list. The emote motion is drawn directly by the mod via `pose_set` in the `pose_override` event (e.g. `emote_wave` is `emote_play(0)` followed by waving only the right arm and sleeve).
- Broadcasting to other players is handled by the server channel (§6.11 `gesshoku:cosm`).
- Returns 0 on success, -1 if `id` is 16 or greater or negative.
- The host test checks the current number via the `emote()` value.

### 6.4 Model Files and Attachments (attach)

Models are **ModelFileV1** JSON. Blockbench JSON is not accepted in v3.

```json
{"v":1,"tex":[64,32],"cubes":[{"from":[-4,-8,-4],"size":[8,8,8],"uv":[0,0],"pivot":[0,0,0],"rot":[0,0,0],"mirror":false}]}
```

- Units are **pixels** (1/16 block). One cube = one vanilla `ModelRenderer` box.
- `tex` is the texture size for this model (width/height 1..=512). If a face extends beyond `tex`, that face is discarded.
- Limits: **2048** cubes, `size` 0..=256 per axis, JSON **256 KiB**.

Functions:

| Function | What it does |
|---|---|
| `model_load(ptr, len, tex) -> i32` | Reads ModelFileV1 JSON from memory. `tex` is a v2 `image_load` handle. Returns handle (≥0) on success, -1 on failure |
| `model_free(h)` | Frees the model. Attachments using that model are also detached |
| `attach(entity, bone, model, ox, oy, oz, rx, ry, rz, scale) -> i32` | Attaches a model to a bone. Position is in pixels, rotation in **degrees**, `scale` is clamped to 0.1..=4. Returns attach handle (≥0) on success, -1 on failure. The attached model also follows that bone's pose |
| `detach(h)` | Detaches |

- Up to **256** simultaneous attachments.
- Attachment cubes drawn per frame: **16384** total across all mods. If exceeded, only attachment models are skipped for that frame. Vanilla models are still drawn.
- Rotations in `pose_set` are radians, rotations in `attach` are degrees. Easy to confuse.
- The current host actually draws `attach` models in the player render path. Mobs have no player-bone path, so attachments are not applied to them.

### 6.5 HD Skins and Cape Swapping

`skin_override(kind, tex) -> i32`

- `kind` 0 = skin, 1 = cape. `tex` = `image_load` handle. If `tex = -1`, reverts to vanilla.
- Changes **only your own player**. Both skins (kind 0) and capes (kind 1) are hooked into the host's player rendering. Capes are drawn with the same pose math as the vanilla LayerCape, and the cape selection order is **mod override > mark server `gesshoku:cosm` > cosmetics server (cosmo) > Mojang vanilla** (`entity::pick_cape`). If the game option's cape section (model section bit 0) is disabled or transparent, it is not drawn.
- Cape image layout: if the aspect ratio is 22:17, the image is interpreted as containing only the cape region (the top-left 22×17 region of the vanilla 64×32 layout, or multiples thereof) and the UV is scaled up. Otherwise it is interpreted as the vanilla 64×32 layout (or multiples).
- Size: like `image_load`, each image is at most 512×512. Skins received from the server must be multiples of 64 (64–512) with aspect ratio 1:1 or 2:1; capes must be 22k×17k (k=1–16) (B3 table §3). Whether the same rules are enforced for images passed directly to `skin_override` is not listed in the A3 table (unverified).
- Returns 0 on success, -1 on failure.
- HD skin UVs are divided by the model texture size to proportionally map the vanilla UVs (the player render path in `entity.rs`).
- Images passed directly to `skin_override` also apply the host's 512×512 limit. The server cape size rules apply only to assets received via `gesshoku:cosm`.

The pose calculation for the vanilla cape (LayerCape) is a port of the vanilla `bkp` math. Images set via `skin_override(kind=1)` are drawn with this same pose math using the mod's texture (`mod_model_gpu`, nearest-neighbor filter).

If 月蝕 "Cape Physics" (options.txt `gesshokuCapePhysics`, on by default) is enabled, any cape is drawn as a 16-segment cloth (`cape::Cloth`, which only consumes vanilla LayerCape input). On frames where the mod moves the cape bone (12) via `pose_override`, the cape is drawn on the vanilla plate using the mod's pose instead of the cloth. When disabled, it is bit-for-bit identical to the vanilla plate.

### 6.6 Custom Entity Models

`entity_model(kind, model) -> i32`: draws a custom entity kind (vehicles·pets) announced by the server with this model.

- `model = -1` clears it. Returns 0 on success, -1 on failure.
- Only render state changes. Hitboxes·collision remain those of the vanilla entity spawned by the server. It looks up the index of the bound vehicle kind and draws the mod's model in the regular entity rendering path.

### 6.7 Camera

`camera_set(mode, ox, oy, oz, shake) -> i32`

- mode 0 = offset applied to the vanilla 3rd-person camera. mode 1·2 (vehicle-follow · driver seat) are still rejected by the host.
- `ox..oz` are in pixels, `shake` is 0..1. Returns -1 for an unknown mode.
- **You must call it every frame to keep it active.** Frames without a call use the vanilla camera.
- The mode 0 offset is applied to the render matrix. `shake` is only stored as the current value and is not applied to rendering. Aiming and the look direction sent to the server (C05) remain vanilla.

### 6.8 Looping Sounds

`sound_loop(name_ptr, name_len, entity, vol, pitch) -> i32` / `sound_loop_stop(h)`

- Loops a sound at the entity's position (engine sounds, etc.).
- Name rules are the same as v2 `sound_play` (vanilla sound names). Volume is clamped to 0..1, pitch to 0.5..2.
- **You must call it every frame for it to continue.** Missing a single frame stops it.
- Up to **4** per mod. Returns a loop handle (≥0) on success, -1 on failure.

### 6.9 Resource Bundle (Custom Section `mc189-res`)

A slot for embedding PNGs·models inside the mod's wasm.

| Item | Value |
|---|---|
| Format | `u32 count`, then for each entry `u8 name length` · `name` · `u32 length` · `bytes` |
| Name | ASCII 1..=64 characters, only `a-z 0-9 _ . / -` |
| Kind | `.png` (textures·skins·capes) or `.json` (ModelFileV1). **No sounds** (only vanilla names are used) |
| Count | Up to **64** |
| Size | Up to **8 MiB** for the whole section, each PNG 512×512 or smaller |
| Reload | The bundle is re-read and old handles become invalid (-1). Unloading the mod releases everything |

- `u32` is **little-endian** (A3 `src/mods/res.rs`, 73cd601).
- Names must not contain `..`, and must not start or end with `/`·`.`. Duplicate names are also not allowed.
- If even one bundle entry is invalid, **that mod fails to load** (reason shown in the info area of the "Mods" screen). If there are multiple `mc189-res` sections, only the first is read.
- Bundles in v1·v2 mods are still validated. However, since the two imports below are v3-only, they cannot be used.

Imports for opening by name (names are **final**):

| Function | What it does |
|---|---|
| `res_image(name_ptr, name_len) -> i32` | Opens a `.png` from the bundle as an image handle (same handles·slot limits as v2 `image_load`). Returns -1 if missing or not `.png` |
| `res_model(name_ptr, name_len, tex) -> i32` | Opens a `.json` from the bundle as a model handle (same as `model_load`; `tex` is an image handle). Returns -1 if missing or not `.json` |

- On reload, the new bundle is read. Old handles disappear along with the old instance.
- SDK method: build the section with the `mc189_res!` macro and open entries with `res::image`·`res::model`. All five v3 examples use this path.
- `tools/mods-check.sh` checks all of the above limits.

### 6.10 Content: Items, Tabs, Windows, Vehicles

Content works on the principle that **the server sends definitions and the client only draws them**. If the server does not REGISTER the channel (a vanilla server), nothing happens. That is normal.

**Items**

- The server sends them as `ItemDefs`. ids range 4096–32000; if an id overlaps a vanilla item id (0–2256), it is discarded.
- Slot packets (SetSlot, WindowItems, EntityEquipment) are read through the vanilla path as-is. Only drawing and tooltips use the definition table.
- Icons: borrowing a vanilla item appearance · a 16×16 PNG from the mod bundle · none.

**Creative tabs**

- They are appended after the vanilla tabs. 12 per screen (6 top, 6 bottom). If overflowing, ◀ ▶ pagination.
- (ctab) **v5 mods automatically get a tab.** The built-in server isrv collects the blocks, items, and entities (spawn eggs) registered by mods and sends one tab per mod.
  If you want to split it, call `reg::creative_tab(json)` in `mc_common_init`. Mob egg color and name come from `entity_def`'s `egg` and `display`. See `docs/en/spec/mods-v5.md` §16 for details.

**Mod windows**

- If the `windowType` in the server's vanilla S2D OpenWindow matches a mod window kind, it is drawn as a mod window.
- Slot layout, progress bars, and text lines follow the `WindowKinds` definitions. Bar and text values arrive via the vanilla S31 WindowProperty.
- **Slot clicks are exactly the vanilla C0E.** There is no new click packet.

**Vehicles**

- Vehicle entities are spawned by the server as **vanilla entities** (carts, boats, etc.). Hitbox, collision, and position sent to the server are exactly that vanilla entity's.
- The vanilla C0C (forward/back, left/right, jump, dismount) always goes out first through the vanilla path. Extra keys (accelerate, brake, horn, etc.) go through `gesshoku:veh` `Input`, sent on the tick the key changed or once per second. **Only values from real keys.**
- Client prediction: only for the vehicle the player is riding. When the server `State` arrives, discard everything up to the acknowledged input and reapply. If the deviation is 8 blocks or more, teleport to the server position; otherwise reduce the difference by 1/2 per tick.
- **The predicted position is used only for drawing, camera, and HUD.** It is not included in C03–C06 sent to the server.

**What mods use** (B3 `claude/mods-v3-content` eba6e58, protocol §7):

- There is **no import for defining** items, tabs, windows, or vehicles. Only the server sends definitions.
- Tab and window drawing is done by the game. There are no hooks for mods to interfere.
- Mods receive `gesshoku:*` messages **as-is** via the v2 `channel_recv` (event 13). The game forwards them to all subscribed mods first, before processing them as content. Read them with the SDK's `content::read_content` and `read_veh`. That's it—up to reading and drawing previews/HUDs (e.g., `creative_tab_demo`, `machine_gui`, `vehicle_demo`).
- Only vehicle extra keys have an import:

| Function | What it does |
|---|---|
| `veh_key_bind(key, bit) -> i32` | Binds a key created with the v1 `key_register` to a bit (0–15) of the vehicle's `Input.extra_keys`. The bit is on **only while that key is actually pressed**. Returns 1 on success, 0 on failure |

- `veh_key_bind` and B3 channel receive are abi 3 only; the host and the checker both reject them otherwise.
- Current SDK examples read tabs, windows, and vehicles as previews/HUDs. The game also finds and draws PNG icons and window backgrounds from `mc189-res` via path (`res_png`), and the vehicle's predicted position itself follows the vanilla entity path.

### 6.11 Cosmetic Sync and Mod-to-Mod API

**Cosmetic sync** (`gesshoku:cosm`)

- Other players' cosmetics, skins, and emotes only appear **when the server announces them**. The client asks for a newly seen player's cosmetics with `Query`, and sends only its own emote/cosmetic selections.
- Received assets must pass SHA-1 verification to be used. Anything blocked by the server `Policy` (HD skins, OptiFine capes, emotes) is discarded.
- External URLs must be `https://`, at most 2 MiB, with a 5-second limit. Downloads happen only when the client option "Receive remote cosmetics" is on (**off by default**).
- The OptiFine cape server is optional. It is only used when both the server policy and the client option are on, and it **can be disabled**.

**Mod-to-Mod API**

A function exported by one mod is called by another mod. This happens inside the client and is unrelated to the server. The SDK, host, and validation tool all share the B3 §7 confirmation table.

| Function | What it does |
|---|---|
| `export_fn(name_ptr, name_len) -> i32` | Exports a function name (32 per mod, names 1–64 bytes, no spaces) |
| `call_mod(mod_ptr, mod_len, fn_ptr, fn_len, data_ptr, data_len) -> i32` | Calls a function of another mod (by id). Returns a **ticket** (≥1) or -1 (rejected). The reply arrives later as event 18 |
| `mod_reply(ptr, len)` | Places a reply inside `Event::ModCall` handling (16 KiB max, no return value) |

- The callee receives `Event::ModCall` (kind 17) and calls `modapi::reply`. The event body is `u16 caller length` · caller · `u16 name length` · name · data.
- Event **18 `ModReply`** (no subscription bit, delivered only to the calling mod): `u32 ticket` (LE) · `u8 code` · reply data.
  - Numbering rule (compatible with protocol §7): a mod that imported `mod_reply` receives ModReply as 18, while a mod that only calls receives canonical 17. The SDK distinguishes ModCall/ModReply on 17 based on whether `modapi::export` has been called — a mod that exports functions but never uses `reply` should not call other mods.
  - Codes: 0 success · 1 no such mod · 2 no such function · 3 cycle · 4 depth · 5 time budget · 6 too large · 7 failure.
- Limits: data **16 KiB** per call, call chain **4**, total **2 ms** per pump, **16 calls** per mod per pump. Calling a mod already in the chain is a cycle (3).
- Calls are processed after the current callback finishes. Therefore **no reply arrives within the same callback.**
- `mod_api_demo/provider`·`consumer` use this round trip. Call limits: 16 KiB data, chain 4, 2 ms pump, 16 calls per mod.

**Mod ↔ Server Arbitrary Messages** (`gesshoku:mod`): received partitioned by `mod_id`. The receiving side is the v2 `channel_recv` event (13).

For the byte formats of the four channels (`gesshoku:content`·`veh`·`cosm`·`mod`), see `docs/en/spec/mods-v3-protocol.md`. Intended for server implementers.

### 6.12 Implementation Status (as of integ 7f40dbe)

| Bundle | Status |
|---|---|
| Vanilla cape | Implemented (A3). LayerCape pose computation + rendering of the vanilla cape texture |
| Receiving `mc_abi` 3, rejecting v3 imports from v1·v2 mods | Implemented (A3) |
| `pose_override` (subscription bit11, event 16) · `pose_set` | Implemented and wired into player rendering. Up to the nearest 64 players from the camera; flags bit1 is unused, vanilla flags bit0·2–5 are filled in |
| `model_load`·`attach`·`detach`·`model_free` | Host value validation, state, and test accessors implemented. Attached models wired into the player rendering path |
| `skin_override` | Both kind 0 skins and kind 1 capes wired into player rendering (cape priority: mod > gesshoku:cosm > server-hosted cosmetics > vanilla) |
| `entity_model` | Host value validation, state, and test accessors implemented. Wired into generic entity rendering via the VehicleKinds ordering |
| `camera_set`·`sound_loop`·`emote_play` | Mode 0 camera offset, looping sounds, and emote state wired into the game path. Camera shake and mode 1/2 not yet available |
| Resource bundle `mc189-res` reading, `res_image`·`res_model` | Implemented (A3 73cd601, including hot reload) |
| `gesshoku:content` items·tabs (◀ ▶ buttons)·mod window (byte-identical to the C0E chest window) | Implemented (B3). The v3 example receives the channel and opens a preview screen. Bundle PNG icons and window backgrounds are also drawn with `res_png` |
| Vehicle input keys·own-vehicle prediction·correction | Implemented (B3). vehicle_demo uses the kind-ordered model, mode 0 camera, engine sound, and speed HUD |
| Cosmetic receiving (`gesshoku:cosm`) | Up to receiving and validation state (B3). HTTPS download, options screen, and rendering are unimplemented. Option keys `gesshokuRemoteCosmetics`·`gesshokuOptifineCape` (off by default) |
| Mod-to-Mod API | Implemented (B3 §7). `export_fn`·ticket `call_mod`·`mod_reply`·events 17/18, abi 3 only |
| SDK v3 | Matches the A3·B3 confirmation tables. Includes `mc189_res!`, `res::image/model`, and `modapi` |
| A3·B3 integration | Complete (integ 7f40dbe). Real host tests load all 11 v3 examples |
| `tools/mods-check.sh` v3 checks | Implemented (mc_abi 3, 17 imports by name·signature, resource bundle = host `res.rs` rules) |

- The statuses above are based on the integrated host code and real host tests. Since the environment has no GPU, screenshots are left in `.scratch/SHOTS-TODO.md`.

## 7. Permitted and Prohibited, and Why

The principle of this project is: **do not create features that give a gameplay advantage.** What is prohibited is not "functions you must not call" but **functions that simply do not exist**. A wasm module that imports a missing function is refused by the game on load, and `tools/mods-check.sh` also reports it as a failure.

### 7.1 Three Things That Will Never Exist

**1. Sending arbitrary packets directly**

- Why it doesn't exist: if position, attack, or window-click packets can be crafted at will, it becomes reach, blink (teleport), knockback immunity, or inventory-manipulation cheats. Anti-cheat on servers catches exactly these packets and **bans** the user. A user's account must not be banned because of a mod.
- What exists instead:
  - `chat_send`: a chat packet identical to one typed by a human, once per second.
  - `action`: one action that goes through the same path as a vanilla key press.
  - `channel_send`: only channels the server explicitly opens.
- Receiving is possible via `packet_in`. It is read-only, so packets cannot be cancelled or tampered with.

**2. Auto-clicking, aiming, and movement without real key presses**

- Why it doesn't exist: autoclickers, aimbots, auto block placement, and auto potion use substitute for a human hand to gain an advantage. They are the archetypal cheats that servers detect via CPS and aim patterns and ban for.
- What exists instead:
  - `action` succeeds **exactly once per human key press**. A single key can trigger a macro like "select sword slot" or "pearl slot → throw", but repetition/automation is not possible.
  - Attack, movement, and camera-rotation actions do not exist at all.
  - `set_hold` (toggle sprint/sneak) is equivalent to a human holding a key down, which is the level of feature allowed even in PvP clients like Lunar or Badlion.
  - `freelook` rotates only the on-screen camera and does not change the look direction sent to the server.

**3. Drawing through blocks**

- Why it doesn't exist: ESP/x-ray that makes players or ores behind walls visible is an information cheat.
- What exists instead: `world_line`, `world_box`, and `world_text` **always perform depth testing**. If something is behind a wall, it is occluded just like a vanilla block. There is no option to disable this.

### 7.2 Other Things That Don't Exist

- **Changing physics/verdict values such as reach, hitbox, or speed**: changing the verdict breaks PvP. This project's physics must be bit-for-bit identical to the vanilla game.
- **Widening FOV**: `set_zoom` only accepts values of 1.0 or below (zoom).
- **Entities outside the drawing range**: `entities` only returns entities within the range our client would normally draw. It does not know about more entities than would originally appear on screen.

### 7.3 Things the API Alone Cannot Prevent (A Request to Mod Authors)

The read APIs **read occluded data too.** Drawing is occluded by depth testing, but the API cannot stop someone from displaying read values as HUD text.

- `block` and `blocks` return blocks in loaded chunks even behind walls. Finding ore coordinates and showing them on the HUD is equivalent to x-ray.
- `entities` returns players behind walls if they are within the drawing range. A HUD that reports "a player 10 blocks behind you" is equivalent to a radar (ESP).

Do not make mods like this. This is also why the example `minimap` does not draw other players. Whether to restrict this further at the API level (e.g., returning only visible blocks) has not been decided: (pending shino's decision)

### 7.4 Allowed Examples

- FPS·CPS·coordinates·keystrokes, armor·potion HUD, minimap (terrain and my position)
- Health display above heads (`world_text` that passes depth checks)
- Chat filter·chat timestamps, auto greeting (`chat_send` within 1 per second)
- Zoom·toggle sprint·freelook, selecting slots with a single key
- Minigame HUDs that read the scoreboard·tab (Bedwars team status, etc.)
- Sending and receiving with the server over plugin channels the server has opened

### 7.5 v3: Modify Only What Is Visible

The v3 model·animation API is **draw-only**.

- `pose_set`·`attach`·`skin_override`·`entity_model`·`camera_set`·`sound_loop` do not affect hitboxes, collision, or physics.
- Position·look (C03~C06) sent to the server remain unchanged. The v3 host import does not create packet sends. Byte-for-byte comparison of C03·C05 against the vanilla client is a development-PC test item.
- The v3 host does not send packets. Showing emotes·cosmetics to others is the server channel's job (§6.11).

Why:

- **Hit detection must stay unchanged for fairness.** If an arm-lowering pose or a large wing model changes the hitbox, where you get hit and where you appear to be diverge. That would make cosmetics an advantage (or a disadvantage).
- **It does not trip anticheat.** The server only sees C03~C06. If those bytes match vanilla, the server cannot tell that a cosmetic mod is in use, and there is no ban reason.
- **Aiming does not change even when the camera moves.** Only the render camera changes, so camera shake or follow perspectives cannot be used to correct your aim.

### 7.6 v3: The Server Judges Content

Items·windows·vehicles are **defined and judged by the server.** Client mods only draw, predict, and forward real keys.

- Client→server messages are only **key states·emote requests·greetings·cosmetic choices**. There are no messages like "give me an item" or "open this window".
- Window slot clicks remain vanilla C0E. Basic vehicle movement remains vanilla C0C.
- Predicted positions are for drawing only and are never fed into positions sent to the server.

Why:

- **The trusted side must judge.** If the client decides "an item appeared" or "I moved here", anyone who modifies the mod can make anything happen. If the server decides, tampering with the client is useless.
- **No bans on regular servers.** A content channel is only used if the server REGISTERs it. On regular servers (Zatex etc.), no extra packets go out. It simply does not work.
- **Vanilla packet shapes are preserved.** Since no new click·movement packets are created, there is no chance of strange packets going out to servers other than ours.

### 7.7 Copyright: Imitate the Category, Create the Assets Yourself

With v3 you may want to create "things that exist in other games·mods". There is one rule.

- **Imitating the category (idea) is fine.** Things like wings, hats, wave emotes, vehicles, machine windows, creative tab pages.
- **Models·textures·sounds·text must be made yourself.** Do not copy PNGs, model files, or named designs from other mods·games·clients (OptiFine·Lunar·Badlion·Forge mods, etc.) into your asset bundle. The same goes for converted or recolored versions.
- Do not put vanilla Minecraft assets into the bundle either. If you need vanilla art, **borrow what the game already has by name or id**, like item icons (`icon_kind` 0, vanilla sound names for `sound_play`).
- Do not use someone else's skin PNG with `skin_override`. It is an API that only changes your own skin, and you use your own artwork with it.
- The models·artwork of the 10 examples (§8.3) must all be made from scratch as well.

### 7.8 v3 Allowed Examples

- Cosmetics like capes, wings, hats, backpacks, and halos (rendering only)
- Emotes like waving and dancing, smooth walking animations
- Your HD skin (your own player only)
- Rendering vehicles, machine windows, items, and tabs for your own server
- Vehicle engine sounds, follow cameras

## 8. Examples

Located in `mods-examples/<name>`, each a separate crate. Build, check, and install with `bash tools/mkmod.sh <name>`.

### 8.1 v1 Examples

| Name | What it does | Uses |
|---|---|---|
| `fps_cps` | FPS and clicks per second (left/right) in the top left | `client`, `hud_text` |
| `keystrokes` | Shows whether WASD and mouse keys are pressed | `key` events (mouse -100/-99), `hud_rect`, `hud_text` |
| `chat_time` | Prepends `[hh:mm]` to received chat. Timezone via the `utc_offset_minutes` setting | `chat_recv` cancel + `chat_show`, `now_ms`, `config_get` |

### 8.2 v2 Examples

All use `abi = 2` and follow the B2 handoff (`docs/ko/spec/mods-v2-sdk-handoff.md`). Default keys are chosen to avoid overlapping with vanilla default bindings and can be changed in the "Mods" category of the controls screen.

| Name | What it does | Uses |
|---|---|---|
| `combat_keys` | R/F/G = select sword/fishing rod/pearl hotbar slot. If already held, that press is a single "use". One action per press (no select-and-throw in one press) | `key_register`, `key` events, `action`(0 slot · 1 use), `inventory` |
| `health_tags` | Heart-based health above player nametags. Hidden behind walls. Skips translucent entities, yourself, and entities with unknown health. With `mobs=1` set, also shows mobs | `entities`, `world_text`, `mc_world`(bit9) |
| `armor_hud` | Icons and remaining durability for the 4 armor slots + held item | `inventory`, `hud_item` |
| `potion_hud` | Colored circle + name + amplifier + remaining time per effect (name/amplifier/time formatting matches vanilla InventoryEffectRenderer) | `effects`, `image_load`, `hud_image` |
| `minimap` | A 64×64 terrain minimap (vanilla MapColor colors) with north up, plus your position. **Does not render other players or entities** — never calls `entities` at all (§7.3) | `height`, `block`, `player` |
| `bedwars_hud` | Sidebar lines of `text team: ✔/✗/number` + team-colored player counts from the tab list (line format is assumed) | `scoreboard`, `tab` |
| `zoom_sprint` | Zoom (C, ×0.25, `zoom` setting), toggle sprint (V), freecam (left Alt) | `set_zoom`, `set_hold`, `freelook`, `key_register` |
| `settings_demo` | "Settings" → mod screen. Slider (text position) · buttons (color, visibility, reset), saves when closed with Esc | `open_settings`, `screen_open`, `ui_button`, `ui_slider`, `config_*` |

All 11 load on the host right now (runs only when the host test `examples_load_tick_hud_world` is run with `MC189_MOD_EXAMPLES=<.wasm folder>`).

### 8.3 v3 Examples

Located in the C3 SDK's `mods-examples/`. All 11 crates use `abi = 3`. Assets are self-made solid-color/striped PNGs and a few-cube JSON models; 5 examples use the `mc189-res` bundle.

| Example | What it does | Key | v3 imports used | .wasm | Check |
|---|---|---|---|---|---|
| `cape_custom` | Replaces my cape texture (64×32). Shape/sway follow vanilla LayerCape | C(46) | `res_image`·`skin_override` | 6,016 | Pass |
| `wings` | Two wing panels on the body bone. Reattached at ±(37.5+17.5·sin) degrees on each pose event | None | `res_image`·`model_load`·`model_free`·`attach`·`detach` | 14,426 | Pass |
| `top_hat` | Silk hat on the head bone (2 cubes, scale 1.05) | H(35) | `res_image`·`res_model`·`model_free`·`attach`·`detach` | 9,747 | Pass |
| `emote_wave` | After `emote_play(0)`, waves only the right arm and sleeve. Ends after 40 ticks, on walk, or on crouch | G(34) | `emote_play`·`pose_set` | 10,324 | Pass |
| `smooth_anim` | Vanilla pose ×1.3, body sway, head bob. For players, also moves the outer layer bones | None | `pose_set` | 7,322 | Pass |
| `hd_skin` | 256×256 skin (vanilla 64×64 layout ×4) | K(37) | `res_image`·`skin_override` | 6,913 | Pass |
| `vehicle_demo` | Kart model at the `demo:kart` index of `VehicleKinds`. While riding: mode 0 camera, engine sound, speedometer | None | `res_image`·`res_model`·`entity_model`·`camera_set`·`sound_loop`·`model_free` | 26,535 | Pass |
| `creative_tab_demo` | Previews received `TabDefs` in a 9×5 grid with tab icons and ◀ ▶ pages | J(36) | `screen_open`·`ui_button`·`hud_item`·`channel_recv` | 24,525 | Pass |
| `machine_gui` | Previews the received `WindowKinds` layout. Reads vanilla S2D·S31 to fill bars and text | N(49) | `screen_open`·`ui_button`·`packet_in`·`channel_recv` | 31,587 | Pass |
| `mod_api_demo/provider` | Exposes `session`·`echo` and answers ModCall(17) with `mod_reply` | None | `export_fn`·`mod_reply` | 6,088 | Pass |
| `mod_api_demo/consumer` | Calls the provider's `session` with a ticket every second and shows the ModReply(18) on the HUD | None | `call_mod` | 10,666 | Pass |

- The size/keys/imports/check results table was produced by running `tools/mods-check.sh` against the `target/mod-examples/wasm32-unknown-unknown/release` output. The actual host test `examples_load_tick_hud_world` brings up all 11 as `Loaded` and verifies the main paths.
- Attached models and custom entity models are wired into the `entity.rs`·`mod_model_gpu.rs` render paths. The cape override (kind 1) is also drawn with the LayerCape pose formula (on-screen verification unconfirmed). On-screen verification items for GPU-less environments are kept in `.scratch/SHOTS-TODO.md`.
- For examples that need a server (`vehicle_demo`·`creative_tab_demo`·`machine_gui`), doing nothing on a regular server is expected behavior.

## 9. Performance Rules

### 9.1 Time and Memory Limits

- Normal calls (`mc_tick`, `mc_hud`, `mc_event`, `mc_alloc`, `mc_shutdown`) have a deadline of **5–6 ms** (1 ms tick × 6).
- Instance creation, `mc_abi`, and `mc_init` have a deadline of **100 ms**.
- If a deadline is exceeded, only that mod is disabled for the current run, and the chat shows `[모드] <id> 가 너무 오래 걸려 껐습니다` ("[Mod] <id> took too long and was turned off"). Other errors (traps) show `… 가 오류(…)로 껐습니다` ("… was turned off due to an error (…)").
- Memory is **64 MiB** per mod. If the initial declaration exceeds it, loading fails; if you try to exceed it via `memory.grow`, you receive -1 (not a trap).
- `mc_world` and screen events share the same 5–6 ms deadline. Heavy v2 calls (`blocks` max region, `entities`) must also fit within it.

### 9.2 Per-Frame Call Sites

- `mc_hud`, `mc_world`, and `screen_draw` are called **every frame**. Do not allocate new Vecs or Strings here; reuse pre-allocated buffers.
- Draw commands are collected by the host and transferred in one batch. The more text and boxes you draw, the more calls are generated, so draw only what is needed.

### 9.3 Cost of v2 Reads

**`entities`**

- Only the calling mod pays the cost. 52 bytes are copied per entity.
- Do not call it multiple times in the same frame; read once and reuse.
- If it is not needed every frame, such as health display, read it in `mc_tick` (20 Hz) instead.

**`blocks`**

- The max region (64×256×64 = 1,048,576 cells) is a **2 MiB buffer**. The target is under 2 ms per read, but **measured time is about 3.4 ms, missing the target** (A2 second measurement). Since this uses more than half of the 5–6 ms deadline, calling the max region twice in one call may get the mod disabled.
- Do not read the full minimap every frame. Read only changed rows when the player crosses a chunk border, or every few ticks.
- Top-down views can often be handled by `height` alone.

**`block`**: Cheap for a single cell, but each call pays a boundary-crossing cost. For larger areas, a single `blocks` call is better.

**`scoreboard` / `tab`**: Costs JSON serialization and parsing. Read per tick or on change, not per frame.

**`inventory` / `effects`**: Small (360 bytes / 8 bytes × effect count). Even so, reading per tick is sufficient.

### 9.4 `packet_in` Subscription Cost

- If **no mod is subscribed, the cost is zero**. Packets are not copied.
- If at least one mod is subscribed, **one copy per packet + one `mc_event` per subscribed mod** occurs. Large packets like chunk data (0x21, 0x26) are delivered as-is.
- Filter by the required packet IDs and return immediately for the rest. Filter on the first byte (ID) before parsing the body.
- There is no per-ID selection feature. All play-state server→client packets are delivered (login-state packets are not delivered).
- Do not subscribe if you don't need it. If the same information is available via read APIs (`scoreboard`, `tab`, `entities`, `effects`), those are cheaper.

### 9.5 Measured numbers (v1, lane A)

- With 3 mods (HUD), host CPU time is **0.66–0.69 µs per frame**.
- With 0 mods, `Host::hud` is 0.035 µs and a single branch is 0.48 ns.
- Cache loading takes 0.08–0.15 ms per mod.
- v2 (A2 6th, headless same machine 25s ×2): 0 mods 0.673 / 0.886 ms, 11 examples 0.768 / 0.747 ms. The difference is within measurement jitter, and the `hud` section accounts for roughly +0.02 ms attributable to 11 mods.
- Per-call times for `entities` and `packet_in` were not measured separately (unconfirmed).

### 9.6 Compilation cache

- The first run takes time to translate wasm into machine code. After that, it uses the cache at `$XDG_CACHE_HOME/mc189rs/mods/` (default `~/.cache/mc189rs/mods/`).
- The cache key is the wasm's sha1. If the game's Engine settings change, the cache is discarded.

### 9.7 v3 costs and limits

- `pose_override` goes only to subscribed mods. Every frame, `mc_event` is called up to **64 entities × number of subscribed mods** times. Inside the event, only compute; call `pose_set` at most 12 times.
- `camera_set` and `sound_loop` must be called **every frame** to persist. Here too, use pre-built values without allocation.
- Attached model cubes total **16384** per frame across all mods. If exceeded, attached models are not drawn at all for that frame. Making a single model out of hundreds of cubes means even a few players can overflow it.
- Call `model_load` and `image_load` once in `init` and reuse the handles.
- Resource bundles are limited to 8 MiB. Downscale PNGs to the needed size.
- Event 17 (`ModReply`) goes only to mods invoked without a subscription. Mod-to-mod calls are capped at 2 ms per processing tick and 16 calls per mod (§6.11).
- v3 measured numbers: **awaiting measurements on a dev PC**. This build server has no GPU/Vulkan adapter, so headless render measurements cannot be done.

## 10. Troubleshooting

- **Viewing logs**: A mod's `log` output goes to stderr with a `[mod:<id>]` prefix.
  ```
  mc189 play --server <address> --name <name> 2>&1 | grep '\[mod:'
  ```
- **Mod doesn't appear**:
  - Check it with `bash tools/mods-check.sh <file.wasm>`. It inspects custom sections, id, required exports, ABI version, and imports.
  - Check that `mc_abi()` returns 1, 2, or 3. If the checker sees `mc_abi` as a shape returning a single constant (SDK release build), it reads that value; otherwise it records "unconfirmed" and guesses from imports.
  - Check that it doesn't use imports above its own version: if `v1 모드(mc_abi=1)가 v2 import 'mc.…' 를 쓴다` ("v1 mod uses v2 import") appears, change `mc_abi` to 2.
  - Check that it doesn't use functions still unimplemented in §5.9. The checker may pass, but the game fails at link time.
  - Check that the id isn't listed in `disabled.json` (enable it in the "Mods" screen).
  - If `state.json` is `{"enabled": false}`, the loader itself is disabled.
- **Patched mod behaves like before**: Press "Reload" in the "Mods" screen. If that doesn't help, clear the cache.
  ```
  rm -rf ~/.cache/mc189rs/mods/
  ```
- **Mod got disabled**: It exceeded a deadline (§9.1) or memory, or it trapped. The reason appears in chat and in `[mod:<id>]` logs.
- **`action` is -1**: You weren't processing a real key press event, or you already consumed it once for that press (§5.5).
- **`blocks` is -1**: The region exceeded 64 per side or y 256. A negative value other than -1 means the buffer was too small, so call again with that size.
- Using a forbidden item (missing import) makes the checker fail with `금지된 import` ("forbidden import"). This rule does not change.
- **v3 mod doesn't appear**: Check that the integ build includes the v3 imports, and compare the `tools/mods-check.sh` result with loader errors.
  - If `v2 모드(mc_abi=2)가 v3 import 'mc.…' 를 쓴다` ("v2 mod uses v3 import") appears, change `mc_abi` to 3.
  - `v3 import 'mc.…' 의 시그니처가 … 인데 호스트는 … 다` ("signature of v3 import is … but the host has …") means the argument count/types differ from the host's. The game fails at link time. Fix it per the tables in §6.
  - B3 names and signatures are `export_fn`, `call_mod` (6 arguments), and `mod_reply`. The old `call_reply` or 8-argument `call_mod` is rejected (§6.11).
  - For resource bundle issues (`mc189-res …`), see the rules in §6.9. Duplicate names and names containing `..` also fail.
- **`pose_set` is -1**: You called it outside the `pose_override` event, used bones 6–12 on a mob, or exceeded 12 calls in one event.
- **Attached model sometimes doesn't show**: A frame exceeded 16384 attached cubes (§9.7).
- **Camera or looping sound plays once and disappears**: It must be called again every frame (§6.7·§6.8).

## 11. ABI v6 — Free-Form UI Drawing `mc_ui2` ---- mods v6 UI ----

When a mod with ABI ≥ 4 imports `mc_ui2`, it gets linked (allowed bundle `ui`). Drawing is only allowed **inside** the HUD (`mc_hud`) and mod screen drawing; calling outside returns 0 and draws nothing. Coordinates are GUI pixels as f32, colors are `0xAARRGGBB` (non-premultiplied alpha).

- Shapes: `rect` (corner radii) · `stroke` · `circle` · `arc` · `line` · `shadow` · `blur` (background blur + color overlay) — all GPU SDF, so edges stay smooth regardless of GUI scale or window size.
- Images: `image` (uv·color multiply) · `image_nine` (9-slice). Mods using `mc_ui2` can have up to **64** `image_load`/`res_image` images (previously 16).
- Gradients: `grad_linear` · `grad_radial` · `grad_none` — applied from the next shape onward.
- Transforms & clipping: `save`/`restore`, `translate` · `scale` · `rotate` · `alpha`, `clip_push`/`clip_pop` (depth 32 each).
- Fonts: `font_load` (TTF/OTF/TTC, 8 per mod, 16 MiB each, 32 MiB total) · `font_fallback` · `font_metrics` · `text` · `text_box` (wrapping·alignment·clipping·`…` on overflow) · `text_measure`. Sizes 1..256 GUI px, weight 100..900. Rasterized with pure-Rust `ab_glyph`+`ttf-parser`; Hangul, Hanja, and Latin work fine. **No GPOS kerning or shaping.**
- Frame time: `frame_time` (monotonic seconds) · `frame_dt` (interval since the previous draw of the same kind). The screen draw event (10) data also grew to 32B, with `dt f32 @20` and `time f64 @24` appended (the first 20B are unchanged).
- Limits: 16384 shapes (including glyphs) per frame per mod, 8192 bytes per text call. On overflow, only that shape is dropped and 0 is returned.

The SDK lives in `mc189_mod_sdk::ui2`: `rect(x,y,w,h, Radii::all(4.0), argb)`, `saved`, `clip`, `Font::load`, `linear_gradient`, `align`, `weight`, `mix`, `ease` (easing functions · `approach` · `Anim`). See the example at `mods-examples/ui_showcase` (blur·shadow·clipped scroll list·animated toggle·9-slice·Hangul TTF·HUD card, with a Noto Sans CJK KR subset under OFL bundled).

- If no mod uses `mc_ui2`, the HUD draw command order and bindings stay exactly as before (pixel-identical verified: `docs/en/spec/mods-v6-ui.md` §6).
- For costs, limits, and the unverified list, see `docs/en/spec/mods-v6-ui.md` §5 and §8.
