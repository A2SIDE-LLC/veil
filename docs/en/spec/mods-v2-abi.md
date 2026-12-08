# mods v2 — Finalized ABI Table (A2 host → B2 SDK · C2 docs)

Status: **Finalized (2026-10-18, first commit of claude/mods-v2-host)**. This fixes the table in `docs/ko/spec/mods-v2.md` down to the layout. If this table and mods-v2.md differ, **this table takes precedence**.

Common: all values are **little-endian**; structs are laid out like `#[repr(C)]` with no reordering or padding (offsets below are exact). Every out buffer is `(out_ptr: i32, out_len: i32) -> i32` and returns the number of bytes written. If the buffer is too small, it returns **the required byte count as a negative number** (e.g. -40 = 40 bytes needed). A value ≥ 0 means success. If the access is outside the memory range, the guest traps (that mod is turned off).

## 1. Struct Layout

### ItemV2 — 8 bytes
| Offset | Type | Meaning |
|---|---|---|
| 0 | i16 | item id (empty slot = 0) |
| 2 | u8 | count (empty slot = 0) |
| 3 | u8 | has enchant (1/0) |
| 4 | i16 | durability (damage/meta) |
| 6 | i16 | max durability (0 if unknown) |

### EffectV2 — 8 bytes
| 0 | u8 | effect id |
|---|---|---|
| 1 | u8 | amplifier |
| 2 | i32 | remaining ticks |
| 6 | u8 | ambient (1/0) |
| 7 | u8 | show particles (1/0) |

### EntityV2 — 52 bytes
| 0 | i32 | entity id |
|---|---|---|
| 4 | u16 | kind: player = 0xFFFF, mob = spawn type, item = 0x8000 \| type |
| 6 | u16 | flags (bits below) |
| 8 | f64 | x |
| 16 | f64 | y (feet) |
| 24 | f64 | z |
| 32 | f32 | yaw (degrees) |
| 36 | f32 | pitch (degrees) |
| 40 | f32 | head_yaw (degrees) |
| 44 | f32 | health (-1 if unknown) |
| 48 | f32 | max_health (-1 if unknown) |

flags bits: bit0 on fire, bit1 sneaking, bit2 sprinting, bit3 invisible, bit4 on ground (on_ground).

### Strings·JSON
- `entity_name`: UTF-8 bytes (may include § color codes).
- `scoreboard`·`tab`: UTF-8 JSON. Shape is exactly as in mods-v2.md §1.

## 2. Read API (import module `mc`)
| Function (wasm signature) | Result |
|---|---|
| `inventory(out, len) -> i32` | 0..44 slots × ItemV2 = 360 bytes (window 0 slot order) |
| `effects(out, len) -> i32` | EffectV2 array. count = return value / 8 |
| `scoreboard(out, len) -> i32` | JSON |
| `tab(out, len) -> i32` | JSON |
| `block(x i32, y i32, z i32) -> i32` | `id<<4 \| meta`, -1 if the chunk isn't loaded |
| `blocks(x0,y0,z0, x1,y1,z1 : i32 ×6, out, len) -> i32` | u16 array. Slot order: y outer, z middle, x inner (x fastest). Inclusive of end coordinates. Max 64 per side, max 256 for y — otherwise -1. Required bytes = slot count × 2 |
| `height(x i32, z i32) -> i32` | Highest opaque block y in that column, -1 if none |
| `entities(out, len) -> i32` | EntityV2 array (within our client's render range). count = return value / 52 |
| `entity_name(id i32, out, len) -> i32` | Name bytes. -1 if none |
| `entity_equip(id i32, out, len) -> i32` | 5 × ItemV2 = 40 bytes, order: **hand, boots, pants, armor, helmet**. Unknown slots are empty (0) |

## 3. Drawing·Resource API
| Function | Result |
|---|---|
| `hud_item(x i32, y i32, id i32, damage i32, count i32, ench i32)` | Draws a vanilla item (RenderItem.renderItemAndEffectIntoGUI + renderItemOverlays — same path as the hotbar, count·durability bar). Only inside `mc_hud`·screen drawing, 256 per frame. `ench` is accepted but the glint isn't drawn since it doesn't exist game-wide yet |
| `image_load(ptr i32, len i32) -> i32` | PNG → texture handle (0 or higher), -1 on failure. Max 16 per mod, each 512×512 or smaller, PNG 2MB or less. Slots are returned when the mod is unloaded or reloaded |
| `hud_image(h i32, x i32, y i32, w i32, h i32, u0 f32, v0 f32, u1 f32, v1 f32, argb u32)` | Draw (uv 0..1 covers the whole image). Only inside `mc_hud`·screen drawing |
| `world_line(x0..z1 f64 ×6, argb u32, width f32)` | World line — **depth test on**, thickness 1..10 px (screen space). Only inside `mc_world`, 8192 per frame |
| `world_box(x0..z1 f64 ×6, argb u32)` | World box edges, 12 edges — **depth test on**, 1px (F3+B renderDebugBoundingBox thickness) |
| `world_text(x f64, y f64, z f64, argb u32, ptr i32, len i32)` | World nametag — **depth test on**. Same billboard·scale·0.25 black background as renderLivingLabel, § color codes. 512 per frame, 256 bytes |
| `sound_play(ptr i32, len i32, vol f32, pitch f32)` | Vanilla sound heard only by me (no position). Name is truncated to 64 bytes of alphanumerics·`._:-/`, volume 0..1·pitch 0.5..2, 20 per second |

## 4. Input API
| Function | Rules |
|---|---|
| `set_zoom(mul f32)` | FOV multiplier 0.1..1.0 (widening not allowed), must be re-set every frame |
| `set_hold(kind i32, on i32)` | kind 0 toggle sprint, 1 toggle sneak — treated like vanilla KeyBinding.pressed |
| `freelook(on i32)` | Rotates the camera only — the look packet (C05) to the server is unchanged |
| `action(kind i32, arg i32) -> i32` | **Only during a genuine key down event (kind 3, down=1), once per that press.** 1 on success, -1 on failure or otherwise. kind 0 hotbar select (arg 0..8), 1 item right-click once, 2 drop item (Q), 3 open inventory |
| `channel_send(name_ptr, name_len, data_ptr, data_len)` | Only channels the server announced via REGISTER, 20 per second — **not implemented (this turn)**, see the status below |

## 5. Subscription bits and event kinds (added to v1)
| Subscription bit | Event kind | Data |
|---|---|---|
| bit8 | 8 `packet_in` | `id u8` + original body (read-only, cannot be canceled) |
| bit9 | 9 `world` | none (at `mc_world` call time) |
| bit10 | 13 `channel_recv` | channel name length u16 + name + data |
| (no subscription) | 10 `screen_draw` | `gw u32, gh u32, mx i32, my i32, partial f32` (20 bytes) |
| (no subscription) | 11 `screen_mouse` | `button i32, down u8, x i32, y i32` (**13 bytes**: 0..4 button, 4 down, 5..9 x, 9..13 y) |
| (no subscription) | 12 `screen_key` | `code i32, char u32` (8 bytes, char is 0 if absent) |
| (no subscription) | 14 `screen_close` | none (closed via Esc) |
| (no subscription) | 15 `open_settings` | none — the "Settings" button in the "Mods" list |

- **Bit 10 overlap clarification**: subscription bit 10 is only for kind 13 `channel_recv`. Screen events 10·11·12·14·15 are **not sent via subscription bits** (host `abi::sub_bit` is None) — they go only to the mod that opened the screen (10·11·12·14) or the mod whose "Settings" was pressed (15). A mod subscribed to bit 10 never receives screen events (test `v2_screen_settings_draw_mouse_key_close`). Same as SDK `sub::CHANNEL_RECV = 1<<10`.
- Screen events 10·11·12 are sent **only while a mod screen is open**. Esc is closed by the host, which then sends 14 (the mod cannot block this).
- `screen_open(id u32)` (import): the host opens the mod's screen (`id` is a screen number used by the mod; the host passes it through). **Accepted only while processing human input** — key down (kind 3, down=1)·`open_settings`(15)·mouse/keys inside a mod screen. Ignored otherwise (ticks, HUD, etc. — so input cannot be taken over automatically, test `v2_screen_open_on_key_down_only`). If opened during gameplay, a shell screen appears and closing it returns to the game; if opened from the "Mods" list, it is drawn inside that screen.
- `ui_button(x i32, y i32, w i32, h i32, ptr i32, len i32) -> i32`: only inside `screen_draw`. Vanilla GuiButton (avs.drawButton, widgets.png) look, returns 1 if the mouse is over it, else 0. Clicks are received via 11 `screen_mouse` and judged by the mod (if pressed while over it, the host plays the vanilla click sound gui.button.press). Drawn with height 20.
- `ui_slider(x i32, y i32, w i32, h i32, ptr i32, len i32, value f32) -> f32`: only inside `screen_draw`. Vanilla GuiSlider (awj) look. If the handle is being dragged, returns the new value computed from the mouse that frame `(mx-(x+4))/(w-8)` (0..1); otherwise clamps the received value to 0..1 and returns it as is.

## 6. Boundaries (§0, to be pinned by tests)
1. There is **no** packet sending API.
2. `action` succeeds only once during key down processing — all other calls return -1 (test `action_outside_key_down_fails`).
3. World drawing (`world_*`) always performs depth testing — lines and boxes use src/mod_world.rs (reversed Z GreaterEqual, depth write off, test `mod_lines_depth_test_is_on`), while text uses only the depth-tested pass of entity name tags (P_TAG) — there is no faded pass that shows through walls. It shares no code with the devtools debug lines (no depth test).

## 7. Status (what A2 actually implemented — first implementation turn, 2026-10-18)
- **Implemented**: §2 `block`, `blocks`, `height` (the borrowed world is readable only inside `mods::with_view`, returns -1/0xFFFF outside, test `v2_read_sees_world_only_inside_view`), §1 the three struct layouts (`ItemV2`, `EffectV2`, `EntityV2`, `src/mods/abi.rs`, test `v2_layouts_match_abi_table`), §4 `action` (host key-down window + one action per press + argument validation; the game side handles kind 0 hotbar, 1 right click, 2 drop Q, 3 inventory in `play.rs` `mods_action`), ①② of the three §6 boundaries (with tests); §5 subscription bits 8·9·10 are reserved only.
- **Not implemented (B2 must not call these — unresolved links cause the load to be rejected)**: §2 read APIs `inventory`, `effects`, `scoreboard`, `tab`, `entities`, `entity_name`, `entity_equip`; all of §3 drawing and resources (`hud_item`, `image_load`, `hud_image`, `world_*`, `sound_play`); §4 `set_zoom`, `set_hold`, `freelook`, `channel_send`; §5 screen APIs (`screen_open`, events 10–15); `packet_in`, `channel_recv`, and `world` event delivery.
- See `docs/ko/spec/mods-v2-host-handoff.md` for the reasons and ordering of unimplemented items.
- Pinned by tests: imports for packet sending, window clicking, and interaction (`send_packet`, `window_click`, `use_entity`, `attack`, `set_look`, `move`) are not linked (`v2_forbidden_imports_are_not_linked`).
- **2026-10-18 additional implementation in the draw lane (claude/mods-v2-draw)**: all of §3 (`hud_item`, `image_load`, `hud_image`, `world_line`, `world_box`, `world_text`, `sound_play`), §5 screen APIs (`screen_open`, `ui_button`, `ui_slider`, events 10·11·12·14·15, "Mods" list "Settings" button). These are removed from the "not implemented" list above. Accepts both mc_abi 1 and 2; if a v1 mod uses v2 imports, its load is rejected.
