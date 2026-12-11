# API 요약 (모듈별)

`mods-sdk/src` 의 공개 함수를 모듈별로 모은 목록이다. **손으로 쓴 게 아니라 `mods-sdk/sdkdoc.rs` 가 소스에서 뽑는다** (기준 커밋 29d088a8, SDK 0.5.0). 이 파일은 그 출력을 그대로 옮긴 것이고, SDK 가 바뀌면 목록도 다시 뽑아야 한다. 소스와 다르면 소스가 맞다.

읽는 법:

- `## 모듈 [import 모듈] — 설명`. 대괄호가 있으면 호스트의 wasm import 모듈 이름이고, 없으면 `mc`(기본) 이거나 순수 도우미다.
- `Type.method(…)` 는 메서드, `Type::new(…)` 는 연관 함수다. `fn {a b c}` 처럼 중괄호로 묶인 건 이름만 보여 주는 덜 쓰는 모듈이다 (시그니처는 소스).
- 설명 첫머리의 `(v2)`·`(v3)`·`(v4)`·`(v5)`·`(v6)`·`(v7)` 은 그 기능이 들어온 판이다. 어느 abi 로 써야 하는지는 [abi.md](abi.md).
- **측**: `srv*`·`container`·`store`·`body` 는 서버(Umbra) 훅 안에서만, `block`·`item`·`ent`·`ui2`·`fx`·`render`·`anim`·`cam`·`model`·`pose`·`sound`·`draw3` 는 클라에서만 쓴다. `reg`·`net`·`res`·`p4` 는 양쪽이다.

**목록에서 일부러 뺀 것** (`sdkdoc.rs` 의 `SKIP`·`FORBID`): `sys`(호스트 import 선언)·`rt`·`json`(내부 도우미), `compat`(SDK↔ABI 표, [abi.md](abi.md))·`settings`(타입 있는 설정 표, [guides/settings.md](guides/settings.md))·`decl`(콘텐츠 표, [guides/blocks.md](guides/blocks.md)), 그리고 판정을 바꾸거나 입력을 대신하는 쪽이다. `caps`(권한 기능: 이동 배율·히트박스 같은 것)와 `input`(키·클릭 넣기), `ctl::set_hold`·`ctl::action` 은 공개 모드에 쓸 수 없고 사람 심사가 필요하다 ([faq.md](faq.md)). 소스 `mods-sdk/src/caps.rs`·`input.rs`·`ctl.rs` 에 있다.

---

## anim [mc] — (v4) 뼈대 애니메이션
const LAYERS: i32 = 4 — 섞는 층 수 (배우 하나)
mod body — `Actor::body` flags
body::HIDE_VANILLA — 정품 몸(겹층·갑옷·손 아이템 포함)을 그리지 않는다
body::FIRST_PERSON — 내 플레이어면 1인칭에서도 그린다 (머리 뼈는 `super::Actor::fp_hide` 로 숨겨라)
struct Model(pub i32) — 애니 모델 핸들
struct Clip(pub i32) — 클립 번호 (모델 안)
Model::load(bytes: &[u8], tex: i32) -> Option<Model> — .glb (머리 `glTF`) 또는 .bbmodel JSON 바이트를 올…
Model::res(name: &str, tex: i32) -> Option<Model> — 자원 묶음(mc189-res)의 `.glb`·`.bbmodel` 을 올린…
Model.add_clips(bytes: &[u8]) -> Option<u32> — 다른 파일(Bedrock .animation.json · .bbmodel…
Model.clip(name: &str) -> Option<Clip>
Model.clip_len(c: Clip) -> Option<f32> — 클립 길이 (초)
Model.bone(name: &str) -> Option<i32>
Model.free() — 해제 (이 모델의 배우도 사라진다)
struct Actor(pub i32) — 배우 = 모델 하나 + 섞는 층 4개 + 놓을 자리
Actor::new(m: Model) -> Option<Actor>
Actor.play(c: Clip, fade: f32, restart: bool) -> Option<i32> — 크로스페이드 재생 (`fade` 초, 0 = 바로)
Actor.layer(slot: i32, c: Option<Clip>, time: f32, weight: f32, speed: f32) -> bool — 층 직접 쓰기: 시간(초)·가중치 0..=1·배속(0 = 시간 고정)
Actor.time(slot: i32) -> Option<f32> — 층의 지금 시간 (초)
Actor.bone_offset(bone: i32, rot: [f32; 3], pos: [f32; 3]) -> bool — 뼈 덧붙임: 클립 위에 회전(라디안, Z·Y·X)·위치(픽셀)를 더한다
Actor.attach(entity: i32, bone: i32, at: crate::model::Place) -> bool — 플레이어 정품 뼈(`pose::bone::*`, 0..=11)에 붙인다
Actor.body(entity: i32, flags: i32) -> bool — 엔티티 몸 자리(발·몸 방향)에 놓는다
Actor.fp_hide(bone: i32, on: bool) -> bool — 1인칭에서 이 뼈와 그 아래를 숨긴다 (머리 등)
Actor.detach()
Actor.free()

## block [mc_block] — (v5 2단계) 블록 모양
model(name: &str, meta: Option<u8>, model: &str, tex: &str) -> bool

## board — (v2) 사이드바 스코어보드·탭 목록 (호스트가 주는 JSON 을 읽어 …
struct Scoreboard { title: String, lines: Vec<(String, i32)> }
struct TabPlayer { name: String, display: String, ping: i32, gamemode: i32 }
struct Tab { header: String, footer: String, players: Vec<TabPlayer> }
fn {scoreboard tab strip_codes}

## body [mc_srv_body] — (v7) 몸 — 서버 전용 import 모듈 `mc_srv_body`
mod phys — `set_physics` 깃발
phys::FREEZE — 중력·이동·물 밀림·낙하·벽 끼임 피해 끔
phys::NO_PUSH — 남이 못 밀고 남을 안 밂
phys::EVERY_TICK — 추적 패킷 매 틱
phys::KEEP_CHUNK — 이 몹 자리 청크와 둘레 한 칸을 사람이 안 봐도 내리지 않음 (달리는 열차 편성
mod seat — `seat` 깃발
seat::YAW_FOLLOW — 탈것이 돈 만큼 탄 사람 시선도
seat::KEEP_SNEAK — 웅크려도 엔진이 내리지 않음
mod mask — `overlap` mask
mask::{PLAYER MOB OTHER ALL}
struct Input { strafe: f32, forward: f32, jump: bool, sneak: bool, age: u32 } — 탄 사람 입력 (C0C)
set_pos(eid: i32, x: f64, y: f64, z: f64, yaw: f32, pitch: f32) -> bool — 물리 없이 바로 그 자리로 (prev 도 새 자리
set_physics(eid: i32, flags: i32) -> bool
mount(rider: i32, vehicle: i32) -> i32 — 0 성공 / -1 잘못 / -2 다른 사람이 탐
dismount(rider: i32) -> bool
rider(vehicle: i32) -> Option<i32>
vehicle(eid: i32) -> Option<i32> — 이 엔티티(플레이어·몹·정품 엔티티)가 탄 탈것 eid. 안 탔으면 None (EK-01, 호스트 0.46.17 까지는 없음)
set_seat(vehicle: i32, x: f32, y: f32, z: f32, flags: i32) -> bool — 좌석 자리 (탈것 기준, RTM playerPos 와 같은 뜻
input(vehicle: i32) -> Option<Input>
overlap(min: [f64; 3], max: [f64; 3], mask: i32, cap: usize) -> Vec<i32> — 상자에 걸친 엔티티 (최대 `cap`)
push(eid: i32, dx: f64, dy: f64, dz: f64) -> bool
blocked(min: [f64; 3], max: [f64; 3]) -> bool
budget_left_us() -> i32 — 이번 예산 창에 남은 µs (저금 포함)
sound(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — 내 묶음의 `.ogg` 를 그 자리에 (정품 playSoundEffect…
struct Jobs<T> { queue: Vec<T>, margin_us: i32 } — 긴 작업을 여러 틱에 나눠 돌리는 도우미
Jobs.push(t: T)
Jobs.run(mut step: impl FnMut(&mut T) -> bool) -> u32 — 예산 안에서 맨 앞 일부터 `step` 을 부른다

## cam — (v3) 그리기 카메라·반복 소리
mod mode
mode::VANILLA
mode::FOLLOW
mode::SEAT
camera_set(mode: i32, offset: [f32; 3], shake: f32) -> bool
mod set — (eng4) camera_set_flags 깃발: set::CLIP 1 = 옮긴 자리를 벽 앞에서 멈춤
camera_set_flags(mode: i32, offset: [f32; 3], shake: f32, flags: i32) -> bool — (eng4) camera_set + 깃발. CLIP = 눈 → 옮긴 자리로 정품 3인칭 벽 광선(orientCamera 광선 8 개 ±0.1) — 원본 SBW getMaxZoom (탈것 custom3pDistance). 엔진 mc.camera_set2
wheel_take() -> f32 — (eng4) 지난번 뒤로 쌓인 게임 안 마우스 휠 (줄 수, 위 = 양수, 읽으면 0). 화면이 안 열렸을 때 핫바로 가던 휠만
wheel_grab() — (eng4) 이번 프레임 게임 안 휠을 핫바·관전·줌으로 안 보냄 (원본 MouseScrollingEvent 취소, 매 프레임 world 에서). 입력이라 사람 심사
camera_roll(rad: f32, flags: i32) -> bool — (sbwengine) 이번 프레임 그리기 카메라를 시선 축으로 기울인다 (뷰 행렬만, 매 프레임 mc_world 에서, flags 1 = 1인칭 손은 안 기울임)
no_bob(flags: i32) -> bool — (sbwengine) 이번 프레임 정품 걸음 흔들림 끄기 (매 프레임 mc_world 에서). flags `bob::VIEW`(1) = 화면만 · `bob::HAND`(2) = 1인칭 손만 · 둘 다 = 원본 SBW bobView cancel. 맞은 기울기·손 늦게 따라오기·소리·물리는 그대로
frame() -> Frame — (sbwengine) 이번 프레임 보기: eye·feet(보간 f64), yaw·pitch(도), fov_options(설정 도)·fov_world(이번 프레임 세계 FOV 도)·fov_hand(손 FOV 도), partial, valid. mc_world 에서 부르면 이번 프레임 값 (player() 는 한 틱 늦음)
lens(&Lens) -> bool — (sbwengine) 조준경 렌즈 확대 (원본 ScopeLensShader): 화면 원(cx·cy 0..1, r = 화면 높이 비) 안만 mag 배 확대, 매 프레임 mc_world 에서, 전체 4 개. 세계는 ctl::set_zoom(1/√배율) + 렌즈 √배율 이 원본 방식. (6차) cx·cy·r = 읽는 원(원본 LensCenter·LensRadius), 그리는 영역 = dst_cx·dst_cy·dst_r 원 ∩ mask(draw3 flag::LENS_MASK 실루엣) ∩ 읽는 원, world_only = draw3 flag::VIEW·손 그리기 전 화면을 확대 (원본 GeoGunRenderer 순서, 렌즈 안에 총 부품 없음). 엔진 mc.lens2
view_add(dyaw: f32, dpitch: f32, droll: f32) -> bool — (engcli) 이번 프레임 그리기 카메라 각에만 더하기 (도, yaw 양수 오른쪽 · pitch 양수 아래 · roll = camera_roll 쪽, 매 프레임 world 에서, 모드들 합 ±180). 정품 Forge CameraSetup 자리 — 걸음 흔들림·맞은 기울기·1인칭 −0.1·조준·시선 패킷·이름표 방향은 그대로. 화면 흔들림용
camera_abs(pos: [f64; 3], yaw: f32, pitch: f32, roll: f32, flags: i32) -> bool — (sbwengine) 그리기 카메라 통째로 (도, 매 프레임 world, 조준·소리는 그대로, 내 몸 숨김). flags abs::NO_HAND 손 없음 · abs::SHOW_SELF 몸 그림
hide_ent(eid: i32) -> bool — (sbwengine) 이번 프레임 안 그림 (몸·그림자·이름표·든 것), -1 = 나 · ent_hidden(eid) -> bool
sound_loop(name: &str, entity: i32, vol: f32, pitch: f32) -> Option<i32>
sound_loop_stop(h: i32)

## chat — 채팅
show(s: &str)
send(s: &str)

## config — 모드별 설정 (`~/.config/mc189rs/mods/<id>.jso…
get(key: &str) -> Option<String>
set(key: &str, val: &str)

## container [mc_container] — 상자식 인벤토리
mod ev — 컨테이너 훅 사건 (정의 `inventory.hooks` 이름은 괄호 안…
ev::OPEN — 창을 열었다 (`open`)
ev::CLOSE — 창을 닫았다 (`close`)
ev::CHANGED — 칸이 바뀌었다 (`changed`)
ev::TICK — 틱마다 (`tick`)
ev::BUTTON — ---- rtmb 버튼 ---- 창 단추를 눌렀다 (`button`, 정의 `gui.buttons`)
mod side — 면 (그 블록의 어느 면으로 들어가고 나오나)
side::{DOWN UP NORTH SOUTH WEST EAST NONE}
struct Hook { ev: i32, blk: u32, x: i32, y: i32, z: i32, a: i32, b: i32 } — 훅 한 번
struct Draw { blk: u32, x: i32, y: i32, z: i32, left: i32, top: i32, mx: i32, my: i32 } — 클라 창 그리기 한 번 (`container_draw = 함수`): 창 …
struct Stack { id: i32, count: u8, damage: i32, tagged: bool } — 칸 하나
size(x: i32, y: i32, z: i32) -> Option<usize> — 그 자리 인벤토리 칸 수 (정품 상자·화로·호퍼… 도, 큰 상자는 54)
get(x: i32, y: i32, z: i32, slot: usize) -> Option<Stack> — 칸 읽기 (빈칸 None)
set(x: i32, y: i32, z: i32, slot: usize, s: Option<(i32, u8, i32)>) -> bool — 내 컨테이너 칸 쓰기 (None = 비움)
prop(x: i32, y: i32, z: i32, k: u8, v: i16) -> bool — 창 진행값 k 를 v 로 (연 사람에게 S31 로 간다
prop_get(x: i32, y: i32, z: i32, k: u8) -> i32
viewers(x: i32, y: i32, z: i32) -> i32 — 창을 연 사람 수
insert(x: i32, y: i32, z: i32, face: i32, id: i32, count: u8, damage: i32, simulate: bool) -> i32 — 아이템 넣기 (그 컨테이너 규칙 그대로
extract(x: i32, y: i32, z: i32, face: i32, max: u8, simulate: bool) -> Option<Stack> — 꺼내기: 그 면에서 꺼낼 수 있는 첫 칸(태그 없는 것)에서 max 개까…
transfer(from: (i32, i32, i32), f1: i32, to: (i32, i32, i32), f2: i32, max: u8) -> i32 — 옮기기 (태그 그대로): from 의 f1 면 → to 의 f2 면, m…
smelt(id: i32, damage: i32) -> Option<Stack> — 화로 결과 (정품 표 + 모드 화로 조합법)
max_stack(id: i32) -> Option<i32> — 아이템 최대 개수 (없는 아이템 None)
fuel(id: i32, damage: i32) -> i32 — 연료 틱 (정품 getItemBurnTime + 모드 아이템 fuel)
mod ent — (sbwengine) 엔티티에 붙은 상자 (호스트 저장, key = 모드의 안정된 번호, 9×N ≤54, 멀어지거나 엔티티가 사라지면 닫힘). 사건은 h.entity() = (key, eid)
ent::open(player, key, bound_eid, slots, title) -> Option<i32> (≤54, 정품 상자 창) · ent::open_def(player, key, bound, def_json, title) -> Option<i32> (≤102 = cols×rows, 정의 화면 — 블록 inventory JSON 꼴 + gui.player·images) · make · size · get · set · viewers · close · close_for(player, key) (6차: 그 사람만 닫기 — 1/0/-1) · spill(key, x, y, z) · free · (0.5.2 rtmgaps) get_item(key, slot) -> Option<Vec<u8>> (칸 아이템 NBT 통째로, srvdata::slot 형식) · set_item(key, slot, nbt) -> bool (NBT 그대로 쓰기) · open_def 정의에 rules(accept·max·take)

## content — (v3) 콘텐츠 채널 메시지 읽기·쓰기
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

## ctl — (v2) 조작
set_zoom(mul: f32) — FOV 배율 (0.1..1.0, 줌만)
freelook(on: bool) — 카메라만 따로 돌리기 (서버로 가는 시선은 그대로)
stop_sprint() — (engcli) 다음 몸 물리 틱에 내 달리기 끄기 (정품 EntityPlayerSP.setSprinting(false), 그 틱은 달리기 키를 눌러도 안 켜짐, 서버로 STOP_SPRINTING). 계속 끄려면 틱마다. 입력에 닿아 set_hold 처럼 공개 모드는 사람 심사
channel_send(name: &str, data: &[u8]) — 플러그인 채널 보내기
sound(name: &str, vol: f32, pitch: f32) — 내게만 들리는 정품 소리
mod pos_flag — (eng3) set_pos flags: pos_flag::NO_INPUT 1 = 그 틱 이동·점프 키를 안 먹음
set_pos(x: f64, y: f64, z: f64, flags: i32) -> bool — (eng3) 다음 몸 물리 틱 끝에 내 플레이어를 그 자리에 (속도 0, 원본 SBW DeployedWeaponHandler applyOrbit). 서버 모드가 srvdata::allow_client_pos 로 연 공 안에서만, 아니면 false. 입력에 닿아 공개 모드는 사람 심사

## draw3 [mc_draw3] — (v7) 3D 메시 그리기·모델팩
type Mat4 = [f32; 16] — 4×4 행렬 (열 우선)
const IDENTITY
mod flag — 그리기 flags (docs §3.5)
flag::{CULL NORMAL_MODEL ENT_YAW ENT_PITCH FULLBRIGHT NO_SHADE}
flag::ALPHA_CUT — 알파 자르기 a > 0.1 (정품 기본)
flag::ALPHA_OPAQUE — 불투명 픽셀만 (a == 1, RTM 차량 1패스)
flag::ALPHA_BLEND_ONLY — 섞기, a < 1 픽셀만 (RTM AlphaBlend 패스)
flag::ALPHA_BLEND — 섞기 전부
flag::ENT_NEG — draw_ent: 엔티티 yaw·pitch 를 뒤집어 쓴다 (모드가 정품 엔티티에 −각을 보내는 경우, 예: RTM…
flag::HAND — (sbwengine) draw_ent: 그 엔티티의 3인칭 오른손(1.8 LayerHeldItem 자리)에 붙인다 — 「모드가 그림」 아이템을 든…
flag::HAND12 — (sbwengine) HAND 와 같되 1.12 ItemInHandLayer 자리 (renderItemSide 직전)
flag::VIEW — (sbwengine 6) 1인칭 뷰모델: world_only 렌즈가 있으면 렌즈 원천 복사 뒤에 그림 (없으면 평소대로)
flag::LENS_MASK — (sbwengine 6) 렌즈 실루엣: 색 없이 렌즈 마스크에만 (cam::Lens.mask)
flag::OVER_LENS — (sbwengine 7) 렌즈 위: 렌즈 합성 다음·HUD 앞, 깊이 없음, 렌즈가 그린 창 안에서만 (원본 눈금 division)
flag::HEAT — (sbwengine 11) 열화상(pass::THERMAL)에서 뜨겁게: 이 그리기를 열원 마스크에도 (층 0·1 — 총·탈것 엔진 등)
flag::ADD — (eng3) 더하기 섞기 blendFunc(ONE, ONE) (정품 대전된 크리퍼 막·1.20 energySwirl), 깊이 씀, 불투명 다음. 메시 그리기만
flag::ADD_ALPHA — (eng4) 빛 더하기 blendFuncSeparate(SRC_ALPHA, ONE, ONE, ONE), 깊이 안 씀 (원본 SBW 총구 불꽃 MUZZLE_FLASH_TYPE·1.20 lightning), ADD 보다 앞섬, 불투명 다음. 메시 그리기만
ent_hand(eid: i32, kind: i32) -> Option<Mat4> — (sbwengine) 지난 프레임 그 엔티티의 3인칭 오른손 행렬 (엔티티 보간 위치 기준, kind 0 = HAND·1 = HAND12 자리)
mod side — (sbwengine 10) arm 의 팔 고르기: side::RIGHT 0 (renderRightArm) · side::LEFT 1
arm(side: i32, pos: [f64; 3], mat: &Mat4, rot: Option<[f32; 3]>, argb: u32, flags: i32) -> bool — (sbwengine 10) 이번 프레임 **내 1인칭 팔**(내 스킨·가는 팔·소매)을 이 행렬에 (mat = 정품 renderRightArm/1.20 renderRightHand 를 부르는 자리, rot None = 정품 쉬는 자세)
struct SkinInfo { slim, right_sleeve, left_sleeve, hd } — skin_info 결과
skin_info() -> Option<SkinInfo> — (sbwengine 10) 내 스킨 정보 (그림 핸들 = Tex::MY_SKIN)
const Tex::MY_SKIN — (sbwengine 10) 내 스킨 텍스처 (1인칭 팔과 같은 그림, UV 0..1)
block(id: i32, meta: i32, pos: [f64; 3], mat: &Mat4, bright: f32, flags: i32) -> bool — (sbwengine 10) 정품 블록 모델 하나를 이 행렬에 (renderBlockBrightness 자리: 엔진이 Ry(90)·0..1 모델, 색 × bright, 음수 = 그 칸 정품 밝기, 깃발 ENT_YAW·ENT_PITCH·ENT_NEG·FULLBRIGHT, 한 프레임 1024)
block_ent(eid: i32, id: i32, meta: i32, mat: &Mat4, bright: f32, flags: i32) -> bool — (sbwengine 10) block 을 그 엔티티 보간 자리에 (bright 음수 = 정품 Entity.getBrightness, 눈높이 칸)
item(id: i32, meta: i32, pos: [f64; 3], mat: &Mat4, flags: i32) -> bool — (engcli) 정품 아이템 하나를 세계에 (평면 아이템 포함 — RenderEntityItem 의 applyTransform(GROUND) → RenderItem.renderItem 자리, 엔진이 GROUND·S(0.5)·T(−0.5)). 둥실·돌기·3D 모델 S(0.5)·배율은 mat 에. 빛 = 그 자리 칸, 깃발 FULLBRIGHT 만, block 과 합쳐 한 프레임 1024
struct Vertex { pos: [f32; 3], uv: [f32; 2], normal: [f32; 3] } — 정점: 위치·UV·법선
struct Mesh(pub i32) — 메시 핸들
struct Tex(pub i32) — 텍스처 핸들 (`Tex::NONE` = 흰색)
struct Set(pub i32) — 고정 묶음 핸들
struct Pack(pub i32) — 열린 모델팩
struct Model(pub i32) — 읽은 모델 (obj/mqo)
Mesh::new(verts: &[Vertex], idx: &[u32]) -> Option<Mesh> — 삼각형 목록
Mesh.free()
Mesh.info() -> Option<([f32; 6], u32, u32)> — (경계 min·max, 정점 수, 삼각형 수)
Mesh.draw(tex: Tex, pos: [f64; 3], mat: Option<&Mat4>, argb: u32, flags: i32) -> bool — 이번 프레임 그리기 (mc_world 안에서만)
Mesh.draw_ent(eid: i32, tex: Tex, mat: Option<&Mat4>, argb: u32, flags: i32) -> bool — 엔티티의 보간된 그리기 위치에 (flag::ENT_YAW·ENT_PITC…
Mesh.gui(tex: Tex, rect: [f32; 4], mat: &Mat4, argb: u32, flags: i32) -> bool — (sbwengine 11) 모드 화면·HUD 그리기 안 3D: 지금 자리(앞 그림 위·뒤 글 아래)에 GUI 픽셀 행렬로, rect 밖은 잘림, 늘 최대 밝기, 깃발은 알파·CULL·NORMAL_MODEL·NO_SHADE 만, 한 번에 64 개 (원본 VehicleSkinScreen 단추 미리보기)
gui_preview_mat(cx: f32, cy: f32, s: f32) -> Mat4 — (sbwengine 11) 원본 단추 미리보기 행렬 T(cx,cy,80)·S(s,s,−s)·Rx(195°)·Ry(30°) (cy = 단추 아래−20, s = 폭×0.3/max(상자,1))
Tex::NONE
Tex::png(bytes: &[u8], smooth: bool) -> Option<Tex> — PNG (한 변 4096 까지)
Tex.free()
Set::new(mesh: Mesh, tex: Tex, origin: [f64; 3], inst: &[Mat4], flags: i32) -> Option<Set> — 고정 묶음: 원점 + 인스턴스 행렬들 (엔진이 매 프레임 그린다, 밝기도…
Set.free()
Set.visible(on: bool)
ent_name(eid: i32) -> Option<String> — 내 모드 엔티티면 등록 이름 (`모드id:이름`), 아니면 None
packs() -> Vec<String> — 모드 팩 폴더의 zip/jar 이름들
Pack::open(name: &str) -> Option<Pack>
Pack.close()
Pack.find(prefix: &str) -> Vec<String> — prefix 로 시작하는 항목 이름
Pack.read(path: &str) -> Option<Vec<u8>> — 항목 바이트 (64 MiB 까지)
Pack.tex(path: &str, smooth: bool) -> Option<Tex> — 팩 안 PNG 를 바로 텍스처로
Pack.model_async(path: &str, low: bool, smooth: bool) -> Option<i32> — ---- rtmcompat ---- `Pack::model` 을 엔진 뒤…
Pack.tex_async(path: &str, smooth: bool) -> Option<i32> — ---- rtmcompat ---- `Pack::tex` 를 엔진 뒤 스…
Pack.script(path: &str, args: &str) -> Option<String> — ---- rtmcompat ---- 팩 렌더 스크립트(`scripts/……
Pack.model(path: &str, low: bool, smooth: bool) -> Option<Model> — obj/mqo/mqoz → 모델
Model.parts() -> Vec<(String, u32)> — (그룹 이름, 면 수) 파일 순서
Model.materials() -> Vec<String> — 재질 이름 (번호 = 자리)
Model.mesh(names: &[&str], mat: Option<u8>) -> Option<Mesh> — 그룹 이름들(정확히 같은 이름, 비면 전부)·재질(None = 전부) 의…
Model.free()
model_poll(ticket: i32) -> Result<Option<Model>, ()> — ---- rtmcompat ---- 뒤에서 읽는 모델: Ok(Some) …
tex_poll(ticket: i32) -> Result<Option<Tex>, ()> — ---- rtmcompat ---- `Pack::tex_async` 표:…
mul(a: &Mat4, b: &Mat4) -> Mat4 — 열 우선 행렬 곱 a·b
translate(x: f32, y: f32, z: f32) -> Mat4 — 이동 행렬

## ent [mc_ent] — (v5 5단계) 몹 모양
model_json(json: &str) -> bool
model(entity: &str, model: &str, texture: &str, idle: &str, walk: &str) -> bool

## ents — (v2) 엔티티 읽기
entities() -> Vec<EntityV2>
name(id: i32) -> Option<String>
self_id() -> Option<i32>
team(id: i32) -> Option<String> — (sbwengine 11) 그 엔티티(내 id 면 나)의 정품 팀 이름 (S3E 로 받은 팀, Entity.getTeam — 플레이어만, 몹은 정품 클라도 모름). 없으면 None
same_team(a: i32, b: i32) -> bool — (sbwengine 11) 정품 isOnSameTeam: 둘 다 팀이 있고 같은 팀 (SBW SeekTool.IS_FRIENDLY)
bbox(id: i32, interp: bool) -> Option<Aabb> — (sbwengine 9) 정품 getEntityBoundingBox (Aabb { min, max }, w()·h()), interp = 이번 프레임 보간 자리. 없거나 나면 None
pick(origin: [f64; 3], dir: [f64; 3], range: f64, flags: i32) -> Pick — (sbwengine 9) 레이 → 첫 엔티티 (정품 getMouseOver 엔티티 갈래, 테두리 0.1F·큰 화염구 1.0F, 눈이 상자 안 = 0, 거리 1024 까지). Pick::None·Block{dist,hit,face}·Entity{eid,dist,hit}. face = 맞은 면 0 아래·1 위·2 북·3 남·4 서·5 동 (정품 EnumFacing), 옛 호스트(0.46.17 까지)는 pick::FACE_UNKNOWN(255) — `p.face()` 가 Option 으로 준다 (EK-07)
pick_look(range: f64, flags: i32) -> Pick — (sbwengine 9) 이번 프레임 눈·시선(cam::frame)으로 pick. 깃발 pick::BLOCKS·SKIP_VEHICLE·NO_BORDER·INTERP
look_vec(yaw: f32, pitch: f32) -> [f64; 3] — (sbwengine 9) 정품 getVectorForRotation

## ev — ExtendVERSION 쓰기 도우미 (docs/ko/spec/extendv…
const MOD_ID: &str = "extendversion" — ExtendVERSION 모드 id
const F_TABLE: &str = "table" — 배치·기능 표 (답: 줄 단위 글, `Table::parse`)
const F_SOUNDS: &str = "sounds" — 소리 이름 표 (답: 줄 단위 글, `Sounds::parse`)
const FORMAT: u32 = 1 — 표 형식 판 (`ev 1`)
enum Anchor { TopLeft, TopCenter, TopRight, CenterLeft, Center, CenterRight, BottomLeft, BottomCenter, BottomRight } — 화면 기준점 (GUI 배율 적용 뒤 크기 `gw`×`gh` 에서)
Anchor::parse(s: &str) -> Option<Anchor> — 표 글자 (`tl tc tr cl cc cr bl bc br`)
Anchor.origin(gw: u32, gh: u32) -> (i32, i32) — 기준점 좌표
struct Rect { x: i32, y: i32, w: i32, h: i32 } — 화면 위 네모 (왼쪽 위 x,y · 폭 w · 높이 h)
Rect.overlaps(o: &Rect) -> bool
Rect.contains(px: i32, py: i32) -> bool
enum Side { Left, Right, Above, Below } — `Ev::place` 에서 어느 쪽에 붙일지
struct Elem { name: String, anchor: Anchor, dx: i32, dy: i32, w: i32, h: i32 } — 정품 요소 하나 (이름, 기준점, 기준점에서 x·y, 폭·높이)
struct Table { version: String, protocol: i32, fmt: String, has: Vec<String>, elems: Vec<Elem>, nums: Vec<(String, i32)> } — `table` 답: 버전·기능·정품 요소 배치·숫자
Table::parse(s: &str) -> Option<Table> — ```text ev 1 ver 1.12.2 340
Table.has(feature: &str) -> bool
Table.num(key: &str) -> Option<i32>
Table.rect(name: &str, gw: u32, gh: u32) -> Option<Rect> — 정품 요소의 화면 위치 (이 버전에 없는 요소면 None)
Table.place(near: &str, side: Side, w: i32, h: i32, gap: i32, gw: u32, gh: u32) -> Option<Rect> — 정품 요소 `near` 의 `side` 쪽에 `w`×`h` 를 붙이되, …
struct Sounds { same: bool, map: Vec<(String, String)> } — `sounds` 답: 1.8.9 소리 이름 → 이 버전 이름
Sounds::parse(s: &str) -> Option<Sounds> — ```text ev 1 same 0 random.orb entity.ex…
Sounds::get<'a>(&'a self, name: &'a str) -> Option<&'a str> — 1.8.9 소리 이름 → 이 버전 이름 (없는 소리·미확인이면 None)
struct Ev { last_code: Option<u8> } — ExtendVERSION 에 물어 둔 답을 들고 있는 도우미
Ev::new() -> Ev — 만들면서 바로 물어본다 (`init` 에서)
Ev.request() — 다시 묻기 (접속할 때 `Ev::event` 가 알아서 부른다)
Ev.event(ev: &Event<'_>) -> bool — 모드의 `event` 에서 모든 이벤트를 넘긴다
Ev.ready() -> bool — 표를 받았는가
Ev.table() -> Option<&Table>
Ev.version() -> &str — 접속 버전 이름 ("1.12.2"), 아직 모르면 ""
Ev.has(feature: &str) -> bool — 그 버전 정품에 그 기능이 있는가 (`title` · `action_ba…
Ev.rect(name: &str, gw: u32, gh: u32) -> Option<Rect> — 정품 요소 위치 (`hotbar` · `inventory` · `offh…
Ev.place(near: &str, side: Side, w: i32, h: i32, gap: i32, gw: u32, gh: u32) -> Option<Rect> — 정품 요소 옆에 붙이기 (그 버전 정품 요소는 피한다)
Ev::sound<'a>(&'a self, name_189: &'a str) -> Option<&'a str> — 1.8.9 소리 이름 → 지금 버전 이름
Ev.play(name_189: &str, vol: f32, pitch: f32) -> Option<String> — 1.8.9 소리 이름으로 내게만 들리는 소리 (`ctl::sound`)
Ev.text<'a>(s: &'a str) -> &'a str — 글자 서식 맞추기

## fx [mc_fx] — (v4-core) 이펙트
particles(name: &str, at: Vec3, vel: [f32; 3], count: i32, speed: f32) -> Result<i32, ()> — 정품 파티클 `count` 개 (이름은 정품 S2A 이름표: `flame…
particle1(name: &str, at: Vec3, vel: [f32; 3]) -> Result<(), ()> — 파티클 하나 (속도 그대로)
particle_tinted(name: &str, at: Vec3, vel: [f32; 3], color: Argb, scale: f32, life: i32) -> Result<(), ()> — 파티클 하나를 색·크기 배율·수명(틱)까지
sound_at(res: &str, at: Vec3, vol: f32, pitch: f32) -> Result<(), ()> — 모드 묶음(`mc189-res`)의 `.ogg` 를 그 자리에서
sound_ui(res: &str, vol: f32, pitch: f32) -> Result<(), ()> — 모드 묶음의 `.ogg` 를 위치 없이 (내게만
beam_line(a: Vec3, b: Vec3, color: Argb, width: f32, ticks: i32) -> Result<(), ()> — 빔 한 토막: `ticks` 동안 남고 알파가 0 으로 사라진다 (깊이 …
tint(color: Argb, ticks: i32) — 화면 전체 색 (번쩍임)
camera_shake(strength: f32, ticks: i32) — 그리기 카메라 흔들림 0..1 (1 = 각 방향 최대 4픽셀), `tic…
struct Trail { color: Argb, width: f32, ticks: i32, min_step: f64 } — 칼 궤적 같은 꼬리: 점을 넣을 때마다 직전 점과 빔으로 잇는다 (`mc…
Trail::new(color: Argb, width: f32, ticks: i32) -> Trail
Trail.push(p: Vec3) -> bool — 점 하나 더하기
Trail.cut() — 꼬리 끊기 (다음 점부터 새로 시작)

## hud — HUD 2D 그리기 (좌표는 GUI 배율 적용 후 단위)
text(x: f32, y: f32, argb: u32, shadow: bool, s: &str) -> f32 — 글을 그리고 폭을 돌려준다
hide_crosshair() -> bool — (sbwengine 8) 이번 프레임 정품 십자(+ 1.12 공격 표시)를 안 그림. world() 안 = 같은 프레임, hud() 안 = 다음 프레임, 매 프레임 다시 (원본 VehicleCrosshairOverlay)
rect(x0: f32, y0: f32, x1: f32, y1: f32, argb: u32) — 채운 사각형
text_width(s: &str) -> f32 — 글 폭
item(x: i32, y: i32, it: &crate::ItemV2) — (v2) 정품 아이템 그리기 + 개수·내구도 막대 (RenderItem.…
image_load(png: &[u8]) -> Option<i32> — (v2) PNG 를 텍스처로 (모드당 16장, 512×512 이하)
image(handle: i32, x: i32, y: i32, w: i32, h: i32, uv: [f32; 4], argb: u32) — (v2) 텍스처 그리기
part(n: u8) — (HUD 배치 편집) 여기부터 그리는 것은 HUD 조각 `n` (0..=…

## inv — (v2) 내 인벤토리·물약 효과·엔티티 장비 읽기
const SLOTS: usize = 45
const HOTBAR: usize = 36
const ARMOR_HEAD: usize = 5
inventory() -> [ItemV2; SLOTS]
effects() -> Vec<EffectV2>
mod equip_slot
equip_slot::{HAND BOOTS LEGS CHEST HELMET}
equipment(entity_id: i32) -> [ItemV2; 5]

## item [mc_item] — (v5 4단계) 아이템 그림
model(name: &str, tex: &str) -> bool
model_meta(name: &str, damage: u16, tex: &str) -> bool — (0.5.2 itemvar) subtypes 아이템의 손상값별 그림 (없으면 model 그림). 옛 게임(0.5.1 까지)에선 모드 로드 실패
model_bytes(name: &str, damage: Option<u16>, png: &[u8]) -> bool — (0.5.2 rtmgaps) 실행 중 PNG 바이트로 그림 (None = 기본 그림, Some = 종류 그림). 한 장 ≤256 KiB·한 변 ≤512 px·모드 합 ≤16 MiB. 옛 게임에선 모드 로드 실패
mod hand_mode — (sbwengine) hand 값
hand_mode::{ENGINE MOD MOD_ARM}
hand(name: &str, mode: i32) -> bool — (sbwengine) 이 아이템을 손에 들면 엔진 손 그림(1·3인칭)을 끈다 (mc_client_init 안에서)
tooltip_hover() -> Option<String> — (sbwengine 11) 지금(·지난 프레임) 인벤토리 설명이 뜬 아이템 JSON {"id","damage","count","tag"(NBT→JSON)}
tooltip_image(cols, rows, cell, ox, oy, w, h: u32, argb: &[u32]) -> bool — (sbwengine 11) 그 아이템 설명 글 아래 w×h 칸에 cell px 칸 그림 (줄 순서, 알파 0 빈칸 · 원본 DogTag = 16,16,4,5,5,80,80). 한 프레임 늦게
tooltip_image_clear() -> bool — (sbwengine 11) 떼기

## keys — 조작 설정 「모드」 분류에 키 추가
struct KeyId(pub u32)
register(name: &str, default_lwjgl: i32) -> KeyId — 키 등록
is_down(id: KeyId) -> bool — 지금 눌려 있나
mod code — 자주 쓰는 LWJGL 키 코드
code::{W A S D SPACE MOUSE_RIGHT}
code::MOUSE_LEFT — 정품 키바인드 관례: 마우스 버튼 n 은 `-100 + n` (왼쪽 -100, 오른쪽 -99)

## (루트) mc189_mod_sdk:: — mc189rs 모드 SDK
mod sub — `subscribe` 마스크 비트
sub::{TICK HUD CHAT_RECV KEY GUI_OPEN JOIN LEAVE TITLE_SCREEN}
sub::PACKET_IN — (v2) 서버→클라 패킷 읽기 전용 → `crate::Event::PacketIn`
sub::WORLD — (v2) 월드 공간 그리기 → `crate::Mod::world` (`mc_world`)
sub::CHANNEL_RECV — (v2) 플러그인 채널 받기 → `crate::Event::ChannelRecv`
sub::POSE — (v3) 모델 그리기 직전 뼈 자세 → `crate::Event::Pose`
sub::EMOTE — (v3) 서버 치장 이모트 상태 → `crate::Event::Emote`
mod kind — 이벤트 종류 번호 (`mc_event` 의 kind)
kind::{CHAT_RECV KEY GUI_OPEN JOIN LEAVE TITLE_SCREEN PACKET_IN WORLD SCREEN_DRAW SCREEN_MOUSE SCREEN_KEY CHANNEL_RECV SCREEN_CLOSE OPEN_SETTINGS POSE}
kind::MOD_CALL — (v3) 다른 모드가 내 함수를 부름
kind::MOD_REPLY — (v3) 모드끼리 API 의 답
kind::EMOTE — (v3) 서버 치장 이모트 상태
enum Event<'a> { ChatRecv(&'a str), Key { code: i32, down: bool }, GuiOpen(&'a str), Join(&'a str), Leave, TitleScreen, PacketIn { id: u8, body: &'a [u8] }, ScreenDraw { gw: u32, gh: u32, mx: i32, my: i32, partial: f32 }, ScreenMouse { button: i32, down: bool, x: i32, y: i32 }, ScreenKey { code: i32, ch: Option<char> }, ChannelRecv { channel: &'a str, data: &'a [u8] }, ScreenClose, OpenSettings, Pose(pose::Pose), ModCall { caller: &'a str, name: &'a str, data: &'a [u8] }, ModReply { ticket: u32, code: u8, data: &'a [u8] }, Emote { entity: i32, start_tick: u32, looping: bool, name: &'a str } } — 호스트가 `mc_event` 로 주는 이벤트
trait Mod — 모드 본체
Mod::init() -> Self — 로드 직후 1회
Mod.tick() — 20Hz 클라 틱 (`sub::TICK` 구독 시)
Mod.hud(_partial: f32, _gw: u32, _gh: u32) — HUD 그리기 (`sub::HUD` 구독 시)
Mod.event(_ev: Event<'_>) -> bool — 이벤트
Mod.world(_partial: f32) — (v2) 월드 공간 그리기 (`sub::WORLD` 구독 시, `mc_w…
Mod.shutdown() — 종료·모드 끄기 전
Mod.input() — (v6 gameplay, `sub::INPUT` 구독 시) 입력 자리: …
log(msg: &str) — 로그 (stderr `[mod:<id>] …`)
subscribe(mask: u32) — 이벤트 구독 (`sub::*` 비트 OR)
now_ms() -> u64 — 밀리초 시계 (호스트 정의
player() -> PlayerV1 — 내 플레이어 상태
client() -> ClientV1 — 클라 상태 (fps, cps, ping …)

## modapi — (v3) 모드끼리 API
fn {exported}
const MAX_DATA: usize = 16 * 1024 · MAX_EXPORTS: usize = 32 · MAX_NAME: usize = 64 · MAX_DEPTH: usize = 4 · MAX_CALLS_PER_PUMP: usize = 16 · OK: u8 = 0 · E_NO_MOD: u8 = 1 · E_NO_FN: u8 = 2 · E_CYCLE: u8 = 3 · E_DEPTH: u8 = 4 · E_BUDGET: u8 = 5 · E_TOO_BIG: u8 = 6 · E_FAILED: u8 = 7 · E_PERM: u8 = 8
fn {export reply call}
macro mc189_public!("이름", …) — (bug22, 손으로 더함: sdkdoc 은 매크로를 안 뽑는다) 권한 없이 부를 수 있는 공개·읽기 전용 함수 표 (커스텀 섹션 `mc189-public`). [guides/modapi.md](guides/modapi.md#공개-함수-권한-없이-부를-수-있는-함수)

## model — (v3) 모드 모델·치장 붙이기·스킨·커스텀 엔티티 모델
struct Cube { from: [f32; 3], size: [f32; 3], uv: [u16; 2], pivot: [f32; 3], rot: [f32; 3], mirror: bool } — 큐브 하나
Cube::new(from: [f32; 3], size: [f32; 3], uv: [u16; 2]) -> Self
Cube.rotated(pivot: [f32; 3], rot_deg: [f32; 3]) -> Self
Cube.mirrored() -> Self
struct Model { tex: [u16; 2], cubes: Vec<Cube> } — ModelFileV1
const MAX_CUBES: usize = 2048 · MAX_JSON: usize = 256 * 1024
Model::new(tex_w: u16, tex_h: u16) -> Self
Model.cube(c: Cube) -> &mut Self
Model.to_json() -> String
Model.load(tex: i32) -> Option<i32> — 호스트에 올린다 (`tex` = `hud::image_load` 핸들)
load(json: &[u8], tex: i32) -> Option<i32> — ModelFileV1 JSON 바이트를 올린다
free(h: i32) — 모델 해제 (붙인 치장도 떼어진다)
struct Place { offset: [f32; 3], rot: [f32; 3], scale: f32 } — 붙일 자리: 위치(픽셀)·회전(**도**)·배율(0.1..=4 로 잘림)
attach(entity: i32, bone: i32, model: i32, at: Place) -> Option<i32> — 엔티티 `entity` 의 뼈(`pose::bone::*`)에 모델 붙이…
detach(h: i32)
mod skin — `skin_override` 종류
skin::{SKIN CAPE}
skin_override(kind: i32, tex: Option<i32>) -> bool — **내** 스킨·망토 교체 (`tex` = `hud::image_load…
entity_model(kind: i32, model: Option<i32>) -> bool — 커스텀 엔티티 종류(서버가 알려 준 번호)를 그릴 모델

## net [mc_net] — 모드 패킷
const MAX: usize = 32000 — 한 통 최대 바이트
send_to(eid: i32, data: &[u8]) -> Option<i32> — (서버 쪽) eid 플레이어의 이 모드 클라 쪽으로 (-1 = v5 확인…
send(data: &[u8]) -> bool — (클라 쪽) 이 모드 서버 쪽으로

## p4::wire — P4 판 1 공통 바이트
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

## p4 [mc_p4] — P4 동기 전송
fn {is_server call}
energy::{offer offer_simulated extract stored capacity}
item::{insert extract slots}
trait EnergyStorage
EnergyStorage.{stored capacity set_energy offer_limit extract_limit}
trait ItemSlots
ItemSlots.{slots get set_item limit can_extract}
fn {dispatch}

## pose — (v3) 뼈 자세 덮어쓰기와 이모트
mod bone
bone::{HEAD BODY RIGHT_ARM LEFT_ARM RIGHT_LEG LEFT_LEG HEAD_OVERLAY BODY_OVERLAY RIGHT_ARM_OVERLAY LEFT_ARM_OVERLAY RIGHT_LEG_OVERLAY LEFT_LEG_OVERLAY CAPE}
struct Bone { rot: [f32; 3], pos: [f32; 3] } — rot 는 덮어씀, **pos 는 정품 회전점에 더할 오프셋 (픽셀, 0 = 그대로)**
struct Pose { entity: i32, kind: u16, flags: u16, limb_swing: f32, limb_swing_amount: f32, age: f32, head_yaw: f32, head_pitch: f32, swing: f32 }
Pose::SIZE
Pose::FLAG_SNEAK
Pose::FLAG_SPRINT
Pose::FLAG_ON_GROUND
Pose::FLAG_SWINGING
Pose::FLAG_USING
Pose::FLAG_CAPE
Pose::FLAG_SLIM — (sbwengine) 가는 팔(알렉스) 플레이어
Pose::{from_bytes}
Pose.{has is_player slim}
fn {set emote_play sin cos biped biped_pivots sqrt} — biped 의 pos 는 0 (set 에 그대로), 절대 회전점은 biped_pivots

## reg [mc_reg] — (v5) 등록
entity_def(json: &str) -> Option<u32> — (5단계) 몹 하나를 정의 JSON 으로 등록
block_def(json: &str) -> Option<u32> — 블록 하나를 정의 JSON 으로 등록 (2단계)
block(name: &str) -> Option<u32> — 블록 하나 등록
item(name: &str) -> Option<u32> — 아이템 하나 등록
item_def(json: &str) -> Option<u32> — 아이템 하나를 정의 JSON 으로 등록 (4단계: 최대 개수·내구도·도구…
recipe(json: &str) -> Option<u32> — 조합법 하나 (4단계: `shaped`·`shapeless`·`smelt…
creative_tab(json: &str) -> Option<u32> — 크리에이티브 탭 하나를 낸다 (`mc_common_init` 안)
item_alias(json: &str) -> Option<u32> — 옛 아이템 이름 별칭 하나 (`mc_common_init` 안, 0.5.2) — 서버가 세계를 읽을 때 바꾼다

## render [mc_render] — (v4) 렌더
mod pass — 효과 이름 (모드 import `post_pass` 와 셰이더 팩 `en…
pass::{BLOOM VIGNETTE LUT FOG WATER DYN_LIGHT SHADOW THERMAL}
mod uniform — uniform 이름 (docs/ko/spec/mods-v4-render.md…
uniform::{BLOOM_STRENGTH BLOOM_THRESHOLD BLOOM_KNEE VIGNETTE_STRENGTH VIGNETTE_SOFTNESS LUT_MIX SATURATION CONTRAST BRIGHTNESS FOG_STRENGTH FOG_START FOG_END WATER_STRENGTH WATER_LEVEL WATER_RIPPLE LIGHT_STRENGTH SHADOW_STRENGTH THERMAL_PIXEL THERMAL_NOISE THERMAL_VIGNETTE}
mod kind — 엔티티 종류 번호
kind::mob(t: u8) -> i32 — Spawn Mob type (정품 1.8: 50 크리퍼 … 120 주민)
kind::object(t: u8) -> i32 — Spawn Object type (2 아이템, 10 마인카트 …)
kind::{PLAYER}
set_pass(name: &str, on: bool) -> Result<(), ()> — 후처리 효과 켜기/끄기
set_uniform(name: &str, v: f32) -> Result<(), ()> — 후처리 uniform
thermal_filter(kinds: &[i32], ids: &[i32]) -> Result<(), ()> — (sbwengine 11) 열화상(pass::THERMAL, 원본 ScopeThermalRenderer) 열원 고르기: 둘 다 비면 플레이어+몹, kinds = kind 번호만, ids = 그 엔티티는 늘 (각 64 개). 투명 엔티티는 빠짐. uniform THERMAL_PIXEL 1.5·NOISE 0.09·VIGNETTE 0.9
enabled() -> bool — 후처리 효과가 하나라도 켜져 있나 (모드 여럿이면 그중 하나라도)
block_model(id: u16, meta: Option<u8>, model_json: &[u8], tex: &str) -> Result<(), ()> — 블록 id:meta 의 모델을 v3 ModelFileV1 JSON 으로 …
entity_model(kind: i32, model_json: &[u8], image: i32) -> Result<(), ()> — 엔티티 종류의 모델을 v3 ModelFileV1 JSON + `image…
entity_anim(kind: i32, anim: i32) -> Result<(), ()> — 엔티티 종류의 모델을 v4 anim 모델(`anim_load` 핸들)로 …
light(at: Vec3, color: Argb, radius: f32, ticks: i32) -> Result<(), ()> — 동적 조명 하나를 `ticks` 동안

## res — (v3) 자원 묶음 `mc189-res`
const MAX_ENTRIES: usize = 512 · MAX_TOTAL: usize = 8 <<20 · MAX_NAME: usize = 64
fn {image model valid_name bundle_len bundle}

## sound [mc_sound] — (v7) 모드 소리
play_at(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — 그 자리에서 한 번
play_ui(name: &str, vol: f32, pitch: f32) -> bool — 위치 없이 (UI 소리처럼)
play_tail_at(name, x, y, z, vol, pitch) -> bool · play_tail_ui(name, vol, pitch) -> bool — (sbwengine) 꼬리 소리 (반사음·잔향): 모드 소리 96 칸(정품 28 과 따로)이 차면 먼저 끊기고 보통 소리를 밀어내지 않음. 초당 160 공용
struct Loop(pub i32) — 반복 소리 핸들
loop_on(name: &str, eid: i32, vol: f32, pitch: f32) -> Option<Loop> — 엔티티를 따라가는 반복 (없어지면 멈춤)
loop_at(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> Option<Loop> — 자리에 박힌 반복
Loop.set(x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — 자리·음량·피치 바꾸기 (엔티티를 따라가는 반복이면 자리는 무시)
Loop.stop() -> bool
register(name: &str, ogg: &[u8]) -> bool — ---- rtmpack ---- 모드가 읽은 ogg 바이트를 이름 `pa…

## srv [mc_srv] — (v5) 서버 전용
log(s: &str)
file_read(path: &str, out: &mut [u8]) -> Option<usize>
file_write(path: &str, data: &[u8]) -> Result<(), ()>

## srvblock [mc_srv_block] — (v5 3단계) 블록 동작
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
struct Hook { ev: i32, blk: u32, x: i32, y: i32, z: i32, meta: u8, a: i32, b: i32 } — 훅 한 번의 내용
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

## srvdata [mc_srv_data] — 서버 상태 읽기·쓰기
block_at(x: i32, y: i32, z: i32) -> i32
set_block_at(x: i32, y: i32, z: i32, state: u16, notify: bool) -> bool
tile(x: i32, y: i32, z_: i32) -> Option<Vec<u8>>
tile_set(x: i32, y: i32, z_: i32, nbt: &[u8]) -> bool
mod mask
mask::{PLAYER MOB OTHER ALL}
near_entities(x: f64, y: f64, z_: f64, r: f64, mask: i32) -> Vec<i32>
struct Info { kind: i32, on_ground: bool, alive: bool, invulnerable: bool, sneaking: bool, x: f64, y: f64, z: f64, mx: f64, my: f64, mz: f64, yaw: f32, pitch: f32, health: f32, max_health: f32, width: f32, height: f32, hurt_time: i32, fire: i32 } — 엔티티 정보 (96 바이트 표의 앞부분)
entity(eid: i32) -> Option<Info>
entity_type(eid: i32) -> Option<String>
entity_nbt(eid: i32) -> Option<Vec<u8>>
entity_nbt_merge(eid: i32, nbt: &[u8]) -> bool
summon(kind: &str, x: f64, y: f64, z_: f64, nbt: &[u8]) -> Option<i32>
kill_silent(eid: i32) -> bool — (eng4) 화살·경험치 구슬도 지움 (PROJECTILE_HIT 안에서 그 화살이면 맞힘·이동 없이 끝)
teleport_to(eid: i32, x: f64, y: f64, z_: f64, yaw: f32, pitch: f32) -> bool
set_motion(eid: i32, mx: f64, my: f64, mz: f64) -> bool
reset_hurt_resist(eid: i32) -> bool
set_fire_ticks(eid: i32, ticks: i32) -> bool — (eng3) 화살에도 (불화살: 맞은 대상 5초 · (eng4) 불화살이 TNT 에 닿으면 점화). (eng4) PROJECTILE_HIT 사건 안에서도 그 화살의 entity().fire 가 보이고 바꿀 수 있다
set_fall_distance(eid: i32, d: f32) -> bool
absorption(eid: i32) -> Option<f32>
set_absorption(eid: i32, v: f32) -> bool
hurt(eid: i32, amount: f32, src: i32, by: i32) -> bool
allow_client_pos(player: i32, x: f64, y: f64, z_: f64, r: f32) -> bool — (eng3) 그 플레이어 클라에 가운데·반지름 r(≤ 4, 0 = 닫음) 공 안 ctl::set_pos 허락
heal_entity(eid: i32, amount: f32) -> bool
potion(eid: i32, id: i32, secs: i32, amp: i32, hide_particles: bool) -> bool
potion_ticks(eid: i32, id: i32, ticks: i32, amp: i32, hide_particles: bool) -> bool — (sbwengine 7) 정품 PotionEffect 틱 그대로 (20 틱 = 1 초), ticks 0 = 지우기
effects(eid: i32) -> Option<Vec<Effect>> — (sbwengine 8) 걸린 효과 id 순 (Effect { id, ticks 남은 틱, amp, ambient, particles }), 플레이어·몹, 산 것 아니면 None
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
team_of(eid: i32) -> Option<String> — (sbwengine 11) 정품 Entity.getTeam (플레이어 = 이름, 몹 = UUID 로 찾음). 팀 없음·없는 엔티티 = None
same_team(a: i32, b: i32) -> Option<bool> — (sbwengine 11) 정품 isOnSameTeam (1.20 isAlliedTo). 한쪽이라도 팀 없음 = false, 없는 엔티티 = None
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

## srvent [mc_srv_ent] — (v5 5단계) 몹 동작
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

## srvevent [mc_srv_event] — 이벤트 버스
const PRE: i32 = 1 · POST: i32 = 2
mod kind — 사건 종류
kind::JOIN — [eid] data=이름 (POST 만)
kind::QUIT — [eid] data=이름 (POST 만)
kind::CHAT — [eid] data=글 ✎
kind::COMMAND — [eid] data=명령 줄 (`/` 없이)
kind::MOVE — [eid, fx,fy,fz, tx,ty,tz, yaw, pitch]
kind::INTERACT_BLOCK — [eid, x,y,z, face, 든 id, count, damage, 든 칸]
kind::INTERACT_ENTITY — [eid, target, action(0 쓰기 1 때리기 2 쓰기-자리)]
kind::BLOCK_BREAK — [eid, x,y,z, state]
kind::BLOCK_PLACE — [eid, x,y,z, 놓을 state, 누른 면 쪽 dx,dy,dz]
kind::ENTITY_DAMAGE — [eid, 1 플레이어/2 몹, src, by, amount ✎, (POST) 맞은 뒤 체력]
kind::ENTITY_DEATH — [eid, 1/2, x,y,z] data=종류 (POST 만)
kind::ENTITY_SPAWN — [eid, x,y,z] data=종류
kind::ITEM_USE — [eid, 든 칸, id, count, damage]
kind::ITEM_DROP — [eid, id, count, damage, 통째(1)]
kind::ITEM_PICKUP — [eid, 아이템 eid, id, count, damage]
kind::INV_CLICK — [eid, window, slot, button, mode, action]
kind::CHUNK_LOAD — [cx, cz, 새로 만듦(1)] (POST 만)
kind::CHUNK_POPULATE — [cx, cz] — 정품 populate(꾸미기) 뒤 (POST 만)
kind::TICK_START — [틱] (POST 만)
kind::TICK_END — [틱] (POST 만)
kind::PROJECTILE_HIT — [화살 eid, 쏜 eid, 맞은 eid(-1), bx,by,bz, 1 엔티티/2 블록]
kind::EXPLOSION — [주인 eid(TNT=점화자), x,y,z, size, 부수기 ✎(0/1), 일으킨 eid] list=부서질 칸 ✎(부분집합)
kind::CMD_RUN — (구독 없이 이 모드에만) [eid, 내 명령 번호] data=인수 줄
kind::CMD_COMPLETE — (구독 없이 이 모드에만) [eid, 내 명령 번호] data=지금까지 친 줄 (`/` 없이, 명령 이름 포함)
kind::NET_RECV — (구독 없이 이 모드에만) [eid] data=클라 쪽이 보낸 바이트 (mc_net)
struct Event { kind: i32, phase: i32, cancellable: bool, cancelled: bool, nums: Vec<f64>, data: Vec<u8>, list: Vec<(i32, i32, i32)> } — 한 사건 (Umbra 가 준 바이트를 푼 것)
Event.num(k: usize) -> f64
Event.int(k: usize) -> i32
Event.text() -> &str
Event.is_pre() -> bool
Event::decode(b: &[u8]) -> Option<Event> — 바이트 → 사건 (event.rs Event::encode 꼴)
subscribe(k: i32, phases: i32, priority: i32) -> bool — 구독 (phases = PRE|POST 비트, PRE 가 없는 종류는 P…
unsubscribe(k: i32)
current() -> Option<Event> — 지금 사건 (매크로가 `event` 함수에 넘겨 준다
cancel(on: bool) -> bool — 막기 / 풀기 (PRE 만)
set_num(k: usize, v: f64) -> bool — ✎ 숫자 칸 고치기
set_text(v: &str) -> bool — ✎ 글 고치기 (CHAT, 256 바이트까지)
set_list(keep: &[(i32, i32, i32)]) -> bool — ✎ 칸 목록 고치기 (EXPLOSION
suggest(v: &str) -> bool — 탭 완성 답 (CMD_COMPLETE 안에서만)
args(e: &Event) -> Vec<String> — 내 명령 인수를 빈칸으로 나눔

## srvitem [mc_srv_item] — (v5 4단계) 아이템 동작
mod ev
ev::USE
ev::HIT_ENTITY
ev::USE_ON_BLOCK
ev::USING
ev::CRAFT — (eng3) 이 아이템이 결과인 조합이 맞을 때 (`craft`)
struct Hook { ev: i32, item: u32, eid: i32, x: i32, y: i32, z: i32, c: i32, damage: i32 } — 훅 한 번의 내용
held(eid: i32) -> Option<(i32, u8, i32)>
damage_held(eid: i32, n: i32) -> bool
consume_held(eid: i32, n: i32) -> i32
give(eid: i32, item: i32, count: u8, meta: i32) -> bool
num(name: &str) -> Option<i32>
craft_slot(slot: i32) -> Option<(i32, u8, i32)> — (eng3) craft 훅 안에서 조합칸 하나 (아이템, 개수, 손상값)
craft_nbt(slot: i32) -> Option<Vec<u8>> — (eng3) craft 훅 안에서 그 칸 NBT tag
craft_out(damage: Option<i32>) -> i32 — (eng3) craft 훅 돌려줄 값 (Some(d) = 손상값 d · None = 결과 없음 · 0 = 그대로)

## srvpack [mc_srv_pack] — (rtmpack, v7) 서버 모드 팩 읽기
packs() -> Vec<String> — 서버 팩 폴더의 zip/jar 이름 (정렬)
struct Pack(pub i32) — 열린 팩 (동시에 8 개까지)
Pack::open(name: &str) -> Option<Pack>
Pack.close()
Pack.find(prefix: &str) -> Vec<String> — prefix 로 시작하는 항목 이름
Pack.read(path: &str) -> Option<Vec<u8>> — 항목 바이트 (64 MiB 까지)

## store [mc_store] — 모드 키-값 저장소
get(key: &[u8]) -> Option<Vec<u8>> — 값 읽기 (없으면 None)
set(key: &[u8], val: &[u8]) -> Result<(), ()> — 값 쓰기
del(key: &[u8]) -> bool — 지우기 (없던 키면 false)
keys(prefix: &[u8]) -> Vec<Vec<u8>> — 접두사로 시작하는 키 (정렬 순서)
used() -> usize — 쓴 바이트 (키+값 합)
quota() -> usize — 한도 (바이트)

## (루트 타입)
struct PlayerV1 { x: f64, y: f64, z: f64, yaw: f32, pitch: f32, health: f32, max_health: f32, food: i32, xp_level: i32, xp_progress: f32, gamemode: u8, on_ground: u8, sprinting: u8, sneaking: u8, held_item_id: i16, held_slot: u8, ext: u8, held_damage: i16, _pad: [u8; 2] } — 내 플레이어 (64바이트, 리틀엔디언 고정 레이아웃). (0.5.2 rtmgaps) held() -> Option<(u8, i16)> = 든 핫바 칸·손상값 (옛 게임 None, 권한 묶음 없음)
struct ClientV1 { fps: u32, cps_left: u32, cps_right: u32, ping_ms: i32, gui_scale: u32, server_addr_len: u32, flags: u32, _reserved: u32 } — 클라 상태 (32바이트, 리틀엔디언 고정 레이아웃)
ClientV1::FLAG_IN_WORLD
ClientV1::FLAG_GUI_OPEN
ClientV1::FLAG_MULTIPLAYER
ClientV1::FLAG_HUD_EDIT — HUD 배치 편집기가 열려 있다
ClientV1::FLAG_THIRD_PERSON — ---- RTM-B ---- 3인칭 시점
ClientV1.in_world() -> bool
ClientV1.gui_open() -> bool
ClientV1.multiplayer() -> bool
ClientV1.hud_editing() -> bool
ClientV1.third_person() -> bool — ---- RTM-B ---- 3인칭인가
ClientV1::FLAG_HIDE_GUI · ClientV1.hide_gui() -> bool — (engcli) F1 GUI 숨김 (정품 hideGUI). 정품 renderHand 는 이때 1인칭 손을 안 그린다 — 모드가 draw3 로 그리는 1인칭 그림도 끌 것 (flag::VIEW 그리기·draw3::arm 은 엔진이 뺌)
struct ItemV2 { id: i16, count: u8, ench: bool, damage: i16, max_damage: i16 } — 아이템 한 칸 (8바이트)
ItemV2::SIZE
ItemV2::from_bytes(b: &[u8]) -> Self
ItemV2.is_empty() -> bool
struct EffectV2 { id: u8, amplifier: u8, duration_ticks: i32, ambient: bool, particles: bool } — 물약 효과 하나 (8바이트)
EffectV2::SIZE
EffectV2::from_bytes(b: &[u8]) -> Self
struct EntityV2 { id: i32, kind: u16, flags: u16, x: f64, y: f64, z: f64, yaw: f32, pitch: f32, head_yaw: f32, health: f32, max_health: f32 } — 엔티티 하나 (52바이트)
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
EntityV2.is_mob() -> bool — 몹(살아 있는 것)
EntityV2.has(flag: u16) -> bool

## ui — (v2) 모드 설정 화면
open(id: u32) — 모드 화면 열기 (`id` 는 모드가 정한 화면 번호)
close() — 이 모드가 연 화면을 닫는다 (Esc 와 같음 → `crate::Even…
button(x: i32, y: i32, w: i32, h: i32, label: &str) -> bool — 정품 GuiButton 모양 버튼
slider(x: i32, y: i32, w: i32, h: i32, label: &str, value: f32) -> f32 — 정품 GuiSlider 모양 슬라이더

## ui2 [mc_ui2] — (v6) 자유 그리기
time() -> f64 — 게임 시작부터 초 (애니메이션 시계)
dt() -> f32 — 이 모드의 지난 같은 그리기(HUD 는 HUD 끼리, 화면은 화면끼리)부…
save() -> bool — 지금 변환·알파를 쌓는다 (깊이 32)
restore() -> bool
saved<R>(f: impl FnOnce() -> R) -> R — save → f → restore
translate(x: f32, y: f32)
scale(sx: f32, sy: f32)
rotate(rad: f32) — 라디안, 화면에서 시계 방향
alpha(a: f32) — 알파에 곱한다 (0..1)
clip<R>(x: f32, y: f32, w: f32, h: f32, f: impl FnOnce() -> R) -> R — 자르기 상자 안에서만 f 를 그린다 (지금 변환으로 옮긴 상자, 바깥 자…
linear_gradient(x0: f32, y0: f32, x1: f32, y1: f32, a: u32, b: u32) — 선형 그라데이션 (지역 좌표 (x0,y0) 에서 a, (x1,y1) 에서…
radial_gradient(cx: f32, cy: f32, r: f32, a: u32, b: u32) — 원형 그라데이션 (가운데 a, 반지름 r 에서 b)
no_gradient()
image_filter(nearest: bool) — 그림 거르기: `true` = 가장 가까운 점(픽셀 아트), 기본은 선형
text_style(line_mul: f32, tracking: f32) — 줄 간격 배율(기본 1)·자간(GUI 픽셀, 기본 0)
hit(x: f32, y: f32, w: f32, h: f32) -> bool — (모드 화면에서만) 지금 변환·자르기에서 마우스가 그 상자 안인가
struct Radii(pub [f32; 4]) — 모서리 반지름 (왼위·오위·오아래·왼아래)
Radii::ZERO
Radii::all(r: f32) -> Radii
Radii::new(tl: f32, tr: f32, br: f32, bl: f32) -> Radii
Radii::top(r: f32) -> Radii — 위 두 모서리만
Radii::bottom(r: f32) -> Radii
rect(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, argb: u32) -> bool — 채운 둥근 사각형
stroke(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, width: f32, argb: u32) -> bool — 테두리
circle(cx: f32, cy: f32, r: f32, argb: u32) -> bool — 채운 원
ring(cx: f32, cy: f32, r: f32, width: f32, argb: u32) -> bool — 고리 (바깥 반지름 r, 굵기 width)
arc(cx: f32, cy: f32, r: f32, width: f32, a0: f32, sweep: f32, argb: u32) -> bool — 호: 시작각 a0 에서 sweep 만큼 (라디안, 0 = 오른쪽, + =…
line(x0: f32, y0: f32, x1: f32, y1: f32, width: f32, round: bool, argb: u32) -> bool — 선분. `round` 면 둥근 끝, 아니면 자른 끝
shadow(x: f32, y: f32, w: f32, h: f32, radius: f32, blur: f32, argb: u32) -> bool — 그림자: 둥근 상자(반지름 radius)를 blur GUI 픽셀만큼 번진…
blur(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, strength: f32, tint: u32) -> bool — 뒤 게임 화면을 흐려 둥근 상자 안에
image(handle: i32, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], argb: u32) -> bool — 그림 (`hud::image_load`·`res::image` 핸들)
nine(handle: i32, x: f32, y: f32, w: f32, h: f32, insets: [f32; 4], k: f32, argb: u32) -> bool — 아홉 조각: 그림 가장자리 `insets` (왼·위·오·아래, 그림 픽셀…
mod align — 글 상자 정렬 비트 (`Font::draw_box`)
align::{LEFT CENTER RIGHT TOP MIDDLE BOTTOM}
align::ELLIPSIS — 줄을 바꾸지 않고 넘치면 「…」
mod weight — 굵기 (CSS 숫자)
weight::{THIN LIGHT REGULAR MEDIUM SEMIBOLD BOLD BLACK}
struct Metrics { ascent: f32, descent: f32, line_gap: f32, line_height: f32 } — 글꼴 재기 (GUI 픽셀)
struct Size { w: f32, h: f32, lines: u32 } — 글 크기 재기 결과
struct Font(pub i32) — 모드가 올린 글꼴 (핸들)
Font::load(bytes: &[u8]) -> Option<Font> — TTF·OTF 바이트
Font::load_index(bytes: &[u8], index: u32) -> Option<Font> — TTC 면 index 번째 글꼴
Font.fallback(other: Font) -> bool — 이 글꼴에 없는 글자를 `other` 에서 찾는다 (사슬 최대 5)
Font.metrics(size: f32) -> Option<Metrics>
Font.draw(x: f32, y: f32, size: f32, weight: i32, argb: u32, s: &str) -> f32 — 한 줄 글 (y = 줄 상자 위, 글자는 줄 상자 가운데)
Font.draw_box(x: f32, y: f32, w: f32, h: f32, size: f32, weight: i32, argb: u32, align: u32, s: &str) -> f32 — 상자 글: 폭 w 에서 줄바꿈(공백·한자 사이), `align` 정렬, …
Font.measure(size: f32, weight: i32, max_w: f32, s: &str) -> Size — 재기 (max_w ≤ 0 이면 줄바꿈 없음)
Font.width(size: f32, weight: i32, s: &str) -> f32
mix(a: u32, b: u32, t: f32) -> u32 — a·b 를 t (0..1) 로 섞은 `0xAARRGGBB`
fade(argb: u32, a: f32) -> u32 — 알파만 곱한 색
mod ease — 이징 함수 (t 0..1 → 0..1)
ease::{clamp01 linear in_quad out_quad in_out_quad in_cubic out_cubic in_out_cubic out_quart in_out_sine out_back out_elastic smoothstep exp2 exp approach}
struct Anim { t: f32, secs: f32 } — 0..1 을 오가는 애니메이션 값 (토글·호버 등)
Anim::new(secs: f32) -> Anim
Anim.step(on: bool, dt: f32) -> f32 — on 이면 1 쪽, 아니면 0 쪽으로 dt 만큼
Anim.eased(f: fn(f32) -> f32) -> f32 — 이징을 먹인 값

## v4 — (v4) 공통 타입
struct Vec3 { x: f64, y: f64, z: f64 } — 월드 좌표 (블록 단위)
Vec3::ZERO
Vec3::new(x: f64, y: f64, z: f64) -> Vec3
Vec3.add(o: Vec3) -> Vec3
Vec3.sub(o: Vec3) -> Vec3
Vec3.scale(k: f64) -> Vec3
Vec3.length_sq() -> f64
Vec3.lerp(b: Vec3, t: f64) -> Vec3 — a 에서 b 로 t (0..1)
Vec3.arr() -> [f64; 3]
struct Argb(pub u32) — `0xAARRGGBB` 색
Argb::rgba(r: u8, g: u8, b: u8, a: u8) -> Argb
Argb.alpha() -> u8
Argb.with_alpha(a: u8) -> Argb — 알파만 바꾼다
ok(v: i32) -> Result<i32, ()> — 호스트 결과 규칙: ≥ 0 이면 `Ok(값)`, -1 이면 `Err(()…
const MAX_TICKS: i32 = 200 — 호스트가 v4 이펙트 길이를 자르는 한도 (틱)

## ver — (abi >= 2) 지금 접속 버전
struct GameVersion { protocol: i32, name: String } — 접속 버전
parse(b: &[u8]) -> Option<GameVersion> — `mc.game_version` 바이트 → 버전 (4바이트 미만이면 No…
game() -> GameVersion — 지금 접속 버전 (호스트가 모르면 1.8.9)

## world — (v2) 블록 읽기와 월드 공간 그리기
struct BlockState(pub u16) — 블록 상태 `id<<4 | meta`
BlockState.id() -> u16
BlockState.meta() -> u8
block(x: i32, y: i32, z: i32) -> Option<BlockState>
blocks(x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32) -> Option<Vec<u16>>
height(x: i32, z: i32) -> Option<i32>
line(a: [f64; 3], b: [f64; 3], argb: u32, width: f32)
bbox(min: [f64; 3], max: [f64; 3], argb: u32)
text(x: f64, y: f64, z: f64, argb: u32, s: &str)
