# GUI Windows

Mods can open three kinds of windows. First, pick which one you need.

| What you want to do | Method | Mod template |
|---|---|---|
| A **screen the user opens** (settings, lists, panels) | Mod screen `ui::open` + `ScreenDraw` | `mc189_mod!` |
| A **machine GUI opened by right-clicking a block** (slots, progress bar) | `inventory` + `gui` in the block definition | `mc189_mod_v5!` |
| Drawing a server-defined window (our custom server content) | `WindowKinds` in `gesshoku:content` | `mc189_mod!` abi 3 |

## 1. Mod Screens

1. Decide when to open the screen. It can only open **while player input is being processed** (key press events, the "Settings" button `OpenSettings` in the "Mods" list, input inside a mod screen). Calling it from `tick` will not open anything.
2. Call `ui::open(number)`. The number is chosen by the mod; use it to distinguish multiple screens.
3. While open, `ScreenDraw` (every frame), `ScreenMouse`, and `ScreenKey` arrive. Esc closes it on the host side and you get `ScreenClose`. To close it yourself, use `ui::close()`.
4. Draw inside `ScreenDraw` using `hud::*` or `ui2::*`. For vanilla-style buttons or sliders, use `ui::button` and `ui::slider` ([settings.md](settings.md)).

The example below is a panel opened with the J key. Shadows and rounded cards come from `ui2`, so it requires `abi = 4` with `groups = ["base", "ui"]`.

<!-- snip:screen_ui2 -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::ui2::{self, Radii};
use mc189_mod_sdk::{hud, keys, mc189_mod, sub, subscribe, ui, Event, Mod};

const SCREEN: u32 = 1;

struct Panel {
    key: keys::KeyId,
    clicks: u32,
    hover: bool,
}

impl Mod for Panel {
    fn init() -> Self {
        subscribe(sub::KEY);
        Panel { key: keys::register("Open panel", 36), clicks: 0, hover: false } // 36 = J
    }

    fn event(&mut self, ev: Event<'_>) -> bool {
        match ev {
            Event::Key { down: true, .. } if keys::is_down(self.key) => ui::open(SCREEN),
            Event::OpenSettings => ui::open(SCREEN),
            Event::ScreenDraw { gw, gh, .. } => {
                let (w, h) = (160.0, 80.0);
                let (x, y) = ((gw as f32 - w) / 2.0, (gh as f32 - h) / 2.0);
                ui2::shadow(x, y, w, h, 6.0, 8.0, 0x8000_0000);
                ui2::rect(x, y, w, h, Radii::all(6.0), 0xF020_2030);
                hud::text(x + 8.0, y + 8.0, 0xFFFF_FFFF, true, "Panel");
                hud::text(x + 8.0, y + 22.0, 0xFFC0_C0C0, false, &format!("Clicks {}", self.clicks));
                // Button: whether the mouse hovers over it is known at draw time (clicks come via ScreenMouse)
                self.hover = ui2::hit(x + 8.0, y + 48.0, 60.0, 22.0);
                let col = if self.hover { 0xFF6C_8CFF } else { 0xFF40_60C0 };
                ui2::rect(x + 8.0, y + 48.0, 60.0, 22.0, Radii::all(4.0), col);
                hud::text(x + 20.0, y + 55.0, 0xFFFF_FFFF, false, "Press");
            }
            Event::ScreenMouse { button: 0, down: true, .. } if self.hover => self.clicks += 1,
            _ => {}
        }
        false
    }
}

mc189_mod!(Panel, abi = 4, id = "panel", name = "Panel", version = "1.0.0",
           description = "A small panel opened with the J key", authors = ["me"], groups = ["base", "ui"]);
```

`ui2::hit` only makes sense inside mod screens. To see rounded boxes, shadows, blurs, clipped scroll lists, and animated toggles, open the `ui_showcase` example (open it with right Shift, scroll the list with the wheel).

## 2. Machine window of a block

Blocks with slots (furnace·chest·machine) add `inventory` to the block definition. In this case `"tile": true` is required. The host handles slot rules, shift-click, hoppers, comparators, and drops when broken just like vanilla, so mod code only writes **what the machine does** (smelting·power).

Only the key slots are listed (taken from `docs/en/spec/mods-v6-container.md` §2).

| `inventory` field | Meaning |
|---|---|
| `slots` | Slot count 1..54 |
| `title` | Window title (32 chars) |
| `rules` | Per slot: `{"accept": "any"/"none"/"fuel"/"smeltable"/[names…], "extract": bool, "max": n}`. `none` is a result slot (no insertion) |
| `faces` | Which slots are exposed to hoppers per face. Keys `down up north south west east side` |
| `props` | Number of window progress values (bars like fire·smelting) |
| `hooks` | `tick` · `changed` · `open` · `close` |
| `comparator` | Comparator value |
| `gui` | Appearance for our client: `width`·`height`, `background` (PNG name), `slots` coordinates, `bars` (progress bars), `texts` (progress value text) |

`container_hook = function` (`fn(&container::Hook) -> i32`) receives the events from `hooks`. In the hook, read and write slots via `mc189_mod_sdk::container` (`get`·`set`), set progress values (`prop`), and query the furnace recipe table and fuel time (`smelt`·`fuel`·`max_stack`). `"container"` must be in `groups`, and `"store"` as well to save world-wide state ([storage.md](storage.md)).

<!-- src:mods-examples/moon_furnace/src/lib.rs -->
```rust
fn hook(h: &Hook) -> i32 {
    match h.ev {
        ev::TICK => tick(h),
        ev::CHANGED => changed(h),
        _ => {}
    }
    0
}

mc189_mod_v5!(
    id = "moon_furnace",
    name = "Moonlight Hearth (v6 example)",
    version = "1.0.0",
    description = "v6 container: a machine that replicates vanilla furnace mechanics — fuel, input, and result slots, progress arrow, hopper, and storage",
    authors = ["shino"],
    // ---- mods v6 policy ---- groups used (mc = base, mc_reg·mc_block = content, mc_srv_block = server, mc_container, mc_store)
    groups = ["base", "content", "server", "container", "store"],
    common = common,
    client = client,
    container_hook = hook,
);
```

If you want to draw extra text or shapes on top of the window background, attach `container_draw = function` (`fn(&container::Draw)`). It is called after the background and slots, before items, and can use `hud::*`. There is no example, so this line was not verified in code (unconfirmed).

## 3. Drawing a Server-Defined Window (v3)

When our dedicated server sends `WindowKinds` (slot coordinates, progress bars, text lines) over the `gesshoku:content` channel, the client mod can read it and render it on screen. The example `machine_gui` draws that layout in the mod's screen. On a regular server, it is normal for this example to do nothing. The reading helpers are in `mc189_mod_sdk::content` (`read_content`, `Content::WindowKinds`). For the side receiving the channel, see [network.md](network.md).

## Common Pitfalls

- **`ui::open` was called but nothing opens**: It was called outside player input handling (`tick`, `hud`). Call it from a key event or inside `OpenSettings`.
- **`ui2` is rejected at link time**: Both `abi = 4` and `groups = [..., "ui"]` are required.
- **The block window looks like a vanilla chest**: `gui` is for the Eklise client only. A vanilla client sees it as a vanilla chest window.
- **The mod doesn't know a slot was clicked**: Slot clicks are handled by the host as if vanilla. The mod observes the result via the `CHANGED` hook.

Reference examples: `settings_demo`, `ui_showcase`, `moon_furnace`, `machine_gui`, `creative_tab_demo`.
