# mods v4-render — 後処理・シャドウ・モデル差し替え・動的ライティング（claude/v4-render）

基準 integ `d3bb01a`。全体像は `mods-v4.md`、ロードマップ「v4 レーン」。
このレーンは**レンダラ中核**であり、デフォルト画面を絶対に変えないことを第一原則とします。

## 0. 原則 — オフならピクセル単位で今と同一

- 後処理エフェクトが一つも有効でない場合、`Renderer::post` は `None` となります。シーンは従来通り**サーフェスに直接**描画します。
  カラーテクスチャや合成パスは作らず、深度も読みません。
- シャドウがオフの場合、シャドウテクスチャ・シェーダー変種・パイプラインを作りません。
- モッドが無い場合、メッシャーは `mod_render::block_variant` のアトミック読み込みを 1 回だけ行う（`ANY=false`）。
  エンティティも `ENT_ANY` のアトミック読み込みを 1 回のみ。
- 有効化の経路は 2 つだけ：v4 モッドの `mc_render` import、またはユーザーシェーダーパック（`MC189RS_SHADER_PACK`）。
- すべて**視覚のみ**の変更。ヒットボックス・衝突・物理・サーバー宛ての C03~C06 バイトはそのまま（テストで固定）。
- OptiFine/Iris の **GLSL は非対応**（未確認）。独自の WGSL パック形式のみ受け付けます。

## 1. 後処理パイプライン（`src/render_post.rs`, `src/post.wgsl`）

```
シーン(色+深度) ──> [明部抽出(½解像度)] ──> [水平ブラー] ──> [垂直ブラー]
      │                                                              │
      └────────────────────> [合成: フォグ→水→動的ライティング→ブルーム→カラーグレーディング→ビネット] ──> 画面
                                                                        (その後 HUD は後処理なしで画面へ)
```

- シーンの色はサーフェスと同じフォーマット（非 sRGB）、深度は既存の `Depth32Float`（逆 Z、近い=1）に `TEXTURE_BINDING` を追加して読みます。
- エフェクト：`bloom`（しきい値・強度・柔らかさ）、`vignette`（強度・柔らかさ）、`lut`（16³ 3D LUT + 彩度・コントラスト・明るさ）、
  `fog`（距離ベースのフォグ色）、`water`（スクリーン空間の水面反射近似）、`dyn_light`（深度からワールド座標を復元して加算のみ）、
  `shadow`（下記 §2）。
- HUD は合成後に画面へ描画する — ブルーム・ビネットが HUD の文字をぼかしません。
- 画面サイズが変わった場合はテクスチャのみ再生成します。エフェクトをオフにしてもテクスチャは保持したまま再利用しません（メモリのみ消費）。
- 水面反射は水面を平面 `y = water_level` と見なし、水面より下に見えるピクセルに反射方向のスクリーン色を混ぜます。
  正確な水面判定・遮蔽・法線はありません（未確認）。モッド/パックが `water_level` を決めます（デフォルト 62）。
- 動的ライティングには遮蔽（シャドウ）がない — 壁の向こう側も明るくなり得ます（未確認）。

## 2. シャドウマップ（`src/render_shadow.rs`）

- 太陽/月の方向で 1 枚、2048² の `Depth32Float`。バニラの `celestialAngle` から方向を近似する
  （0 = 日の出の東、0.25 = 正午; 正確なバニラの角度は未確認）。
- 表示中の地形の不透明・カットアウトセクションを同じ間接描画バッファでもう一度描画します。
  シャドウパスにはフラグメントがない → **カットアウトの葉はアルファを見ずにボックス全体で影を落とします**（未確認）。
  エンティティ・手・パーティクルは影を落としません（未確認）。
- 本パスの地形シェーダーは `shader.wgsl` のマーカー（`//@@SHADOW_*@@`）を置換した**変種モジュール**を使います。
  変種でのみワールド座標 varying と group 1 バインディングが生成され、3×3 PCF で `shade()` の結果に乗算します。
  オフの場合は元のシェーダーモジュール・パイプラインをそのまま使います。
- `shadow_strength` uniform（0..1、デフォルト 0.65）。

## 3. `mc_render` ABI (`src/mods/render.rs`)

`mc_abi = 4` のモッドのみリンクされます。ゲートキーパーなし（`allow`）— 見た目だけを変更します。
結果のルールは v2/v3 と同じです：成功 0、失敗 -1、メモリ範囲外はトラップ。

| 関数（wasm シグネチャ） | 結果・意味 |
|---|---|
| `post_pass(name_ptr i32, name_len i32, on i32) -> i32` | 内蔵エフェクトのオン/オフ。名前：`bloom`・`vignette`・`lut`・`fog`・`water`・`dyn_light`・`shadow`。不明な名前は -1 |
| `post_uniform(name_ptr i32, name_len i32, v f32) -> i32` | uniform を設定（範囲外はクリップ）。名前は §4 の表。不明な名前・NaN は -1 |
| `post_enabled() -> i32` | エフェクトが 1 つでも有効なら 1 |
| `block_model_override(id i32, meta i32, model_ptr i32, model_len i32, tex_ptr i32, tex_len i32) -> i32` | ブロック `id:meta` の **見た目のモデル** を ModelFileV1 JSON に置き換え。`meta = -1` はその id 全体。`tex` はアトラスのテクスチャ名。最大 64 個/モッド |
| `entity_model_override(kind i32, model_ptr i32, model_len i32, tex i32) -> i32` | エンティティ種類の身体を v3 ModelFileV1 + `image_load` ハンドルに置き換え。最大 64 個/モッド |
| `entity_anim_override(kind i32, anim i32) -> i32` | エンティティ種類の身体を v4 anim モデル（`anim_load` ハンドル）の **休止ポーズ** に置き換え |
| `dyn_light(x f64, y f64, z f64, argb u32, radius f32, ticks i32) -> i32` | 動的ライトを 1 個、ticks（1..=200）の間。半径は 0.1..=32、`Argb(0)` は白。モッドごとに 32 個 |

- エンティティ種類の番号：`-1` プレイヤー、`0..=255` Spawn Mob type、`1000+` Spawn Object type。
- ブロックモデルのテクスチャ名は `blocks/stone`、`minecraft:blocks/stone`、`textures/blocks/stone.png` のすべてを受け付けます
  （アトラスに存在しない名前の場合はそのリクエストだけスキップします）。
- ブロックモデルは、地形メッシャーがそのブロックのみ異なる `Variant` として焼き付けます。液体・タイルエンティティなど `render != 3` のブロックは対象外です。
  モデルが変わると、読み込み済みのチャンクをすべて再構築します（リクエストが変わったときのみ）。
- モデル空間の規約（ModelFileV1）: ピクセル単位、Y 下向き、正面 +Z、回転点を基準。ブロックは中心が原点で、
  `from [-8,-8,-8] size [16,16,16]` が正確に 1 ブロックです。面の法線で面の明るさ・方向を決め、カリングは無効にします。
- 置き換えは **描画のみ** を変更します。ヒットボックス・衝突・液体判定・サーバー判定はそのままです。
- テクスチャは ModelFileV1 `tex` サイズの **シート** でなければなりません（例：16³ キューブ = 64×32）。アトラスにそのようなシートがない場合、
  既存の 16×16 ブロックテクスチャの一部しか表示されません。リソースパックの PNG をアトラスレイヤーに入れるのは今後の課題です。
  キューブが UV 展開の関係ですべて拒否された場合は、そのリクエストを無視して元のブロックを描画します。

## 4. uniform 表

| 名前 | 既定値 | 範囲 | 意味 |
|---|---:|---|---|
| `bloom_strength` | 0.8 | 0..4 | ブ loom の加算強度 |
| `bloom_threshold` | 0.72 | 0..1 | 明るい部分のしきい値 |
| `bloom_knee` | 0.12 | 0.001..0.5 | しきい値の緩やかな幅 |
| `vignette_strength` | 0.55 | 0..1 | 周辺を暗くする強さ |
| `vignette_softness` | 0.55 | 0.05..1 | ビネットの幅 |
| `lut_mix` | 1.0 | 0..1 | LUT の混合度 |
| `saturation` | 1.0 | 0..2 | 彩度 |
| `contrast` | 1.0 | 0.25..2 | コントラスト |
| `brightness` | 0.0 | -0.5..0.5 | 明るさ |
| `fog_strength` | 0.5 | 0..1 | ポストプロセス霧の強さ |
| `fog_start` / `fog_end` | 48 / 128 | ≥0 | 霧の開始・終了（ブロック） |
| `water_strength` | 0.45 | 0..1 | 水の反射の強さ |
| `water_level` | 62.0 | -64..512 | 水面の高さ |
| `water_ripple` | 0.02 | 0..0.2 | 波の揺らぎ |
| `light_strength` | 1.0 | 0..4 | 動的ライトの強さ |
| `shadow_strength` | 0.65 | 0..1 | 影の強さ |

## 5. シェーダーパック形式（独自のもの）

フォルダー 1 つ + `pack.json` + `.wgsl` + 任意の `lut.rgba`。環境変数 `MC189RS_SHADER_PACK=<フォルダー>` で有効化します。
`pack.json`:

```json
{
  "name": "サンプルパック",
  "version": 1,
  "enable": ["bloom", "vignette", "lut"],
  "uniforms": { "bloom_strength": 0.9, "lut_mix": 0.6 },
  "passes": {
    "bright": "bright.wgsl",
    "composite": "composite.wgsl"
  },
  "lut": "lut.rgba"
}
```

- `enable`: 有効にするエフェクト名（§4 のリスト）。`uniforms`: uniform 名→値。
- `passes`: 任意。`bright`（明部抽出 + 水平/垂直ブラー）と `composite`（合成）を上書きできます。
  ファイルは**完全な WGSL モジュール**であり、`vs_post` と対応するステージの entry point を両方定義する必要があります。
  `bright` を上書きする場合は `fs_bright`・`fs_blur_h`・`fs_blur_v`、`composite` は `fs_composite` が必要です。
  バインディングは `src/post.wgsl` と同じです：group0 binding0 uniform、1 シーン色、2 深度、3 サンプラー、4 LUT 3D、5 ブルーム、6 深度サンプラー。
- `lut`: 16×16×16 RGBA8 = 131072 バイトの生データ（`.rgba`）。なければ恒等 LUT を使用します。
- ロード時にまず `naga` で検証します。不正なファイルがあればパック全体をスキップし、警告を 1 行だけ出力します。
- **OptiFine/Iris の GLSL（shaders/ フォルダーの .fsh/.vsh）は読みません** — 未確認・未対応です。

## 6. パフォーマンス

- 無効時：ポストプロセステクスチャ 0、シャドウテクスチャ 0、シェーダーバリアント 0。フレームパスは従来どおりです。
  モッドがなければメッシャー・エンティティごとにアトミック読み取り 1 回。
- 有効時（測定：RTX 2080 Vulkan、1280×720、**ワールドなしで空のみ**、`cargo test --release -- --ignored bench_post_cost --nocapture`）:
  オフ 0.10ms、全オン（ブルーム・ビネット・LUT・フォグ・水・動的ライト 8 個・シャドウ）0.21ms/フレーム。
  ワールド地形がある場合、シャドウパスが可視セクション数ぶん追加されます（このテストは地形 0 — 実コストは未確認）。
- ポストプロセス合成の bind group は現在毎フレーム再作成しています（深度ビューが変わったときだけキャッシュすればさらに削減可能 — 残課題）。

## 7. テスト

| テスト | 固定するもの |
|---|---|
| `render::tests::post_off_is_pixel_stable_and_on_draws` | ポストプロセス無効時の 2 フレーム間ピクセル同一（デフォルト画面不変）、有効時は画面が変化、GPU パイプライン有効 |
| `render::tests::world_border_pass_validates` | 既存レンダリングパスの回帰なし |
| `shader_check::wgsl_shaders_validate` | `post.wgsl`・シャドウバリアント WGSL の naga 検証 |
| `render_post::tests::*` | デフォルト全オフ、名前・スコープ、LUT 恒等 |
| `render_shadow::tests::*` | マーカー置換、光方向単位ベクトル |
| `mod_render::tests::렌더_모드를_켜도_c03_c06_바이트가_같다` | 60 ティックの歩行・回転・ジャンプ・走行で C03〜C06 バイト同一、チャット・チャンネル・行動・カメラ・ズーム・ホールドなし |
| `mod_render::tests::모델을_블록_공간_육면체로_굽는다` | ModelFileV1 → Variant 6 面、0..1 ブロック空間、uv 0..16 |
| hosttest `render_glow_는_키로_블룸_비네트_LUT_를_켜고_끈다` | サンプルがキーで有効/無効を切り替え、uniform を設定 |
| `tools/mods-check.sh` | `mc_render` のシグネチャ・ABI 4 検査（サンプル render_glow が合格） |

## 8. 未確認

- 画面：ブルームの強さ・しきい値、ビネットの幅、LUT の色、霧の色が見栄えするか（SHOTS-TODO で開発 PC にて確認）。
- 影：方向・バイアス・PCF サイズ、カットアウトの葉影、エンティティ影なし、影の境界の揺れ（shimmer）。
- 水面反射：水面判定が平面近似のため、段差・遮蔽エラーが出る可能性があります。
- 動的照明：遮蔽なし、手元の松明位置は近似（カメラ前方 0.35 ブロック）、燃焼中エンティティの判定はメタ 0 bit0。
- シェーダーパック：実際のユーザーパックで検証していません。`bright` 上書きインターフェースはドキュメントのみ。
- 性能：ワールド地形が存在する実際のシーンでの影のコストは未計測。

## 9. 残作業

- ポストプロセス bind group キャッシュ（深度ビューポインタ）、シャドウマップのテクセルスナップ（揺れ）、カットアウト影フラグメント。
- 水面反射にノーマル/遮蔽（深度比較）を追加、水面自動高さ（バイオーム・水ブロックから）。
- ブロックモデル差し替えのリソースバンドル PNG テクスチャ（アトラス追加レイヤー）— 現状は既存アトラス名のみ。
- モデル差し替え解除 import（`block_model_clear`）・優先度（複数モッド時）。
- ポストプロセス効果の状態はグローバルです。複数モッドが同じ効果をオンにした場合は最後の呼び出しが勝ち、モッドが終了する際に
  自らオフにする規約（`shutdown`）である — モッドごとの所有権・自動解除は残作業。
- モッドが**新しい WGSL パスを追加する** import は存在しない — 現状は内蔵効果のオン/オフとシェーダーパックの `passes` 上書きのみ。
- 画面確認（SHOTS-TODO）と実際のパックのサンプル。

## 10. 共有ファイルの修正箇所（マージ時に衝突が起こりうる箇所）

- `src/render.rs` — `Renderer` フィールド（post/post_pack/shader_terrain/shadow/shadow_globals/shadow_world_bind）、`Env.dyn_lights`、
  深度 usage、`render()` 内のポストプロセス対象・シャドウパス・合成・post 復元、tests 2 件＋bench。
- `src/shader.wgsl` — マーカーコメント 4 件（`@@SHADOW_GLOBALS@@`・`@@VOUT_EXTRA@@`・`@@VS_EXTRA@@`・`@@SHADE_EXTRA@@`）のみ。基本モジュールはそのまま。
- `src/mesh.rs` — `mesh_block` の `let var` 一箇所（cfg mods）。
- `src/entity.rs` — `living_model` の `push_entity_kind` 呼び出し一箇所。
- `src/play.rs` — `env()` の `dyn_lights`、`dyn_lights()` 関数、`apply_render_mods()`・`mods_frame` の先頭行、`apply_packs` の再適用。
- `src/mods/mod.rs` — `pub mod render;`・`render_reqs`・`render_lights`、`after_load`/`leave` の `dirty()`。
- `src/mods/v4.rs` — `MODULES` 一行。`src/mods/render.rs` 新規ファイル。
- `src/main.rs` — `mod render_post;`・`mod render_shadow;`・`mod mod_render;`。
- `src/prof.rs` — `Sec::RPost` 一枠（N 24→25）。
- `src/shader_check.rs` — post・影チェックの二行。`Cargo.toml` — `naga` 依存（dev→通常）。
- `tools/mods-check.sh` — `V4_MODULES` `mc_render` の表。
- `mods-sdk/src/lib.rs` — `pub mod render;` 一行。`mods-sdk/hosttest` — Host フィールド・stub・テスト。

## 11. handoff

- ブランチ `claude/v4-render`（ベース `d3bb01a`）、push しないこと — 統括がマージします。
- ビルド/テスト：`CARGO_TARGET_DIR=<ビルドキャッシュフォルダー> nice cargo build --release -j3`、
  `cargo test --release -j3`。サンプルは `mods-examples/render_glow` で
  `cargo build --target wasm32-unknown-unknown --release` を実行、hosttest はそのサンプルのフォルダー `target/` を見ます。
- 既定画面不変：`post_off_is_pixel_stable_and_on_draws` ＋既存の `rend_golden`・`shader_check` を通過。
- 実画面確認は `SHOTS-TODO.md` の「v4 レンダー」項目。
