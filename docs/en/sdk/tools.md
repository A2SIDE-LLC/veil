# Dev tool: `mc189 mod`

Create, build, and install mods, and make the game reload every time you save. Does not open a window. Follow [quickstart.md](quickstart.md) the first time.

> **`mod` vs `mods`**: The names are similar. `mc189 mod …` is the **creating** side (new · build · install · hot-reload), while `mc189 mods groups|get|approved` is the **downloading and review** side.

## Command table

| Command | What it does |
|---|---|
| `mc189 mod new <name> [--template hud\|block\|item\|server] [--dir parent-folder] [--sdk SDK-folder] [--author name]` | Creates a new mod crate (default template `hud`) |
| `mc189 mod build [folder] [--debug]` | Build + check (`cargo build --target wasm32-unknown-unknown`, default is `--release`) |
| `mc189 mod install [folder\|file.wasm] [--to mods-folder]` | (builds if it's a folder) + check + installs as `<id>.wasm` into the mods folder |
| `mc189 mod dev [folder] [--to mods-folder]` | Builds and installs on every save, with hot-reload enabled. Ends with Ctrl+C |
| `mc189 mod check <file.wasm>` | Check only: manifest · `mc_abi` · groups · settings table · name sections · size |
| `mc189 mod hot [on\|off]` | Toggles the `.hot` marker file in the mods folder (calling with no argument shows the current state) |
| `mc189 mod abi` | SDK version ↔ Veil version table ([abi.md](abi.md)) |
| `mc189 mod templates` | List of templates |

- With `new`, the name becomes the crate name and the mod id (`[a-z0-9_]{1,32}`, must not start with a digit).
- SDK lookup order: `--sdk` > environment variable `MC189_MOD_SDK` > walking up from the current folder and the executable's folder looking for `mods-sdk/` (or `sdk/`) > the `mods-sdk` of the repository this game was built from. If not found, it writes `mc189-mod-sdk = "0.5.2"` and warns. It is not published on crates.io yet, so in that case pass the folder with `--sdk`.
- `install` writes to `.<id>.wasm.part` and renames, so the game never reads a half-written file.
- The old paths `tools/mods-check.sh` and `tools/mkmod.sh` still work as before (the latter is called as `mkmod.sh fps_cps` with an example name).

Four templates:

| Template | Contents | Version |
|---|---|---|
| `hud` | A one-line HUD text + typed settings table + a toggle key | 4 |
| `block` | A glowing block + a right-click server hook (`decl` table) | 5 |
| `item` | An item + crafting recipe + a right-click server hook (`decl` table) | 5 |
| `server` | A `/hello` server command + connection events | 5 |

The code is available verbatim in [quickstart.md](quickstart.md) (hud), [guides/blocks.md](guides/blocks.md), [guides/items.md](guides/items.md), and [guides/server.md](guides/server.md).

## Hot-reload

You don't need to restart the game every time you modify a mod.

- **Enabling**: either have a `.hot` file in the mods folder (`mc189 mod hot on`, or `mc189 mod dev` creates one) or launch the game with the environment variable `MC189_MOD_HOT=1`.
- **Behavior**: the game re-checks `.hot` every 5 seconds; if enabled, it checks every 1 second whether the mods folder changed. If changed, it reloads in the background (the old mod keeps drawing meanwhile). On reload, all mods start over from `init` after `shutdown`. When disabled, the cost is just a single file check every 5 seconds.
- **Disabling**: `mc189 mod hot off`. The environment variable must be cleared separately.
- Works both on the title screen and in-game.

**Do not change content mods while connected.** If any content mods (v5·v7, blocks · items · mobs) are enabled while you're on a server, or a changed file is a content mod, the game will not reload and will show a one-time notification ("Not reloading while connected — changes apply after you leave"). This is because the registration hashes of the client and server would diverge. Changes take effect once you leave the server. HUD mods without content do reload while connected.

Unverified: at the time of writing this doc, how the notification actually appears in the game window, and long-running `mod dev` alongside a real game, had not been verified (record in the original repository: "Unverified" in `docs/spec/sdkdx.md`). `mod build` on Windows had also not been verified.

## When a Mod Dies: Reading the Panic Notification

When a mod panics or traps, the game turns that mod off and shows the reason in the notification "§c[Mod] … disabled" and in the status of the "Mods" list. A panic looks like this (the game prints it in Korean: "패닉(…)으로" = "due to panic (…)", "안" = "inside"):

```
패닉(src/lib.rs:27:9: 일부러 멈춤)으로 — my_hud::boom (mc_hud 안)
```

| Part | Meaning |
|---|---|
| `src/lib.rs:27:9` | Source file, line, and column where the panic occurred |
| `일부러 멈춤` | Panic message (here, "stopping on purpose") |
| `my_hud::boom` | The innermost **mod function** name (frames inside the standard library or `unwrap` are skipped) |
| `mc_hud 안` | The mod's exported function that the game called (`mc_init`, `mc_tick`, `mc_hud`, …) |

- **Message**: The SDK default only includes fixed text (`panic!("…")`, `unwrap()`). To see messages with interpolated values like `expect("…")` or `panic!("{x}")`, enable the `panic-message` feature in `Cargo.toml` (`mc189-mod-sdk = { …, features = ["panic-message"] }`). The template keeps it enabled. Enabling it makes the mod about 8 KB larger. Even when disabled, the location (file:line:column) is still shown.
- **Function names** come from the wasm `name` section. In `Cargo.toml` under `[profile.release]`, `strip = "debuginfo"` keeps the names, while `strip = "symbols"` or setting the `strip` line to `true` removes them, so "which function" will not appear. Unless you are trying to reduce size, keep it as `"debuginfo"`.
- **Traps that are not panics** (out-of-bounds memory, time limit, etc.) show `오류(…)로` ("due to error (…)") and the function name. Source line numbers only appear for panics.
- For mods running on the server (Umbra), the panic line is attached to the reason when the mod is unloaded.
- Log with `log("…")`; if you launched the game from a terminal, it appears as `[mod:<id>]`.

## Versions

For the relationship between SDK versions and Veil versions, and what the "Please update the game" notice means, see "SDK version and promises" in [abi.md](abi.md).
