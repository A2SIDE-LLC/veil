# mods v6 lane C — Free-form UI drawing `mc_ui2`

Branch `claude/v6c` (from integ 39842eb). Client-only, draw-only. It reads no additional information that grants advantage — it merely **draws nicely** what is already obtainable via existing read APIs (mc_hud, screen events).

## 1. At a glance

- New import module `mc_ui2` (V4Module, allowed bundle `ui`). Linked when a mod with `mc_abi` ≥ 4 imports it.
- Drawing is only accepted **inside** `mc_hud` (HUD) and mod screen drawing (event 10). Called elsewhere, it does nothing and returns 0.
- Coordinates are in **GUI pixels, f32** (the same space behind hud_rect's ScaledResolution). Subpixels are kept as-is. Since the shader smooths edges at actual window pixels, it stays crisp regardless of GUI scale or window size.
- Colors are `0xAARRGGBB` (non-premultiplied alpha). Return `i32`: 1 = drew/ok, 0 = discarded (outside scissor, over limit, or outside draw scope).
- **If no mod uses mc_ui2**, the HUD draw command order and bindings stay exactly as before (§6 pixel-identical check).
- Code: `src/ui2/` (paint, font, gpu, shot), `src/mods/ui2.rs` (imports), SDK `mods-sdk/src/ui2.rs`, example `mods-examples/ui_showcase`.

## 2. API table (`mc_ui2`)

wasm types: F=f32, I=i32/u32, D=f64. Same as the table in `tools/mods-check.sh`.

| Function | Args → return | What it does |
|---|---|---|
| `frame_time` | () → D | Monotonic time (seconds). Anywhere |
| `frame_dt` | () → F | Interval (seconds, 0..0.25) since the previous draw of the same kind (HUD/screen) |
| `save` / `restore` | () → I | Save/restore transform, alpha, clip depth, gradient, glyph state (depth 32) |
| `translate` `scale` | (x, y) | Multiplies into the current transform |
| `rotate` | (rad) | Clockwise (screen y is down) |
| `alpha` | (a) | Alpha multiply (0..1) |
| `clip_push` / `clip_pop` | (x,y,w,h) → I / () → I | Push intersecting clip box (AABB of current transform) (depth 32). Under rotation, clips by the AABB |
| `grad_linear` | (x0,y0,x1,y1, argb0, argb1) | Linear gradient from the next shape onward (local coordinates) |
| `grad_radial` | (cx,cy,r, argb0, argb1) | Radial gradient |
| `grad_none` | () | Turn off gradient |
| `image_filter` | (nearest) | 1 = nearest, 0 = linear (default) |
| `text_style` | (line_mul, tracking) | Line spacing multiplier (0.5..4), letter spacing (GUI px, -4..32) |
| `rect` | (x,y,w,h, r_tl,r_tr,r_br,r_bl, argb) → I | SDF rounded rect with per-corner radii |
| `stroke` | (x,y,w,h, r×4, width, argb) → I | Border (width drawn inward from the box) |
| `circle` | (cx,cy,r, width, argb) → I | width 0 = filled circle, >0 = ring |
| `arc` | (cx,cy,r, width, a0, sweep, argb) → I | Arc (rounded caps, radians, a0 0=right, clockwise) |
| `line` | (x0,y0,x1,y1, width, cap, argb) → I | cap 0=flat 1=round |
| `shadow` | (x,y,w,h, radius, blur, argb) → I | Rounded box shadow (Gaussian, σ = blur/2) |
| `blur` | (x,y,w,h, r×4, strength, tint) → I | Blur the background behind (0..1) + tint overlay. On surfaces that can't blur, tint only |
| `image` | (h, x,y,w,h, u0,v0,u1,v1, argb) → I | Draw an image from image_load/res_image by uv, tinted by argb |
| `image_nine` | (h, x,y,w,h, l,t,r,b, k, argb) → I | 9-slice (insets in image pixels, k = GUI scale) |
| `font_load` | (ptr, len, index) → I | Load TTF/OTF/TTC. Returns a per-mod index (0..) or -1 |
| `font_fallback` | (f, fb) → I | Look up glyphs missing from f in fb (chain up to 4) |
| `font_metrics` | (f, size, out) → I | out 16B: ascent, descent, line_gap, line_height (f32, GUI px) |
| `text` | (f, x, y, size, weight, argb, ptr, len) → F | Single line (y = top of line). Returns width |
| `text_box` | (f, x,y,w,h, size, weight, argb, align, ptr, len) → F | Wrapping, alignment, clipping inside a box. Returns used height |
| `text_measure` | (f, size, weight, max_w, ptr, len, out) → I | out 12B: width, height (f32), line count (u32). If max_w ≤ 0, no wrapping. Also works outside draw scope |
| `hit` | (x,y,w,h) → I | Whether the last mouse position is inside the box (in current transform and clip) |

- align bits: horizontal 0=left 1=center 2=right · vertical 0=top 4=center 8=bottom · 16=`…` on overflow.
- weight: 100..900 (400 default). If the font has a variable `wght` axis, that value is used; otherwise at 600 or above, faux bold (dilation) is applied.
- size: em size 1..256 GUI px.

### 2.1 Limits

| Item | Value |
|---|---|
| Shapes per frame (including glyphs) | 16384 per mod (excess is dropped, returns 0) |
| Fonts | 8 per mod, 16 MiB each, 32 MiB total |
| Single text draw | 8192 bytes (UTF-8) |
| Images (image_load·res_image) | **64** for mods using mc_ui2 (previously 16) |
| Transform/clip depth | 32 / 32 |

### 2.2 Screen Events·Wheel

- The screen draw event (10) data grew to 32B: after the old 20B, `dt f32 @20`, `time f64 @24`. The first 20B is unchanged, so old mods are unaffected.
- Mouse wheel in a mod screen = `EV_SCREEN_MOUSE` buttons 8 (up)·9 (down), down=1, at the last mouse position.

## 3. SDK (`mc189_mod_sdk::ui2`)

`rect(x,y,w,h, Radii::all(4.0), argb)`, `stroke`, `circle`, `ring`, `arc`, `line`, `shadow`, `blur`, `image`, `nine`, `saved(|| ..)`, `clip(x,y,w,h, || ..)`, `translate/scale/rotate/alpha`, `linear_gradient/radial_gradient/no_gradient`, `Font::load(bytes)`·`fallback`·`metrics`·`draw`·`draw_box`·`measure`·`width`, `align::*`, `weight::*`, `mix`·`fade`, `time()`·`dt()`.

The `ease` module: linear, in/out/in_out quad·cubic, out_quart, in_out_sine, out_back, out_elastic, smoothstep, `approach(cur, target, rate, dt)` (frame-rate-independent exponential approach). `Anim::new(secs)` + `step(on, dt)` + `eased(f)` for toggle animations.

## 4. Implementation

### 4.1 Drawing (src/ui2/gpu.rs)

- A single large pipeline for instanced SDF rectangles (Inst 176B). Kinds: rounded rect·border·circle/arc·line·shadow·glyph·image·blur.
- Edge AA uses `fwidth` for the actual pixel width. Clipping is done in the fragment shader with GUI coordinates (does not break batching).
- Shadow = Evan Wallace's rounded-box Gaussian approximation (computation skipped outside ±3σ). SDF formulas by Inigo Quilez (sdRoundBox, sdArc). Sources are in THIRD_PARTY.md.
- Adds `Blend::Ui2` to the Hud batch line to preserve ordering relative to `hud_*`. After a ui2 bundle, Hud bindings are set again. Without ui2, that code does not run.
- Bind groups are not recreated while (mod image array, blur texture) stay the same.

### 4.2 Fonts (src/ui2/font.rs)

- **ab_glyph 0.2.32 (Apache-2.0) + ttf-parser 0.25 (MIT/Apache-2.0)** — pure Rust, both were already in Cargo.lock (via sctk-adwaita). No new C dependencies.
- Glyphs are rasterized at **actual window pixel size** and shelf-packed into an R8 2048² atlas. With unrounded transforms they are snapped to pixels for sharpness; with rotation, linear sampling.
- When the atlas fills up, it is cleared and that frame is re-rendered (counted in `atlas_resets`).
- Line breaking: at spaces, and between CJK ideographs·kana. Korean breaks at word boundaries, or per character if a word is longer than a line.
- Kerning: `kern` table only. **No GPOS·shaping (Arabic·Indic ligatures)** — Korean, CJK ideographs, and Latin are fine.
- Bundled font: a subset of Noto Sans CJK KR (only the glyphs used, pyftsubset, about 40KB ×2). **SIL OFL 1.1**, © Adobe, no reserved font name. Included at `mods-examples/ui_showcase/assets/OFL.txt`.

### 4.3 Background blur

- Copy that frame's screen texture (when the surface has COPY_SRC, otherwise an offscreen target) → half-resolution dual kawase down 5 passes → when drawing, 8-tap upsample at `strength*4` lod.
- If there are no blur shapes, skip the copy and down passes.
- If the surface has no COPY_SRC, draw only the tint quad (unverified — this path hasn't been seen on real hardware).

## 5. Cost (build server GTX 750, 1600×900, `mc189 ui2test --bench 6`)

`ui2test` runs a real wasm mod headlessly over a background (panorama, color bands, text) and measures prof sections (Sec::Mods, RHud) and GPU timestamps.

| Scenario | Mod call | Hud CPU | GPU | Shape count |
|---|---|---|---|---|
| No screen | 0 | 0.0641 ms | 0.2422 ms | |
| Empty mod screen | 0.0032 ms | 0.0654 ms | 0.2450 ms | |
| Example screen | 0.2322 ms | 0.2807 ms | 2.5138 ms | 210 |
| Example HUD | 0.0188 ms | 0.1850 ms | 0.5197 ms | 16 |

- Values are after optimization (out-of-shadow ±3σ computation skipped + bind group cache). Frame counts: no screen 6443, empty mod screen 6372, example screen 1614, example HUD 4458 (1600×900, 6 s each).
- Pre-optimization values with the same commands: no screen 0.063/0.240, empty mod screen 0.0033/0.064/0.244, example screen 0.259/0.376/2.72, example HUD 0.024/0.233/0.529. Screen GPU dropped from 2.72 to 2.51 ms, Hud CPU from 0.376 to 0.281 ms. The rest is within measurement noise.
- "Empty mod screen" = a hand-written screen mod that draws nothing (doesn't use `mc_ui2`).
- The example screen's weight is mostly the full-screen blur panel + large shadow. Measured without them: blur off 2.14 ms, shadow off 1.82 ms, both off 1.24 ms (pre-optimization values — no re-measurement after optimization).

## 6. Pixel-identical verification

Ran both binaries under the same conditions and compared **pixel by pixel**.

- A = untouched integ 39842eb build (`v6c-lane/mc189-base`), B = this branch's build.
- 5 `hudtest` variants: default, `--extended`, `--scale 2`, `--unicode`, `--extended --scale 3 --unicode`.
- 3 sizes (1600×900, 1280×720, 854×480) × 5 variants = 15 pairs. In all of them the bbox of `PIL.ImageChops.difference` was `None` — **fully pixel-identical**.
- The PNG file bytes are not identical. The `Mem:` line on the right side of the HUD prints a different RSS on each run, and even comparing the same binary to itself yields different bytes. Verified via pixel comparison.
- Command: run `mc189 hudtest <variant>` in each folder → `.scratch/screens/hud-*.png` → `python3 pixdiff.py A B`.
- Once (right after the first build), 3 screen shots came out without UI. Rerunning 20+ times afterward with the same binary was fine every time, and the cause is **unidentified**. The pixel-identical verification above used screenshots from runs that came out normal.

## 7. Example `ui_showcase`

- Right Shift (54) or "Mod Settings" → settings panel: blurred background, shadow, left category list, clipped scrollable list (wheel), per-card animated toggle (corner radius 3), nine-slice badge, Korean TTF (regular, bold).
- HUD: small card in the top right (FPS, ping, arc gauges).
- Pill-shaped buttons, no emoji, corner radius 3–6.

## 8. Unverified

- Drawing and blurring in the real play window (surface) path — headless ui2test only uses offscreen targets. It goes through the same Hud::encode, but never seen on screen.
- Blur fallback path for surfaces without COPY_SRC.
- Integration with lane A (permission bundle): only decided on the bundle name `ui` for `mc_ui2`. Didn't touch the permission decision code here.
- No `res_font` (reading fonts from resource bundles) — currently embedded in the wasm via `include_bytes!`.
- GPOS kerning and shaping.
- Ordering when gui entities (inventory player model) split drawing and ui2 coexist — handled in code but not verified on screen.
- tools/perf-pix.sh during play — **unverified** (needs a world and a real-hardware window; this round only ran headless hudtest and ui2test).
