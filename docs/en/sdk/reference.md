# API Summary (by module)

A list of the public functions in `mods-sdk/src`, grouped by module. **This is not hand-written; `mods-sdk/sdkdoc.rs` extracts it from the source** (reference commit 29d088a8, SDK 0.5.0). This file is that output copied verbatim; when the SDK changes, the list must be regenerated. If it differs from the source, the source is correct.

How to read:

- `## module [import module] — description`. If brackets are present, that is the host's wasm import module name; if absent, it is `mc` (default) or a pure helper.
- `Type.method(…)` is a method, `Type::new(…)` is an associated function. Modules grouped with braces like `fn {a b c}` are less-used modules shown by name only (see the source for signatures).
- The `(v2)`·`(v3)`·`(v4)`·`(v5)`·`(v6)`·`(v7)` at the start of a description indicate the version that feature was introduced in. For which abi to use, see [abi.md](abi.md).
- **Side**: `srv*`, `container`, `store` and `body` only inside server (Umbra) hooks; `block`, `item`, `ent`, `ui2`, `fx`, `render`, `anim`, `cam`, `model`, `pose`, `sound` and `draw3` only on the client. `reg`, `net`, `res` and `p4` on both.

**Deliberately excluded from the list** (the `SKIP`·`FORBID` lists in `sdkdoc.rs`): `sys` (host import declarations)·`rt`·`json` (internal helpers), `compat` (SDK↔ABI table, [abi.md](abi.md))·`settings` (typed settings table, [guides/settings.md](guides/settings.md))·`decl` (content table, [guides/blocks.md](guides/blocks.md)), plus those that alter judgments or substitute input. `caps` (capability features: movement multipliers, hitboxes, etc.) and `input` (key·click injection), as well as `ctl::set_hold`·`ctl::action`, cannot be used in public mods and require human review ([faq.md](faq.md)). See the source files `mods-sdk/src/caps.rs`·`input.rs`·`ctl.rs`.

---

## anim [mc] — (v4) Skeletal animation
const LAYERS: i32 = 4 — number of blending layers (per actor)
mod body — `Actor::body` flags
body::HIDE_VANILLA — do not draw the vanilla body (including overlay layers, armor, and held items)
body::FIRST_PERSON — if it is my player, draw it in first person too (hide the head bone with `super::Actor::fp_hide`)
struct Model(pub i32) — animation model handle
struct Clip(pub i32) — clip number (within a model)
Model::load(bytes: &[u8], tex: i32) -> Option<Model> — loads .glb (head `glTF`) or .bbmodel JSON bytes…
Model::res(name: &str, tex: i32) -> Option<Model> — loads `.glb`·`.bbmodel` from the resource bundle (mc189-res)…
Model.add_clips(bytes: &[u8]) -> Option<u32> — adds clips from another file (Bedrock .animation.json · .bbmodel…
Model.clip(name: &str) -> Option<Clip>
Model.clip_len(c: Clip) -> Option<f32> — clip length (seconds)
Model.bone(name: &str) -> Option<i32>
Model.free() — frees (this model's actors disappear too)
struct Actor(pub i32) — actor = one model + 4 blending layers + a placement
Actor::new(m: Model) -> Option<Actor>
Actor.play(c: Clip, fade: f32, restart: bool) -> Option<i32> — crossfade playback (`fade` seconds, 0 = immediate)
Actor.layer(slot: i32, c: Option<Clip>, time: f32, weight: f32, speed: f32) -> bool — direct layer use: time (seconds)·weight 0..=1·speed (0 = time frozen)
Actor.time(slot: i32) -> Option<f32> — current time of the layer (seconds)
Actor.bone_offset(bone: i32, rot: [f32; 3], pos: [f32; 3]) -> bool — bone offset: adds rotation (radians, Z·Y·X)·position (pixels) on top of the clip
Actor.attach(entity: i32, bone: i32, at: crate::model::Place) -> bool — attaches to a player's vanilla bone (`pose::bone::*`, 0..=11)
Actor.body(entity: i32, flags: i32) -> bool — places at the entity's body position (feet·body orientation)
Actor.fp_hide(bone: i32, on: bool) -> bool — hides this bone and everything below it in first person (head, etc.)
Actor.detach()
Actor.free()

## block [mc_block] — (v5 stage 2) block shapes
model(name: &str, meta: Option<u8>, model: &str, tex: &str) -> bool

## board — (v2) sidebar scoreboard · tab list (reads the JSON provided by the host …
struct Scoreboard { title: String, lines: Vec<(String, i32)> }
struct TabPlayer { name: String, display: String, ping: i32, gamemode: i32 }
struct Tab { header: String, footer: String, players: Vec<TabPlayer> }
fn {scoreboard tab strip_codes}

## body [mc_srv_body] — (v7) body — server-only import module `mc_srv_body`
mod phys — `set_physics` flags
phys::FREEZE — disables gravity, movement, water push, falling, and wall-suffocation damage
phys::NO_PUSH — cannot be pushed by others, and does not push others
phys::EVERY_TICK — tracking packets every tick
phys::KEEP_CHUNK — keeps the chunk this mob stands on and one chunk around it loaded even when no player is watching (for running train consists)
mod seat — `seat` flags
seat::YAW_FOLLOW — rider's view rotates with the vehicle
seat::KEEP_SNEAK — sneaking does not make the vehicle drop the rider
mod mask — `overlap` mask
mask::{PLAYER MOB OTHER ALL}
struct Input { strafe: f32, forward: f32, jump: bool, sneak: bool, age: u32 } — rider input (C0C)
set_pos(eid: i32, x: f64, y: f64, z: f64, yaw: f32, pitch: f32) -> bool — moves directly to that position without physics (prev is also set to the new position)
set_physics(eid: i32, flags: i32) -> bool
mount(rider: i32, vehicle: i32) -> i32 — 0 success / -1 invalid / -2 ridden by someone else
dismount(rider: i32) -> bool
rider(vehicle: i32) -> Option<i32>
vehicle(eid: i32) -> Option<i32> — eid of the vehicle this entity (player, mob, vanilla entity) is riding. None if not riding (EK-01; absent on hosts up to 0.46.17)
set_seat(vehicle: i32, x: f32, y: f32, z: f32, flags: i32) -> bool — seat position (relative to the vehicle, same meaning as RTM playerPos)
input(vehicle: i32) -> Option<Input>
overlap(min: [f64; 3], max: [f64; 3], mask: i32, cap: usize) -> Vec<i32> — entities overlapping the box (up to `cap`)
push(eid: i32, dx: f64, dy: f64, dz: f64) -> bool
blocked(min: [f64; 3], max: [f64; 3]) -> bool
budget_left_us() -> i32 — remaining µs in the current budget window (including savings)
sound(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — plays a `.ogg` from your bundle at that position (vanilla playSoundEffect…
struct Jobs<T> { queue: Vec<T>, margin_us: i32 } — helper for spreading long tasks across multiple ticks
Jobs.push(t: T)
Jobs.run(mut step: impl FnMut(&mut T) -> bool) -> u32 — calls `step` on the front task within the budget

## cam — (v3) drawing camera · looping sounds
mod mode
mode::VANILLA
mode::FOLLOW
mode::SEAT
camera_set(mode: i32, offset: [f32; 3], shake: f32) -> bool
mod set — (eng4) camera_set_flags flags: set::CLIP 1 = stop the moved position in front of walls
camera_set_flags(mode: i32, offset: [f32; 3], shake: f32, flags: i32) -> bool — (eng4) camera_set + flags. CLIP = vanilla third-person wall rays from the eye → moved position (orientCamera, 8 rays ±0.1) — original SBW getMaxZoom (vehicle custom3pDistance). Engine mc.camera_set2
wheel_take() -> f32 — (eng4) In-game mouse wheel accumulated since last time (lines, up = positive, reset to 0 on read). Only wheel input that would have gone to the hotbar while no screen is open
wheel_grab() — (eng4) This frame, don't send the in-game wheel to hotbar, spectator or zoom (original MouseScrollingEvent cancel, every frame in world). It's input, so human review
camera_roll(rad: f32, flags: i32) -> bool — (sbwengine) Tilt this frame's render camera around the view axis (view matrix only, every frame in mc_world, flags 1 = don't tilt the first-person hand)
no_bob(flags: i32) -> bool — (sbwengine) Turn off this frame's vanilla view bobbing (every frame in mc_world). flags `bob::VIEW`(1) = screen only · `bob::HAND`(2) = first-person hand only · both = original SBW bobView cancel. Hurt tilt, hand lag, sounds and physics stay as they are
frame() -> Frame — (sbwengine) View of this frame: eye·feet (interpolated f64), yaw·pitch (degrees), fov_options (setting, degrees)·fov_world (this frame's world FOV, degrees)·fov_hand (hand FOV, degrees), partial, valid. Called in mc_world it gives this frame's values (player() is one tick behind)
lens(&Lens) -> bool — (sbwengine) Scope lens magnification (original ScopeLensShader): magnifies only inside a screen circle (cx·cy 0..1, r = ratio of screen height) by mag, every frame in mc_world, 4 in total. The original approach is ctl::set_zoom(1/√mag) for the world + √mag in the lens. (6th) cx·cy·r = the circle read from (original LensCenter·LensRadius), drawn area = dst_cx·dst_cy·dst_r circle ∩ mask (draw3 flag::LENS_MASK silhouette) ∩ read circle, world_only = magnify the screen before draw3 flag::VIEW and hand drawing (original GeoGunRenderer order, no gun parts inside the lens). Engine mc.lens2
view_add(dyaw: f32, dpitch: f32, droll: f32) -> bool — (engcli) Add only to this frame's render camera angles (degrees, yaw positive = right · pitch positive = down · roll = camera_roll's direction, every frame in world, sum over mods ±180). The vanilla Forge CameraSetup spot — view bobbing, hurt tilt, first-person −0.1, aiming, look packets and name tag direction stay as they are. For screen shake
camera_abs(pos: [f64; 3], yaw: f32, pitch: f32, roll: f32, flags: i32) -> bool — (sbwengine) The whole render camera (degrees, every frame in world; aiming and sound unchanged; hides your own body). flags abs::NO_HAND no hand · abs::SHOW_SELF draw body
hide_ent(eid: i32) -> bool — (sbwengine) Don't draw this frame (body, shadow, name tag, held item), -1 = me · ent_hidden(eid) -> bool
sound_loop(name: &str, entity: i32, vol: f32, pitch: f32) -> Option<i32>
sound_loop_stop(h: i32)

## chat — Chat
show(s: &str)
send(s: &str)

## config — Per-mod settings (`~/.config/mc189rs/mods/<id>.jso…
get(key: &str) -> Option<String>
set(key: &str, val: &str)

## container [mc_container] — Chest-style inventory
mod ev — Container hook events (defined `inventory.hooks`, names in parenthes…
ev::OPEN — Opened the window (`open`)
ev::CLOSE — Closed the window (`close`)
ev::CHANGED — A slot changed (`changed`)
ev::TICK — Every tick (`tick`)
ev::BUTTON — ---- rtmb button ---- A window button was pressed (`button`, defined `gui.buttons`)
mod side — Face (which face of the block items enter/exit through)
side::{DOWN UP NORTH SOUTH WEST EAST NONE}
struct Hook { ev: i32, blk: u32, x: i32, y: i32, z: i32, a: i32, b: i32 } — One hook
struct Draw { blk: u32, x: i32, y: i32, z: i32, left: i32, top: i32, mx: i32, my: i32 } — One client window draw (`container_draw = function`): window …
struct Stack { id: i32, count: u8, damage: i32, tagged: bool } — One slot
size(x: i32, y: i32, z: i32) -> Option<usize> — Number of inventory slots at that location (vanilla chest·furnace·hopper… too; large chest is 54)
get(x: i32, y: i32, z: i32, slot: usize) -> Option<Stack> — Read a slot (empty slot = None)
set(x: i32, y: i32, z: i32, slot: usize, s: Option<(i32, u8, i32)>) -> bool — Write to my container slot (None = empty it)
prop(x: i32, y: i32, z: i32, k: u8, v: i16) -> bool — Set window progress value k to v (sent as S31 to those who have it open
prop_get(x: i32, y: i32, z: i32, k: u8) -> i32
viewers(x: i32, y: i32, z: i32) -> i32 — Number of people with the window open
insert(x: i32, y: i32, z: i32, face: i32, id: i32, count: u8, damage: i32, simulate: bool) -> i32 — Insert items (following that container's rules as-is
extract(x: i32, y: i32, z: i32, face: i32, max: u8, simulate: bool) -> Option<Stack> — Extract: from the first slot extractable from that face (untagged), up to max …
transfer(from: (i32, i32, i32), f1: i32, to: (i32, i32, i32), f2: i32, max: u8) -> i32 — Transfer (tags preserved): from's face f1 → to's face f2, m…
smelt(id: i32, damage: i32) -> Option<Stack> — Furnace result (vanilla recipes + mod furnace recipes)
max_stack(id: i32) -> Option<i32> — Max stack size of an item (None if item doesn't exist)
fuel(id: i32, damage: i32) -> i32 — Fuel ticks (vanilla getItemBurnTime + mod item fuel)
mod ent — (sbwengine) Containers attached to entities (stored by the host, key = a stable number of the mod, 9×N ≤54, closes when you move away or the entity disappears). Events are h.entity() = (key, eid)
ent::open(player, key, bound_eid, slots, title) -> Option<i32> (≤54, vanilla chest window) · ent::open_def(player, key, bound, def_json, title) -> Option<i32> (≤102 = cols×rows, definition screen — block inventory JSON form + gui.player·images) · make · size · get · set · viewers · close · close_for(player, key) (6th: close for that person only — 1/0/-1) · spill(key, x, y, z) · free

## content — (v3) Content channel message read/write
fn {veh_key_bind}
const CH_CONTENT: &str = "gesshoku:content" · CH_VEH: &str = "gesshoku:veh" · CH_COSM: &str = "gesshoku:cosm" · CH_MOD: &str = "gesshoku:mod" · MAX_MESSAGE: usize = 32767
struct Reader<'a> {..}
Reader::{new}
Reader.{rest bytes u8 i8 u16 i16 u32 f32 f64 varint str}
struct Out(pub Vec<u8>)
Out.{u8 u16 i16 u32 f32 f64 varint str}
struct TabDef { id: String, title: String, icon: (i32, u16), items: Vec<(i32, u16)> }
struct WindowBar { id: u8, x: i16, y: i16, w: i16, h: i16, dir: u8, fill: u32, back: u32 }
struct WindowText { id: u8, x: i16, y: i16, argb: u32, default: String }
struct WindowKind { kind: String, width: i16, height: i16, bg: Option<String>, slots: Vec<(i16, i16)>, bars: Vec<WindowBar>, texts: Vec<WindowText> }
struct VehicleKind { kind: String, max_speed: f32, accel: f32, brake: f32, drag: f32, turn_rate: f32, gravity: f32, step_height: f32, nextra: u8, cam_mode: u8 }
enum Content { HelloAck { proto: u8, server: String, rev: u32 }, ItemDefs { replace: bool, count: usize }, TabDefs { replace: bool, tabs: Vec<TabDef> }, WindowKinds { replace: bool, kinds: Vec<WindowKind> }, VehicleKinds { replace: bool, kinds: Vec<VehicleKind> }, Reset }
fn {read_content}
enum Veh { Bind { eid: i32, kind: String, model: String, seat: [i16; 3] }, Unbind { eid: i32 }, State(VehState) }
struct VehState { eid: i32, seq_ack: u32, server_tick: u32, pos: [f64; 3], yaw: f32, pitch: f32, vel: [f32; 3], on_ground: bool, extra: Vec<f32> }
VehState.{speed_bps}
fn {read_veh mod_frame read_mod_frame}

## ctl — (v2) controls
set_zoom(mul: f32) — FOV multiplier (0.1..1.0, zoom only)
freelook(on: bool) — rotate the camera independently (view sent to the server stays unchanged)
stop_sprint() — (engcli) Turn off your sprint on the next body physics tick (vanilla EntityPlayerSP.setSprinting(false); in that tick sprint doesn't turn on even with the sprint key, STOP_SPRINTING to the server). Call every tick to keep it off. It touches input, so like set_hold, public mods need human review
channel_send(name: &str, data: &[u8]) — send a plugin channel message
sound(name: &str, vol: f32, pitch: f32) — vanilla sound heard only by me
mod pos_flag — (eng3) set_pos flags: pos_flag::NO_INPUT 1 = that tick ignores movement and jump keys
set_pos(x: f64, y: f64, z: f64, flags: i32) -> bool — (eng3) At the end of the next body physics tick, put your player at that spot (velocity 0, original SBW DeployedWeaponHandler applyOrbit). Only inside a sphere opened by a server mod with srvdata::allow_client_pos, otherwise false. It touches input, so public mods need human review

## draw3 [mc_draw3] — (v7) 3D mesh drawing · model packs
type Mat4 = [f32; 16] — 4×4 matrix (column-major)
const IDENTITY
mod flag — draw flags (docs §3.5)
flag::{CULL NORMAL_MODEL ENT_YAW ENT_PITCH FULLBRIGHT NO_SHADE}
flag::ALPHA_CUT — alpha cut a > 0.1 (vanilla default)
flag::ALPHA_OPAQUE — opaque pixels only (a == 1, single pass for RTM vehicles)
flag::ALPHA_BLEND_ONLY — blend, pixels with a < 1 only (RTM AlphaBlend pass)
flag::ALPHA_BLEND — blend everything
flag::ENT_NEG — draw_ent: uses negated entity yaw·pitch (when a mod sends −angles for vanilla entities, e.g. RTM…
flag::HAND — (sbwengine) draw_ent: attach to that entity's third-person right hand (the 1.8 LayerHeldItem spot) — for items "drawn by the mod"…
flag::HAND12 — (sbwengine) Same as HAND but at the 1.12 ItemInHandLayer spot (right before renderItemSide)
flag::VIEW — (sbwengine 6) First-person view model: if there is a world_only lens, drawn after copying the lens source (otherwise as usual)
flag::LENS_MASK — (sbwengine 6) Lens silhouette: only into the lens mask, without color (cam::Lens.mask)
flag::OVER_LENS — (sbwengine 7) Above the lens: after lens compositing and before the HUD, no depth, only inside the window the lens drew (original reticle division)
flag::HEAT — (sbwengine 11) Hot in thermal view (pass::THERMAL): this draw also goes into the heat-source mask (layers 0·1 — guns, vehicle engines, etc.)
flag::ADD — (eng3) Additive blending blendFunc(ONE, ONE) (vanilla charged creeper layer, 1.20 energySwirl), writes depth, after opaque. Mesh draws only
flag::ADD_ALPHA — (eng4) Light-additive blendFuncSeparate(SRC_ALPHA, ONE, ONE, ONE), no depth write (original SBW muzzle flash MUZZLE_FLASH_TYPE, 1.20 lightning), takes precedence over ADD, after opaque. Mesh draws only
ent_hand(eid: i32, kind: i32) -> Option<Mat4> — (sbwengine) That entity's third-person right-hand matrix from the last frame (based on the entity's interpolated position, kind 0 = HAND · 1 = HAND12 spot)
mod side — (sbwengine 10) Arm choice for arm: side::RIGHT 0 (renderRightArm) · side::LEFT 1
arm(side: i32, pos: [f64; 3], mat: &Mat4, rot: Option<[f32; 3]>, argb: u32, flags: i32) -> bool — (sbwengine 10) Put this frame's **first-person arm** (your skin, slim arm, sleeve) at this matrix (mat = where vanilla renderRightArm / 1.20 renderRightHand is called, rot None = vanilla rest pose)
struct SkinInfo { slim, right_sleeve, left_sleeve, hd } — result of skin_info
skin_info() -> Option<SkinInfo> — (sbwengine 10) Your skin info (image handle = Tex::MY_SKIN)
const Tex::MY_SKIN — (sbwengine 10) Your skin texture (the same image as the first-person arm, UV 0..1)
block(id: i32, meta: i32, pos: [f64; 3], mat: &Mat4, bright: f32, flags: i32) -> bool — (sbwengine 10) One vanilla block model at this matrix (the renderBlockBrightness spot: the engine applies Ry(90) and a 0..1 model, color × bright, negative = vanilla brightness of that cell, flags ENT_YAW·ENT_PITCH·ENT_NEG·FULLBRIGHT, 1024 per frame)
block_ent(eid: i32, id: i32, meta: i32, mat: &Mat4, bright: f32, flags: i32) -> bool — (sbwengine 10) block at that entity's interpolated position (bright negative = vanilla Entity.getBrightness, at eye-height cell)
item(id: i32, meta: i32, pos: [f64; 3], mat: &Mat4, flags: i32) -> bool — (engcli) One vanilla item in the world (including flat items — the spot of RenderEntityItem's applyTransform(GROUND) → RenderItem.renderItem; the engine applies GROUND·S(0.5)·T(−0.5)). Bobbing, spinning, the 3D model's S(0.5) and scaling go in mat. Light = that cell, only the FULLBRIGHT flag, 1024 per frame together with block
struct Vertex { pos: [f32; 3], uv: [f32; 2], normal: [f32; 3] } — vertex: position·UV·normal
struct Mesh(pub i32) — mesh handle
struct Tex(pub i32) — texture handle (`Tex::NONE` = white)
struct Set(pub i32) — static batch handle
struct Pack(pub i32) — open model pack
struct Model(pub i32) — loaded model (obj/mqo)
Mesh::new(verts: &[Vertex], idx: &[u32]) -> Option<Mesh> — triangle list
Mesh.free()
Mesh.info() -> Option<([f32; 6], u32, u32)> — (bounds min·max, vertex count, triangle count)
Mesh.draw(tex: Tex, pos: [f64; 3], mat: Option<&Mat4>, argb: u32, flags: i32) -> bool — draw this frame (only inside mc_world)
Mesh.draw_ent(eid: i32, tex: Tex, mat: Option<&Mat4>, argb: u32, flags: i32) -> bool — draws at the entity's interpolated render position (flag::ENT_YAW·ENT_PITC…
Mesh.gui(tex: Tex, rect: [f32; 4], mat: &Mat4, argb: u32, flags: i32) -> bool — (sbwengine 11) 3D inside mod screen / HUD drawing: at the current spot (above earlier drawing, below later text) with a GUI pixel matrix, clipped outside rect, always full brightness, flags only alpha·CULL·NORMAL_MODEL·NO_SHADE, 64 at a time (original VehicleSkinScreen button preview)
gui_preview_mat(cx: f32, cy: f32, s: f32) -> Mat4 — (sbwengine 11) Original button preview matrix T(cx,cy,80)·S(s,s,−s)·Rx(195°)·Ry(30°) (cy = button bottom − 20, s = width×0.3/max(box,1))
Tex::NONE
Tex::png(bytes: &[u8], smooth: bool) -> Option<Tex> — PNG (up to 4096 per side)
Tex.free()
Set::new(mesh: Mesh, tex: Tex, origin: [f64; 3], inst: &[Mat4], flags: i32) -> Option<Set> — static batch: origin + instance matrices (the engine draws it every frame, brightness to…
Set.free()
Set.visible(on: bool)
ent_name(eid: i32) -> Option<String> — registered name if it's my mod's entity (`modid:name`), otherwise None
packs() -> Vec<String> — names of zip/jar files in the mod pack folder
Pack::open(name: &str) -> Option<Pack>
Pack.close()
Pack.find(prefix: &str) -> Vec<String> — entry names starting with prefix
Pack.read(path: &str) -> Option<Vec<u8>> — entry bytes (up to 64 MiB)
Pack.tex(path: &str, smooth: bool) -> Option<Tex> — use a PNG inside the pack directly as a texture
Pack.model_async(path: &str, low: bool, smooth: bool) -> Option<i32> — ---- rtmcompat ---- loads `Pack::model` in the engine background…
Pack.tex_async(path: &str, smooth: bool) -> Option<i32> — ---- rtmcompat ---- loads `Pack::tex` in the engine backgroun…
Pack.script(path: &str, args: &str) -> Option<String> — ---- rtmcompat ---- pack render script (`scripts/…
Pack.model(path: &str, low: bool, smooth: bool) -> Option<Model> — obj/mqo/mqoz → model
Model.parts() -> Vec<(String, u32)> — (group name, face count) in file order
Model.materials() -> Vec<String> — material names (number = slot)
Model.mesh(names: &[&str], mat: Option<u8>) -> Option<Mesh> — by group names (exact match, empty = all)·material (None = all)…
Model.free()
model_poll(ticket: i32) -> Result<Option<Model>, ()> — ---- rtmcompat ---- model being loaded in the background: Ok(Some) …
tex_poll(ticket: i32) -> Result<Option<Tex>, ()> — ---- rtmcompat ---- poll for `Pack::tex_async`:…
mul(a: &Mat4, b: &Mat4) -> Mat4 — column-major matrix product a·b
translate(x: f32, y: f32, z: f32) -> Mat4 — translation matrix

## ent [mc_ent] — (v5 step 5) mob shapes
model_json(json: &str) -> bool
model(entity: &str, model: &str, texture: &str, idle: &str, walk: &str) -> bool

## ents — (v2) entity reading
entities() -> Vec<EntityV2>
name(id: i32) -> Option<String>
self_id() -> Option<i32>
team(id: i32) -> Option<String> — (sbwengine 11) Vanilla team name of that entity (you if it's your id) (team received by S3E, Entity.getTeam — players only; even the vanilla client doesn't know mobs'). None if none
same_team(a: i32, b: i32) -> bool — (sbwengine 11) Vanilla isOnSameTeam: both have a team and it's the same team (SBW SeekTool.IS_FRIENDLY)
bbox(id: i32, interp: bool) -> Option<Aabb> — (sbwengine 9) Vanilla getEntityBoundingBox (Aabb { min, max }, w()·h()), interp = this frame's interpolated position. None if missing or yourself
pick(origin: [f64; 3], dir: [f64; 3], range: f64, flags: i32) -> Pick — (sbwengine 9) Ray → first entity (vanilla getMouseOver entity branch, border 0.1F·large fireball 1.0F, eye inside the box = 0, up to distance 1024). Pick::None·Block{dist,hit,face}·Entity{eid,dist,hit}. face = hit face 0 down·1 up·2 north·3 south·4 west·5 east (vanilla EnumFacing); old hosts (up to 0.46.17) give pick::FACE_UNKNOWN(255) — `p.face()` returns it as an Option (EK-07)
pick_look(range: f64, flags: i32) -> Pick — (sbwengine 9) pick with this frame's eye and look (cam::frame). Flags pick::BLOCKS·SKIP_VEHICLE·NO_BORDER·INTERP
look_vec(yaw: f32, pitch: f32) -> [f64; 3] — (sbwengine 9) Vanilla getVectorForRotation

## ev — ExtendVERSION write helper (docs/en/spec/extendv…
const MOD_ID: &str = "extendversion" — ExtendVERSION mod id
const F_TABLE: &str = "table" — layout·feature table (reply: line-based text, `Table::parse`)
const F_SOUNDS: &str = "sounds" — sound name table (reply: line-based text, `Sounds::parse`)
const FORMAT: u32 = 1 — table format version (`ev 1`)
enum Anchor { TopLeft, TopCenter, TopRight, CenterLeft, Center, CenterRight, BottomLeft, BottomCenter, BottomRight } — screen anchor (in size `gw`×`gh` after GUI scale is applied)
Anchor::parse(s: &str) -> Option<Anchor> — table text (`tl tc tr cl cc cr bl bc br`)
Anchor.origin(gw: u32, gh: u32) -> (i32, i32) — anchor coordinates
struct Rect { x: i32, y: i32, w: i32, h: i32 } — a rectangle on screen (top-left x,y · width w · height h)
Rect.overlaps(o: &Rect) -> bool
Rect.contains(px: i32, py: i32) -> bool
enum Side { Left, Right, Above, Below } — which side to attach to in `Ev::place`
struct Elem { name: String, anchor: Anchor, dx: i32, dy: i32, w: i32, h: i32 } — one vanilla element (name, anchor, x·y offset from anchor, width·height)
struct Table { version: String, protocol: i32, fmt: String, has: Vec<String>, elems: Vec<Elem>, nums: Vec<(String, i32)> } — `table` reply: version·features·vanilla element layout·numbers
Table::parse(s: &str) -> Option<Table> — ```text ev 1 ver 1.12.2 340
Table.has(feature: &str) -> bool
Table.num(key: &str) -> Option<i32>
Table.rect(name: &str, gw: u32, gh: u32) -> Option<Rect> — screen position of a vanilla element (None if the element doesn't exist in this version)
Table.place(near: &str, side: Side, w: i32, h: i32, gap: i32, gw: u32, gh: u32) -> Option<Rect> — attach a `w`×`h` rect to the `side` of vanilla element `near`, but …
struct Sounds { same: bool, map: Vec<(String, String)> } — `sounds` reply: 1.8.9 sound name → this version's name
Sounds::parse(s: &str) -> Option<Sounds> — ```text ev 1 same 0 random.orb entity.ex…
Sounds::get<'a>(&'a self, name: &'a str) -> Option<&'a str> — 1.8.9 sound name → this version's name (None for missing or unknown sounds)
struct Ev { last_code: Option<u8> } — helper holding the reply asked from ExtendVERSION
Ev::new() -> Ev — creates and immediately asks (`init`)
Ev.request() — ask again (`Ev::event` calls it automatically on connect)
Ev.event(ev: &Event<'_>) -> bool — pass all events from the mod's `event`
Ev.ready() -> bool — has the table been received?
Ev.table() -> Option<&Table>
Ev.version() -> &str — connected version name ("1.12.2"), "" if not yet known
Ev.has(feature: &str) -> bool — does that version's vanilla have that feature (`title` · `action_ba…
Ev.rect(name: &str, gw: u32, gh: u32) -> Option<Rect> — vanilla element position (`hotbar` · `inventory` · `offh…
Ev.place(near: &str, side: Side, w: i32, h: i32, gap: i32, gw: u32, gh: u32) -> Option<Rect> — attach next to a vanilla element (avoids that version's vanilla elements)
Ev::sound<'a>(&'a self, name_189: &'a str) -> Option<&'a str> — 1.8.9 sound name → current version's name
Ev.play(name_189: &str, vol: f32, pitch: f32) -> Option<String> — play a sound audible only to me by 1.8.9 sound name (`ctl::sound`)
Ev.text<'a>(s: &'a str) -> &'a str — format text

## fx [mc_fx] — Effects
particles(name: &str, at: Vec3, vel: [f32; 3], count: i32, speed: f32) -> Result<i32, ()> — Spawn `count` vanilla particles (name is a vanilla S2A particle name: `flame…
particle1(name: &str, at: Vec3, vel: [f32; 3]) -> Result<(), ()> — Spawn one particle (velocity as-is)
particle_tinted(name: &str, at: Vec3, vel: [f32; 3], color: Argb, scale: f32, life: i32) -> Result<(), ()> — Spawn one particle with color, scale factor, and lifetime (ticks)
sound_at(res: &str, at: Vec3, vol: f32, pitch: f32) -> Result<(), ()> — Play an `.ogg` from the mod bundle (`mc189-res`) at a position
sound_ui(res: &str, vol: f32, pitch: f32) -> Result<(), ()> — Play an `.ogg` from the mod bundle without a position (only I hear it)
beam_line(a: Vec3, b: Vec3, color: Argb, width: f32, ticks: i32) -> Result<(), ()> — One beam segment: lasts `ticks`, fades alpha to 0 (depth …
tint(color: Argb, ticks: i32) — Full-screen color tint (flash)
camera_shake(strength: f32, ticks: i32) — Shake the render camera 0..1 (1 = up to 4 pixels per direction), `tic…
struct Trail { color: Argb, width: f32, ticks: i32, min_step: f64 } — A sword-trail-like tail: each pushed point is connected to the previous one with a beam (`mc…
Trail::new(color: Argb, width: f32, ticks: i32) -> Trail
Trail.push(p: Vec3) -> bool — Add a point
Trail.cut() — Cut the tail (start fresh from the next point)

## hud — HUD 2D drawing (coordinates are in GUI-scaled units)
text(x: f32, y: f32, argb: u32, shadow: bool, s: &str) -> f32 — Draw text, returns its width
hide_crosshair() -> bool — (sbwengine 8) Don't draw the vanilla crosshair (+ the 1.12 attack indicator) this frame. Inside world() = same frame, inside hud() = next frame, again every frame (original VehicleCrosshairOverlay)
rect(x0: f32, y0: f32, x1: f32, y1: f32, argb: u32) — Filled rectangle
text_width(s: &str) -> f32 — Text width
item(x: i32, y: i32, it: &crate::ItemV2) — (v2) Draw a vanilla item + count and durability bar (RenderItem.…
image_load(png: &[u8]) -> Option<i32> — (v2) Load a PNG as a texture (16 per mod, 512×512 or less)
image(handle: i32, x: i32, y: i32, w: i32, h: i32, uv: [f32; 4], argb: u32) — (v2) Draw a texture
part(n: u8) — (HUD layout editing) Everything drawn from here on is HUD piece `n` (0..=…

## inv — (v2) Read my inventory, potion effects, and entity equipment
const SLOTS: usize = 45
const HOTBAR: usize = 36
const ARMOR_HEAD: usize = 5
inventory() -> [ItemV2; SLOTS]
effects() -> Vec<EffectV2>
mod equip_slot
equip_slot::{HAND BOOTS LEGS CHEST HELMET}
equipment(entity_id: i32) -> [ItemV2; 5]

## item [mc_item] — (v5 stage 4) Item visuals
model(name: &str, tex: &str) -> bool
mod hand_mode — (sbwengine) hand values
hand_mode::{ENGINE MOD MOD_ARM}
hand(name: &str, mode: i32) -> bool — (sbwengine) Turn off the engine's hand drawing (first and third person) while this item is held (inside mc_client_init)
tooltip_hover() -> Option<String> — (sbwengine 11) JSON of the item whose inventory tooltip is showing now (or last frame) {"id","damage","count","tag"(NBT→JSON)}
tooltip_image(cols, rows, cell, ox, oy, w, h: u32, argb: &[u32]) -> bool — (sbwengine 11) Draw cell-px cells in a w×h area below that item's tooltip text (row order, alpha 0 = empty · original DogTag = 16,16,4,5,5,80,80). One frame late
tooltip_image_clear() -> bool — (sbwengine 11) Remove it

## keys — Add keys to the "Mods" category in controls
struct KeyId(pub u32)
register(name: &str, default_lwjgl: i32) -> KeyId — Register a key
is_down(id: KeyId) -> bool — Is it currently held down
mod code — Commonly used LWJGL key codes
code::{W A S D SPACE MOUSE_RIGHT}
code::MOUSE_LEFT — Vanilla keybind convention: mouse button n is `-100 + n` (left -100, right -99)

## (root) mc189_mod_sdk:: — mc189rs mod SDK
mod sub — `subscribe` mask bits
sub::{TICK HUD CHAT_RECV KEY GUI_OPEN JOIN LEAVE TITLE_SCREEN}
sub::PACKET_IN — (v2) read-only server→client packets → `crate::Event::PacketIn`
sub::WORLD — (v2) world-space drawing → `crate::Mod::world` (`mc_world`)
sub::CHANNEL_RECV — (v2) plugin channel receive → `crate::Event::ChannelRecv`
sub::POSE — (v3) bone pose right before model drawing → `crate::Event::Pose`
sub::EMOTE — (v3) server cosmetic emote state → `crate::Event::Emote`
mod kind — event kind numbers (`kind` in `mc_event`)
kind::{CHAT_RECV KEY GUI_OPEN JOIN LEAVE TITLE_SCREEN PACKET_IN WORLD SCREEN_DRAW SCREEN_MOUSE SCREEN_KEY CHANNEL_RECV SCREEN_CLOSE OPEN_SETTINGS POSE}
kind::MOD_CALL — (v3) another mod calls my function
kind::MOD_REPLY — (v3) API reply between mods
kind::EMOTE — (v3) server cosmetic emote state
enum Event<'a> { ChatRecv(&'a str), Key { code: i32, down: bool }, GuiOpen(&'a str), Join(&'a str), Leave, TitleScreen, PacketIn { id: u8, body: &'a [u8] }, ScreenDraw { gw: u32, gh: u32, mx: i32, my: i32, partial: f32 }, ScreenMouse { button: i32, down: bool, x: i32, y: i32 }, ScreenKey { code: i32, ch: Option<char> }, ChannelRecv { channel: &'a str, data: &'a [u8] }, ScreenClose, OpenSettings, Pose(pose::Pose), ModCall { caller: &'a str, name: &'a str, data: &'a [u8] }, ModReply { ticket: u32, code: u8, data: &'a [u8] }, Emote { entity: i32, start_tick: u32, looping: bool, name: &'a str } } — events delivered by the host via `mc_event`
trait Mod — mod body
Mod::init() -> Self — once, right after load
Mod.tick() — 20Hz client tick (when subscribed to `sub::TICK`)
Mod.hud(_partial: f32, _gw: u32, _gh: u32) — HUD drawing (when subscribed to `sub::HUD`)
Mod.event(_ev: Event<'_>) -> bool — events
Mod.world(_partial: f32) — (v2) world-space drawing (when subscribed to `sub::WORLD`, `mc_w…
Mod.shutdown() — before shutdown/mod unload
Mod.input() — (v6 gameplay, when subscribed to `sub::INPUT`) input slot: …
log(msg: &str) — log (stderr `[mod:<id>] …`)
subscribe(mask: u32) — subscribe to events (OR of `sub::*` bits)
now_ms() -> u64 — millisecond clock (host-defined
player() -> PlayerV1 — my player state
client() -> ClientV1 — client state (fps, cps, ping …)

## modapi — (v3) mod-to-mod API
fn {exported}
const MAX_DATA: usize = 16 * 1024 · MAX_EXPORTS: usize = 32 · MAX_NAME: usize = 64 · MAX_DEPTH: usize = 4 · MAX_CALLS_PER_PUMP: usize = 16 · OK: u8 = 0 · E_NO_MOD: u8 = 1 · E_NO_FN: u8 = 2 · E_CYCLE: u8 = 3 · E_DEPTH: u8 = 4 · E_BUDGET: u8 = 5 · E_TOO_BIG: u8 = 6 · E_FAILED: u8 = 7 · E_PERM: u8 = 8
fn {export reply call}
macro mc189_public!("name", …) — (bug22, added by hand: sdkdoc doesn't extract macros) Table of public, read-only functions callable without permissions (custom section `mc189-public`). [guides/modapi.md](guides/modapi.md#public-functions-functions-callable-without-permissions)

## model — (v3) mod models·cosmetic attachments·skins·custom entity models
struct Cube { from: [f32; 3], size: [f32; 3], uv: [u16; 2], pivot: [f32; 3], rot: [f32; 3], mirror: bool } — one cube
Cube::new(from: [f32; 3], size: [f32; 3], uv: [u16; 2]) -> Self
Cube.rotated(pivot: [f32; 3], rot_deg: [f32; 3]) -> Self
Cube.mirrored() -> Self
struct Model { tex: [u16; 2], cubes: Vec<Cube> } — ModelFileV1
const MAX_CUBES: usize = 2048 · MAX_JSON: usize = 256 * 1024
Model::new(tex_w: u16, tex_h: u16) -> Self
Model.cube(c: Cube) -> &mut Self
Model.to_json() -> String
Model.load(tex: i32) -> Option<i32> — uploads to the host (`tex` = handle from `hud::image_load`)
load(json: &[u8], tex: i32) -> Option<i32> — uploads ModelFileV1 JSON bytes
free(h: i32) — frees a model (attached cosmetics are detached too)
struct Place { offset: [f32; 3], rot: [f32; 3], scale: f32 } — attach slot: position (pixels)·rotation (**degrees**)·scale (clamped to 0.1..=4)
attach(entity: i32, bone: i32, model: i32, at: Place) -> Option<i32> — attaches a model to a bone (`pose::bone::*`) of entity `entity`…
detach(h: i32)
mod skin — `skin_override` kinds
skin::{SKIN CAPE}
skin_override(kind: i32, tex: Option<i32>) -> bool — replaces **my** skin/cape (`tex` = `hud::image_load…
entity_model(kind: i32, model: Option<i32>) -> bool — model to draw for a custom entity kind (number announced by the server)

## net [mc_net] — mod packets
const MAX: usize = 32000 — maximum bytes per transmission
send_to(eid: i32, data: &[u8]) -> Option<i32> — (server side) to the mod client side of player eid (-1 = v5 check…
send(data: &[u8]) -> bool — (client side) to the mod server side

## p4::wire — P4 version 1 common bytes
const MAX_DATA: usize = 16 * 1024 · MAX_DEPTH: usize = 8 · BAD: i32 = -1 · MISSING: i32 = -2 · DEPTH: i32 = -3 · CYCLE: i32 = -4 · READ_ONLY: i32 = -5 · FAILED: i32 = -6 · BUDGET: i32 = -7
kind::{ENERGY_OFFER ENERGY_EXTRACT ENERGY_STORED ENERGY_CAPACITY ITEM_INSERT ITEM_EXTRACT ITEM_SLOTS FLUID_FILL FLUID_DRAIN}
enum Side { Down = 0, Up = 1, North = 2, South = 3, West = 4, East = 5 }
Side::{from_byte}
Side.{opposite}
struct Pos { x: i32, y: i32, z: i32 }
struct Target { pos: Pos, side: Side }
Target.{encode}
Target::{decode}
struct EnergyRequest { x: i32, y: i32, z: i32, side: Side, amount: u64, simulate: bool }
EnergyRequest::SIZE
EnergyRequest.{encode}
EnergyRequest::{decode}
struct P4Stack { id: i16, count: u8, damage: i16, nbt: Vec<u8> }
P4Stack.{encode}
P4Stack::{decode}
fn {validate valid_nbt}

## p4 [mc_p4] — P4 synchronous transfer
fn {is_server call}
energy::{offer offer_simulated extract stored capacity}
item::{insert extract slots}
trait EnergyStorage
EnergyStorage.{stored capacity set_energy offer_limit extract_limit}
trait ItemSlots
ItemSlots.{slots get set_item limit can_extract}
fn {dispatch}

## pose — (v3) bone pose overrides and emotes
mod bone
bone::{HEAD BODY RIGHT_ARM LEFT_ARM RIGHT_LEG LEFT_LEG HEAD_OVERLAY BODY_OVERLAY RIGHT_ARM_OVERLAY LEFT_ARM_OVERLAY RIGHT_LEG_OVERLAY LEFT_LEG_OVERLAY CAPE}
struct Bone { rot: [f32; 3], pos: [f32; 3] } — rot overrides, **pos is an offset added to the vanilla pivot (pixels, 0 = unchanged)**
struct Pose { entity: i32, kind: u16, flags: u16, limb_swing: f32, limb_swing_amount: f32, age: f32, head_yaw: f32, head_pitch: f32, swing: f32 }
Pose::SIZE
Pose::FLAG_SNEAK
Pose::FLAG_SPRINT
Pose::FLAG_ON_GROUND
Pose::FLAG_SWINGING
Pose::FLAG_USING
Pose::FLAG_CAPE
Pose::FLAG_SLIM — (sbwengine) Player with slim arms (Alex)
Pose::{from_bytes}
Pose.{has is_player slim}
fn {set emote_play sin cos biped biped_pivots sqrt} — biped's pos is 0 (pass it to set as is); absolute pivots come from biped_pivots

## reg [mc_reg] — (v5) Registration
entity_def(json: &str) -> Option<u32> — (stage 5) registers one mob from a definition JSON
block_def(json: &str) -> Option<u32> — registers one block from a definition JSON (stage 2)
block(name: &str) -> Option<u32> — registers one block
item(name: &str) -> Option<u32> — registers one item
item_def(json: &str) -> Option<u32> — registers one item from a definition JSON (stage 4: max stack, durability, tools…
recipe(json: &str) -> Option<u32> — one recipe (stage 4: `shaped`·`shapeless`·`smelt…
creative_tab(json: &str) -> Option<u32> — submits one creative tab (inside `mc_common_init`)

## render [mc_render] — (v4) Render
mod pass — effect names (mod imports `post_pass` and shader pack `en…
pass::{BLOOM VIGNETTE LUT FOG WATER DYN_LIGHT SHADOW THERMAL}
mod uniform — uniform names (docs/en/spec/mods-v4-render.md…
uniform::{BLOOM_STRENGTH BLOOM_THRESHOLD BLOOM_KNEE VIGNETTE_STRENGTH VIGNETTE_SOFTNESS LUT_MIX SATURATION CONTRAST BRIGHTNESS FOG_STRENGTH FOG_START FOG_END WATER_STRENGTH WATER_LEVEL WATER_RIPPLE LIGHT_STRENGTH SHADOW_STRENGTH THERMAL_PIXEL THERMAL_NOISE THERMAL_VIGNETTE}
mod kind — entity kind numbers
kind::mob(t: u8) -> i32 — Spawn Mob type (vanilla 1.8: 50 creeper … 120 villager)
kind::object(t: u8) -> i32 — Spawn Object type (2 item, 10 minecart …)
kind::{PLAYER}
set_pass(name: &str, on: bool) -> Result<(), ()> — turn a post-processing effect on/off
set_uniform(name: &str, v: f32) -> Result<(), ()> — post-processing uniform
thermal_filter(kinds: &[i32], ids: &[i32]) -> Result<(), ()> — (sbwengine 11) Choose heat sources for thermal view (pass::THERMAL, original ScopeThermalRenderer): both empty = players + mobs, kinds = only those kind numbers, ids = always those entities (64 each). Invisible entities are excluded. uniform THERMAL_PIXEL 1.5·NOISE 0.09·VIGNETTE 0.9
enabled() -> bool — whether any post-processing effect is on (if multiple mods, whether any of them has one)
block_model(id: u16, meta: Option<u8>, model_json: &[u8], tex: &str) -> Result<(), ()> — sets the model of a block id:meta as a v3 ModelFileV1 JSON …
entity_model(kind: i32, model_json: &[u8], image: i32) -> Result<(), ()> — sets an entity kind's model as a v3 ModelFileV1 JSON + `image…
entity_anim(kind: i32, anim: i32) -> Result<(), ()> — sets an entity kind's model to a v4 anim model (an `anim_load` handle)…
light(at: Vec3, color: Argb, radius: f32, ticks: i32) -> Result<(), ()> — one dynamic light for `ticks`

## res — (v3) Resource bundle `mc189-res`
const MAX_ENTRIES: usize = 512 · MAX_TOTAL: usize = 8 <<20 · MAX_NAME: usize = 64
fn {image model valid_name bundle_len bundle}

## sound [mc_sound] — (v7) Mod sounds
play_at(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — plays once at that position
play_ui(name: &str, vol: f32, pitch: f32) -> bool — no position (like a UI sound)
play_tail_at(name, x, y, z, vol, pitch) -> bool · play_tail_ui(name, vol, pitch) -> bool — (sbwengine) Tail sounds (echo, reverb): when the 96 mod sound channels (separate from vanilla's 28) are full they are cut first and don't push out normal sounds. 160 per second shared
struct Loop(pub i32) — looping sound handle
loop_on(name: &str, eid: i32, vol: f32, pitch: f32) -> Option<Loop> — loop that follows an entity (stops when it disappears)
loop_at(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> Option<Loop> — loop fixed to a position
Loop.set(x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — change position·volume·pitch (position is ignored for entity-following loops)
Loop.stop() -> bool
register(name: &str, ogg: &[u8]) -> bool — ---- rtmpack ---- registers the ogg bytes read by the mod under the name `pa…

## srv [mc_srv] — (v5) server-only
log(s: &str)
file_read(path: &str, out: &mut [u8]) -> Option<usize>
file_write(path: &str, data: &[u8]) -> Result<(), ()>

## srvblock [mc_srv_block] — (v5 stage 3) block behavior
mod ev
ev::ADDED
ev::REMOVED
ev::USE
ev::NEIGHBOR
ev::RANDOM_TICK
ev::SCHEDULED_TICK
ev::ENTITY_INSIDE
ev::PLACED_BY
ev::HARVESTED
ev::CAUGHT_FIRE
mod face
face::{DOWN UP NORTH SOUTH WEST EAST}
face::OFF
face::ALL
struct Hook { ev: i32, blk: u32, x: i32, y: i32, z: i32, meta: u8, a: i32, b: i32 } — contents of a single hook
get(x: i32, y: i32, z: i32) -> Option<u16>
set(x: i32, y: i32, z: i32, state: u16) -> bool
set_quiet(x: i32, y: i32, z: i32, state: u16) -> bool
schedule(x: i32, y: i32, z: i32, delay: u32, prio: i32) -> bool
powered(x: i32, y: i32, z: i32) -> bool
power_in(x: i32, y: i32, z: i32) -> u8
side_power(x: i32, y: i32, z: i32, side: u8) -> u8
power_out(x: i32, y: i32, z: i32, weak: u8, strong: u8, mask: u8) -> bool
comparator_out(x: i32, y: i32, z: i32, v: u8) -> bool
te_get(x: i32, y: i32, z: i32, out: &mut [u8]) -> Option<usize>
te_set(x: i32, y: i32, z: i32, data: &[u8]) -> bool
te_sync(x: i32, y: i32, z: i32, data: &[u8]) -> bool
sound(x: f32, y: f32, z: f32, name: &str, vol: f32, pitch: f32) -> bool
particle(id: i32, x: f32, y: f32, z: f32, dx: f32, dy: f32, dz: f32, speed: f32, count: i32) -> bool
drop_item(x: f32, y: f32, z: f32, item: i32, count: u8, meta: i16) -> bool
break_block(x: i32, y: i32, z: i32, drop: bool) -> bool
entity(eid: i32) -> Option<(i32, f64, f64, f64)>
rand(n: i32) -> i32
time() -> i64
num(name: &str) -> Option<u16>

## srvdata [mc_srv_data] — Server state read/write
block_at(x: i32, y: i32, z: i32) -> i32
set_block_at(x: i32, y: i32, z: i32, state: u16, notify: bool) -> bool
tile(x: i32, y: i32, z_: i32) -> Option<Vec<u8>>
tile_set(x: i32, y: i32, z_: i32, nbt: &[u8]) -> bool
mod mask
mask::{PLAYER MOB OTHER ALL}
near_entities(x: f64, y: f64, z_: f64, r: f64, mask: i32) -> Vec<i32>
struct Info { kind: i32, on_ground: bool, alive: bool, invulnerable: bool, sneaking: bool, x: f64, y: f64, z: f64, mx: f64, my: f64, mz: f64, yaw: f32, pitch: f32, health: f32, max_health: f32, width: f32, height: f32, hurt_time: i32, fire: i32 } — Entity info (front portion of the 96-byte table)
entity(eid: i32) -> Option<Info>
entity_type(eid: i32) -> Option<String>
entity_nbt(eid: i32) -> Option<Vec<u8>>
entity_nbt_merge(eid: i32, nbt: &[u8]) -> bool
summon(kind: &str, x: f64, y: f64, z_: f64, nbt: &[u8]) -> Option<i32>
kill_silent(eid: i32) -> bool — (eng4) Also removes arrows and XP orbs (inside PROJECTILE_HIT, for that arrow it ends without hit or movement)
teleport_to(eid: i32, x: f64, y: f64, z_: f64, yaw: f32, pitch: f32) -> bool
set_motion(eid: i32, mx: f64, my: f64, mz: f64) -> bool
reset_hurt_resist(eid: i32) -> bool
set_fire_ticks(eid: i32, ticks: i32) -> bool — (eng3) Works on arrows too (fire arrow: target hit burns 5 seconds · (eng4) a fire arrow ignites TNT it touches). (eng4) Inside the PROJECTILE_HIT event, that arrow's entity().fire is visible and can be changed
set_fall_distance(eid: i32, d: f32) -> bool
absorption(eid: i32) -> Option<f32>
set_absorption(eid: i32, v: f32) -> bool
hurt(eid: i32, amount: f32, src: i32, by: i32) -> bool
allow_client_pos(player: i32, x: f64, y: f64, z_: f64, r: f32) -> bool — (eng3) Allow ctl::set_pos on that player's client inside a sphere with center and radius r (≤ 4, 0 = close)
heal_entity(eid: i32, amount: f32) -> bool
potion(eid: i32, id: i32, secs: i32, amp: i32, hide_particles: bool) -> bool
potion_ticks(eid: i32, id: i32, ticks: i32, amp: i32, hide_particles: bool) -> bool — (sbwengine 7) Vanilla PotionEffect ticks as is (20 ticks = 1 second), ticks 0 = remove
effects(eid: i32) -> Option<Vec<Effect>> — (sbwengine 8) Active effects in id order (Effect { id, ticks remaining, amp, ambient, particles }), players and mobs; None if not a living thing
custom_name(eid: i32, v: &str) -> bool
equipment(eid: i32, slot: i32) -> Option<Vec<u8>>
set_equipment(eid: i32, slot: i32, item: &[u8]) -> bool
player_list() -> Vec<i32>
player_name(eid: i32) -> Option<String>
player_by_name(n: &str) -> Option<i32>
struct Player { health: f32, food: i32, saturation: f32, level: i32, xp_bar: f32, xp_total: i32, gamemode: i32, held: i32, op: i32, dim: i32 }
player_info(eid: i32) -> Option<Player>
slot(eid: i32, slot: i32) -> Option<Vec<u8>>
set_slot(eid: i32, slot: i32, item: &[u8]) -> bool
add_xp(eid: i32, points: i32, levels: i32) -> bool
set_food(eid: i32, f: i32, sat: f32) -> bool
set_gamemode(eid: i32, mode: i32) -> bool
tell_json(eid: i32, json: &str) -> bool
tell(eid: i32, msg: &str) -> bool
text_json(msg: &str) -> String
action_bar(eid: i32, msg: &str) -> bool
show_title(eid: i32, action: i32, json: &str) -> bool
set_title_times(eid: i32, fade_in: i32, stay: i32, fade_out: i32) -> bool
score_set(objective: &str, who: &str, v: i32) -> bool
score_add(objective: &str, who: &str, v: i32) -> bool
score_get(objective: &str, who: &str) -> Option<i32>
team_join(team_name: &str, who: &str, join: bool) -> bool
team_of(eid: i32) -> Option<String> — (sbwengine 11) Vanilla Entity.getTeam (player = name, mob = looked up by UUID). No team or missing entity = None
same_team(a: i32, b: i32) -> Option<bool> — (sbwengine 11) Vanilla isOnSameTeam (1.20 isAlliedTo). If either has no team = false, missing entity = None
op(eid: i32) -> i32
set_op(eid: i32, on: bool) -> bool
player_data(eid: i32) -> Option<Vec<u8>>
set_player_data(eid: i32, v: &[u8]) -> bool
register_enchant(full_name: &str, max_level: i32) -> bool
enchant(eid: i32, slot: i32, name_: &str, level: i32) -> bool
enchant_level(eid: i32, slot: i32, name_: &str) -> i32
world_time() -> i64
set_world_time(t: i64) -> bool
set_weather(kind: i32, ticks: i32) -> bool
weather() -> (f32, f32)
game_rule(n: &str) -> Option<String>
set_game_rule(n: &str, v: &str) -> bool
world_spawn() -> Option<(i32, i32, i32)>
set_world_spawn(x: i32, y: i32, z_: i32) -> bool
explosion(x: f64, y: f64, z_: f64, power: f32, grief: bool) -> bool
play_sound(eid: i32, sound_name: &str, x: f64, y: f64, z_: f64, vol: f32, pitch: f32) -> bool
particles(eid: i32, id: i32, x: f32, y: f32, z_: f32, dx: f32, dy: f32, dz: f32, speed: f32, count: i32, long: bool) -> bool
register_command(n: &str, perm: i32) -> Option<i32>
run_command(line: &str) -> Result<String, String>

## srvent [mc_srv_ent] — (v5 stage 5) mob behavior
mod ev
ev::TICK
ev::HURT
ev::DEATH
ev::SPAWN
mod src
src::{OTHER PLAYER MOB ARROW EXPLOSION FIRE LAVA DROWN FALL VOID MAGIC WALL}
struct Hook { ev: i32, ent: u32, eid: i32, src: i32, by: i32, amount: f32 }
struct Info { kind: i32, local: i32, x: f64, y: f64, z: f64, yaw: f32, pitch: f32, health: f32, max_health: f32, width: f32, height: f32, on_ground: bool, in_water: bool, alive: bool, invulnerable: bool, hurt_time: i32 }
fn {spawn remove info nav_to nav_to_entity nav_stop nav_idle move_to look_at jump can_see nearest_player target set_target attack swing data_get data_set heal random_pos}

## srvevent [mc_srv_event] — event bus
const PRE: i32 = 1 · POST: i32 = 2
mod kind — event types
kind::JOIN — [eid] data=name (POST only)
kind::QUIT — [eid] data=name (POST only)
kind::CHAT — [eid] data=text ✎
kind::COMMAND — [eid] data=command line (without `/`)
kind::MOVE — [eid, fx,fy,fz, tx,ty,tz, yaw, pitch]
kind::INTERACT_BLOCK — [eid, x,y,z, face, held id, count, damage, held slot]
kind::INTERACT_ENTITY — [eid, target, action(0 use 1 hit 2 use-at-position)]
kind::BLOCK_BREAK — [eid, x,y,z, state]
kind::BLOCK_PLACE — [eid, x,y,z, state to place, side of clicked face dx,dy,dz]
kind::ENTITY_DAMAGE — [eid, 1 player/2 mob, src, by, amount ✎, (POST) health after hit]
kind::ENTITY_DEATH — [eid, 1/2, x,y,z] data=type (POST only)
kind::ENTITY_SPAWN — [eid, x,y,z] data=type
kind::ITEM_USE — [eid, held slot, id, count, damage]
kind::ITEM_DROP — [eid, id, count, damage, whole stack(1)]
kind::ITEM_PICKUP — [eid, item eid, id, count, damage]
kind::INV_CLICK — [eid, window, slot, button, mode, action]
kind::CHUNK_LOAD — [cx, cz, newly created(1)] (POST only)
kind::CHUNK_POPULATE — [cx, cz] — after vanilla populate (decoration) (POST only)
kind::TICK_START — [tick] (POST only)
kind::TICK_END — [tick] (POST only)
kind::PROJECTILE_HIT — [arrow eid, shooter eid, hit eid(-1), bx,by,bz, 1 entity/2 block]
kind::EXPLOSION — [owner eid (TNT = igniter), x,y,z, size, break ✎(0/1), causing eid] list = cells to be broken ✎ (subset)
kind::CMD_RUN — (no subscribe, this mod only) [eid, my command number] data=argument string
kind::CMD_COMPLETE — (no subscribe, this mod only) [eid, my command number] data=line typed so far (without `/`, includes command name)
kind::NET_RECV — (no subscribe, this mod only) [eid] data=bytes sent by the client (mc_net)
struct Event { kind: i32, phase: i32, cancellable: bool, cancelled: bool, nums: Vec<f64>, data: Vec<u8>, list: Vec<(i32, i32, i32)> } — one event (the bytes Umbra gave, unpacked)
Event.num(k: usize) -> f64
Event.int(k: usize) -> i32
Event.text() -> &str
Event.is_pre() -> bool
Event::decode(b: &[u8]) -> Option<Event> — bytes → event (event.rs Event::encode format)
subscribe(k: i32, phases: i32, priority: i32) -> bool — subscribe (phases = PRE|POST bits; types without PRE use P…
unsubscribe(k: i32)
current() -> Option<Event> — current event (passed to the `event` function by the macro)
cancel(on: bool) -> bool — cancel / uncancel (PRE only)
set_num(k: usize, v: f64) -> bool — ✎ modify a numeric field
set_text(v: &str) -> bool — ✎ modify the text (CHAT, up to 256 bytes)
set_list(keep: &[(i32, i32, i32)]) -> bool — ✎ modify the block list (EXPLOSION
suggest(v: &str) -> bool — tab-completion reply (only inside CMD_COMPLETE)
args(e: &Event) -> Vec<String> — split my command arguments by whitespace

## srvitem [mc_srv_item] — (v5 step 4) Item behavior
mod ev
ev::USE
ev::HIT_ENTITY
ev::USE_ON_BLOCK
ev::USING
ev::CRAFT — (eng3) When a crafting grid whose result is this item matches (`craft`)
struct Hook { ev: i32, item: u32, eid: i32, x: i32, y: i32, z: i32, c: i32, damage: i32 } — one hook event
held(eid: i32) -> Option<(i32, u8, i32)>
damage_held(eid: i32, n: i32) -> bool
consume_held(eid: i32, n: i32) -> i32
give(eid: i32, item: i32, count: u8, meta: i32) -> bool
num(name: &str) -> Option<i32>
craft_slot(slot: i32) -> Option<(i32, u8, i32)> — (eng3) One crafting slot inside the craft hook (item, count, damage)
craft_nbt(slot: i32) -> Option<Vec<u8>> — (eng3) NBT tag of that slot inside the craft hook
craft_out(damage: Option<i32>) -> i32 — (eng3) Value to return from the craft hook (Some(d) = damage d · None = no result · 0 = unchanged)

## srvpack [mc_srv_pack] — (rtmpack, v7) Server mod pack reading
packs() -> Vec<String> — zip/jar names in the server pack folder (sorted)
struct Pack(pub i32) — open pack (up to 8 at a time)
Pack::open(name: &str) -> Option<Pack>
Pack.close()
Pack.find(prefix: &str) -> Vec<String> — entry names starting with prefix
Pack.read(path: &str) -> Option<Vec<u8>> — entry bytes (up to 64 MiB)

## store [mc_store] — Mod key-value storage
get(key: &[u8]) -> Option<Vec<u8>> — read a value (None if missing)
set(key: &[u8], val: &[u8]) -> Result<(), ()> — write a value
del(key: &[u8]) -> bool — delete (false if the key did not exist)
keys(prefix: &[u8]) -> Vec<Vec<u8>> — keys starting with prefix (sorted order)
used() -> usize — bytes written (keys + values)
quota() -> usize — limit (bytes)

## (Root types)
struct PlayerV1 { x: f64, y: f64, z: f64, yaw: f32, pitch: f32, health: f32, max_health: f32, food: i32, xp_level: i32, xp_progress: f32, gamemode: u8, on_ground: u8, sprinting: u8, sneaking: u8, held_item_id: i16, _pad: [u8; 6] } — the local player (64 bytes, fixed little-endian layout)
struct ClientV1 { fps: u32, cps_left: u32, cps_right: u32, ping_ms: i32, gui_scale: u32, server_addr_len: u32, flags: u32, _reserved: u32 } — client state (32 bytes, fixed little-endian layout)
ClientV1::FLAG_IN_WORLD
ClientV1::FLAG_GUI_OPEN
ClientV1::FLAG_MULTIPLAYER
ClientV1::FLAG_HUD_EDIT — the HUD layout editor is open
ClientV1::FLAG_THIRD_PERSON — ---- RTM-B ---- third-person view
ClientV1.in_world() -> bool
ClientV1.gui_open() -> bool
ClientV1.multiplayer() -> bool
ClientV1.hud_editing() -> bool
ClientV1.third_person() -> bool — ---- RTM-B ---- whether in third person
ClientV1::FLAG_HIDE_GUI · ClientV1.hide_gui() -> bool — (engcli) F1 GUI hidden (vanilla hideGUI). Vanilla renderHand doesn't draw the first-person hand then — first-person drawing a mod does with draw3 should be turned off too (the engine skips flag::VIEW draws and draw3::arm)
struct ItemV2 { id: i16, count: u8, ench: bool, damage: i16, max_damage: i16 } — one item slot (8 bytes)
ItemV2::SIZE
ItemV2::from_bytes(b: &[u8]) -> Self
ItemV2.is_empty() -> bool
struct EffectV2 { id: u8, amplifier: u8, duration_ticks: i32, ambient: bool, particles: bool } — one potion effect (8 bytes)
EffectV2::SIZE
EffectV2::from_bytes(b: &[u8]) -> Self
struct EntityV2 { id: i32, kind: u16, flags: u16, x: f64, y: f64, z: f64, yaw: f32, pitch: f32, head_yaw: f32, health: f32, max_health: f32 } — one entity (52 bytes)
EntityV2::SIZE
EntityV2::PLAYER
EntityV2::OBJECT_BIT
EntityV2::FLAG_BURNING
EntityV2::FLAG_SNEAKING
EntityV2::FLAG_SPRINTING
EntityV2::FLAG_INVISIBLE
EntityV2::FLAG_ON_GROUND
EntityV2::from_bytes(b: &[u8]) -> Self
EntityV2.is_player() -> bool
EntityV2.is_mob() -> bool — mob (living thing)
EntityV2.has(flag: u16) -> bool

## ui — (v2) Mod Settings Screen
open(id: u32) — Opens a mod screen (`id` is a screen number chosen by the mod)
close() — Closes the screen opened by this mod (same as Esc → `crate::Even…
button(x: i32, y: i32, w: i32, h: i32, label: &str) -> bool — Button styled like the vanilla GuiButton
slider(x: i32, y: i32, w: i32, h: i32, label: &str, value: f32) -> f32 — Slider styled like the vanilla GuiSlider

## ui2 [mc_ui2] — (v6) Free-form Drawing
time() -> f64 — Seconds since the game started (animation clock)
dt() -> f32 — Time since this mod's previous same-kind draw (HUD with HUD, screens with screens)…
save() -> bool — Pushes the current transform·alpha (depth 32)
restore() -> bool
saved<R>(f: impl FnOnce() -> R) -> R — save → f → restore
translate(x: f32, y: f32)
scale(sx: f32, sy: f32)
rotate(rad: f32) — Radians, clockwise on screen
alpha(a: f32) — Multiplies into alpha (0..1)
clip<R>(x: f32, y: f32, w: f32, h: f32, f: impl FnOnce() -> R) -> R — Draws f only inside the clip box (box moved by the current transform, clipped outside)…
linear_gradient(x0: f32, y0: f32, x1: f32, y1: f32, a: u32, b: u32) — Linear gradient (from a at local coordinates (x0,y0) to at (x1,y1)…
radial_gradient(cx: f32, cy: f32, r: f32, a: u32, b: u32) — Radial gradient (a at the center, b from radius r outward)
no_gradient()
image_filter(nearest: bool) — Image filtering: `true` = nearest-neighbor (pixel art), default is linear
text_style(line_mul: f32, tracking: f32) — Line spacing multiplier (default 1)·letter spacing (GUI pixels, default 0)
hit(x: f32, y: f32, w: f32, h: f32) -> bool — (Mod screens only) Whether the mouse is inside that box under the current transform·clip
struct Radii(pub [f32; 4]) — Corner radii (top-left·top-right·bottom-right·bottom-left)
Radii::ZERO
Radii::all(r: f32) -> Radii
Radii::new(tl: f32, tr: f32, br: f32, bl: f32) -> Radii
Radii::top(r: f32) -> Radii — Only the top two corners
Radii::bottom(r: f32) -> Radii
rect(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, argb: u32) -> bool — Filled rounded rectangle
stroke(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, width: f32, argb: u32) -> bool — Border
circle(cx: f32, cy: f32, r: f32, argb: u32) -> bool — Filled circle
ring(cx: f32, cy: f32, r: f32, width: f32, argb: u32) -> bool — Ring (outer radius r, thickness width)
arc(cx: f32, cy: f32, r: f32, width: f32, a0: f32, sweep: f32, argb: u32) -> bool — Arc: from start angle a0 sweeping by sweep (radians, 0 = right, + =…
line(x0: f32, y0: f32, x1: f32, y1: f32, width: f32, round: bool, argb: u32) -> bool — Line segment. If `round`, rounded ends, otherwise squared ends
shadow(x: f32, y: f32, w: f32, h: f32, radius: f32, blur: f32, argb: u32) -> bool — Shadow: a rounded box (radius radius) blurred by blur GUI pixels…
blur(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, strength: f32, tint: u32) -> bool — Blurs the game view behind, inside a rounded box
image(handle: i32, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], argb: u32) -> bool — Image (`hud::image_load`·`res::image` handles)
nine(handle: i32, x: f32, y: f32, w: f32, h: f32, insets: [f32; 4], k: f32, argb: u32) -> bool — Nine-slice: image edges `insets` (left·top·right·bottom, in image pixels…
mod align — Text box alignment bits (`Font::draw_box`)
align::{LEFT CENTER RIGHT TOP MIDDLE BOTTOM}
align::ELLIPSIS — If overflowing without wrapping, draws "…"
mod weight — Weight (CSS numeric)
weight::{THIN LIGHT REGULAR MEDIUM SEMIBOLD BOLD BLACK}
struct Metrics { ascent: f32, descent: f32, line_gap: f32, line_height: f32 } — Font metrics (GUI pixels)
struct Size { w: f32, h: f32, lines: u32 } — Result of text size measurement
struct Font(pub i32) — Font uploaded by the mod (handle)
Font::load(bytes: &[u8]) -> Option<Font> — TTF·OTF bytes
Font::load_index(bytes: &[u8], index: u32) -> Option<Font> — The index-th font of a TTC
Font.fallback(other: Font) -> bool — Looks up glyphs missing from this font in `other` (chain up to 5)
Font.metrics(size: f32) -> Option<Metrics>
Font.draw(x: f32, y: f32, size: f32, weight: i32, argb: u32, s: &str) -> f32 — Single-line text (y = top of the line box; glyphs are centered in the line box)
Font.draw_box(x: f32, y: f32, w: f32, h: f32, size: f32, weight: i32, argb: u32, align: u32, s: &str) -> f32 — Boxed text: wraps within width w (at spaces·between CJK characters), aligned by `align`, …
Font.measure(size: f32, weight: i32, max_w: f32, s: &str) -> Size — Measurement (if max_w ≤ 0, no wrapping)
Font.width(size: f32, weight: i32, s: &str) -> f32
mix(a: u32, b: u32, t: f32) -> u32 — Blends a·b by t (0..1) into `0xAARRGGBB`
fade(argb: u32, a: f32) -> u32 — Color with only alpha multiplied
mod ease — Easing functions (t 0..1 → 0..1)
ease::{clamp01 linear in_quad out_quad in_out_quad in_cubic out_cubic in_out_cubic out_quart in_out_sine out_back out_elastic smoothstep exp2 exp approach}
struct Anim { t: f32, secs: f32 } — Animated value oscillating in 0..1 (toggles, hover, etc.)
Anim::new(secs: f32) -> Anim
Anim.step(on: bool, dt: f32) -> f32 — Moves toward 1 if on, otherwise toward 0, by dt
Anim.eased(f: fn(f32) -> f32) -> f32 — Value with easing applied

## v4 — (v4) Common types
struct Vec3 { x: f64, y: f64, z: f64 } — World coordinates (in blocks)
Vec3::ZERO
Vec3::new(x: f64, y: f64, z: f64) -> Vec3
Vec3.add(o: Vec3) -> Vec3
Vec3.sub(o: Vec3) -> Vec3
Vec3.scale(k: f64) -> Vec3
Vec3.length_sq() -> f64
Vec3.lerp(b: Vec3, t: f64) -> Vec3 — from a to b by t (0..1)
Vec3.arr() -> [f64; 3]
struct Argb(pub u32) — `0xAARRGGBB` color
Argb::rgba(r: u8, g: u8, b: u8, a: u8) -> Argb
Argb.alpha() -> u8
Argb.with_alpha(a: u8) -> Argb — changes only the alpha
ok(v: i32) -> Result<i32, ()> — host result rule: ≥ 0 means `Ok(value)`, -1 means `Err(()…
const MAX_TICKS: i32 = 200 — the limit at which the host truncates v4 effect duration (in ticks)

## ver — (abi >= 2) Current connection version
struct GameVersion { protocol: i32, name: String } — connection version
parse(b: &[u8]) -> Option<GameVersion> — `mc.game_version` bytes → version (if fewer than 4 bytes, No…
game() -> GameVersion — current connection version (1.8.9 if the host doesn't know)

## world — (v2) Block reading and world-space drawing
struct BlockState(pub u16) — block state `id<<4 | meta`
BlockState.id() -> u16
BlockState.meta() -> u8
block(x: i32, y: i32, z: i32) -> Option<BlockState>
blocks(x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32) -> Option<Vec<u16>>
height(x: i32, z: i32) -> Option<i32>
line(a: [f64; 3], b: [f64; 3], argb: u32, width: f32)
bbox(min: [f64; 3], max: [f64; 3], argb: u32)
text(x: f64, y: f64, z: f64, argb: u32, s: &str)
