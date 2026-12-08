# Key Input

There are two things: having your mod **register its own key** so the user can change it in the controls settings, and receiving **key-pressed events**.

## Registering My Key

`keys::register(name, default key code)` adds a line under the "Mods" category in the controls settings. When the user changes the key, that value is saved and reused on the next run. You must call it **inside `init`**. Calling it outside turns the mod off.

Default key codes are LWJGL numbers (H = 35, R = 19, C = 46 …). Common ones like W·A·S·D·Space·left/right mouse are in `keys::code`. Mouse buttons are `-100 + n` (left -100, right -99).

To check whether a key is held down, use `keys::is_down(id)`. The **"moment of press"** is detected by comparing against the previous value. Nearly every mod uses this pattern.

<!-- snip:keys_toggle -->
```rust
#![no_std]
extern crate alloc;

use mc189_mod_sdk::{hud, keys, mc189_mod, sub, subscribe, Mod};

struct Toggle {
    key: keys::KeyId,
    was_down: bool,
    on: bool,
}

impl Mod for Toggle {
    fn init() -> Self {
        subscribe(sub::TICK | sub::HUD);
        Toggle { key: keys::register("Toggle display", 35), was_down: false, on: true }
    }

    fn tick(&mut self) {
        let down = keys::is_down(self.key); // respects the key the user changed it to
        if down && !self.was_down {
            self.on = !self.on; // once, at the moment of press
        }
        self.was_down = down;
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if self.on {
            hud::text(2.0, 2.0, 0xFFFF_FFFF, true, "ON");
        }
    }
}

mc189_mod!(Toggle, id = "key_toggle", name = "Key Toggle", version = "1.0.0",
           description = "Turns text on and off with a key", authors = ["me"]);
```

## Receiving Key Events

Subscribing to `sub::KEY` delivers `Event::Key { code, down }` via `event`. It also fires when a key is released (`down == false`). This suits mods that need to hold state while a key is pressed (like a key indicator). Since variants keep being added to `Event`, always include `_ => {}` in your `match`. If `event` returns `true`, the event is canceled (key events cannot be canceled, so nothing happens).

<!-- src:mods-examples/keystrokes/src/lib.rs -->
```rust
    fn event(&mut self, ev: Event<'_>) -> bool {
        if let Event::Key { code: c, down } = ev {
            match c {
                code::W => self.w = down,
                code::A => self.a = down,
                code::S => self.s = down,
                code::D => self.d = down,
                code::SPACE => self.space = down,
                code::MOUSE_LEFT => self.lmb = down,
                code::MOUSE_RIGHT => self.rmb = down,
                _ => {}
            }
        }
        false
    }
```

## Single-Key Actions (v2)

`mc189_mod_sdk::ctl` provides tools that bind one action to one key. The design is that **they do not simulate a human pressing keys**.

- `ctl::set_zoom(0.25)`: FOV multiplier. Only accepts 0.1~1.0 (zoom in only; it cannot widen the view). It persists every frame, so set it to 1.0 to turn it off.
- `ctl::freelook(true)`: Rotates the camera independently. The view direction sent to the server stays unchanged.
- `ctl::set_hold(Hold::Sprint, on)`: Toggle sprint/sneak. Same state as holding the key down.
- `ctl::action(Action::Hotbar(n))` etc.: Succeeds **only while a real key press event is being processed, and only once per press**. Returns `false` if called from a tick or HUD, or called twice for one press.

<!-- src:mods-examples/zoom_sprint/src/lib.rs -->
```rust
    fn sync(&mut self) {
        let z = keys::is_down(self.zoom_key);
        if z != self.zooming {
            self.zooming = z;
            ctl::set_zoom(if z { self.zoom_mul } else { 1.0 });
        }
        let s = keys::is_down(self.sprint_key);
        if s && !self.sprint_was_down {
            self.sprint_on = !self.sprint_on;
            ctl::set_hold(Hold::Sprint, self.sprint_on);
        }
        self.sprint_was_down = s;
        let l = keys::is_down(self.look_key);
        if l != self.looking {
            self.looking = l;
            ctl::freelook(l);
        }
    }
```

Since `set_hold`, `action`, and `freelook` touch input, using them on a public server requires human review ([faq.md](../faq.md)). When shutting down your mod, it is good manners to restore state in `shutdown` with `set_zoom(1.0)`, `set_hold(.., false)`, and `freelook(false)` (the example above does this). The `combat_keys` example uses `action` to select the sword, fishing rod, and ender pearl slots.

## Common pitfalls

- **Calling `keys::register` outside `init` turns the mod off**: call it once, when creating your struct.
- **The pressed moment gets caught multiple times**: you need to keep the previous value, like `was_down`. `is_down` is a state, not an event.
- **Want to ignore input while a GUI is open**: filter with `client().gui_open()` (`ClientV1::FLAG_GUI_OPEN`). I could not verify whether events arrive while a GUI is open (unconfirmed).
- **Mouse buttons don't arrive**: on some hosts mouse button events don't arrive, so `keystrokes` supplements them with `client().cps_left` / `cps_right`.

Reference examples: `keystrokes`, `zoom_sprint`, `combat_keys`, `emote_wave`.
