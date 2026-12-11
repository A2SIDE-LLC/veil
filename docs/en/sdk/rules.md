# What is allowed and forbidden, and why

This is the authoritative document on **what can and cannot be built** as a Veil mod. It used to be chapter 7 of the old integrated document `docs/en/spec/mods-overview.md`, and the content was moved over unchanged (the version names v2 and v3 refer to the features that arrived then).

Changing this document weighs more than changing the SDK. The features forbidden here have **no functions at all** in the SDK or the game — if you use one, the game won't load the mod and `tools/mods-check.sh` fails too. Features that touch hit detection or input (the `caps` and `gameplay` groups) are enabled only with human review and server permission. Server-side functions (the `server` group — including `srvdata` command execution, op and explosions, `srvevent`, and mod packets `net`) also need human review to be approved for public servers ([abi.md](abi.md), "Permission groups").

**Developer keys** ([devkey.md](devkey.md), 2026-11-26): mods signed with a developer key issued by 月蝕 are enabled like approved mods. A regular developer key still leaves gameplay to review and server permission; only a dev-team key enables gameplay on ordinary servers without a policy. With either key, the policy the server sends wins, and the public-server block list and the revocation list still apply. The forbidden features in this document are not unlocked by a developer key either.

The principle of this project is: **do not create features that give a gameplay advantage.** What is prohibited is not "functions you must not call" but **functions that simply do not exist**. A wasm module that imports a missing function is refused by the game on load, and `tools/mods-check.sh` also reports it as a failure.

## 1. Three Things That Will Never Exist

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

## 2. Other Things That Don't Exist

- **Changing physics/verdict values such as reach, hitbox, or speed**: changing the verdict breaks PvP. This project's physics must be bit-for-bit identical to the vanilla game.
- **Widening FOV**: `set_zoom` only accepts values of 1.0 or below (zoom).
- **Entities outside the drawing range**: `entities` only returns entities within the range our client would normally draw. It does not know about more entities than would originally appear on screen.

## 3. Things the API Alone Cannot Prevent (A Request to Mod Authors)

The read APIs **read occluded data too.** Drawing is occluded by depth testing, but the API cannot stop someone from displaying read values as HUD text.

- `block` and `blocks` return blocks in loaded chunks even behind walls. Finding ore coordinates and showing them on the HUD is equivalent to x-ray.
- `entities` returns players behind walls if they are within the drawing range. A HUD that reports "a player 10 blocks behind you" is equivalent to a radar (ESP).

Do not make mods like this. This is also why the example `minimap` does not draw other players. Whether to restrict this further at the API level (e.g., returning only visible blocks) has not been decided: (pending decision)

## 4. Allowed Examples

- FPS·CPS·coordinates·keystrokes, armor·potion HUD, minimap (terrain and my position)
- Health display above heads (`world_text` that passes depth checks)
- Chat filter·chat timestamps, auto greeting (`chat_send` within 1 per second)
- Zoom·toggle sprint·freelook, selecting slots with a single key
- Minigame HUDs that read the scoreboard·tab (Bedwars team status, etc.)
- Sending and receiving with the server over plugin channels the server has opened

## 5. v3: Modify Only What Is Visible

The v3 model·animation API is **draw-only**.

- `pose_set`·`attach`·`skin_override`·`entity_model`·`camera_set`·`sound_loop` do not affect hitboxes, collision, or physics.
- Position·look (C03~C06) sent to the server remain unchanged. The v3 host import does not create packet sends. Byte-for-byte comparison of C03·C05 against the vanilla client is a development-PC test item.
- The v3 host does not send packets. Showing emotes·cosmetics to others is the job of the server channel (§6.11 of the old document `docs/en/spec/mods-overview.md`, [guides/models.md](guides/models.md)).

Why:

- **Hit detection must stay unchanged for fairness.** If an arm-lowering pose or a large wing model changes the hitbox, where you get hit and where you appear to be diverge. That would make cosmetics an advantage (or a disadvantage).
- **It does not trip anticheat.** The server only sees C03~C06. If those bytes match vanilla, the server cannot tell that a cosmetic mod is in use, and there is no ban reason.
- **Aiming does not change even when the camera moves.** Only the render camera changes, so camera shake or follow perspectives cannot be used to correct your aim.

## 6. v3: The Server Judges Content

Items·windows·vehicles are **defined and judged by the server.** Client mods only draw, predict, and forward real keys.

- Client→server messages are only **key states·emote requests·greetings·cosmetic choices**. There are no messages like "give me an item" or "open this window".
- Window slot clicks remain vanilla C0E. Basic vehicle movement remains vanilla C0C.
- Predicted positions are for drawing only and are never fed into positions sent to the server.

Why:

- **The trusted side must judge.** If the client decides "an item appeared" or "I moved here", anyone who modifies the mod can make anything happen. If the server decides, tampering with the client is useless.
- **No bans on regular servers.** A content channel is only used if the server REGISTERs it. On regular servers (Zatex etc.), no extra packets go out. It simply does not work.
- **Vanilla packet shapes are preserved.** Since no new click·movement packets are created, there is no chance of strange packets going out to servers other than ours.

## 7. Copyright: Imitate the Category, Create the Assets Yourself

With v3 you may want to create "things that exist in other games·mods". There is one rule.

- **Imitating the category (idea) is fine.** Things like wings, hats, wave emotes, vehicles, machine windows, creative tab pages.
- **Models·textures·sounds·text must be made yourself.** Do not copy PNGs, model files, or named designs from other mods·games·clients (OptiFine·Lunar·Badlion·Forge mods, etc.) into your asset bundle. The same goes for converted or recolored versions.
- Do not put vanilla Minecraft assets into the bundle either. If you need vanilla art, **borrow what the game already has by name or id**, like item icons (`icon_kind` 0, vanilla sound names for `sound_play`).
- Do not use someone else's skin PNG with `skin_override`. It is an API that only changes your own skin, and you use your own artwork with it.
- The models and artwork of the examples (`mods-examples/`) are all made from scratch too.

## 8. v3 Allowed Examples

- Cosmetics like capes, wings, hats, backpacks, and halos (rendering only)
- Emotes like waving and dancing, smooth walking animations
- Your HD skin (your own player only)
- Rendering vehicles, machine windows, items, and tabs for your own server
- Vehicle engine sounds, follow cameras

