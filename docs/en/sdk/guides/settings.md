# Settings Screen

There are three ways to let users edit mod settings. Choose based on the order below.

1. **Hub settings table** (`settings::Table` + `mc189_settings!`): Use this for checkboxes, sliders, and color pickers. Write items as constants and the game's "Mods" settings screen builds the UI for you. Almost no code, and it's checked at compile time. The older JSON-based style still works too.
2. **Draw your own settings screen** (`ui::open` + `ScreenDraw`): When the hub table can't produce the layout you want.
3. In both cases, values are read and written via `config::get`/`config::set`.

## Reading and Writing Values: `config`

`config::get("key")` returns `Option<String>`, and `config::set("key", "value")` saves it. All values are **strings**, and each value can be up to 1024 bytes. The file is `<id>.json` in the mod folder, saved on exit, mod disable, and reload. Numbers and booleans are parsed directly.

## Hub Settings Table: `settings::Table`

Declare settings items **one constant per line** and gather them in a `Table`. It's checked at compile time, and the same constants are used when reading values, so there are no key typos. The hud template from `mc189 mod new` follows this pattern.

<!-- snip:settings_table -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::settings::{Category, Check, Choice, Color, Icon, Slider, Table};
use mc189_mod_sdk::{client, hud, mc189_mod, mc189_settings, sub, subscribe, Mod};

const SHOW: Check = Check::new("show", "Show FPS", true);
const COLOR: Color = Color::new("color", "Text color", 0xFFFFFF).tab(1);
const SHADOW: Check = Check::new("shadow", "Text shadow", true).tab(1);
const SIZE: Slider = Slider::new("size", "Text size", 50.0, 200.0, 10.0, 100.0).unit("%").tab(1).tip("100 = default");
const CORNER: Choice = Choice::new("corner", "Position", &[("tl", "Top left"), ("tr", "Top right")], "tl").dropdown();

const SETTINGS: Table = Table::new(Category::Hud, Icon::Gauge)
    .tabs(&["General", "Appearance"])
    .items(&[SHOW.item(), CORNER.item(), COLOR.item(), SHADOW.item(), SIZE.item()]);
mc189_settings!(SETTINGS);

struct Fps;

impl Mod for Fps {
    fn init() -> Self {
        subscribe(sub::HUD);
        Fps
    }

    // Read settings in the hud. Changes by the user apply immediately.
    fn hud(&mut self, _partial: f32, gw: u32, _gh: u32) {
        if !SHOW.get() {
            return;
        }
        let text = format!("FPS: {}", client().fps);
        let x = if CORNER.get() == "tr" { gw as f32 - hud::text_width(&text) - 2.0 } else { 2.0 };
        hud::text(x, 2.0, COLOR.argb(0xFF), SHADOW.get(), &text);
        let _ = SIZE.get_i32(); // Sliders are f32; use get_i32 when you need an integer
    }
}

mc189_mod!(Fps, abi = 4, id = "fps_tbl", name = "FPS Table", version = "1.0.0",
           description = "settings::Table example", authors = ["me"], groups = ["base", "ui"]);
```

- Item constants can take `.tab(number)` (inner tab, index into the `Table::tabs` list) and `.tip("help text")`. Since the constants are `const`, `SHOW.item()` is also const and goes into the table.
- Values are the raw strings from the settings file (`config`). `get` returns the default value if nothing was changed, so don't repeat defaults in your code.

Reading and writing per item type:

| Type | Create | Read | Write | Saved text |
|---|---|---|---|---|
| `Check` | `Check::new(key, name, default bool)` | `get() -> bool` | `set(bool)` | `"1"`/`"0"` |
| `Choice` | `Choice::new(key, name, &[(value, label)], default value)`, `.dropdown()` makes it a dropdown | `get() -> &str`, `index() -> usize` | `set(&str) -> bool` (false if not in the list) | value string |
| `Slider` | `Slider::new(key, name, min, max, step, default)`, `.unit("%")` | `get() -> f32`, `get_i32()` | `set(f32)` | number string |
| `Color` | `Color::new(key, name, 0xRRGGBB)` | `get() -> u32` (RGB), `argb(alpha u8) -> u32` | `set(0xRRGGBB)` | `"#rrggbb"` |
| `Key` | `Key::new(key, name, LWJGL key code)` | `get() -> i32` | `set(i32)` | number string |

Common: `reset()` writes the default value back, `raw() -> Option<String>` returns the stored value, and `key()` gives the key.

**Category** (hub tabs): `Hud` `Combat` `Screen` `Util`.

**Icon**: `Gauge` `Keyboard` `Shirt` `Flask` `Pin` `Run` `Zoom` `Clock` `Crosshair` `Waves` `Chat` `Film` `Map` `Compass` `Signal` `Bolt` `Eye` `Cube`. Only names the hub knows are valid enum values, so a typo is a compile error.

Checked at compile time (violating these stops the build): at most 64 items and 8 tabs, 1..12 choices, keys of 1..64 characters matching `[a-z0-9_.]`, no duplicate keys, tab index within `tabs`, choice default in the list, slider `min < max`, `step > 0`, and default within range. These are the same limits the game enforces when it reads settings.

To skip category and icon, start with `Table::plain()` (it only appears in the hub's "All" tab).

## Legacy way: JSON literals

You can also write a JSON literal directly in `mc189_settings!` (all old mods use this form, and it still works). If you pass a literal it is taken as JSON; if you pass a constant path it is taken as the table above. Typos are only discovered when the game reads the settings.

 If a value field contains `"#` (a color default), wrap the string in `r##"…"##`. Inside a raw string, do not escape quotes as `\"`. The JSON is passed through as-is.

<!-- snip:settings_cfg -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::{client, config, hud, mc189_mod, mc189_settings, sub, subscribe, Mod};

struct Fps;

/// On if "1" or "true". Falls back to default `d` if the value is missing.
fn on(k: &str, d: bool) -> bool {
    config::get(k).map(|s| s.trim() == "1" || s.trim() == "true").unwrap_or(d)
}

/// "#rrggbb" → 0xFFrrggbb
fn color(k: &str, d: u32) -> u32 {
    config::get(k)
        .and_then(|s| u32::from_str_radix(s.trim().trim_start_matches('#'), 16).ok())
        .map(|c| 0xFF00_0000 | (c & 0xFF_FFFF))
        .unwrap_or(d)
}

impl Mod for Fps {
    fn init() -> Self {
        subscribe(sub::HUD);
        Fps
    }

    // Settings are read in hud. Changes apply immediately (if you read only once in init, they take effect on the next run).
    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if on("show", true) {
            hud::text(2.0, 2.0, color("color", 0xFFFF_FFFF), on("shadow", true), &format!("FPS: {}", client().fps));
        }
    }
}

mc189_settings!(r##"{"category":"hud","icon":"gauge","items":[
{"key":"show","name":"Show FPS","type":"check","default":"1"},
{"key":"color","name":"Text color","type":"color","default":"#ffffff"},
{"key":"shadow","name":"Text shadow","type":"check","default":"1"}
]}"##);

mc189_mod!(Fps, id = "fps_cfg", name = "FPS settings", version = "1.0.0",
           description = "Hub settings table example", authors = ["me"]);
```

JSON fields:

| Field | Meaning |
|---|---|
| `category` | Hub tab: `hud` · `combat` · `screen` · `util` |
| `icon` | `gauge` `keyboard` `shirt` `flask` `pin` `run` `zoom` `clock` `crosshair` `waves` `chat` `film` `map` `compass` `signal` `bolt` `eye` `cube` |
| `tabs` | (optional) List of inner tab names. An item's `tab` is an index into this list |
| Item `key`·`name`·`type`·`default` | `type` is `check`("1"/"0") · `choice` · `slider` · `dropdown` · `color`("#rrggbb") · `key`(LWJGL code) |
| Item `options` | `[["value","label"],…]` for `choice`·`dropdown` |
| Item `min`·`max`·`step`·`unit` | `slider` |
| Item `tab`·`tip` | Inner tab index, tooltip on hover (optional) |

For usage of `choice` and `slider`, see the examples `keystrokes` and `zoom_sprint` (`mc189_settings!` call).

This section (`mc189-settings`) is separate from `mc189-mod`, so mods still run as-is on older game builds that don't know about it.

## Drawing your own settings screen

Each mod row in the "Mods" list has a "Settings" button. Pressing it sends `Event::OpenSettings` to the mod (delivered without a subscription). If you call `ui::open(id)` here, your mod screen opens, and events arrive while it is open.

| Event | When |
|---|---|
| `ScreenDraw { gw, gh, mx, my, partial }` | Every frame. Draw here and call `ui::button` and `ui::slider` |
| `ScreenMouse { button, down, x, y }` | Clicks (wheel is button 8/9) |
| `ScreenKey { code, ch }` | Keys |
| `ScreenClose` | Closed with Esc. Save here |

`ui::button(x, y, w, h, label)` does not report clicks. It only returns **true while the mouse is hovering**, so decide clicks in `ScreenMouse` by checking the values from the previous `ScreenDraw`. `ui::slider` returns the new value while dragging.

<!-- src:mods-examples/settings_demo/src/lib.rs -->
```rust
    fn event(&mut self, ev: Event<'_>) -> bool {
        match ev {
            Event::OpenSettings => ui::open(SCREEN),
            Event::ScreenDraw { gw, gh, .. } => {
                let cx = gw as i32 / 2;
                let y0 = gh as i32 / 4;
                let title = "Settings Demo";
                hud::text(cx as f32 - hud::text_width(title) / 2.0, (y0 - 20) as f32, 0xFFFF_FFFF, true, title);
                self.pos = ui::slider(cx - 100, y0, 200, 20, &format!("Text position: {}%", (self.pos * 100.0) as i32), self.pos).clamp(0.0, 1.0);
                self.hover.color = ui::button(cx - 100, y0 + 24, 200, 20, &format!("Color: {}", COLORS[self.color].0));
                self.hover.show = ui::button(cx - 100, y0 + 48, 200, 20, if self.show { "Show: On" } else { "Show: Off" });
                self.hover.reset = ui::button(cx - 100, y0 + 72, 200, 20, "Reset");
            }
            Event::ScreenMouse { button: 0, down: true, .. } => {
                if self.hover.color {
                    self.color = (self.color + 1) % COLORS.len();
                } else if self.hover.show {
                    self.show = !self.show;
                } else if self.hover.reset {
                    self.pos = 0.1;
                    self.color = 0;
                    self.show = true;
                }
            }
            Event::ScreenClose => self.save(),
            _ => {}
        }
        false
    }
```

This mod uses `abi = 2` (`ui` and `hud::text` are v2). If you just want to draw pretty graphics, use `ui2` inside `ScreenDraw` ([gui.md](gui.md), example `ui_showcase`).

## Common Pitfalls

- **Changed it in the hub but it doesn't apply**: Are you only reading it in `init`? To reflect changes immediately, call `config::get` in `hud` or `tick`. If you're worried about the cost, read it in `tick` (20Hz) and store it in a field.
- **`config::get` returns `None`**: There is no value if the user has never changed it. The table's `default` is only used for display, so keep the same default in your code.
- **Broken JSON means settings don't load**: Common causes are a trailing comma after the last item, or wrapping a string containing `"#` in `r#"…"#` (it must be `r##"…"##`).
- **Want to store larger data**: `config` is for text values up to 1 KiB. For byte blobs, see [storage.md](storage.md).

Reference examples: `fps_cps`, `keystrokes`, `zoom_sprint`, `settings_demo`.
