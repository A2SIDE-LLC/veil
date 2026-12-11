# HUD Text and Pieces

Drawing text, boxes and images on screen. It's done in `hud` of the type (`Mod` trait) you give to `main:` in `veil_mod!`.

## Basics: text and boxes

When you subscribe to `sub::HUD`, `Mod::hud(partial, gw, gh)` is called every frame. `gw` and `gh` are the screen size with GUI scale applied. All coordinates use these units.

- `hud::text(x, y, argb, shadow, "text")` returns the width of the drawn text. Color is `0xAARRGGBB`.
- `hud::text_width("text")` measures just the width. Use for right or center alignment.
- `hud::rect(x0, y0, x1, y1, argb)` draws a filled rectangle. The arguments are **two corners**, not (x, y, width, height).
- For vanilla item images use `hud::item(x, y, &item)` (abi 2); for PNG, load with `hud::image_load` then draw with `hud::image` (abi 2).

An example of measuring text width for centering is in the `keystrokes` example.

<!-- src:mods-examples/keystrokes/src/lib.rs -->
```rust
fn cell(x: f32, y: f32, w: f32, h: f32, on: bool, label: &str, off: u32) {
    hud::rect(x, y, x + w, y + h, if on { ON } else { off });
    let tw = hud::text_width(label);
    hud::text(x + (w - tw) / 2.0, y + (h - 8.0) / 2.0, if on { TXT_ON } else { TXT_OFF }, false, label);
}
```

Text height is 8. The `(h - 8.0) / 2.0` in the code above is the vertical centering.

## Rounded boxes, shadows, blur: `ui2`

To draw without being tied to the vanilla look, use `mc189_mod_sdk::ui2`. It has rounded corners, borders, circles, gradients, shadows, and background blur. Two conditions:

- Version 4 or higher (the `veil_mod!` default), and `groups` must contain `"ui"` for it to link. List `base` in `groups` as well.
- Drawing works **only inside** the HUD and mod screen functions. Called outside, nothing is drawn and 0 is returned.

<!-- snip:hud_ui2 -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::ui2::{self, Radii};

struct Card;

impl Mod for Card {
    fn init() -> Self {
        subscribe(sub::HUD);
        Card
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        // rounded translucent card + text
        ui2::rect(2.0, 2.0, 70.0, 14.0, Radii::all(4.0), 0x9010_1018);
        hud::text(6.0, 5.0, 0xFFFF_FFFF, true, &format!("FPS {}", client().fps));
    }
}

veil_mod! {
    id: "hud_card",
    name: "HUD Card",
    version: "1.0.0",
    description: "FPS on a rounded card",
    authors: ["me"],
    main: Card,
    groups: ["base", "ui"],
}
```

`ui2::rect(x, y, w, h, radius, argb)` uses (x, y, **width, height**) here. This differs from `hud::rect`. For other shapes (`stroke`, `circle`, `line`, `shadow`, `blur`, `nine`) and the transform stack (`save`, `translate`, `clip`), see `ui2` in [reference.md](../reference.md). For a large example using `ui2::Font`, which loads a font file, and motion helpers (`Anim`, `ease`), see `mods-examples/ui_showcase`.

Text uses `hud::text` (vanilla font) by default. `ui2::Font` requires a TTF/OTF file, and GPOS kerning and shaping are not supported.

## HUD pieces: making things movable in the layout editor

In the game's HUD layout editor, the user drags widgets around. If the mod splits what it draws into **pieces**, each piece can be moved separately.

1. In `veil_mod!`, write the piece ids and the names shown in the editor with the field `hud_parts: ["fps" = "FPS", "cps" = "CPS"]` (in the old way `mc189_hud_parts!("fps" = "FPS", "cps" = "CPS");`). The order written is the piece number. ids are `[a-z0-9_]{1,32}`.
2. Before drawing, call the number like `hud::part(0)`, and `hud::part(1)` before the next chunk. Everything drawn from that call until the next one belongs to that piece.

<!-- src:mods-examples/fps_cps/src/lib.rs -->
```rust
        hud::part(0);
        if on("fps", true) {
            hud::text(2.0, 2.0, col, sh, &format!("FPS: {}", c.fps));
        }
        hud::part(1);
        if on("cps", true) {
            hud::text(2.0, 12.0, col, sh, &format!("CPS: {} | {}", c.cps_left, c.cps_right));
        }
// …
mc189_hud_parts!("fps" = "FPS", "cps" = "CPS");
```

Piece markers live in a separate section (`mc189-hud`), so mods still work as-is in older games that don't know about this.

## Checking current state: `client()` and `flags`

`client()` gives you `ClientV1`: `fps`, `cps_left`, `cps_right`, `ping_ms`, `gui_scale`, `server_addr_len`, and the state bitfield `flags`. Bits are read via constants or methods.

| Bit | Constant | Method | Meaning |
|---|---|---|---|
| bit0 (1) | `ClientV1::FLAG_IN_WORLD` | `in_world()` | In a world |
| bit1 (2) | `FLAG_GUI_OPEN` | `gui_open()` | A GUI screen is open |
| bit2 (4) | `FLAG_MULTIPLAYER` | `multiplayer()` | Multiplayer |
| bit3 (8) | `FLAG_HUD_EDIT` | `hud_editing()` | The HUD layout editor is open |
| bit4 (16) | `FLAG_THIRD_PERSON` | `third_person()` | Third-person view |

HUD that is normally hidden (e.g. when outside a world or when a condition isn't met) must still be drawn while `hud_editing()` is true, so it shows up as an element in the layout editor. `third_person()` tells you whether the view is third-person.

## Your position, direction and clock: `player()` and `now_ms()`

The one-line descriptions in [reference.md](../reference.md) are cut short, so the meaning of frequently asked values is written here (checked by running in the game).

| Value | Meaning |
|---|---|
| `player().x / y / z` | Feet position (in blocks, one tick behind) |
| `player().yaw` | Vanilla yaw as is (degrees). **0 = south (+Z), 90 = west (−X), 180 = north (−Z), 270 = east (+X)**. Same as the first number in the parentheses of F3's `Facing`. It can exceed 360 or be negative, so wrap it to 0..360 yourself |
| `player().pitch` | Vanilla pitch (degrees). The vanilla rule is positive = down, negative = up (not confirmed with values read from a mod; unverified) |
| `now_ms()` | **Unix epoch milliseconds (UTC)**. There is no time zone information — for Japan time add +9 hours yourself (the example below lets you pick it in settings) |
| In-game time of day | No client-side function. Use `srvdata::world_time()` in a server field ([server.md](server.md)) |

Because of `no_std` there are no methods like `f32::rem_euclid` ([faq.md](../faq.md)). Wrap angles with `%`.

<!-- snip:hud_clock -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;

const TZ: Slider = Slider::new("tz", "Time zone (UTC+)", -12.0, 14.0, 1.0, 9.0).tip("Japan = 9");
const SETTINGS: Table = Table::new(Category::Hud, Icon::Compass).items(&[TZ.item()]);

/// Vanilla yaw → 8 directions (0 = south, 90 = west, 180 = north, 270 = east)
fn dir8(yaw: f32) -> &'static str {
    const N: [&str; 8] = ["S", "SW", "W", "NW", "N", "NE", "E", "SE"];
    let y = yaw % 360.0;
    let y = if y < 0.0 { y + 360.0 } else { y };
    N[((y + 22.5) / 45.0) as usize % 8]
}

struct Clock {
    line: String,
}

impl Mod for Clock {
    fn init() -> Self {
        subscribe(sub::HUD | sub::TICK);
        Clock { line: String::new() }
    }

    // Build the text in tick (20Hz); hud only draws it
    fn tick(&mut self) {
        let secs = (now_ms() / 1000) as i64 + TZ.get_i32() as i64 * 3600; // now_ms = UTC epoch
        let day = secs.rem_euclid(86_400);
        self.line = format!("{:02}:{:02}  {}", day / 3600, day / 60 % 60, dir8(player().yaw));
    }

    // Bottom right: based on gw·gh (don't hard-code numbers)
    fn hud(&mut self, _partial: f32, gw: u32, gh: u32) {
        let w = hud::text_width(&self.line);
        hud::text(gw as f32 - w - 4.0, gh as f32 - 12.0, 0xFFFF_FFFF, true, &self.line);
    }
}

veil_mod! {
    id: "hud_clock",
    name: "Clock & Direction",
    version: "1.0.0",
    main: Clock,
    settings: SETTINGS,
}
```

## Common pitfalls

- **`hud` isn't called**: check that you did `subscribe(sub::HUD)` in `init`. Same for `tick` and `event` — only subscribed things arrive.
- **`hud` is called (confirmed in the log) but nothing is on screen**: isn't the F3 debug screen open? Each element of the HUD layout has "Hide while F3 is open" **turned on by default**, and mod HUDs hide the same way (even mods that don't declare `hud_parts`). Close F3, or turn off "Hide while F3 is open" in that element's settings in the hub. "Hide while the tab list is open" and "Hide while chat is open" are off by default.
- **Position is off because you don't know the screen size**: to anchor to the right or bottom, use `gw`/`gh` from `hud`. Hardcoding numbers breaks when the GUI scale changes.
- **You want to attach next to the vanilla HUD, but the position differs per version**: for example, when the connected version is 1.9 or later, an offhand slot appears next to the hotbar. Helpers that ask the `ExtendVERSION` mod for positions are in `mc189_mod_sdk::ev`. It needs the `depends: ["extendversion@>=1.0"]` field and version 4. Example `ev_demo`.
- **Allocating `Vec`/`String` fresh every frame**: `hud` is called every frame. There is a time limit (5–6 ms); exceeding it disables the mod. Compute values in `tick` (20Hz) and only draw in `hud`.
- **You want users to change settings**: see [settings.md](settings.md).

Reference examples: `fps_cps`, `keystrokes`, `armor_hud`, `potion_hud`, `minimap`, `ui_showcase`.
