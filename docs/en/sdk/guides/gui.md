# GUI Windows

Mods can open three kinds of windows. First, pick which one you need.

| What you want to do | Method | Mod template |
|---|---|---|
| **Your own screen** the user opens (settings, lists, panels) | Mod screen `ui::open` + `ScreenDraw` | `main` of `veil_mod!` |
| **A machine window that opens when you right-click a block** (slots, progress bars) | `inventory` + `gui` in the block definition | `content` and `container_hook` of `veil_mod!` (version 5) |
| Drawing a window defined by the server (content for our own servers) | `WindowKinds` of `gesshoku:content` | `main` of `veil_mod!` (version 3 or higher) |

## 1. Mod Screens

1. Decide when to open the screen. It can only open **while player input is being processed** (key press events, the "Settings" button `OpenSettings` in the "Mods" list, input inside a mod screen). Calling it from `tick` will not open anything.
2. Call `ui::open(number)`. The number is chosen by the mod; use it to distinguish multiple screens.
3. While open, `ScreenDraw` (every frame), `ScreenMouse`, and `ScreenKey` arrive. Esc closes it on the host side and you get `ScreenClose`. To close it yourself, use `ui::close()`.
4. Draw inside `ScreenDraw` using `hud::*` or `ui2::*`. For vanilla-style buttons or sliders, use `ui::button` and `ui::slider` ([settings.md](settings.md)).

The example below is a panel opened with the J key. The shadow and rounded card come from `ui2`, so it needs version 4 (the `veil_mod!` default) and `groups: ["base", "ui"]`.

<!-- snip:screen_ui2 -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::ui2::{self, Radii};
use mc189_mod_sdk::ui;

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

veil_mod! {
    id: "panel",
    name: "Panel",
    version: "1.0.0",
    description: "A small panel opened with the J key",
    authors: ["me"],
    main: Panel,
    groups: ["base", "ui"],
}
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

`container_hook: function` (`fn(&container::Hook) -> i32`) receives the events in `hooks`. In the hook, use `mc189_mod_sdk::container` to read and write slots (`get`, `set`), set progress values (`prop`), and query the furnace table and fuel times (`smelt`, `fuel`, `max_stack`). `groups` must contain `"container"`, and also `"store"` if you want to save world-wide state ([storage.md](storage.md)).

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

The excerpt above is the example as is, so it is in the old `mc189_mod_v5!` form. With `veil_mod!` you write the same thing with the `content:`, `container_hook: hook,` and `groups: [..]` fields.

To draw extra text or shapes on top of the window background, plug in `container_draw: function` (`fn(&container::Draw)`). It is called after the background and slots and before the items, and you can use `hud::*`. There is no example, so this line was not checked in code (unverified).

## 3. Drawing a Server-Defined Window (v3)

When our dedicated server sends `WindowKinds` (slot coordinates, progress bars, text lines) over the `gesshoku:content` channel, the client mod can read it and render it on screen. The example `machine_gui` draws that layout in the mod's screen. On a regular server, it is normal for this example to do nothing. The reading helpers are in `mc189_mod_sdk::content` (`read_content`, `Content::WindowKinds`). For the side receiving the channel, see [network.md](network.md).

## Common Pitfalls

- **`ui::open` was called but nothing opens**: It was called outside player input handling (`tick`, `hud`). Call it from a key event or inside `OpenSettings`.
- **`ui2` is refused at link time**: you need both version 4 or higher and `groups: [..., "ui"]` (`veil_mod!` picks version 4 by itself, so only check `groups`).
- **The block window looks like a vanilla chest**: `gui` is for the Eklise client only. A vanilla client sees it as a vanilla chest window.
- **The mod doesn't know a slot was clicked**: Slot clicks are handled by the host as if vanilla. The mod observes the result via the `CHANGED` hook.

Reference examples: `settings_demo`, `ui_showcase`, `moon_furnace`, `machine_gui`, `creative_tab_demo`.
