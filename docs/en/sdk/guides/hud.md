# HUD Text and Pieces

Drawing text, boxes, and images on screen. Done in `hud` of the client mod (`mc189_mod!`).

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

- `abi = 4` is required, and `"ui"` must be in `groups` for linking. Also include `base` in `groups`.
- Drawing works **only inside** the HUD and mod screen functions. Called outside, nothing is drawn and 0 is returned.

<!-- snip:hud_ui2 -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::ui2::{self, Radii};
use mc189_mod_sdk::{client, hud, mc189_mod, sub, subscribe, Mod};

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

mc189_mod!(Card, abi = 4, id = "hud_card", name = "HUD Card", version = "1.0.0",
           description = "FPS on a rounded card", authors = ["me"], groups = ["base", "ui"]);
```

`ui2::rect(x, y, w, h, radius, argb)` uses (x, y, **width, height**) here. This differs from `hud::rect`. For other shapes (`stroke`, `circle`, `line`, `shadow`, `blur`, `nine`) and the transform stack (`save`, `translate`, `clip`), see `ui2` in [reference.md](../reference.md). For a large example using `ui2::Font`, which loads a font file, and motion helpers (`Anim`, `ease`), see `mods-examples/ui_showcase`.

Text uses `hud::text` (vanilla font) by default. `ui2::Font` requires a TTF/OTF file, and GPOS kerning and shaping are not supported.

## HUD pieces: making things movable in the layout editor

In the game's HUD layout editor, the user drags widgets around. If the mod splits what it draws into **pieces**, each piece can be moved separately.

1. Declare piece ids and the names shown in the editor with `mc189_hud_parts!("fps" = "FPS", "cps" = "CPS");`. The declaration order is the piece number. The id must match `[a-z0-9_]{1,32}`.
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

## Common pitfalls

- **`hud` isn't called**: check that you did `subscribe(sub::HUD)` in `init`. Same for `tick` and `event` — only subscribed things arrive.
- **Position is off because you don't know the screen size**: to anchor to the right or bottom, use `gw`/`gh` from `hud`. Hardcoding numbers breaks when the GUI scale changes.
- **You want to sit next to the vanilla HUD, but the layout differs per version**: for example, on 1.9+ an offhand slot appears next to the hotbar. `mc189_mod_sdk::ev` has helpers that ask the `ExtendVERSION` mod for positions. It requires `depends = ["extendversion@>=1.0"]` and abi 4. See the `ev_demo` example.
- **Allocating `Vec`/`String` fresh every frame**: `hud` is called every frame. There is a time limit (5–6 ms); exceeding it disables the mod. Compute values in `tick` (20Hz) and only draw in `hud`.
- **You want users to change settings**: see [settings.md](settings.md).

Reference examples: `fps_cps`, `keystrokes`, `armor_hud`, `potion_hud`, `minimap`, `ui_showcase`.
