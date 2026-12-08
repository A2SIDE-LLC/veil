# mods v6 レーン C — 自由 UI 描画 `mc_ui2`

ブランチ `claude/v6c`（integ 39842eb から）。クライアント専用・描画専用。利益を与える情報は一切読み取らない — すでに存在する読み取り API（mc_hud・スクリーンイベント）で得たものを**きれいに描くだけ**です。

## 1. 一目でわかる概要

- 新しい import モジュール `mc_ui2`（V4Module、許可バンドル `ui`）。`mc_abi` ≥ 4 のモッドが import するとリンクされます。
- 描画は `mc_hud`（HUD）とモッドスクリーン描画（イベント 10）の**中でのみ**受け付けます。外から呼ぶと何もせず 0。
- 座標単位は **GUI ピクセル f32**（hud_rect と同じ ScaledResolution 後の座標）。小数のまま。シェーダーが実際のウィンドウピクセルで縁を滑らかにするため、GUI 倍率・ウィンドウサイズに依らず鮮明。
- 色は `0xAARRGGBB`（事前乗算しないアルファ）。戻り値 `i32` 1 = 描いた/成功、0 = 破棄（クリップ外・上限・描画外）。
- **どのモッドも mc_ui2 を使わなければ** Hud 描画コマンドの順序・バインディングは従来どおりです（§6 ピクセル同一確認）。
- コード：`src/ui2/`（paint・font・gpu・shot）、`src/mods/ui2.rs`（import）、SDK `mods-sdk/src/ui2.rs`、サンプル `mods-examples/ui_showcase`。

## 2. API 表（`mc_ui2`）

wasm 形式：F=f32、I=i32/u32、D=f64。`tools/mods-check.sh` の表と同じ。

| 関数 | 引数 → 戻り値 | 役割 |
|---|---|---|
| `frame_time` | （）→ D | 単調時刻（秒）。どこでも |
| `frame_dt` | （）→ F | 同種（HUD/スクリーン）の前回描画との間隔（秒、0..0.25） |
| `save` / `restore` | （）→ I | 変換・アルファ・クリップ深度・グラデーション・文字形状の保存/復元（深度 32） |
| `translate` `scale` | （x, y） | 現在の変換に乗算 |
| `rotate` | （rad） | 時計回り（画面 y 下向き） |
| `alpha` | （a） | アルファ乗算（0..1） |
| `clip_push` / `clip_pop` | （x,y,w,h）→ I /（）→ I | クリップ矩形（現在の変換の AABB）の交差スタック（深度 32）。回転した変換では AABB でクリップ |
| `grad_linear` | （x0,y0,x1,y1, argb0, argb1） | 次の図形から線形グラデーション（ローカル座標） |
| `grad_radial` | （cx,cy,r, argb0, argb1） | 円形グラデーション |
| `grad_none` | （） | グラデーション解除 |
| `image_filter` | （nearest） | 1 = 最近傍、0 = 線形（既定） |
| `text_style` | （line_mul, tracking） | 行間倍率（0.5..4）、文字間（GUI px、-4..32） |
| `rect` | （x,y,w,h, r_tl,r_tr,r_br,r_bl, argb）→ I | 隅ごとに半径が異なる SDF 角丸矩形 |
| `stroke` | （x,y,w,h, r×4, width, argb）→ I | 枠線（矩形の内側に width） |
| `circle` | （cx,cy,r, width, argb）→ I | width 0 = 塗り円、>0 = リング |
| `arc` | （cx,cy,r, width, a0, sweep, argb）→ I | 円弧（丸端、ラジアン、a0 0=右、時計回り） |
| `line` | （x0,y0,x1,y1, width, cap, argb）→ I | cap 0=平端 1=丸端 |
| `shadow` | （x,y,w,h, radius, blur, argb）→ I | 角丸矩形の影（ガウス、σ = blur/2） |
| `blur` | （x,y,w,h, r×4, strength, tint）→ I | 背景のぼかし（0..1）+ 色重ね。ぼかしできないサーフェスでは tint のみ |
| `image` | （h, x,y,w,h, u0,v0,u1,v1, argb）→ I | image_load/res_image の画像を uv で、argb で色乗算 |
| `image_nine` | （h, x,y,w,h, l,t,r,b, k, argb）→ I | 9 分割（インセットは画像ピクセル、k = 画面倍率） |
| `font_load` | （ptr, len, index）→ I | TTF/OTF/TTC を読み込みます。モッド内番号（0..）または -1 |
| `font_fallback` | （f, fb）→ I | f に無い文字を fb から探す（チェーン最大 4） |
| `font_metrics` | (f, size, out) → I | out 16B: ascent、descent、line_gap、line_height (f32、GUI px) |
| `text` | （f, x, y, size, weight, argb, ptr, len）→ F | 1 行（y = 行の上）。戻り値 = 幅 |
| `text_box` | （f, x,y,w,h, size, weight, argb, align, ptr, len）→ F | 矩形内での折り返し・整列・クリップ。戻り値 = 描いた高さ |
| `text_measure` | （f, size, weight, max_w, ptr, len, out）→ I | out 12B: 幅、高さ（f32）、行数（u32）。max_w ≤ 0 なら折り返しなし。描画外でも可能 |
| `hit` | （x,y,w,h）→ I | 最後のマウス位置が（現在の変換・クリップ基準で）矩形内か |

- align ビット：横 0=左 1=中央 2=右・縦 0=上 4=中央 8=下・16=溢れたら `…`。
- weight: 100..900（400 既定）。フォントに `wght` 可変軸があればその値を、なければ 600 以上で擬似ボールド（膨張）。
- size: em サイズ 1..256 GUI px。

### 2.1 上限

| 項目 | 値 |
|---|---|
| フレームあたりの図形（グリフ含む） | モッドごとに 16384（超過分は破棄して 0） |
| フォント | モッドごとに 8 個、1 個 16 MiB、合計 32 MiB |
| 1 回の文字描画 | 8192 バイト（UTF-8） |
| 画像（image_load・res_image） | mc_ui2 を使うモッドは **64 枚**（以前は 16） |
| 変換/クリップ深度 | 32 / 32 |

### 2.2 画面イベント・ホイール

- 画面描画イベント（10）のデータが 32B に拡張：以前の 20B の後ろに `dt f32 @20`, `time f64 @24` を追加。先頭 20B はそのままのため、既存モッドへの影響はなし。
- モッド画面でのマウスホイール = `EV_SCREEN_MOUSE` のボタン 8（上）・9（下）、down=1、最後のマウス座標。

## 3. SDK (`mc189_mod_sdk::ui2`)

`rect(x,y,w,h, Radii::all(4.0), argb)`, `stroke`, `circle`, `ring`, `arc`, `line`, `shadow`, `blur`, `image`, `nine`, `saved(|| ..)`, `clip(x,y,w,h, || ..)`, `translate/scale/rotate/alpha`, `linear_gradient/radial_gradient/no_gradient`, `Font::load(bytes)`・`fallback`・`metrics`・`draw`・`draw_box`・`measure`・`width`, `align::*`, `weight::*`, `mix`・`fade`, `time()`・`dt()`.

`ease` モジュール：linear、in/out/in_out quad・cubic、out_quart、in_out_sine、out_back、out_elastic、smoothstep、`approach(cur, target, rate, dt)`（フレーム非依存の指数接近）。`Anim::new(secs)` + `step(on, dt)` + `eased(f)` でトグルアニメーション。

## 4. 実装

### 4.1 描画（src/ui2/gpu.rs）

- インスタンス SDF 矩形 1 つの大型パイプライン（Inst 176B）。種類：角丸矩形・枠線・円/円弧・線・影・グリフ・画像・ぼかし。
- エッジ AA は `fwidth` による実ピクセル幅。クリップはフラグメントシェーダーで GUI 座標にて行います（バッチを分割しない）。
- 影 = Evan Wallace の角丸ボックスガウス近似（±3σ 外は計算を省略）。SDF 式は Inigo Quilez（sdRoundBox, sdArc）。出典は THIRD_PARTY.md。
- Hud のバッチ行に `Blend::Ui2` を追加し、`hud_*` との前後順序を維持します。ui2 バンドルの後に Hud バインディングを再び設定します。ui2 がなければこのコードは実行されません。
- バインドグループは（モッド画像配列, ぼかしテクスチャ）が同一なら再生成しません。

### 4.2 フォント（src/ui2/font.rs）

- **ab_glyph 0.2.32（Apache-2.0）+ ttf-parser 0.25（MIT/Apache-2.0）** — 純粋な Rust 製で、どちらもすでに Cargo.lock に存在していた（sctk-adwaita 経由）。新しい C 依存はなし。
- グリフは**実際のウィンドウピクセルサイズ**でラスタライズし、R8 2048² アトラスにシェルフ配置。回転なしの変換ならピクセルにスナップして鮮明。回転する場合は線形サンプリング。
- アトラスが満杯になったら空にして、そのフレームを再描画する（`atlas_resets` カウント）。
- 改行：空白、漢字・かなの間。ハングルは語句単位、語句が行より長い場合は文字単位。
- 字間：`kern` テーブルのみ。**GPOS・シェーピング（アラビア語・インド系文字の合字）はなし** — ハングル・漢字・ラテン文字は問題ありません。
- 同梱フォント：Noto Sans CJK KR のサブセット（使用文字のみ、pyftsubset、約 40KB ×2）。**SIL OFL 1.1**、© Adobe、予約フォント名なし。`mods-examples/ui_showcase/assets/OFL.txt` を同梱。

### 4.3 背景ぼかし

- そのフレームの画面テクスチャ（表面に COPY_SRC があるとき。なければオフスクリーン対象）をコピー → 半解像度の二段 kawase ダウン 5 パス → 描画時に `strength*4` の lod で 8 タップのアップ サンプリング。
- ぼかし図形が一つもなければコピー・ダウンを行いません。
- 表面に COPY_SRC がない場合は tint のパネルだけを描画します（未確認 — この経路は実機で見ていません）。

## 5. コスト（ビルドサーバー GTX 750、1600×900、`mc189 ui2test --bench 6`）

`ui2test` はヘッドレスで背景（パノラマ・色帯・文字）の上に実際の wasm モッドを動かし、prof 区間（Sec::Mods、RHud）と GPU タイムスタンプを測ります。

| 状況 | モッド呼び出し | Hud CPU | GPU | 図形数 |
|---|---|---|---|---|
| 画面なし | 0 | 0.0641 ms | 0.2422 ms | |
| 空モッド画面 | 0.0032 ms | 0.0654 ms | 0.2450 ms | |
| サンプル画面 | 0.2322 ms | 0.2807 ms | 2.5138 ms | 210 |
| サンプル HUD | 0.0188 ms | 0.1850 ms | 0.5197 ms | 16 |

- 最適化後の値です（影の ±3σ 外計算の省略 + バインドグループキャッシュ）。フレーム数：画面なし 6443、空モッド画面 6372、サンプル画面 1614、サンプル HUD 4458（1600×900、各 6 秒）。
- 最適化前の同じコマンドの値：画面なし 0.063/0.240、空モッド画面 0.0033/0.064/0.244、サンプル画面 0.259/0.376/2.72、サンプル HUD 0.024/0.233/0.529。画面 GPU は 2.72→2.51 ms、Hud CPU は 0.376→0.281 ms に減りました。其余は測定の揺らぎの範囲内。
- 「空モッド画面」= 手書きの何も描画しない画面モッド（`mc_ui2` を使わない）。
- サンプル画面の重みは大部分が全画面ぼかしパネル + 大きな影。除いて測ると：ぼかしオフ 2.14ms、影オフ 1.82ms、両方オフ 1.24ms（最適化前の値 — 最適化後の再測定はしていない）。

## 6. ピクセル一致確認

両バイナリを同じ条件で動かし**ピクセル単位で**比較しました。

- A = 手を加えていない integ 39842eb ビルド（`v6c-lane/mc189-base`）、B = このブランチのビルド。
- `hudtest` バリアント 5 種：基本、`--extended`、`--scale 2`、`--unicode`、`--extended --scale 3 --unicode`。
- サイズ 3 種（1600×900・1280×720・854×480）× バリアント 5 種 = 15 組。すべて `PIL.ImageChops.difference` の bbox が `None` — **ピクセル完全一致**。
- PNG ファイルのバイトは同じではありません。HUD 右側の `Mem:` 行が実行ごとに異なる RSS を出力するためで、同じバイナリ同士を比較してもバイトは変わります。ピクセル比較で確認しました。
- コマンド：両フォルダーでそれぞれ `mc189 hudtest <変形>` → `.scratch/screens/hud-*.png` → `python3 pixdiff.py A B`。
- 一度（初回ビルド直後）画面の画像 3 枚が UI なしで出たことがあります。同じバイナリでその後 20 回ほど再実行すると毎回正常で、原因は**未確認**。上記のピクセル一致確認は正常に出た回の画像で行いました。

## 7. サンプル `ui_showcase`

- 右 Shift(54) または「モッド設定」→ 設定パネル：ぼかし背景、影、左側カテゴリリスト、切り詰めスクロールリスト（ホイール）、カードごとのアニメーショントグル（角丸 3）、9 分割バッジ、ハングル TTF（通常・太字）。
- HUD: 右上の小さなカード（FPS・ピン・ゲージ）。
- 薬囊形ボタン・絵文字なし、角丸 3〜6。

## 8. 未確認

- 実際のプレイウィンドウ（表面）経路での描画・ぼかし — ヘッドレス ui2test はオフスクリーン対象のみ。同じ Hud::encode を通るが画面として見たことはありません。
- COPY_SRC のない表面のぼかし代替経路。
- レーン A（権限バンドル）との接続：`mc_ui2` → バンドル `ui` の名前だけ決めました。許可判定コードはここでは触っていません。
- `res_font`（リソースバンドルからフォントを読む）なし — 現在は `include_bytes!` で wasm 内に埋め込みます。
- GPOS 字間・シェーピング。
- gui エンティティ（インベントリの人型）分割描画と ui2 が併存するときの順序 — コードでは処理したが画面確認なし。
- プレイ中の tools/perf-pix.sh — **未確認**（ワールド・実機ウィンドウが必要だが、今回はヘッドレス hudtest・ui2test のみ実行した）。
