# API 要約（モジュール別）

`mods-sdk/src` の公開関数をモジュール別にまとめた一覧です。**手で書いたものではなく `mods-sdk/sdkdoc.rs` がソースから抽出します**（基準コミット 29d088a8、SDK 0.5.0）。このファイルはその出力をそのまま写したもので、SDK が変われば一覧も再抽出が必要です。ソースと異なる場合はソースが正です。

読み方：

- `## モジュール [import モジュール] — 説明`。角括弧があればホストの wasm import モジュール名で、なければ `mc`（デフォルト）か純粋なヘルパーです。
- `Type.method(…)` はメソッド、`Type::new(…)` は関連関数です。`fn {a b c}` のように波括弧で束ねられているのは名前だけを示す使用頻度の低いモジュールです（シグネチャはソース参照）。
- 説明冒頭の `(v2)`·`(v3)`·`(v4)`·`(v5)`·`(v6)`·`(v7)` はその機能が入った版です。どの abi で書くべきかは [abi.md](abi.md) を参照してください。
- **側**：`srv*`・`container`・`store`・`body` はサーバー（Umbra）のフックの中でだけ、`block`・`item`・`ent`・`ui2`・`fx`・`render`・`anim`・`cam`・`model`・`pose`・`sound`・`draw3` はクライアントでだけ使います。`reg`・`net`・`res`・`p4` は両側です。

**一覧から意図的に除外したもの**（`sdkdoc.rs` の `SKIP`·`FORBID`）: `sys`（ホスト import 宣言）·`rt`·`json`（内部ヘルパー）、`compat`（SDK↔ABI 表、[abi.md](abi.md)）·`settings`（型付き設定表、[guides/settings.md](guides/settings.md)）·`decl`（コンテンツ表、[guides/blocks.md](guides/blocks.md)）、そして判定を変えたり入力を代替したりする側のものです。`caps`（権限機能：移動倍率·ヒットボックスなど）と `input`（キー·クリック入力）、`ctl::set_hold`·`ctl::action` は公開モッドには使えず、人間の審査が必要です（[faq.md](faq.md)）。ソースは `mods-sdk/src/caps.rs`·`input.rs`·`ctl.rs` にあります。

---

## anim [mc] —（v4）スケルトンアニメーション
const LAYERS: i32 = 4 — ブレンド層の数（アクター 1 体分）
mod body — `Actor::body` flags
body::HIDE_VANILLA — バニラの体（重ね層·防具·手持ちアイテム含む）を描画しない
body::FIRST_PERSON — 自分のプレイヤーなら一人称でも描画する（頭ボーンは `super::Actor::fp_hide` で隠すこと）
struct Model(pub i32) — アニメモデルハンドル
struct Clip(pub i32) — クリップ番号（モデル内）
Model::load(bytes: &[u8], tex: i32) -> Option<Model> — .glb（頭部 `glTF`）または .bbmodel JSON バイトを読み込…
Model::res(name: &str, tex: i32) -> Option<Model> — リソースバンドル（mc189-res）の `.glb`·`.bbmodel` を読み込…
Model.add_clips(bytes: &[u8]) -> Option<u32> — 別ファイル(Bedrock .animation.json · .bbmodel…
Model.clip(name: &str) -> Option<Clip>
Model.clip_len(c: Clip) -> Option<f32> — クリップ長（秒）
Model.bone(name: &str) -> Option<i32>
Model.free() — 解放（このモデルのアクターも消える）
struct Actor(pub i32) — アクター = モデル 1 つ + ブレンド層 4 つ + 配置位置
Actor::new(m: Model) -> Option<Actor>
Actor.play(c: Clip, fade: f32, restart: bool) -> Option<i32> — クロスフェード再生（`fade` 秒、0 = 即時）
Actor.layer(slot: i32, c: Option<Clip>, time: f32, weight: f32, speed: f32) -> bool — 層を直接操作：時間（秒）·重み 0..=1·再生速度（0 = 時間固定）
Actor.time(slot: i32) -> Option<f32> — 層の現在時刻（秒）
Actor.bone_offset(bone: i32, rot: [f32; 3], pos: [f32; 3]) -> bool — ボーン追加変換：クリップの上に回転（ラジアン、Z·Y·X）·位置（ピクセル）を加算する
Actor.attach(entity: i32, bone: i32, at: crate::model::Place) -> bool — プレイヤーバニラボーン（`pose::bone::*`、0..=11）に取り付ける
Actor.body(entity: i32, flags: i32) -> bool — エンティティの体の位置（足·体の向き）に配置する
Actor.fp_hide(bone: i32, on: bool) -> bool — 一人称でこのボーンとその下を隠す（頭など）
Actor.detach()
Actor.free()

## block [mc_block] —（v5 フェーズ 2）ブロックの形状
model(name: &str, meta: Option<u8>, model: &str, tex: &str) -> bool

## board —（v2）サイドバースコアボード・タブ一覧(ホストが渡す JSON を読み込み …
struct Scoreboard { title: String, lines: Vec<(String, i32)> }
struct TabPlayer { name: String, display: String, ping: i32, gamemode: i32 }
struct Tab { header: String, footer: String, players: Vec<TabPlayer> }
fn {scoreboard tab strip_codes}

## body [mc_srv_body] —（v7）ボディ — サーバー専用 import モジュール `mc_srv_body`
mod phys — `set_physics` フラグ
phys::FREEZE — 重力・移動・水の押し・落下・壁挟みダメージを無効化
phys::NO_PUSH — 他者に押されず、他者も押さない
phys::EVERY_TICK — 追跡パケットを毎ティック送信
phys::KEEP_CHUNK — このモブの位置するチャンクと周囲 1 チャンクを、誰も見ていなくても読み込んだまま維持(走行中の列車編成
mod seat — `seat` フラグ
seat::YAW_FOLLOW — 乗り物が回転した分だけ乗っている人の視線も連動
seat::KEEP_SNEAK — スニークしても乗り物が乗員を降ろさない
mod mask — `overlap` mask
mask::{PLAYER MOB OTHER ALL}
struct Input { strafe: f32, forward: f32, jump: bool, sneak: bool, age: u32 } — 乗っている人の入力（C0C）
set_pos(eid: i32, x: f64, y: f64, z: f64, yaw: f32, pitch: f32) -> bool — 物理を介さずその座標へ直接配置(prev も新しい座標に
set_physics(eid: i32, flags: i32) -> bool
mount(rider: i32, vehicle: i32) -> i32 — 0 成功 / -1 不正 / -2 他の人が搭乗中
dismount(rider: i32) -> bool
rider(vehicle: i32) -> Option<i32>
vehicle(eid: i32) -> Option<i32> — このエンティティ（プレイヤー・モブ・バニラのエンティティ）が乗っている乗り物の eid。乗っていなければ None（EK-01、ホスト 0.46.17 まではない）
set_seat(vehicle: i32, x: f32, y: f32, z: f32, flags: i32) -> bool — 座席の位置(乗り物基準、RTM playerPos と同じ意味
input(vehicle: i32) -> Option<Input>
overlap(min: [f64; 3], max: [f64; 3], mask: i32, cap: usize) -> Vec<i32> — ボックスに重なるエンティティ（最大 `cap`）
push(eid: i32, dx: f64, dy: f64, dz: f64) -> bool
blocked(min: [f64; 3], max: [f64; 3]) -> bool
budget_left_us() -> i32 — 今回の予算ウィンドウに残っている µs（繰り越し含む）
sound(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — 自分のバンドル内の `.ogg` をその位置で再生(バニラの playSoundEffect…
struct Jobs<T> { queue: Vec<T>, margin_us: i32 } — 長い処理を複数ティックに分けて実行するヘルパー
Jobs.push(t: T)
Jobs.run(mut step: impl FnMut(&mut T) -> bool) -> u32 — 予算内で先頭の作業から順に `step` を呼び出す

## cam —（v3）描画カメラ・ループサウンド
mod mode
mode::VANILLA
mode::FOLLOW
mode::SEAT
camera_set(mode: i32, offset: [f32; 3], shake: f32) -> bool
mod set — (eng4) camera_set_flags のフラグ：set::CLIP 1 = 移した位置を壁の手前で止める
camera_set_flags(mode: i32, offset: [f32; 3], shake: f32, flags: i32) -> bool — (eng4) camera_set ＋ フラグ。CLIP = 目 → 移した位置へバニラの 3 人称の壁光線（orientCamera の光線 8 本 ±0.1）— 元の SBW の getMaxZoom（乗り物の custom3pDistance）。エンジン mc.camera_set2
wheel_take() -> f32 — (eng4) 前回から溜まったゲーム内のマウスホイール（行数、上 = 正、読むと 0）。画面が開いていないときにホットバーに行っていたホイールだけ
wheel_grab() — (eng4) このフレームのゲーム内のホイールをホットバー・観戦・ズームに送らない（元の MouseScrollingEvent のキャンセル、毎フレーム world で）。入力なので人間レビュー
camera_roll(rad: f32, flags: i32) -> bool — (sbwengine) このフレームの描画カメラを視線の軸で傾ける（ビュー行列だけ、毎フレーム mc_world で、flags 1 = 1 人称の手は傾けない）
no_bob(flags: i32) -> bool — (sbwengine) このフレームのバニラの歩行の揺れを切る（毎フレーム mc_world で）。flags `bob::VIEW`(1) = 画面だけ・`bob::HAND`(2) = 1 人称の手だけ・両方 = 元の SBW の bobView キャンセル。被ダメージの傾き・手の遅れ・音・物理はそのまま
frame() -> Frame — (sbwengine) このフレームの見え方：eye·feet（補間 f64）、yaw·pitch（度）、fov_options（設定の度）·fov_world（このフレームのワールド FOV 度）·fov_hand（手の FOV 度）、partial、valid。mc_world で呼ぶとこのフレームの値（player() は 1 ティック遅れ）
lens(&Lens) -> bool — (sbwengine) スコープのレンズ拡大（元の ScopeLensShader）：画面の円（cx·cy 0..1、r = 画面の高さ比）の中だけを mag 倍に拡大、毎フレーム mc_world で、全部で 4 つ。ワールドは ctl::set_zoom(1/√倍率) ＋ レンズ √倍率 が元の方式。(6 次) cx·cy·r = 読む円（元の LensCenter·LensRadius）、描く領域 = dst_cx·dst_cy·dst_r の円 ∩ mask（draw3 flag::LENS_MASK のシルエット）∩ 読む円、world_only = draw3 flag::VIEW・手を描く前の画面を拡大（元の GeoGunRenderer の順、レンズの中に銃の部品なし）。エンジン mc.lens2
view_add(dyaw: f32, dpitch: f32, droll: f32) -> bool — (engcli) このフレームの描画カメラの角度にだけ足す（度、yaw 正 = 右・pitch 正 = 下・roll = camera_roll 側、毎フレーム world で、モッドの合計 ±180）。バニラの Forge CameraSetup の位置 — 歩行の揺れ・被ダメージの傾き・1 人称 −0.1・照準・視線パケット・名札の向きはそのまま。画面の揺れ用
camera_abs(pos: [f64; 3], yaw: f32, pitch: f32, roll: f32, flags: i32) -> bool — (sbwengine) 描画カメラを丸ごと（度、毎フレーム world、照準・音はそのまま、自分の体を隠す）。flags abs::NO_HAND 手なし・abs::SHOW_SELF 体を描く
hide_ent(eid: i32) -> bool — (sbwengine) このフレームは描かない（体・影・名札・持っているもの）、-1 = 自分・ent_hidden(eid) -> bool
sound_loop(name: &str, entity: i32, vol: f32, pitch: f32) -> Option<i32>
sound_loop_stop(h: i32)

## chat — チャット
show(s: &str)
send(s: &str)

## config — モッド別設定 (`~/.config/mc189rs/mods/<id>.jso…
get(key: &str) -> Option<String>
set(key: &str, val: &str)

## container [mc_container] — 箱型インベントリ
mod ev — コンテナフックイベント (定義 `inventory.hooks` の名前は括弧内…
ev::OPEN — ウィンドウを開いた（`open`）
ev::CLOSE — ウィンドウを閉じた（`close`）
ev::CHANGED — スロットが変わった（`changed`）
ev::TICK — ティックごと（`tick`）
ev::BUTTON — ---- rtmb ボタン ---- ウィンドウのボタンを押した（`button`, 定義 `gui.buttons`）
mod side — 面（そのブロックのどの面から入る・出るか）
side::{DOWN UP NORTH SOUTH WEST EAST NONE}
struct Hook { ev: i32, blk: u32, x: i32, y: i32, z: i32, a: i32, b: i32 } — フック 1 回分
struct Draw { blk: u32, x: i32, y: i32, z: i32, left: i32, top: i32, mx: i32, my: i32 } — クライアントウィンドウ描画 1 回分（`container_draw = 関数`）: ウィンドウ…
struct Stack { id: i32, count: u8, damage: i32, tagged: bool } — スロット 1 つ
size(x: i32, y: i32, z: i32) -> Option<usize> — その場所のインベントリスロット数（バニラのチェスト・かまど・ホッパー… も対象。ラージチェストは 54）
get(x: i32, y: i32, z: i32, slot: usize) -> Option<Stack> — スロットの読み取り（空きは None）
set(x: i32, y: i32, z: i32, slot: usize, s: Option<(i32, u8, i32)>) -> bool — 自コンテナのスロットへの書き込み（None = 空にする）
prop(x: i32, y: i32, z: i32, k: u8, v: i16) -> bool — ウィンドウの進行値 k を v に (開いている人に S31 で送られる
prop_get(x: i32, y: i32, z: i32, k: u8) -> i32
viewers(x: i32, y: i32, z: i32) -> i32 — ウィンドウを開いている人数
insert(x: i32, y: i32, z: i32, face: i32, id: i32, count: u8, damage: i32, simulate: bool) -> i32 — アイテムの挿入 (そのコンテナのルールのまま
extract(x: i32, y: i32, z: i32, face: i32, max: u8, simulate: bool) -> Option<Stack> — 取り出し：その面から取り出せる最初のスロット（タグなしのもの）から max 個まで…
transfer(from:（i32, i32, i32）, f1: i32, to:（i32, i32, i32）, f2: i32, max: u8) -> i32 — 移動（タグのまま）: from の f1 面 → to の f2 面、m…
smelt(id: i32, damage: i32) -> Option<Stack> — かまどの結果（バニラ表 + モッドかまどレシピ）
max_stack(id: i32) -> Option<i32> — アイテムの最大個数（存在しないアイテムは None）
fuel(id: i32, damage: i32) -> i32 — 燃料ティック（バニラの getItemBurnTime + モッドアイテム fuel）
mod ent — (sbwengine) エンティティに付いたチェスト（ホストが保存、key = モッドの安定した番号、9×N ≤54、離れるかエンティティが消えると閉じる）。イベントは h.entity() = (key, eid)
ent::open(player, key, bound_eid, slots, title) -> Option<i32>（≤54、バニラのチェスト画面）・ent::open_def(player, key, bound, def_json, title) -> Option<i32>（≤102 = cols×rows、定義画面 — ブロックの inventory JSON の形 ＋ gui.player·images）・make・size・get・set・viewers・close・close_for(player, key)（6 次：その人だけ閉じる — 1/0/-1）・spill(key, x, y, z)・free

## content —（v3）コンテンツチャンネルメッセージの読み書き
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

## ctl —（v2）操作
set_zoom(mul: f32) — FOV 倍率（0.1..1.0, ズームのみ）
freelook(on: bool) — カメラだけ別に回す（サーバーへの視線はそのまま）
stop_sprint() — (engcli) 次の体の物理ティックで自分のダッシュを切る（バニラの EntityPlayerSP.setSprinting(false)、そのティックはダッシュキーを押してもオンにならない、サーバーへ STOP_SPRINTING）。切り続けるには毎ティック。入力に関わるので set_hold と同じく公開モッドは人間レビュー
channel_send(name: &str, data: &[u8]) — プラグインチャンネル送信
sound(name: &str, vol: f32, pitch: f32) — 自分だけに聞こえるバニラサウンド
mod pos_flag — (eng3) set_pos の flags：pos_flag::NO_INPUT 1 = そのティックは移動・ジャンプのキーを受け付けない
set_pos(x: f64, y: f64, z: f64, flags: i32) -> bool — (eng3) 次の体の物理ティックの終わりに、自分のプレイヤーをその位置へ（速度 0、元の SBW の DeployedWeaponHandler applyOrbit）。サーバーモッドが srvdata::allow_client_pos で開いた球の中だけ、そうでなければ false。入力に関わるので公開モッドは人間レビュー

## draw3 [mc_draw3] —（v7）3D メッシュ描画・モデルパック
type Mat4 = [f32; 16] — 4×4 行列（列優先）
const IDENTITY
mod flag — 描画 flags（docs §3.5）
flag::{CULL NORMAL_MODEL ENT_YAW ENT_PITCH FULLBRIGHT NO_SHADE}
flag::ALPHA_CUT — アルファカット a > 0.1（バニラデフォルト）
flag::ALPHA_OPAQUE — 不透明ピクセルのみ（a == 1, RTM 車両 1 パス）
flag::ALPHA_BLEND_ONLY — ブレンド、a < 1 ピクセルのみ（RTM AlphaBlend パス）
flag::ALPHA_BLEND — ブレンド全て
flag::ENT_NEG — draw_ent: エンティティ yaw·pitch を反転して使う (モッドがバニラエンティティに −角を送る場合、例：RTM…
flag::HAND — (sbwengine) draw_ent：そのエンティティの 3 人称の右手（1.8 LayerHeldItem の位置）に付ける —「モッドが描く」アイテムを持った…
flag::HAND12 — (sbwengine) HAND と同じだが 1.12 ItemInHandLayer の位置（renderItemSide の直前）
flag::VIEW — (sbwengine 6) 1 人称のビューモデル：world_only のレンズがあれば、レンズの元をコピーした後に描く（なければ普段どおり）
flag::LENS_MASK — (sbwengine 6) レンズのシルエット：色なしでレンズのマスクにだけ（cam::Lens.mask）
flag::OVER_LENS — (sbwengine 7) レンズの上：レンズ合成の後・HUD の前、深度なし、レンズが描いた枠の中だけ（元の目盛り division）
flag::HEAT — (sbwengine 11) 熱画像（pass::THERMAL）で熱く：この描画を熱源のマスクにも（層 0・1 — 銃・乗り物のエンジンなど）
flag::ADD — (eng3) 加算合成 blendFunc(ONE, ONE)（バニラの帯電クリーパーの膜・1.20 energySwirl）、深度を書く、不透明の後。メッシュの描画だけ
flag::ADD_ALPHA — (eng4) 光の加算 blendFuncSeparate(SRC_ALPHA, ONE, ONE, ONE)、深度を書かない（元の SBW の銃口炎 MUZZLE_FLASH_TYPE・1.20 lightning）、ADD より優先、不透明の後。メッシュの描画だけ
ent_hand(eid: i32, kind: i32) -> Option<Mat4> — (sbwengine) 前のフレームのそのエンティティの 3 人称の右手の行列（エンティティの補間位置が基準、kind 0 = HAND・1 = HAND12 の位置）
mod side — (sbwengine 10) arm の腕の選択：side::RIGHT 0（renderRightArm）・side::LEFT 1
arm(side: i32, pos: [f64; 3], mat: &Mat4, rot: Option<[f32; 3]>, argb: u32, flags: i32) -> bool — (sbwengine 10) このフレームの**自分の 1 人称の腕**（自分のスキン・細い腕・袖）をこの行列に（mat = バニラの renderRightArm/1.20 renderRightHand を呼ぶ位置、rot None = バニラの休む姿勢）
struct SkinInfo { slim, right_sleeve, left_sleeve, hd } — skin_info の結果
skin_info() -> Option<SkinInfo> — (sbwengine 10) 自分のスキンの情報（画像ハンドル = Tex::MY_SKIN）
const Tex::MY_SKIN — (sbwengine 10) 自分のスキンのテクスチャ（1 人称の腕と同じ画像、UV 0..1）
block(id: i32, meta: i32, pos: [f64; 3], mat: &Mat4, bright: f32, flags: i32) -> bool — (sbwengine 10) バニラのブロックモデルひとつをこの行列に（renderBlockBrightness の位置：エンジンが Ry(90)・0..1 モデル、色 × bright、負 = そのマスのバニラの明るさ、フラグ ENT_YAW·ENT_PITCH·ENT_NEG·FULLBRIGHT、1 フレーム 1024）
block_ent(eid: i32, id: i32, meta: i32, mat: &Mat4, bright: f32, flags: i32) -> bool — (sbwengine 10) block をそのエンティティの補間位置に（bright 負 = バニラの Entity.getBrightness、目の高さのマス）
item(id: i32, meta: i32, pos: [f64; 3], mat: &Mat4, flags: i32) -> bool — (engcli) バニラのアイテムひとつをワールドに（平面アイテムを含む — RenderEntityItem の applyTransform(GROUND) → RenderItem.renderItem の位置、エンジンが GROUND·S(0.5)·T(−0.5)）。浮遊・回転・3D モデルの S(0.5)・倍率は mat に。光 = その位置のマス、フラグは FULLBRIGHT だけ、block と合わせて 1 フレーム 1024
struct Vertex { pos: [f32; 3], uv: [f32; 2], normal: [f32; 3] } — 頂点：位置·UV·法線
struct Mesh(pub i32) — メッシュハンドル
struct Tex(pub i32) — テクスチャハンドル（`Tex::NONE` = 白）
struct Set(pub i32) — 固定バッチハンドル
struct Pack(pub i32) — 開いたモデルパック
struct Model(pub i32) — 読み込んだモデル（obj/mqo）
Mesh::new(verts: &[Vertex], idx: &[u32]) -> Option<Mesh> — 三角形リスト
Mesh.free()
Mesh.info() -> Option<([f32; 6], u32, u32)> —（境界 min·max, 頂点数, 三角形数）
Mesh.draw(tex: Tex, pos: [f64; 3], mat: Option<&Mat4>, argb: u32, flags: i32) -> bool — 今フレーム描画（mc_world 内のみ）
Mesh.draw_ent(eid: i32, tex: Tex, mat: Option<&Mat4>, argb: u32, flags: i32) -> bool — エンティティの補間された描画位置に (flag::ENT_YAW·ENT_PITC…
Mesh.gui(tex: Tex, rect: [f32; 4], mat: &Mat4, argb: u32, flags: i32) -> bool — (sbwengine 11) モッド画面・HUD の描画の中の 3D：今の位置（前の絵の上・後の文字の下）に GUI ピクセル行列で、rect の外は切り取り、常に最大の明るさ、フラグはアルファ·CULL·NORMAL_MODEL·NO_SHADE だけ、一度に 64 個（元の VehicleSkinScreen のボタンのプレビュー）
gui_preview_mat(cx: f32, cy: f32, s: f32) -> Mat4 — (sbwengine 11) 元のボタンのプレビュー行列 T(cx,cy,80)·S(s,s,−s)·Rx(195°)·Ry(30°)（cy = ボタンの下 −20、s = 幅×0.3/max(箱,1)）
Tex::NONE
Tex::png(bytes: &[u8], smooth: bool) -> Option<Tex> — PNG（一辺 4096 まで）
Tex.free()
Set::new(mesh: Mesh, tex: Tex, origin: [f64; 3], inst: &[Mat4], flags: i32) -> Option<Set> — 固定バッチ：原点 + インスタンス行列群 (エンジンが毎フレーム描画、明るさも…
Set.free()
Set.visible(on: bool)
ent_name(eid: i32) -> Option<String> — 自モッドのエンティティなら登録名（`モッドid:名前`）、なければ None
packs() -> Vec<String> — モッドパックフォルダーの zip/jar 名
Pack::open(name: &str) -> Option<Pack>
Pack.close()
Pack.find(prefix: &str) -> Vec<String> — prefix で始まる項目名
Pack.read(path: &str) -> Option<Vec<u8>> — 項目バイト（64 MiB まで）
Pack.tex(path: &str, smooth: bool) -> Option<Tex> — パック内 PNG を直接テクスチャに
Pack.model_async(path: &str, low: bool, smooth: bool) -> Option<i32> — ---- rtmcompat ---- `Pack::model` をエンジンのバックグラウンドで…
Pack.tex_async(path: &str, smooth: bool) -> Option<i32> — ---- rtmcompat ---- `Pack::tex` をエンジンのバックグラウンドでス…
Pack.script(path: &str, args: &str) -> Option<String> — ---- rtmcompat ---- パックレンダースクリプト(`scripts/……
Pack.model(path: &str, low: bool, smooth: bool) -> Option<Model> — obj/mqo/mqoz → モデル
Model.parts() -> Vec<(String, u32)> —（グループ名, 面数）ファイル順
Model.materials() -> Vec<String> — マテリアル名（番号 = 位置）
Model.mesh(names: &[&str], mat: Option<u8>) -> Option<Mesh> — グループ名群（完全一致、空なら全部）·マテリアル（None = 全部）の…
Model.free()
model_poll(ticket: i32) -> Result<Option<Model>,（）> — ---- rtmcompat ---- バックグラウンドで読み込むモデル：Ok(Some) …
tex_poll(ticket: i32) -> Result<Option<Tex>,（）> — ---- rtmcompat ---- `Pack::tex_async` 表：…
mul(a: &Mat4, b: &Mat4) -> Mat4 — 列優先行列積 a·b
translate(x: f32, y: f32, z: f32) -> Mat4 — 移動行列

## ent [mc_ent] —（v5 ステップ 5）モブの見た目
model_json(json: &str) -> bool
model(entity: &str, model: &str, texture: &str, idle: &str, walk: &str) -> bool

## ents —（v2）エンティティ読み取り
entities() -> Vec<EntityV2>
name(id: i32) -> Option<String>
self_id() -> Option<i32>
team(id: i32) -> Option<String> — (sbwengine 11) そのエンティティ（自分の id なら自分）のバニラのチーム名（S3E で受け取ったチーム、Entity.getTeam — プレイヤーだけ、モブはバニラのクライアントも知らない）。なければ None
same_team(a: i32, b: i32) -> bool — (sbwengine 11) バニラの isOnSameTeam：両方にチームがあり、同じチーム（SBW の SeekTool.IS_FRIENDLY）
bbox(id: i32, interp: bool) -> Option<Aabb> — (sbwengine 9) バニラの getEntityBoundingBox（Aabb { min, max }、w()·h()）、interp = このフレームの補間位置。ないか自分なら None
pick(origin: [f64; 3], dir: [f64; 3], range: f64, flags: i32) -> Pick — (sbwengine 9) レイ → 最初のエンティティ（バニラの getMouseOver のエンティティ分岐、枠 0.1F・大きな火の玉 1.0F、目が箱の中 = 0、距離 1024 まで）。Pick::None·Block{dist,hit,face}·Entity{eid,dist,hit}。face = 当たった面 0 下・1 上・2 北・3 南・4 西・5 東（バニラの EnumFacing）、古いホスト（0.46.17 まで）は pick::FACE_UNKNOWN(255) — `p.face()` が Option で返す（EK-07）
pick_look(range: f64, flags: i32) -> Pick — (sbwengine 9) このフレームの目・視線（cam::frame）で pick。フラグ pick::BLOCKS·SKIP_VEHICLE·NO_BORDER·INTERP
look_vec(yaw: f32, pitch: f32) -> [f64; 3] — (sbwengine 9) バニラの getVectorForRotation

## ev — ExtendVERSION 書き込みヘルパー (docs/ja/spec/extendv…
const MOD_ID: &str = "extendversion" — ExtendVERSION モッド id
const F_TABLE: &str = "table" — 配置・機能表（返信：行単位のテキスト、`Table::parse`）
const F_SOUNDS: &str = "sounds" — サウンド名表（返信：行単位のテキスト、`Sounds::parse`）
const FORMAT: u32 = 1 — 表形式の版（`ev 1`）
enum Anchor { TopLeft, TopCenter, TopRight, CenterLeft, Center, CenterRight, BottomLeft, BottomCenter, BottomRight } — 画面基準点（GUI 倍率適用後のサイズ `gw`×`gh` において）
Anchor::parse(s: &str) -> Option<Anchor> — 表の文字（`tl tc tr cl cc cr bl bc br`）
Anchor.origin(gw: u32, gh: u32) ->（i32, i32）— 基準点の座標
struct Rect { x: i32, y: i32, w: i32, h: i32 } — 画面上の矩形（左上 x,y・幅 w・高さ h）
Rect.overlaps(o: &Rect) -> bool
Rect.contains(px: i32, py: i32) -> bool
enum Side { Left, Right, Above, Below } — `Ev::place` でどちら側に付けるか
struct Elem { name: String, anchor: Anchor, dx: i32, dy: i32, w: i32, h: i32 } — バニラ要素 1 つ（名前、基準点、基準点からの x・y、幅・高さ）
struct Table { version: String, protocol: i32, fmt: String, has: Vec<String>, elems: Vec<Elem>, nums: Vec<(String, i32)> } — `table` 返信：バージョン・機能・バニラ要素の配置・数値
Table::parse(s: &str) -> Option<Table> — ```text ev 1 ver 1.12.2 340
Table.has(feature: &str) -> bool
Table.num(key: &str) -> Option<i32>
Table.rect(name: &str, gw: u32, gh: u32) -> Option<Rect> — バニラ要素の画面上の位置（このバージョンに存在しない要素なら None）
Table.place(near: &str, side: Side, w: i32, h: i32, gap: i32, gw: u32, gh: u32) -> Option<Rect> — バニラ要素 `near` の `side` 側に `w`×`h` を付けるが、…
struct Sounds { same: bool, map: Vec<(String, String)> } — `sounds` 返信：1.8.9 のサウンド名 → このバージョンの名前
Sounds::parse(s: &str) -> Option<Sounds> — ```text ev 1 same 0 random.orb entity.ex…
Sounds::get<'a>(&'a self, name: &'a str) -> Option<&'a str> — 1.8.9 のサウンド名 → このバージョンの名前（存在しないサウンド・未確認なら None）
struct Ev { last_code: Option<u8> } — ExtendVERSION に問い合わせた返信を保持するヘルパー
Ev::new() -> Ev — 生成と同時に問い合わせる（`init` で）
Ev.request() — 再度問い合わせる（接続時に `Ev::event` が自動で呼ぶ）
Ev.event(ev: &Event<'_>) -> bool — モッドの `event` ですべてのイベントを渡す
Ev.ready() -> bool — 表を受信したか
Ev.table() -> Option<&Table>
Ev.version() -> &str — 接続バージョン名（"1.12.2"）、まだ不明なら ""
Ev.has(feature: &str) -> bool — そのバージョンのバニラ UI にその機能があるか (`title`・`action_ba…
Ev.rect(name: &str, gw: u32, gh: u32) -> Option<Rect> — バニラ要素の位置 (`hotbar`・`inventory`・`offh…
Ev.place(near: &str, side: Side, w: i32, h: i32, gap: i32, gw: u32, gh: u32) -> Option<Rect> — バニラ要素の隣に付ける（そのバージョンのバニラ要素は避ける）
Ev::sound<'a>(&'a self, name_189: &'a str) -> Option<&'a str> — 1.8.9 のサウンド名 → 現在のバージョンの名前
Ev.play(name_189: &str, vol: f32, pitch: f32) -> Option<String> — 1.8.9 のサウンド名で自分にのみ聞こえるサウンド（`ctl::sound`）
Ev.text<'a>(s: &'a str) -> &'a str — 文字の書式を合わせる

## fx [mc_fx] —（v4-core）エフェクト
particles(name: &str, at: Vec3, vel: [f32; 3], count: i32, speed: f32) -> Result<i32, ()> — バニラパーティクルを `count` 個 (名前はバニラ S2A 名ラベル：`flame…
particle1(name: &str, at: Vec3, vel: [f32; 3]) -> Result<(), ()> — パーティクルを 1 個（速度はそのまま）
particle_tinted(name: &str, at: Vec3, vel: [f32; 3], color: Argb, scale: f32, life: i32) -> Result<(), ()> — パーティクルを 1 個、色・大きさ倍率・寿命（ティック）まで指定
sound_at(res: &str, at: Vec3, vol: f32, pitch: f32) -> Result<(), ()> — モッド同梱（`mc189-res`）の `.ogg` をその場で再生
sound_ui(res: &str, vol: f32, pitch: f32) -> Result<(), ()> — モッド同梱の `.ogg` を位置なしで (自分にだけ
beam_line(a: Vec3, b: Vec3, color: Argb, width: f32, ticks: i32) -> Result<(), ()> — ビーム 1 本：`ticks` の間残り、アルファが 0 になって消える (深度 …
tint(color: Argb, ticks: i32) — 画面全体の色（フラッシュ）
camera_shake(strength: f32, ticks: i32) — 描画カメラの揺れ 0..1（1 = 各方向 最大 4 ピクセル）、`tic…
struct Trail { color: Argb, width: f32, ticks: i32, min_step: f64 } — 剣の軌跡のようなテール：点を追加するたびに直前の点とビームで結ぶ (`mc…
Trail::new(color: Argb, width: f32, ticks: i32) -> Trail
Trail.push(p: Vec3) -> bool — 点を 1 つ追加
Trail.cut() — テールを切る（次の点から新しく開始）

## hud — HUD 2D 描画（座標は GUI 倍率適用後の単位）
text(x: f32, y: f32, argb: u32, shadow: bool, s: &str) -> f32 — 文字を描画し、幅を返す
hide_crosshair() -> bool — (sbwengine 8) このフレームのバニラの照準（＋ 1.12 の攻撃表示）を描かない。world() の中 = 同じフレーム、hud() の中 = 次のフレーム、毎フレーム呼び直す（元の VehicleCrosshairOverlay）
rect(x0: f32, y0: f32, x1: f32, y1: f32, argb: u32) — 塗りつぶし矩形
text_width(s: &str) -> f32 — 文字幅
item(x: i32, y: i32, it: &crate::ItemV2) —（v2）バニラアイテムの描画 + 個数・耐久バー (RenderItem.…
image_load(png: &[u8]) -> Option<i32> —（v2）PNG をテクスチャとして読み込み（モッドごとに 16 枚、512×512 以下）
image(handle: i32, x: i32, y: i32, w: i32, h: i32, uv: [f32; 4], argb: u32) —（v2）テクスチャの描画
part(n: u8) —（HUD 配置編集）ここから描画するものを HUD パーツ `n` (0..=…

## inv —（v2）自分のインベントリ・ポーション効果・エンティティの装備を読む
const SLOTS: usize = 45
const HOTBAR: usize = 36
const ARMOR_HEAD: usize = 5
inventory() -> [ItemV2; SLOTS]
effects() -> Vec<EffectV2>
mod equip_slot
equip_slot::{HAND BOOTS LEGS CHEST HELMET}
equipment(entity_id: i32) -> [ItemV2; 5]

## item [mc_item] —（v5 第 4 段階）アイテムの描画
model(name: &str, tex: &str) -> bool
mod hand_mode — (sbwengine) hand の値
hand_mode::{ENGINE MOD MOD_ARM}
hand(name: &str, mode: i32) -> bool — (sbwengine) このアイテムを手に持つと、エンジンの手の描画（1・3 人称）を切る（mc_client_init の中で）
tooltip_hover() -> Option<String> — (sbwengine 11) 今（・前のフレーム）インベントリの説明が出ているアイテムの JSON {"id","damage","count","tag"(NBT→JSON)}
tooltip_image(cols, rows, cell, ox, oy, w, h: u32, argb: &[u32]) -> bool — (sbwengine 11) そのアイテムの説明文の下の w×h の枠に cell px のマス絵（行順、アルファ 0 は空き・元の DogTag = 16,16,4,5,5,80,80）。1 フレーム遅れ
tooltip_image_clear() -> bool — (sbwengine 11) 外す

## keys — 操作設定の「モッド」カテゴリにキーを追加
struct KeyId(pub u32)
register(name: &str, default_lwjgl: i32) -> KeyId — キーを登録
is_down(id: KeyId) -> bool — 今押されているか
mod code — よく使う LWJGL キーコード
code::{W A S D SPACE MOUSE_RIGHT}
code::MOUSE_LEFT — バニラキーバインドの慣例：マウスボタン n は `-100 + n`（左 -100、右 -99）

## （ルート）mc189_mod_sdk:: — mc189rs モッド SDK
mod sub — `subscribe` マスクビット
sub::{TICK HUD CHAT_RECV KEY GUI_OPEN JOIN LEAVE TITLE_SCREEN}
sub::PACKET_IN —（v2）サーバー→クライアントのパケット読み取り専用 → `crate::Event::PacketIn`
sub::WORLD —（v2）ワールド空間の描画 → `crate::Mod::world`（`mc_world`）
sub::CHANNEL_RECV —（v2）プラグインチャンネル受信 → `crate::Event::ChannelRecv`
sub::POSE —（v3）モデル描画直前のボーンのポーズ → `crate::Event::Pose`
sub::EMOTE —（v3）サーバー装飾エモート状態 → `crate::Event::Emote`
mod kind — イベント種別番号（`mc_event` の kind）
kind::{CHAT_RECV KEY GUI_OPEN JOIN LEAVE TITLE_SCREEN PACKET_IN WORLD SCREEN_DRAW SCREEN_MOUSE SCREEN_KEY CHANNEL_RECV SCREEN_CLOSE OPEN_SETTINGS POSE}
kind::MOD_CALL —（v3）他のモッドが自分の関数を呼ぶ
kind::MOD_REPLY —（v3）モッド間 API の応答
kind::EMOTE —（v3）サーバー装飾エモート状態
enum Event<'a> { ChatRecv(&'a str), Key { code: i32, down: bool }, GuiOpen(&'a str), Join(&'a str), Leave, TitleScreen, PacketIn { id: u8, body: &'a [u8] }, ScreenDraw { gw: u32, gh: u32, mx: i32, my: i32, partial: f32 }, ScreenMouse { button: i32, down: bool, x: i32, y: i32 }, ScreenKey { code: i32, ch: Option<char> }, ChannelRecv { channel: &'a str, data: &'a [u8] }, ScreenClose, OpenSettings, Pose(pose::Pose), ModCall { caller: &'a str, name: &'a str, data: &'a [u8] }, ModReply { ticket: u32, code: u8, data: &'a [u8] }, Emote { entity: i32, start_tick: u32, looping: bool, name: &'a str } } — ホストが `mc_event` で渡すイベント
trait Mod — モッド本体
Mod::init() -> Self — ロード直後に 1 回
Mod.tick() — 20Hz クライアントティック（`sub::TICK` 購読時）
Mod.hud(_partial: f32, _gw: u32, _gh: u32) — HUD 描画（`sub::HUD` 購読時）
Mod.event(_ev: Event<'_>) -> bool — イベント
Mod.world(_partial: f32) —（v2）ワールド空間の描画 (`sub::WORLD` 購読時、`mc_w…
Mod.shutdown() — 終了・モッド無効化の前
Mod.input() —（v6 gameplay、`sub::INPUT` 購読時）入力枠：…
log(msg: &str) — ログ（stderr `[mod:<id>] …`）
subscribe(mask: u32) — イベント購読（`sub::*` ビットの OR）
now_ms() -> u64 — ミリ秒時計 (ホスト定義
player() -> PlayerV1 — 自分のプレイヤー状態
client() -> ClientV1 — クライアント状態（fps、cps、ping …）

## modapi —（v3）モッド間 API
fn {exported}
const MAX_DATA: usize = 16 * 1024 · MAX_EXPORTS: usize = 32 · MAX_NAME: usize = 64 · MAX_DEPTH: usize = 4 · MAX_CALLS_PER_PUMP: usize = 16 · OK: u8 = 0 · E_NO_MOD: u8 = 1 · E_NO_FN: u8 = 2 · E_CYCLE: u8 = 3 · E_DEPTH: u8 = 4 · E_BUDGET: u8 = 5 · E_TOO_BIG: u8 = 6 · E_FAILED: u8 = 7 · E_PERM: u8 = 8
fn {export reply call}
macro mc189_public!("名前", …) — (bug22、手で追加：sdkdoc はマクロを抜き出さない) 権限なしで呼べる公開・読み取り専用の関数の表（カスタムセクション `mc189-public`）。[guides/modapi.md](guides/modapi.md#公開関数権限なしで呼べる関数)

## model —（v3）モッドモデル・装飾の取り付け・スキン・カスタムエンティティモデル
struct Cube { from: [f32; 3], size: [f32; 3], uv: [u16; 2], pivot: [f32; 3], rot: [f32; 3], mirror: bool } — キューブ 1 つ
Cube::new(from: [f32; 3], size: [f32; 3], uv: [u16; 2]) -> Self
Cube.rotated(pivot: [f32; 3], rot_deg: [f32; 3]) -> Self
Cube.mirrored() -> Self
struct Model { tex: [u16; 2], cubes: Vec<Cube> } — ModelFileV1
const MAX_CUBES: usize = 2048 · MAX_JSON: usize = 256 * 1024
Model::new(tex_w: u16, tex_h: u16) -> Self
Model.cube(c: Cube) -> &mut Self
Model.to_json() -> String
Model.load(tex: i32) -> Option<i32> — ホストにアップロードする（`tex` = `hud::image_load` ハンドル）
load(json: &[u8], tex: i32) -> Option<i32> — ModelFileV1 の JSON バイトをアップロードする
free(h: i32) — モデルを解放する（取り付けた装飾も外れる）
struct Place { offset: [f32; 3], rot: [f32; 3], scale: f32 } — 取り付ける位置：座標（ピクセル）・回転（**度**）・倍率（0.1..=4 に丸め込み）
attach(entity: i32, bone: i32, model: i32, at: Place) -> Option<i32> — エンティティ `entity` のボーン（`pose::bone::*`）にモデルを取り付…
detach(h: i32)
mod skin — `skin_override` 種別
skin::{SKIN CAPE}
skin_override(kind: i32, tex: Option<i32>) -> bool — **自分の**スキン・マントを差し替える (`tex` = `hud::image_load…
entity_model(kind: i32, model: Option<i32>) -> bool — カスタムエンティティ種別（サーバーが通知した番号）を描画するモデル

## net [mc_net] — モッドパケット
const MAX: usize = 32000 — 1 通あたりの最大バイト数
send_to(eid: i32, data: &[u8]) -> Option<i32> —（サーバー側）eid プレイヤーのこのモッドクライアント側へ (-1 = v5 確認…
send(data: &[u8]) -> bool —（クライアント側）このモッドサーバー側へ

## p4::wire — P4 版 1 共通バイト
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

## p4 [mc_p4] — P4 同期転送
fn {is_server call}
energy::{offer offer_simulated extract stored capacity}
item::{insert extract slots}
trait EnergyStorage
EnergyStorage.{stored capacity set_energy offer_limit extract_limit}
trait ItemSlots
ItemSlots.{slots get set_item limit can_extract}
fn {dispatch}

## pose —（v3）ボーンの姿勢の上書きとエモート
mod bone
bone::{HEAD BODY RIGHT_ARM LEFT_ARM RIGHT_LEG LEFT_LEG HEAD_OVERLAY BODY_OVERLAY RIGHT_ARM_OVERLAY LEFT_ARM_OVERLAY RIGHT_LEG_OVERLAY LEFT_LEG_OVERLAY CAPE}
struct Bone { rot: [f32; 3], pos: [f32; 3] } — rot は上書き、**pos はバニラの回転中心に足すオフセット（ピクセル、0 = そのまま）**
struct Pose { entity: i32, kind: u16, flags: u16, limb_swing: f32, limb_swing_amount: f32, age: f32, head_yaw: f32, head_pitch: f32, swing: f32 }
Pose::SIZE
Pose::FLAG_SNEAK
Pose::FLAG_SPRINT
Pose::FLAG_ON_GROUND
Pose::FLAG_SWINGING
Pose::FLAG_USING
Pose::FLAG_CAPE
Pose::FLAG_SLIM — (sbwengine) 細い腕（アレックス）のプレイヤー
Pose::{from_bytes}
Pose.{has is_player slim}
fn {set emote_play sin cos biped biped_pivots sqrt} — biped の pos は 0（set にそのまま）、絶対的な回転中心は biped_pivots

## reg [mc_reg] —（v5）登録
entity_def(json: &str) -> Option<u32> —（第 5 段階）モブ 1 体を定義 JSON で登録
block_def(json: &str) -> Option<u32> — ブロック 1 個を定義 JSON で登録（第 2 段階）
block(name: &str) -> Option<u32> — ブロック 1 個を登録
item(name: &str) -> Option<u32> — アイテム 1 個を登録
item_def(json: &str) -> Option<u32> — アイテム 1 個を定義 JSON で登録(第 4 段階：最大個数・耐久値・ツール…
recipe(json: &str) -> Option<u32> — レシピ 1 件(第 4 段階：`shaped`・`shapeless`・`smelt…
creative_tab(json: &str) -> Option<u32> — クリエイティブタブ 1 個を出す（`mc_common_init` 内）

## render [mc_render] —（v4）レンダー
mod pass — エフェクト名(モッド import `post_pass` とシェーダーパック `en…
pass::{BLOOM VIGNETTE LUT FOG WATER DYN_LIGHT SHADOW THERMAL}
mod uniform — uniform 名(docs/ja/spec/mods-v4-render.md…
uniform::{BLOOM_STRENGTH BLOOM_THRESHOLD BLOOM_KNEE VIGNETTE_STRENGTH VIGNETTE_SOFTNESS LUT_MIX SATURATION CONTRAST BRIGHTNESS FOG_STRENGTH FOG_START FOG_END WATER_STRENGTH WATER_LEVEL WATER_RIPPLE LIGHT_STRENGTH SHADOW_STRENGTH THERMAL_PIXEL THERMAL_NOISE THERMAL_VIGNETTE}
mod kind — エンティティ種別番号
kind::mob(t: u8) -> i32 — Spawn Mob type（バニラ 1.8: 50 クリーパー … 120 村人）
kind::object(t: u8) -> i32 — Spawn Object type（2 アイテム、10 マインカート …）
kind::{PLAYER}
set_pass(name: &str, on: bool) -> Result<(), ()> — ポストプロセスエフェクトのオン/オフ
set_uniform(name: &str, v: f32) -> Result<(), ()> — ポストプロセス uniform
thermal_filter(kinds: &[i32], ids: &[i32]) -> Result<(), ()> — (sbwengine 11) 熱画像（pass::THERMAL、元の ScopeThermalRenderer）の熱源の選択：両方空ならプレイヤー＋モブ、kinds = その kind 番号だけ、ids = そのエンティティは常に（各 64 個）。透明なエンティティは除外。uniform THERMAL_PIXEL 1.5·NOISE 0.09·VIGNETTE 0.9
enabled() -> bool — ポストプロセスエフェクトが 1 つでも有効か（モッドが複数ならそのうち 1 つでも）
block_model(id: u16, meta: Option<u8>, model_json: &[u8], tex: &str) -> Result<(), ()> — ブロック id:meta のモデルを v3 ModelFileV1 JSON で …
entity_model(kind: i32, model_json: &[u8], image: i32) -> Result<(), ()> — エンティティ種別のモデルを v3 ModelFileV1 JSON + `image…
entity_anim(kind: i32, anim: i32) -> Result<(), ()> — エンティティ種別のモデルを v4 anim モデル（`anim_load` ハンドル）で …
light(at: Vec3, color: Argb, radius: f32, ticks: i32) -> Result<(), ()> — ダイナミックライティング 1 個を `ticks` の間

## res —（v3）リソースバンドル `mc189-res`
const MAX_ENTRIES: usize = 512 · MAX_TOTAL: usize = 8 <<20 · MAX_NAME: usize = 64
fn {image model valid_name bundle_len bundle}

## sound [mc_sound] —（v7）モッドサウンド
play_at(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — その場で 1 回
play_ui(name: &str, vol: f32, pitch: f32) -> bool — 位置なし（UI サウンドのように）
play_tail_at(name, x, y, z, vol, pitch) -> bool・play_tail_ui(name, vol, pitch) -> bool — (sbwengine) 尾を引く音（反射音・残響）：モッドの音 96 チャンネル（バニラの 28 とは別）が埋まると先に切られ、普通の音を押し出さない。毎秒 160 で共用
struct Loop(pub i32) — ループサウンドハンドル
loop_on(name: &str, eid: i32, vol: f32, pitch: f32) -> Option<Loop> — エンティティに追従するループ（消えたら停止）
loop_at(name: &str, x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> Option<Loop> — 位置に固定されたループ
Loop.set(x: f64, y: f64, z: f64, vol: f32, pitch: f32) -> bool — 位置・音量・ピッチの変更（エンティティ追従ループの場合は位置は無視）
Loop.stop() -> bool
register(name: &str, ogg: &[u8]) -> bool — ---- rtmpack ---- モッドが読んだ ogg バイトを名前 `pa…

## srv [mc_srv] —（v5）サーバー専用
log(s: &str)
file_read(path: &str, out: &mut [u8]) -> Option<usize>
file_write(path: &str, data: &[u8]) -> Result<(), ()>

## srvblock [mc_srv_block] —（v5 3 段階）ブロック動作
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
struct Hook { ev: i32, blk: u32, x: i32, y: i32, z: i32, meta: u8, a: i32, b: i32 } — フック 1 回分の内容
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

## srvdata [mc_srv_data] — サーバー状態の読み書き
block_at(x: i32, y: i32, z: i32) -> i32
set_block_at(x: i32, y: i32, z: i32, state: u16, notify: bool) -> bool
tile(x: i32, y: i32, z_: i32) -> Option<Vec<u8>>
tile_set(x: i32, y: i32, z_: i32, nbt: &[u8]) -> bool
mod mask
mask::{PLAYER MOB OTHER ALL}
near_entities(x: f64, y: f64, z_: f64, r: f64, mask: i32) -> Vec<i32>
struct Info { kind: i32, on_ground: bool, alive: bool, invulnerable: bool, sneaking: bool, x: f64, y: f64, z: f64, mx: f64, my: f64, mz: f64, yaw: f32, pitch: f32, health: f32, max_health: f32, width: f32, height: f32, hurt_time: i32, fire: i32 } — エンティティ情報（96 バイトテーブルの先頭部分）
entity(eid: i32) -> Option<Info>
entity_type(eid: i32) -> Option<String>
entity_nbt(eid: i32) -> Option<Vec<u8>>
entity_nbt_merge(eid: i32, nbt: &[u8]) -> bool
summon(kind: &str, x: f64, y: f64, z_: f64, nbt: &[u8]) -> Option<i32>
kill_silent(eid: i32) -> bool — (eng4) 矢・経験値オーブも消す（PROJECTILE_HIT の中でその矢なら、命中・移動なしで終わる）
teleport_to(eid: i32, x: f64, y: f64, z_: f64, yaw: f32, pitch: f32) -> bool
set_motion(eid: i32, mx: f64, my: f64, mz: f64) -> bool
reset_hurt_resist(eid: i32) -> bool
set_fire_ticks(eid: i32, ticks: i32) -> bool — (eng3) 矢にも（火矢：当たった相手は 5 秒・(eng4) 火矢が TNT に触れると着火）。(eng4) PROJECTILE_HIT イベントの中でも、その矢の entity().fire が見えて変更できる
set_fall_distance(eid: i32, d: f32) -> bool
absorption(eid: i32) -> Option<f32>
set_absorption(eid: i32, v: f32) -> bool
hurt(eid: i32, amount: f32, src: i32, by: i32) -> bool
allow_client_pos(player: i32, x: f64, y: f64, z_: f64, r: f32) -> bool — (eng3) そのプレイヤーのクライアントに、中心・半径 r（≤ 4、0 = 閉じる）の球の中で ctl::set_pos を許可
heal_entity(eid: i32, amount: f32) -> bool
potion(eid: i32, id: i32, secs: i32, amp: i32, hide_particles: bool) -> bool
potion_ticks(eid: i32, id: i32, ticks: i32, amp: i32, hide_particles: bool) -> bool — (sbwengine 7) バニラの PotionEffect のティックそのまま（20 ティック = 1 秒）、ticks 0 = 消す
effects(eid: i32) -> Option<Vec<Effect>> — (sbwengine 8) かかっている効果を id 順に（Effect { id, ticks 残りティック, amp, ambient, particles }）、プレイヤー・モブ、生き物でなければ None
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
team_of(eid: i32) -> Option<String> — (sbwengine 11) バニラの Entity.getTeam（プレイヤー = 名前、モブ = UUID で探す）。チームなし・ないエンティティ = None
same_team(a: i32, b: i32) -> Option<bool> — (sbwengine 11) バニラの isOnSameTeam（1.20 isAlliedTo）。片方でもチームなし = false、ないエンティティ = None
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

## srvent [mc_srv_ent] —（v5 5 段階）モブの動作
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

## srvevent [mc_srv_event] — イベントバス
const PRE: i32 = 1 · POST: i32 = 2
mod kind — イベントの種類
kind::JOIN — [eid] data=名前（POST のみ）
kind::QUIT — [eid] data=名前（POST のみ）
kind::CHAT — [eid] data=テキスト ✎
kind::COMMAND — [eid] data=コマンド行（`/` なし）
kind::MOVE — [eid, fx,fy,fz, tx,ty,tz, yaw, pitch]
kind::INTERACT_BLOCK — [eid, x,y,z, face, 手持ちの id, count, damage, 手持ちスロット]
kind::INTERACT_ENTITY — [eid, target, action（0 使う 1 攻撃 2 使う-設置）]
kind::BLOCK_BREAK — [eid, x,y,z, state]
kind::BLOCK_PLACE — [eid, x,y,z, 設置する state, クリックした面の方向 dx,dy,dz]
kind::ENTITY_DAMAGE — [eid, 1 プレイヤー/2 モブ, src, by, amount ✎,（POST）被害後の体力]
kind::ENTITY_DEATH — [eid, 1/2, x,y,z] data=種類（POST のみ）
kind::ENTITY_SPAWN — [eid, x,y,z] data=種類
kind::ITEM_USE — [eid, 手持ちスロット, id, count, damage]
kind::ITEM_DROP — [eid, id, count, damage, 全部捨てる（1）]
kind::ITEM_PICKUP — [eid, アイテム eid, id, count, damage]
kind::INV_CLICK — [eid, window, slot, button, mode, action]
kind::CHUNK_LOAD — [cx, cz, 新規生成（1）]（POST のみ）
kind::CHUNK_POPULATE — [cx, cz] — バニラの populate（装飾）の後（POST のみ）
kind::TICK_START — [ティック]（POST のみ）
kind::TICK_END — [ティック]（POST のみ）
kind::PROJECTILE_HIT — [矢 eid, 発射した eid, 当たった eid(-1), bx,by,bz, 1 エンティティ/2 ブロック]
kind::EXPLOSION — [持ち主 eid(TNT=着火した者), x,y,z, size, 壊す ✎(0/1), 引き起こした eid] list=壊れるマス ✎(部分集合)
kind::CMD_RUN —（購読なし・このモッドのみ）[eid, 自コマンド番号] data=引数列
kind::CMD_COMPLETE —（購読なし・このモッドのみ）[eid, 自コマンド番号] data=現在まで入力された行（`/` なし、コマンド名を含む）
kind::NET_RECV —（購読なし・このモッドのみ）[eid] data=クライアント側が送ったバイト（mc_net）
struct Event { kind: i32, phase: i32, cancellable: bool, cancelled: bool, nums: Vec<f64>, data: Vec<u8>, list: Vec<(i32, i32, i32)> } — ひとつのイベント（Umbra が渡したバイト列を解いたもの）
Event.num(k: usize) -> f64
Event.int(k: usize) -> i32
Event.text() -> &str
Event.is_pre() -> bool
Event::decode(b: &[u8]) -> Option<Event> — バイト → イベント（event.rs Event::encode 形式）
subscribe(k: i32, phases: i32, priority: i32) -> bool — 購読 (phases = PRE|POST のビット、PRE がない種類は P…
unsubscribe(k: i32)
current() -> Option<Event> — 現在のイベント（マクロが `event` 関数に渡す）
cancel(on: bool) -> bool — 中止 / 解除（PRE のみ）
set_num(k: usize, v: f64) -> bool — ✎ 数値の欄を修正
set_text(v: &str) -> bool — ✎ テキストを修正（CHAT、256 バイトまで）
set_list(keep: &[(i32, i32, i32)]) -> bool — ✎ ブロック一覧を修正 (EXPLOSION
suggest(v: &str) -> bool — タブ補完の返答（CMD_COMPLETE 内でのみ）
args(e: &Event) -> Vec<String> — 自コマンドの引数を空白で分割

## srvitem [mc_srv_item] —（v5 4 段階）アイテム動作
mod ev
ev::USE
ev::HIT_ENTITY
ev::USE_ON_BLOCK
ev::USING
ev::CRAFT — (eng3) このアイテムが結果になるクラフトが成立したとき（`craft`）
struct Hook { ev: i32, item: u32, eid: i32, x: i32, y: i32, z: i32, c: i32, damage: i32 } — フック 1 回分の内容
held(eid: i32) -> Option<(i32, u8, i32)>
damage_held(eid: i32, n: i32) -> bool
consume_held(eid: i32, n: i32) -> i32
give(eid: i32, item: i32, count: u8, meta: i32) -> bool
num(name: &str) -> Option<i32>
craft_slot(slot: i32) -> Option<(i32, u8, i32)> — (eng3) craft フックの中でクラフト欄のひとつ（アイテム、個数、ダメージ値）
craft_nbt(slot: i32) -> Option<Vec<u8>> — (eng3) craft フックの中でそのマスの NBT tag
craft_out(damage: Option<i32>) -> i32 — (eng3) craft フックが返す値（Some(d) = ダメージ値 d・None = 結果なし・0 = そのまま）

## srvpack [mc_srv_pack] —（rtmpack, v7）サーバーモッドパックの読み取り
packs() -> Vec<String> — サーバーパックフォルダーの zip/jar 名（ソート済み）
struct Pack(pub i32) — 開かれたパック（最大 8 個まで同時）
Pack::open(name: &str) -> Option<Pack>
Pack.close()
Pack.find(prefix: &str) -> Vec<String> — prefix で始まるエントリ名
Pack.read(path: &str) -> Option<Vec<u8>> — エントリのバイト（最大 64 MiB）

## store [mc_store] — モッド用キー・バリュー保存領域
get(key: &[u8]) -> Option<Vec<u8>> — 値の読み取り（なければ None）
set(key: &[u8], val: &[u8]) -> Result<(), ()> — 値の書き込み
del(key: &[u8]) -> bool — 削除（存在しないキーなら false）
keys(prefix: &[u8]) -> Vec<Vec<u8>> — 接頭辞で始まるキー（ソート順）
used() -> usize — 書き込んだバイト数（キー+値の合計）
quota() -> usize — 上限（バイト）

## （ルート型）
struct PlayerV1 { x: f64, y: f64, z: f64, yaw: f32, pitch: f32, health: f32, max_health: f32, food: i32, xp_level: i32, xp_progress: f32, gamemode: u8, on_ground: u8, sprinting: u8, sneaking: u8, held_item_id: i16, _pad: [u8; 6] } — 自分のプレイヤー（64 バイト、リトルエンディアン固定レイアウト）
struct ClientV1 { fps: u32, cps_left: u32, cps_right: u32, ping_ms: i32, gui_scale: u32, server_addr_len: u32, flags: u32, _reserved: u32 } — クライアント状態（32 バイト、リトルエンディアン固定レイアウト）
ClientV1::FLAG_IN_WORLD
ClientV1::FLAG_GUI_OPEN
ClientV1::FLAG_MULTIPLAYER
ClientV1::FLAG_HUD_EDIT — HUD 配置エディターが開いている
ClientV1::FLAG_THIRD_PERSON — ---- RTM-B ---- 三人称視点
ClientV1.in_world() -> bool
ClientV1.gui_open() -> bool
ClientV1.multiplayer() -> bool
ClientV1.hud_editing() -> bool
ClientV1.third_person() -> bool — ---- RTM-B ---- 三人称かどうか
ClientV1::FLAG_HIDE_GUI · ClientV1.hide_gui() -> bool — (engcli) F1 で GUI 非表示（バニラの hideGUI）。バニラの renderHand はこのとき 1 人称の手を描かない — モッドが draw3 で描く 1 人称の絵も切ること（flag::VIEW の描画・draw3::arm はエンジンが外す）
struct ItemV2 { id: i16, count: u8, ench: bool, damage: i16, max_damage: i16 } — アイテム 1 スロット（8 バイト）
ItemV2::SIZE
ItemV2::from_bytes(b: &[u8]) -> Self
ItemV2.is_empty() -> bool
struct EffectV2 { id: u8, amplifier: u8, duration_ticks: i32, ambient: bool, particles: bool } — ポーション効果 1 つ（8 バイト）
EffectV2::SIZE
EffectV2::from_bytes(b: &[u8]) -> Self
struct EntityV2 { id: i32, kind: u16, flags: u16, x: f64, y: f64, z: f64, yaw: f32, pitch: f32, head_yaw: f32, health: f32, max_health: f32 } — エンティティ 1 つ（52 バイト）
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
EntityV2.is_mob() -> bool — モブ（生きているもの）
EntityV2.has(flag: u16) -> bool

## ui —（v2）モッド設定画面
open(id: u32) — モッド画面を開く（`id` はモッドが指定した画面番号）
close() — このモッドが開いた画面を閉じる (Esc と同じ → `crate::Even…
button(x: i32, y: i32, w: i32, h: i32, label: &str) -> bool — バニラの GuiButton 見た目のボタン
slider(x: i32, y: i32, w: i32, h: i32, label: &str, value: f32) -> f32 — バニラの GuiSlider 見た目のスライダー

## ui2 [mc_ui2] —（v6）フリードロー
time() -> f64 — ゲーム開始からの秒数（アニメーション用クロック）
dt() -> f32 — このモッドの前回の同一描画からの経過時間（HUD は HUD 同士、画面は画面同士）…
save() -> bool — 現在の変換・アルファをスタックする（深さ 32）
restore() -> bool
saved<R>(f: impl FnOnce() -> R) -> R — save → f → restore
translate(x: f32, y: f32)
scale(sx: f32, sy: f32)
rotate(rad: f32) — ラジアン、画面上で時計回り
alpha(a: f32) — アルファに乗算する（0..1）
clip<R>(x: f32, y: f32, w: f32, h: f32, f: impl FnOnce() -> R) -> R — クリップ枠の中でのみ f を描画する (現在の変換で移動した枠、外側は切…
linear_gradient(x0: f32, y0: f32, x1: f32, y1: f32, a: u32, b: u32) — 線形グラデーション (ローカル座標（x0,y0）で a、(x1,y1) で…
radial_gradient(cx: f32, cy: f32, r: f32, a: u32, b: u32) — 円形グラデーション（中心 a、半径 r で b）
no_gradient()
image_filter(nearest: bool) — 画像フィルタ：`true` = 最近傍（ピクセルアート）、デフォルトは線形
text_style(line_mul: f32, tracking: f32) — 行間倍率（デフォルト 1）・字間（GUI ピクセル、デフォルト 0）
hit(x: f32, y: f32, w: f32, h: f32) -> bool —（モッド画面でのみ）現在の変換・クリップにおいてマウスがその枠内か
struct Radii(pub [f32; 4]) — 角の半径（左上・右上・右下・左下）
Radii::ZERO
Radii::all(r: f32) -> Radii
Radii::new(tl: f32, tr: f32, br: f32, bl: f32) -> Radii
Radii::top(r: f32) -> Radii — 上の 2 角のみ
Radii::bottom(r: f32) -> Radii
rect(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, argb: u32) -> bool — 塗りつぶしの角丸矩形
stroke(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, width: f32, argb: u32) -> bool — 枠線
circle(cx: f32, cy: f32, r: f32, argb: u32) -> bool — 塗りつぶしの円
ring(cx: f32, cy: f32, r: f32, width: f32, argb: u32) -> bool — リング（外半径 r、太さ width）
arc(cx: f32, cy: f32, r: f32, width: f32, a0: f32, sweep: f32, argb: u32) -> bool — 円弧：開始角 a0 から sweep 分 (ラジアン、0 = 右、+ =…
line(x0: f32, y0: f32, x1: f32, y1: f32, width: f32, round: bool, argb: u32) -> bool — 線分。`round` なら丸端、それ以外は角端
shadow(x: f32, y: f32, w: f32, h: f32, radius: f32, blur: f32, argb: u32) -> bool — 影：角丸矩形（半径 radius）を blur GUI ピクセル分ぼかした…
blur(x: f32, y: f32, w: f32, h: f32, r: impl Into<Radii>, strength: f32, tint: u32) -> bool — 背後のゲーム画面をぼかして角丸矩形の中に
image(handle: i32, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], argb: u32) -> bool — 画像（`hud::image_load`・`res::image` ハンドル）
nine(handle: i32, x: f32, y: f32, w: f32, h: f32, insets: [f32; 4], k: f32, argb: u32) -> bool — 9 スライス：画像の端 `insets` (左・上・右・下、画像ピクセル…
mod align — テキストボックスの整列ビット（`Font::draw_box`）
align::{LEFT CENTER RIGHT TOP MIDDLE BOTTOM}
align::ELLIPSIS — 改行せずあふれた場合に「…」
mod weight — 太さ（CSS 数値）
weight::{THIN LIGHT REGULAR MEDIUM SEMIBOLD BOLD BLACK}
struct Metrics { ascent: f32, descent: f32, line_gap: f32, line_height: f32 } — フォント計測（GUI ピクセル）
struct Size { w: f32, h: f32, lines: u32 } — テキスト計測結果
struct Font(pub i32) — モッドが読み込んだフォント（ハンドル）
Font::load(bytes: &[u8]) -> Option<Font> — TTF・OTF バイト
Font::load_index(bytes: &[u8], index: u32) -> Option<Font> — TTC の場合は index 番目のフォント
Font.fallback(other: Font) -> bool — このフォントに無い文字を `other` から探す（チェーン最大 5）
Font.metrics(size: f32) -> Option<Metrics>
Font.draw(x: f32, y: f32, size: f32, weight: i32, argb: u32, s: &str) -> f32 — 1 行テキスト（y = 行ボックス上端、文字は行ボックス中央）
Font.draw_box(x: f32, y: f32, w: f32, h: f32, size: f32, weight: i32, argb: u32, align: u32, s: &str) -> f32 — ボックス内テキスト：幅 w で折り返し（空白・漢字の間）、`align` 整列、…
Font.measure(size: f32, weight: i32, max_w: f32, s: &str) -> Size — 計測（max_w ≤ 0 なら折り返しなし）
Font.width(size: f32, weight: i32, s: &str) -> f32
mix(a: u32, b: u32, t: f32) -> u32 — a・b を t（0..1）で混合した `0xAARRGGBB`
fade(argb: u32, a: f32) -> u32 — アルファのみ乗算した色
mod ease — イージング関数（t 0..1 → 0..1）
ease::{clamp01 linear in_quad out_quad in_out_quad in_cubic out_cubic in_out_cubic out_quart in_out_sine out_back out_elastic smoothstep exp2 exp approach}
struct Anim { t: f32, secs: f32 } — 0..1 を往復するアニメーション値（トグル・ホバーなど）
Anim::new(secs: f32) -> Anim
Anim.step(on: bool, dt: f32) -> f32 — on なら 1 側、そうでなければ 0 側へ dt 分進める
Anim.eased(f: fn(f32) -> f32) -> f32 — イージングを適用した値

## v4 —（v4）共通型
struct Vec3 { x: f64, y: f64, z: f64 } — ワールド座標（ブロック単位）
Vec3::ZERO
Vec3::new(x: f64, y: f64, z: f64) -> Vec3
Vec3.add(o: Vec3) -> Vec3
Vec3.sub(o: Vec3) -> Vec3
Vec3.scale(k: f64) -> Vec3
Vec3.length_sq() -> f64
Vec3.lerp(b: Vec3, t: f64) -> Vec3 — a から b へ t（0..1）
Vec3.arr() -> [f64; 3]
struct Argb(pub u32) — `0xAARRGGBB` 色
Argb::rgba(r: u8, g: u8, b: u8, a: u8) -> Argb
Argb.alpha() -> u8
Argb.with_alpha(a: u8) -> Argb — アルファのみ変更する
ok(v: i32) -> Result<i32, ()> — ホスト結果規則：≥ 0 なら `Ok(値)`、-1 なら `Err(()…
const MAX_TICKS: i32 = 200 — ホストが v4 エフェクトの長さを切り詰める上限（ティック）

## ver —（abi >= 2）現在の接続バージョン
struct GameVersion { protocol: i32, name: String } — 接続バージョン
parse(b: &[u8]) -> Option<GameVersion> — `mc.game_version` バイト → バージョン（4 バイト未満なら No…
game() -> GameVersion — 現在の接続バージョン（ホストが不明な場合は 1.8.9）

## world —（v2）ブロック読み取りとワールド空間描画
struct BlockState(pub u16) — ブロック状態 `id<<4 | meta`
BlockState.id() -> u16
BlockState.meta() -> u8
block(x: i32, y: i32, z: i32) -> Option<BlockState>
blocks(x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32) -> Option<Vec<u16>>
height(x: i32, z: i32) -> Option<i32>
line(a: [f64; 3], b: [f64; 3], argb: u32, width: f32)
bbox(min: [f64; 3], max: [f64; 3], argb: u32)
text(x: f64, y: f64, z: f64, argb: u32, s: &str)
