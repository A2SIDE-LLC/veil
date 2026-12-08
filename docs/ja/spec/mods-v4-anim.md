# mods v4 — アニメーション（多関節スケルトン・スキニングメッシュ・クリップ混合・一人称体）

レーン：v4-anim（ブランチ `claude/v4-anim`、基準 2624831）。ロードマップ `docs/ko/spec/mods-roadmap.md`「v4 アニメーション」。
v1〜v3 はそのまま動きます — v4 アニメ import は **`mc_abi() == 4` モッドのみ** が使用でき、1・2・3 モッドが使うとロードを拒否します。
**見える部分だけ** を変更します：ヒットボックス・衝突・移動・サーバーへ送る位置/視線（C03〜C06）には関与しません（§5 テスト）。

## 1. 構造

| ファイル | 内容 |
|---|---|
| `src/mods/anim/mod.rs` | コア（純粋コード）: `Skeleton`・`Bone`（親は常に前、バインドポーズ `Xf`）、`Mesh`（頂点ごとジョイント枠 4 個・重み合計 1、ジョイント枠 =（ボーン、逆バインド））、`Track`・`Clip`・`Layer`、`blend`、`apply_offsets`、CPU `skin`、`load`・`load_clips` |
| `src/mods/anim/gltf.rs` | glTF 2.0 バイナリ（.glb）パーサ（仕様のみを見て自作） |
| `src/mods/anim/bb.rs` | Blockbench .bbmodel・Bedrock .animation.json パーサ（公開ファイルの形式のみを見て自作） |
| `src/mods/anim/host.rs` | import 17 個、モッド別 `ModAnim`（モデル・アクター枠）、`Actor`（層 4・クロスフェード）、ゲーム窓口 `begin_frame`・`on`・`for_entity` |
| `src/mod_anim_draw.rs` | アクター → ワールド頂点 → `mod_model_gpu::push_m3d`（3D スキンと同じ待ち行列・シェーダ・ライトマップ） |
| `mods-sdk/src/anim.rs` | SDK ラッパー `Model`・`Clip`・`Actor`、`body::{HIDE_VANILLA, FIRST_PERSON}` |
| `mods-examples/anim_tail` | 例：尻尾 3 関節（自作の bbmodel・animation.json・png） |

スキニングは **CPU** で行います。理由：既存のモッドモデル・3D スキン（m3d）経路がすでに「ワールド座標の頂点をフレームごとに待ち行列に積む」方式のため、
シェーダ・パイプラインを新たに作る必要がなく、上限（モデルあたり頂点 32768・三角形 32768、フレーム四角形 `MAX_QUADS`）もそのまま使えます。
GPU スキニング（ボーン行列 uniform）は、人の多いサーバーで遅くなった場合にそのとき（§6）。

### 座標
- **アクター空間** = ブロック単位、+Y 上、足原点、前 **+Z**（glTF 規約）。`AnimModel::root` がファイル空間 → アクター空間。
  - glb: root = 単位（1 = 1 ブロック）。
  - bbmodel: 前が北（−Z）、ピクセル → root = Ry(180°)·S(1/16)。
- 体の位置：体行列 `T(rel)·Ry(180 − 体 yaw)`（バニラの RendererLivingEntity と同じ前 −Z 枠）· Ry(180°) · root。
- バニラのボーン位置：`Biped::bone_mat`（バニラモデル空間、y 下・前 −Z）· T(off/16) · Rz·Ry·Rx（度）· S(scale) · **Rx(180°)** · root。
  （S(−1,−1,1)·Ry(180°) = Rx(180°)。テスト `actor_space_maps_front_up_into_game_frames`）

### 補間・混合の規則
- 区間補間 = その区間の **前のキー** の補間。Blockbench のように前が linear で後が catmullrom なら catmullrom。
- linear: 位置・倍率・オイラーは線形、**クォータニオン回転は slerp**（近い側）。step: 前のキーの値。glTF CUBICSPLINE: エルミート（値 [in, v, out]、接線 × 区間長）、回転は正規化。catmullrom: 均一 CR、端は端のキーを繰り返します。
- Loop は `t mod 長さ`（終端時刻 = 始まり）、Once・Hold は終端で停止。Once を `actor_play` で再生すると、終わった後そのフェード時間で自動的にフェードアウトします。
- 混合（`blend`）: 重み 0..1 の層ごとにそのクリップのポーズ（トラックのないボーン・成分は休止ポーズ）を求めたうえで、
  累積 Σw で順に混合します — 回転 `q ← slerp(q, qᵢ, wᵢ/Σw)`、位置・倍率は線形。**層が二つなら正確な slerp。** 三つ以上は順序によって少し異なります。
  Σw < 1 ならその結果を休止ポーズと Σw の割合で混合します（フェードインは休止ポーズから始まる）。不正なクリップ・0・NaN の層はスキップします。
- クロスフェード（`actor_play(fade)`）: 既存の層をすべて target 0、新しい層を 0 → 1、両方とも毎秒 1/fade。すべて切れた層は除去します。4 枠がすべて埋まったら最も軽い枠を使います。
- 時間はゲームがエンティティ描画の冒頭（`begin_frame`）で実際に経過した秒で進みます。一度に最大 **0.25 秒**（`MAX_DT`）。

### Blockbench キー符号（未確認を含む）
- ボーンの休止姿勢：グループ origin（絶対ピクセル）・rotation（度、Rz·Ry·Rx）。ローカル位置 = origin − 親 origin、逆バインド = T(−origin)（キューブ頂点は突出前の絶対ピクセル）。キューブ自身の rotation は読み込み時に頂点に焼き込みます。
- キー（bbmodel `animators`・Bedrock `bones`）は **Bedrock 符号として解釈**：回転 = 休止オイラー +（−x, −y, z）、位置 = 休止位置 +（−x, y, z）ピクセル、倍率 = 乗算。
  Blockbench がキーを Bedrock 符号で保存しているという記憶に依拠したものであり、**Blockbench 画面との照合は未確認**（SHOTS-TODO `v4-anim-tail`）。間違っていれば `bb.rs` の `key_rot`・`key_pos` の 2 行だけ直します。
- glb スケルトに Bedrock クリップを付けると、回転 = 休止クォータニオン · オイラー（キー）、位置 = 休止位置 + キー/16。
- キー値は数値または数値文字列のみ。bbmodel の Molang 式の成分は 0（倍率 1）として個数をログに残し、Bedrock ファイルの Molang 式は拒否。
- bezier は線形として扱います（ハンドル無視）。面 `rotation` 0/90/180/270 は UV を回します。box UV は faces のない旧ファイルのみ（Blockbench 展開順 east·north·west·south / up·down — 未確認）。

## 2. 受け付けるファイルと上限

| 項目 | 上限 |
|---|---|
| ファイル 1 つ（glb·bbmodel·animation.json） | 4 MiB |
| ボーン | 128（bbmodel は `__root` を含む） |
| 頂点 / 三角形 | 32768 / 32768 |
| 関節枠（スキン合計） | 256 |
| モデルあたりクリップ / クリップあたりキー合計 | 64 / 65536 |
| モッドあたりアニモデル / アクター | 16 / 64 |
| アクターあたりレイヤー | 4 |

- glb：BIN チャンク 1 つ（外部 `uri` バッファは拒否）、sparse アクセサは拒否、モーフ（weights チャンネル）はスキップ、内蔵画像は無視（画像は `image_load` で扱う）、三角形でないプリミティブはスキップ。スキンのないメッシュは自分のノードに付きます。NORMAL がなければ面法線の平均。JOINTS_0/WEIGHTS_0 は合計 1 に正規化します。
- bbmodel：`type` がないか cube の要素のみ（mesh・locator はスキップ）。`visibility:false`・`export:false` は除外。`texture: null` の面はありません。新版式（outliner は uuid のみ、本体は `groups`）も読みます。
- リソースバンドル `mc189-res` に `.glb`・`.bbmodel`・`.animation.json` を入れられる（ホスト `res.rs` の検査を追加）。**SDK `mc189_res!` の名前規則はまだ .png・.json のみ** — 例では `include_bytes!` でメモリから読み込みます（§6）。

## 3. ABI（モジュール `mc`、`mc_abi() == 4` のみ）

| import（wasm シグネチャ） | 結果 |
|---|---|
| `anim_load(ptr i32, len i32, tex i32) -> i32` | 冒頭が `glTF` なら glb、でなければ bbmodel。`tex` = `image_load` ハンドル。モデルハンドル ≥0、失敗 -1 |
| `res_anim(name_ptr, name_len, tex) -> i32` | リソースバンドルの `.glb`・`.bbmodel` |
| `anim_free(h)` | モデル解放 + そのモデルのアクターを削除。不明なハンドルは無視 |
| `anim_clips_add(h, ptr, len) -> i32` | 別ファイル（animation.json・bbmodel・glb）のクリップを **ボーン名**で紐付け。付けた数、失敗 -1 |
| `anim_clip_find(h, name_ptr, name_len) -> i32` | クリップ番号（名前 ≤64 バイト）、なければ -1 |
| `anim_clip_len(h, clip) -> f32` | 長さ（秒）、誤りなら -1 |
| `anim_bone_find(h, name_ptr, name_len) -> i32` | ボーン番号、なければ -1 |
| `actor_new(h) -> i32` / `actor_free(a)` | アクターの作成・削除 |
| `actor_layer(a, slot, clip, time f32, weight f32, speed f32) -> i32` | レイヤーの直接書き込み（slot 0..3、clip -1 = 空、重み 0..1、速度 −8..8 — 0 なら時間固定）。0 / -1 |
| `actor_play(a, clip, fade f32, flags) -> i32` | クロスフェード（fade 0..10 秒）。flags bit0 = 同じクリップも最初から。書いた枠 / -1 |
| `actor_time(a, slot) -> f32` | レイヤー時間（空枠 -1） |
| `actor_bone(a, bone, rx, ry, rz, px, py, pz) -> i32` | ボーン追加：混合した後、回転（ラジアン、Z·Y·X）を後から掛け、位置（ピクセル）を加算。すべて 0 = 削除 |
| `actor_attach(a, entity, bone, ox, oy, oz, rx, ry, rz, scale) -> i32` | プレイヤーバニラボーン 0..=11（v3 ボーン番号）に取り付け。位置ピクセル・回転度・倍率 0.1..4 |
| `actor_body(a, entity, flags) -> i32` | エンティティの体位置（プレイヤー・モブ）。flags bit0 バニラの体を非表示、bit1 一人称でも（自分のプレイヤー）。他のビットは -1 |
| `actor_fp_hide(a, bone, on) -> i32` | 一人称でこのボーンとその下を非表示（最も重いボーン基準、三角形単位） |
| `actor_detach(a)` | 置いた位置を解除 |

- メモリ外ポインタはトラップ（そのモッド停止）、値範囲外は -1（v3 規則のまま）。
- アクター 1 つは位置 1 つ（attach と body の最後のもの）。
- `actor_body` + bit0 はバニラの体・重ね着・防具・マント・手のアイテムまで描画しない（`draw_living` が即座に終わる）。
- 一人称の体（bit1）：バニラが自分の体を描画しない一人称では、アクターだけ同じ体行列で描画します（ワールドパス、深度検査あり）。バニラの一人 ighth 腕（手パス）はそのまま描画されるため、両者が重なる可能性がある — モッドが腕ボーンを `actor_fp_hide` で隠すか、そのままにします。頭はカメラが中に入るので隠すこと。
- 描画は、ホストが置かれたアクターを 1 つも持たない場合、エンティティごとに問い合わせない（`on()` のアトミック値 1 つ）。

SDK: `mc189_mod!(T, abi = 4, …)`, `mc189_mod_sdk::anim::{Model, Clip, Actor, body}`.

## 4. ゲーム接続（共有ファイル修正 — マージ衝突予想箇所）

| ファイル | 修正 |
|---|---|
| `src/mods/abi.rs` | `pub const ABI_V4: u32 = 4;` の 1 行（v4-core と同じ行） |
| `src/mods/host.rs` | `instantiate` の版受け入れに `ABI_V4` ＋「v4 import は 4 のみ」の拒否、`State.anim` フィールド・初期値、`mem_of` を `pub(super)` に、`linker` に `anim::host::link`、末尾の窓口 `impl State`（image_count・image・mod_id・bundle_get）・`impl Host`（each_state・each_state_mut） |
| `src/mods/mod.rs` | `pub mod anim;` |
| `src/mods/res.rs` | バンドル拡張子 `.animation.json`・`.glb`・`.bbmodel` |
| `src/mods/tests.rs` | `abi_and_exports_rejected` の拒否する版 4 → 5 |
| `src/main.rs` | `mod mod_anim_draw;` |
| `src/entity.rs` | `begin_frame` 呼び出し（m3d begin_frame の後）、一人称の体（自分の体スキップの直前）、`draw_living` の体の位置（m3d の後）、プレイヤーの骨の位置（v3 push_attached の後）、関数 `anim_first_person` |
| `mods-sdk/src/lib.rs` | `pub mod anim;`、`ABI_VERSION_V4`、マクロ `abi = 4` の行（v4-core と重複） |

## 5. テスト（`cargo test --release`）
- パーサー：`glb_reads_skeleton_mesh_and_clips`、`glb_unskinned_mesh_follows_its_node_and_normals_fill`、`glb_rejects_bad_files`（版・バッファ外アクセサ・uri・ループ・骨数・JOINTS 外・サイズ）、`bbmodel_reads_groups_cubes_and_animations`（面の巻き・UV 正規化・locator スキップ）、`bbmodel_new_format_groups_and_errors`、`bedrock_animation_json_binds_by_bone_name`（glb クリップを bbmodel に割り当てるを含む）。テストファイルはすべてコードで作る（`tests.rs` の `Glb` ヘルパー、`BB` 定数）。
- 数値：`linear_rotation_is_slerp_and_skins`（0.5 秒 = ちょうど 45°、頂点（−√½, 1+√½, 0））、`step_and_cubic_interpolation`（エルミート接線 0 → 1.15625）、`blend_two_to_four_layers`（半々 45°、1:3 67.5°、三層 60°、合計 0.5 → 45°）、`bbmodel_keys_add_to_rest_with_bedrock_signs`、catmullrom 22.5°、`crossfade_moves_weight_and_drops_old_layer`（0.25 秒で 0.5/0.5、Once 自動降下、最も軽いレーン）、`bone_offsets_and_first_person_hide`。
- スキニング（ヘッドレス）: `skinning_rest_is_bind_pose`、上記数値テストの頂点位置、`example_anim_tail_loads`（36 三角形、尻尾の先端がアクター −Z）。
- ホスト：`v4_anim_imports_load_play_and_place`（wat モッド：ハンドル・不正なテクスチャ -1・クリップ割り当て・検索・長さ・アクター 2 体・体/骨の位置・倍率の切断・非表示フラグ）、`v4_anim_imports_need_abi_4`。
- **表示のみ**：`visual_only_packets` — 同じ入力 120 ティックの物理軌道をモッドなしで / アニメモッドを有効にして毎ティック アクターを流し・混合し・スキニングしながら実行し、C03〜C06 `encode_cmd` のバイトが同じであること、モッド出力（チャット・チャンネル・アクション・音）がないこと。
- 描画座標：`mod_anim_draw::tests::actor_space_maps_front_up_into_game_frames`。

## 6. 残タスク
- 画面確認すべて（SHOTS-TODO `v4-anim-tail`）: 尻尾の位置・方向、Blockbench キーの符号、一人称の体、モブの体の位置。
- SDK `mc189_res!` の名前規則に `.glb`・`.bbmodel`（現在はホストのみ受け入れる）。
- モブ（ゾンビなど biped）のバニラの骨の位置 — 現在はプレイヤーのみ（v3 attach と同じ範囲）。体の位置はモブも可能。
- 当たり赤・半透明化・発光骨なし（モッドのアクターは常にアルファ 1、ブロック ライトマップ）。
- GPU スキニング（多数のアクターで CPU コストを再測定して判断）。現在はアクターごとにフレームごとにポーズ混合 ＋ 頂点変換。
- glb: sparse・複数バッファ・組み込みテクスチャ・モーフターゲット・KHR 拡張。bbmodel: mesh 要素、bezier ハンドル、キーの pre/post 両方（現在は data_points[0]）。
- サーバーで他者に同じアニメを表示する（v3 §4 の装飾チャンネルのように）— 今回のレーンの範囲外。

## 7. handoff
- コミット：`1f37916`（コア・パーサー・import・描画・テスト）、`89844a1`（SDK・abi=4 マクロ・サンプル）、この文書・SHOTS-TODO コミット。
- マージ時に v4-core と重なる箇所：`abi.rs` の ABI_V4、`host.rs` の instantiate 判受け入れ行、SDK `lib.rs` の ABI_VERSION_V4・マクロ行、`tests.rs` の拒否判の数字。v4-core の共通判定が入ったら、anim 側の「v4 import は 4 のみ」チェックをその枠組みに移し、`anim::host::IMPORTS` を v4 import リストに統合すればよいです。
- サンプル wasm のビルド：`cd mods-examples/anim_tail && CARGO_TARGET_DIR=<保存先>/target/mod-examples cargo build --release --target wasm32-unknown-unknown`（tools/mkmod.sh は ~/.config/mc189rs/mods にコピーするため、テストの際は使用しないこと）。
- `mods::tests::examples_load_tick_hud_world` は target/mod-examples にサンプル 11 個がビルドされている必要があります（このレーンでビルドして確認済み）。`v3_call_mod_roundtrip_and_errors` は負荷が高いときに 2ms の時間予算（R5）でたまに失敗する — 単独で実行すれば通ります（このレーンの変更とは無関係の既存の時間依存テスト）。
