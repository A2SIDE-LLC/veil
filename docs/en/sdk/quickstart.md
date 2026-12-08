# First Mod in 5 Minutes

The `mc189 mod` command creates a mod crate, builds, checks, and installs it, and repeats this every time you save. Three lines:

```
mc189 mod new my_hud
cd my_hud
mc189 mod dev
```

Leave the game running. `mc189` is the game executable, and the `mod` command does not open a window.

Prerequisites: Rust (`rustup`) and the wasm target, plus a copy of this repository (the SDK source).

```
rustup target add wasm32-unknown-unknown
```

## 1. Create a New Mod

```
mc189 mod new my_hud                       # HUD scaffold (default)
mc189 mod new my_block --template block    # block
mc189 mod new my_item  --template item     # item
mc189 mod new my_srv   --template server   # server commands/events
```

The name becomes the crate name and the mod id (`[a-z0-9_]{1,32}`, must not start with a digit). Options: `--dir parent folder`, `--sdk SDK folder`, `--author name`. The SDK is looked up in this order: `--sdk` > the `MC189_MOD_SDK` environment variable > `mods-sdk/` found by walking upward from the current folder or the executable folder. If not found, it writes `mc189-mod-sdk = "0.5.0"` and warns; since it is not yet published on crates.io, use `--sdk` to point at the repository's `mods-sdk`.

| Template | What it generates | ABI |
|---|---|---|
| `hud` | FPS card toggled by a key, typed settings table, HUD layout parts | 4 |
| `block` | Glowing block that plays a sound on right-click (texture placeholder `assets/glow.png`) | 5 |
| `item` | Charm item + crafting recipe + right-click hook (texture `assets/charm.png`) | 5 |
| `server` | `/hello` command + join greeting | 5 |

`mc189 mod templates` lists them. The generated files are:

- `Cargo.toml` (cdylib, release profile, empty `[workspace]`)
- `.cargo/config.toml` (`build.target = wasm32-unknown-unknown` — plain `cargo build` produces wasm too)
- `.gitignore`, `src/lib.rs`, and `assets/*.png` for block/item (16×16 placeholder textures, redraw them)

`Cargo.toml`:

```toml
[package]
name = "my_hud"
version = "0.1.0"
edition = "2021"
publish = false

# Standalone crate (so it does not get mixed into another workspace even if created inside one)
[workspace]

[lib]
crate-type = ["cdylib"]

[dependencies]
mc189-mod-sdk = { path = "<repository>/mods-sdk", features = ["panic-message"] }

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
# Function names (name section) are kept — if the mod crashes, the game shows "which function". Use "symbols" to shrink further
strip = "debuginfo"
```

`.cargo/config.toml`:

```toml
# Just `cargo build` produces wasm ("mc189 mod build" calls the same thing)
[build]
target = "wasm32-unknown-unknown"
```

`src/lib.rs` (the HUD template, as generated with the name `my_hud`):

<!-- snip:tpl_hud -->
```rust
//! my hud — HUD mod scaffold (`mc189 mod new --template hud`).
//! Edit it, keep `mc189 mod dev` running, and every save builds, installs, and the game hot-reloads instantly.
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::settings::{Category, Check, Color, Icon, Slider, Table};
use mc189_mod_sdk::{client, hud, keys, mc189_hud_parts, mc189_mod, mc189_settings, sub, subscribe, ui2, Mod};

// ---- Hub settings (a compile-time-checked table — keys are read as constants, so no typos)
const SHOW: Check = Check::new("show", "Show", true);
const COLOR: Color = Color::new("color", "Text color", 0xFFFFFF).tab(1);
const ALPHA: Slider = Slider::new("bg_alpha", "Background opacity", 0.0, 100.0, 5.0, 55.0).unit("%").tab(1);
const SETTINGS: Table = Table::new(Category::Hud, Icon::Gauge).tabs(&["General", "Appearance"]).items(&[SHOW.item(), COLOR.item(), ALPHA.item()]);
mc189_settings!(SETTINGS);
// ---- Parts shown in the HUD layout editor
mc189_hud_parts!("main" = "my hud");

struct M {
    key: keys::KeyId,
    was: bool,
    on: bool,
}

impl Mod for M {
    fn init() -> Self {
        subscribe(sub::HUD | sub::TICK);
        M { key: keys::register("toggle my hud", 0), was: false, on: true }
    }

    fn tick(&mut self) {
        let d = keys::is_down(self.key);
        if d && !self.was {
            self.on = !self.on;
        }
        self.was = d;
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if !self.on || !SHOW.get() {
            return;
        }
        hud::part(0);
        let c = client();
        let a = (ALPHA.get() * 2.55) as u32;
        ui2::rect(2.0, 2.0, 74.0, 14.0, ui2::Radii::all(4.0), a << 24 | 0x10_1018);
        hud::text(6.0, 5.0, COLOR.argb(0xFF), true, &format!("FPS {}", c.fps));
    }
}

mc189_mod!(M, abi = 4, id = "my_hud", name = "my hud", version = "0.1.0", description = "my hud", authors = ["me"], groups = ["base", "ui"]);
```

- `#![no_std]` + `extern crate alloc;`: mods run without the standard library. Things like `format!` are imported via `use alloc::format;` ([faq.md](faq.md)).
- `mc189_settings!(SETTINGS)` is the hub settings screen table. It is checked at compile time, and values are read through the same constants ([guides/settings.md](guides/settings.md)).
- `mc189_hud_parts!` defines the pieces movable in the HUD layout editor ([guides/hud.md](guides/hud.md)).
- Don't put `"` or `\` in mod info strings. They go into JSON as-is.

## 2. Development loop: `mc189 mod dev`

```
cd my_hud
mc189 mod dev
```

On every save it builds (`cargo build --target wasm32-unknown-unknown --release`), checks, and installs to the mods folder as `<id>.wasm`. It also enables the game's **hot reload**. The game reloads the changed mod within 1 second ([tools.md](tools.md)). Press Ctrl+C to stop. To change the mods folder, use `--to <folder>`.

To do it once:

```
mc189 mod build              # build + check
mc189 mod install            # build + check + install to mods folder
```

The mods folder is resolved in this order:

1. The `MC189RS_MODS_DIR` environment variable
2. `mods/` next to the `options.txt` that `MC189RS_OPTIONS` points to
3. Default: Linux `~/.config/mc189rs/mods/`, Windows `%APPDATA%\mc189rs\mods\`

## 3. Viewing in the game

1. Open "Mods" on the title screen or in the pause menu.
2. Check whether the mod is enabled in the list. If loading failed, the reason appears in red text.
3. If hot reload is off, press "Reload" (folder changes are checked every 1 second, with a yellow "Mods changed" indicator). Reloading restarts all mods from `init` after `shutdown`.
4. Keybindings registered by mods can be changed in the "Mods" category of the controls settings.

Logs are written with `log("…")`; if the game was launched from a terminal, they appear on stderr with the `[mod:my_hud]` prefix. If a mod crashes, the reason is shown in a notification (see "Reading panic notifications" in [faq.md](faq.md)).

## Doing it manually without the commands

What `mc189 mod` does is an ordinary cargo build. If you created the crate yourself:

```
cargo build --target wasm32-unknown-unknown --release
bash <repo>/tools/mods-check.sh target/wasm32-unknown-unknown/release/my_hud.wasm
bash <repo>/tools/mkmod.sh ~/my_hud      # build + check + copy to mods folder
```

`tools/mods-check.sh` and `tools/mkmod.sh` remain at their old paths. You can also pass an example name (`bash tools/mkmod.sh fps_cps`).

## Next

- Once you know what you want to do, find it in [guides/](guides/).
- Full command list and hot reload: [tools.md](tools.md).
- Available function list: [reference.md](reference.md). If you get stuck, see [faq.md](faq.md).
