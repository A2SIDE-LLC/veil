# mods v4-core — 共通枠 + エフェクト `mc_fx`（claude/v4-core）

全体像は `mods-v4.md`。このドキュメントは v4-core レーンの設計・ABI 関数表・残り作業。

## 1. やったこと
- `ABI_V4 = 4` を受け入れ、v4 import モジュール登録表（`src/mods/v4.rs` `MODULES`）、v4 モッドにのみ v4 リンカー、インスタンス全体のゲート（`gate`）、ロード時に `Origin{path, sha256, dev}`。
- マニフェスト add-only 欄 `caps`・`sig`・`sdk`（`src/mods/meta.rs`）。
- `State::ext::<T>()` レーン別状態欄 + `pub(super)` ヘルパー（`mem_of`・`mem_str`・`mem_write`, `State::mod_id/mod_abi/res_bundle/in_init`, `Live::state/state_mut`）。
- roadmap「v3.5 エフェクト」を `mc_fx` として実装：パーティクル（バニラ種類 + 色・サイズ・寿命）、バンドル `.ogg` カスタムサウンド、ビーム（軌跡）、画面色、画面揺れ。
- SDK 0.4.0（`abi = 4` マクロ・`caps`・`SDK_VERSION`・`fx`・`v4` モジュール・`fx::Trail`）、サンプル `fx_spell`・`fx_trail`、hosttest・mods-check v4。

## 2. 状態欄（`State::ext`）
- `HashMap<TypeId, Box<dyn Any + Send>>`。`ext::<T: Default + Send>()` はなければ作成、`ext_ref::<T>()` はなければ None（未使用モッドのコスト 0）。
- モッドを外す・再読み込みすると State とともに消えます。

## 3. `mc_fx` 関数表（ホスト `src/mods/fx.rs`, SDK `mods-sdk/src/fx.rs`）
いつ呼んでもよいです（ティック・HUD・ワールド・イベント）。値が誤っているか上限を超える場合はその呼び出しだけ -1。メモリ外はトラップ。

| 関数（wasm シグネチャ） | 結果・意味 |
|---|---|
| `particle(name_ptr i32, name_len i32, x f64, y f64, z f64, vx f32, vy f32, vz f32, count i32, speed f32) -> i32` | バニラパーティクル。名前は S2A 名前表（EnumParticleTypes, `pkt::known_particle`）。count 1 = `v` が速度そのまま（S2A count 0）、count 2..=64 = `v` はガウス拡散・`speed` はガウス速度（S2A count n）。成功 = count、失敗 -1 |
| `particle_ex(name…, x, y, z, vx, vy, vz, argb u32, scale f32, life i32) -> i32` | 1 個を色（0 = バニラ）・サイズ倍率（0 = バニラ、0.1..=8）・寿命ティック（0 = バニラ、≤200）まで指定。成功 0 |
| `sound(name_ptr, name_len, x f64, y f64, z f64, vol f32, pitch f32, flags u32) -> i32` | モッドバンドル `mc189-res` の `.ogg`。flags bit0 = 位置なし（自分にのみ）。音量 0..1・ピッチ 0.5..2 に丸めます。分類「プレイヤー」、減衰 16 ブロック。成功 0、存在しないリソース・秒間上限 -1 |
| `beam(x0, y0, z0, x1, y1, z1 f64, argb u32, width f32, ticks i32) -> i32` | ticks(1..=200) の間残り、アルファが線形に 0 になる線。モッド線（`r.mod_lines`）距離そのまま = 深度テスト有効。太さ 1..10 px。成功 0 |
| `screen_tint(argb u32, ticks i32) -> i32` | 画面全体の色、ticks の間アルファが減少。ticks ≤ 0 またはアルファ 0 で消します。バニラ HUD の上・モッド HUD の下。モッドが複数なら最も濃いもの |
| `shake(strength f32, ticks i32) -> i32` | **描画カメラのみ**揺らします。0..1、1 = 各方向最大 4 ピクセル（1/4 ブロック）、位相は v3 camera_set shake と同じ `sin(2πt·1.7)`・`cos(2πt·2.3)`。モッドが複数なら最も大きいもの |

上限（モッドごと）：パーティクル秒間 **2000**（個数合計）、一度に **64** 個、サウンド秒間 **20**、ビーム同時 **256**、長さ **200** ティック（10 秒）、名前 64 バイト。

### ゲーム側の適用（`src/mod_fx.rs` 純粋関数 + `src/play/mods_fx.rs`）
- パーティクルは `pkt::spawn_particle` をそのまま踏む = バニラ RenderGlobal.spawnParticle(bfr.b) の **16 ブロック距離カット・particles オプション**（減らすなら 1/3 を最低限、最低なら出さない）。基準位置 = 視点エンティティの足元（`self.feet`）。その後 `spawn_pkt_particle`（S2A と同じ経路）。
- サウンド：`Sound::play_custom(key, bytes, at, vol, pitch)` → サウンドワーカー `Req::Custom`。キー `modfx:<モッド>:<名前>:<ハッシュ>` で一度デコード（lewton）してキャッシュ。再読み込みでバイトが変わればキーも変わります。
- ビームは `mods::world` 結果の線リストの後ろに追加、画面色は HUD、揺れは `third_person_camera` の後（+ v3 camera_set の後）に描画カメラにのみ。
- バンドル `.ogg`：ホスト `res.rs` は `OggS` ヘッダのみ見ます（デコードは最初に再生するとき）。v1~v3 モッドもバンドルに入れられるが、使う import がありません。

## 4. 境界テスト
| テスト | 固定するもの |
|---|---|
| `mod_fx::tests::fx_모드를_켜도_c03_c06_바이트가_같다` | 60 ティック（歩き・回転・ジャンプ・走り）の間エフェクトモッドの有無で onUpdateWalkingPlayer 選択 + `encode_cmd` バイトが同じ。チャット・チャンネル・行動・カメラ・ズーム・ホールド・プリルックが空であること |
| `mod_fx::tests::파티클은_정품_s2a_길을_탄다` | count 1 速度そのまま・色・倍率・寿命、16 ブロック外は破棄、オプション最低なら 0 個、count 10 は 10 個 |
| `mods::tests::v4_모드만_v4_import_모듈을_링크한다` | v1・v2・v3・v4・v4（モジュールなし）ロード、v3+mc_fx 拒否、未知の関数・モジュール失敗 |
| `mods::tests::v4_fx_검사와_꺼내기` | -1 の場合（未知の名前・個数 65・存在しないサウンド・NaN）、取り出すと空に、時間が経てばビーム・色・揺れが消える |
| `mods::tests::v4_예제_fx_spell_fx_trail` | 実際のサンプル wasm を v1・v3 サンプルと同じように読み込み、キー・ティックごとの送出を確認 |
| `mods::tests::v4_매니페스트_필드는_더하기만` | 旧 JSON は空値、新欄の読み取り |

## 5. 例
- `mods-examples/fx_spell` — R: 前方 2.5 ブロックに雷ビーム 3・炎 24・zap.ogg・紫色の閃光・揺れ、続いて 12 ティックにわたって広がる reddust のリング。
- `mods-examples/fx_trail` — G でオン/オフする、自分の周りを回る光のオーブ + `fx::Trail` の軌跡 + 1 周ごとに chime.ogg。
- 音は ffmpeg `aevalsrc` で直接合成したもの（22050 Hz モノラル Vorbis）。画面確認は SHOTS-TODO「v4 fx_spell」・「v4 fx_trail」。

## 6. 残作業・未確認
- （未確認）画面：ビームのアルファのぼかし・画面色の位置・揺れの大きさ・tinted reddust の色が見た目どおりか（SHOTS-TODO）。
- （未確認）音：実機で zap/chime の再生・位置減衰（ヘッドレステストはデコードまで）。
- `particle_ex` の色は生成時に一度だけ決めます。バニラが年齢に応じて色を変える種類（炎など）はバニラの tick 規則がその後を決めます。
- カスタムテクスチャパーティクル（モッド PNG スプライト）は対象外 — パーティクルシェーダーのアトラス拡張が必要（レンダーレーンと同様）。
- 画面エフェクトは色オーバーレイのみ。ブラウス・色収差などの後処理は v4 レンダー（シェーダー）段階。
- 繰り返しカスタム音（エンジン音のような .ogg ループ）はなし — v3 `sound_loop` はバニラ名のみ。必要なら `sound_loop_ex` を候補に。
- `--dev-mod` フラグ・署名検証・サーバー許可は v4-caps。

## 7. 共有ファイルの変更箇所（マージ時に衝突を見る場所）
- `src/mods/abi.rs` — `ABI_V4` の 1 行（他のレーンが同じ行を入れていれば 1 つだけ残す）。
- `src/mods/host.rs` — `State.ext` フィールド・初期化、`State`/`Live` ヘルパー、`Host.linker_v4`、`prepare` タプルに `Origin`、`instantiate` の前半（v4 判定）・判別検査、`mem_*` の `pub(super)`。
- `src/mods/mod.rs` — `pub mod fx;` `pub mod v4;`。
- `src/mods/meta.rs` — 行 3 つ。`src/mods/res.rs` — `.ogg`。`src/mods/tests.rs` — abi 拒否テスト 4→5、末尾に v4 テスト。
- `src/pkt.rs` の `known_particle`、`src/particles.rs` の `last_mut`、`src/sound.rs` の `Req::Custom`・`play_custom`。
- `src/play.rs` — `mod mods_fx;`、揺れ・ビーム・`mods_fx()`・画面色の呼び出しを 1 行ずつ。`src/main.rs` — `mod mod_fx;`。
- `mods-sdk/src/lib.rs` のマクロ（abi = 4 アーム 3 つ・`@body` に `[extra]`）、`Cargo.toml` を 0.4.0、サンプルの Cargo.lock の SDK 版。
- `tools/mods-check.sh` — `V4_MODULES`・`ABI_VERSIONS`・`.ogg`。

## 8. handoff
- ブランチ `claude/v4-core`（基準 2624831）。push しないこと — 統括がマージします。
- テスト：本体 `cargo test --release -j3` 全体 + `mods-sdk` 18 件 + `mods-sdk/hosttest` 37 件。本体のサンプルテスト 2 件（`examples_load_tick_hud_world`・`v4_예제_fx_spell_fx_trail`）は
  `target/mod-examples/...` にサンプルを事前にビルドする必要があり（各サンプルフォルダーで `CARGO_TARGET_DIR=<リポジトリ>/target/mod-examples cargo build --target wasm32-unknown-unknown --release`）、
  hosttest は各サンプルフォルダーの `target/` にビルドする必要がある（`mod_api_demo` は `provider`・`consumer` フォルダーそれぞれ）。
- anim・caps レーンは §4（mods-v4.md）の順に `MODULES` に 1 行 + 自ファイル。`mods-check.sh` の `V4_MODULES` に表を追加。
