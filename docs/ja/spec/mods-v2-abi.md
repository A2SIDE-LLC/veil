# mods v2 — 確定 ABI 表（A2 ホスト → B2 SDK・C2 ドキュメント）

状態：**確定版（2026-10-18、claude/mods-v2-host 初コミット）**。`docs/ko/spec/mods-v2.md` の表をレイアウトまで固定したものです。この表と mods-v2.md が異なる場合は **この表が優先** されます。

共通：すべての値は **リトルエンディアン**、構造体は `#[repr(C)]` と同じ順序・パディングなし（以下のオフセットの通り）。すべての out バッファは `(out_ptr: i32, out_len: i32) -> i32` の形で、書き込んだバイト数を返します。足りなければ **必要なバイト数を負の値で**（例：-40 = 40 バイト必要）返します。0 以上なら成功。メモリ範囲外ならトラップ（そのモッドは停止）。

## 1. 構造体レイアウト

### ItemV2 — 8 バイト
| オフセット | 型 | 意味 |
|---|---|---|
| 0 | i16 | アイテム id（空欄 = 0） |
| 2 | u8 | 個数（空欄 = 0） |
| 3 | u8 | エンチャント有無（1/0） |
| 4 | i16 | 耐久値（damage/meta） |
| 6 | i16 | 最大耐久値（不明なら 0） |

### EffectV2 — 8 バイト
| 0 | u8 | エフェクト id |
|---|---|---|
| 1 | u8 | 強化値（amplifier） |
| 2 | i32 | 残りティック |
| 6 | u8 | ambient(1/0) |
| 7 | u8 | パーティクル表示（1/0） |

### EntityV2 — 52 バイト
| 0 | i32 | エンティティ id |
|---|---|---|
| 4 | u16 | kind: プレイヤー = 0xFFFF、モブ = スポーンタイプ、物體 = 0x8000 \| タイプ |
| 6 | u16 | flags（下記ビット） |
| 8 | f64 | x |
| 16 | f64 | y（足元） |
| 24 | f64 | z |
| 32 | f32 | yaw（度） |
| 36 | f32 | pitch（度） |
| 40 | f32 | head_yaw（度） |
| 44 | f32 | health（不明なら -1） |
| 48 | f32 | max_health（不明なら -1） |

flags ビット：bit0 発火中、bit1 しゃがみ、bit2 走行中、bit3 透明、bit4 地上（on_ground）。

### 文字列・JSON
- `entity_name`: UTF-8 バイト（§ カラーコードを含む可）。
- `scoreboard`・`tab`: UTF-8 JSON。形式は mods-v2.md §1 の通りです。

## 2. 読み取り API（import モジュール `mc`）
| 関数（wasm シグネチャ） | 結果 |
|---|---|
| `inventory(out, len) -> i32` | 0..44 スロット × ItemV2 = 360 バイト（ウィンドウ 0 の番号順） |
| `effects(out, len) -> i32` | EffectV2 配列。個数 = 戻り値 / 8 |
| `scoreboard(out, len) -> i32` | JSON |
| `tab(out, len) -> i32` | JSON |
| `block(x i32, y i32, z i32) -> i32` | `id<<4 \| meta`、チャンクを未ロードなら -1 |
| `blocks(x0,y0,z0, x1,y1,z1 : i32 ×6, out, len) -> i32` | u16 配列。スロット順：y 外側、z 中央、x 内側（x が最速）。終端座標を含みます。1 辺最大 64、y 最大 256 — 超過なら -1。必要バイト = スロット数 × 2 |
| `height(x i32, z i32) -> i32` | その柱の最も高い不透明ブロックの y、なければ -1 |
| `entities(out, len) -> i32` | EntityV2 配列（自クライアントの描画範囲内）。個数 = 戻り値 / 52 |
| `entity_name(id i32, out, len) -> i32` | 名前のバイト。なければ -1 |
| `entity_equip(id i32, out, len) -> i32` | ItemV2 5 個 = 40 バイト、順序：**手、靴、ズボン、防具、兜**。不明なら空スロット（0） |

## 3. 描画・リソース API
| 関数 | 結果 |
|---|---|
| `hud_item(x i32, y i32, id i32, damage i32, count i32, ench i32)` | バニラアイテム描画（RenderItem.renderItemAndEffectIntoGUI + renderItemOverlays — ホットバーと同じ経路、個数・耐久バー）。`mc_hud`・画面描画内でのみ、1 フレーム 256 個。`ench` は受け取るが、きらめきはゲーム全体にまだ存在しないため描画しない |
| `image_load(ptr i32, len i32) -> i32` | PNG → テクスチャハンドル（0 以上）、失敗 -1。モッド毎に最大 16 枚、1 枚 512×512 以下、PNG 2MB 以下。モッドをアンロードまたは再ロードするとスロットを返却 |
| `hud_image(h i32, x i32, y i32, w i32, h i32, u0 f32, v0 f32, u1 f32, v1 f32, argb u32)` | 描画（uv 0..1 はその画像全体）。`mc_hud`・画面描画内でのみ |
| `world_line(x0..z1 f64 ×6, argb u32, width f32)` | ワールド線 — **深度テスト有効**、太さ 1..10 px（画面空間）。`mc_world` 内でのみ、1 フレーム 8192 個 |
| `world_box(x0..z1 f64 ×6, argb u32)` | ワールド Box 枠 12 エッジ — **深度テスト有効**、1px（F3+B renderDebugBoundingBox の太さ） |
| `world_text(x f64, y f64, z f64, argb u32, ptr i32, len i32)` | ワールド名札 — **深度テスト有効**。renderLivingLabel と同じビルボード・サイズ・黒 0.25 背景、§ カラーコード。1 フレーム 512 個、256 バイト |
| `sound_play(ptr i32, len i32, vol f32, pitch f32)` | 自分にのみ聞こえるバニラサウンド（位置なし）。名前 64 バイト英数字・`._:-/`、音量 0..1・ピッチ 0.5..2 に丸め、1 秒 20 回 |

## 4. 操作 API
| 関数 | 規則 |
|---|---|
| `set_zoom(mul f32)` | FOV 倍率 0.1..1.0（広げる禁止）、毎フレーム維持 |
| `set_hold(kind i32, on i32)` | kind 0 トグルスプリント、1 トグルしゃがみ — バニラ KeyBinding.pressed と同様に扱う |
| `freelook(on i32)` | カメラのみ回転 — サーバーへの視線（C05）はそのまま |
| `action(kind i32, arg i32) -> i32` | **実際の key down イベント（kind 3、down=1）処理中のみ、その押下につき 1 回。**成功 1、失敗・その他は -1。kind 0 ホットバー選択（arg 0..8）、1 アイテム右クリック 1 回、2 アイテム破棄（Q）、3 インベントリを開く |
| `channel_send(name_ptr, name_len, data_ptr, data_len)` | サーバーが REGISTER で通知したチャンネルのみ、毎秒 20 回 — **未実装（今ターン）**、下記状態参照 |

## 5. 購読ビットとイベント kind（v1 に追加）
| 購読ビット | イベント kind | データ |
|---|---|---|
| bit8 | 8 `packet_in` | `id u8` + 原文ボディ（読み取り専用、キャンセル不可） |
| bit9 | 9 `world` | なし（mc_world 呼び出し時点） |
| bit10 | 13 `channel_recv` | チャンネル名長 u16 + 名前 + データ |
| （購読なし） | 10 `screen_draw` | `gw u32, gh u32, mx i32, my i32, partial f32`（20 バイト） |
| （購読なし） | 11 `screen_mouse` | `button i32, down u8, x i32, y i32`（**13 バイト**：0..4 button、4 down、5..9 x、9..13 y） |
| （購読なし） | 12 `screen_key` | `code i32, char u32`（8 バイト、char なしは 0） |
| （購読なし） | 14 `screen_close` | なし（Esc で閉じる） |
| （購読なし） | 15 `open_settings` | なし —「モッド」リストの「設定」ボタン |

- **ビット 10 の重複整理**：購読ビット 10 は kind 13 `channel_recv` のみです。画面イベント 10・11・12・14・15 は**購読ビットでは送りません**（ホスト `abi::sub_bit` は None）— 画面を開いたモッド（10・11・12・14）・「設定」を押したモッド（15）にのみ送られます。ビット 10 を購読したモッドが画面イベントを受け取ることはありません（テスト `v2_screen_settings_draw_mouse_key_close`）。SDK の `sub::CHANNEL_RECV = 1<<10` と同じです。
- 画面イベント 10・11・12 は**モッド画面が開いている間のみ**送られます。Esc はホストが閉じて 14 を送ります（モッドは阻止できません）。
- `screen_open(id u32)`（import）: ホストがモッド画面を開きます（`id` はモッドが使う画面番号、ホストはそのまま扱う）。**人間の入力処理中のみ**受け付けます — key down(kind 3、down=1)・`open_settings`（15）・モッド画面内のマウス/キー。それ以外（ティック・HUD 等）で呼ぶと無視します（操作を勝手に奪わないため、テスト `v2_screen_open_on_key_down_only`）。ゲーム中に開くと枠だけの画面が表示され、閉じるとゲームに戻り、「モッド」リストから開くとその画面内に描画します。
- `ui_button(x i32, y i32, w i32, h i32, ptr i32, len i32) -> i32`: `screen_draw` 内でのみ。バニラ GuiButton(avs.drawButton、widgets.png) の外観、マウスが上にあれば 1、なければ 0。クリックは 11 `screen_mouse` で受け取り、モッドが判定します（上で押すとホストがバニラクリック音 gui.button.press を鳴らす）。高さは 20 で描画します。
- `ui_slider(x i32, y i32, w i32, h i32, ptr i32, len i32, value f32) -> f32`: `screen_draw` 内でのみ。バニラ GuiSlider(awj) の外観。つまみをドラッグ中ならそのフレームのマウスから求めた新値 `(mx-(x+4))/(w-8)`（0..1）、そうでなければ受け取った値を 0..1 に丸めてそのまま返します。

## 6. 境界（§0、テストで固定すること）
1. パケット送信 API は**存在しません**。
2. `action` は key down 処理中に 1 回のみ成功 — それ以外の呼び出しは -1（テスト `action_outside_key_down_fails`）。
3. ワールド描画（`world_*`）は常に深度テストあり — 線・ボックスは src/mod_world.rs（Z 逆方向 GreaterEqual、深度書き込みオフ、テスト `mod_lines_depth_test_is_on`）、文字はエンティティの名前タグと同じ深度テスト付きパス（P_TAG）だけを使います（壁越しに薄く見えるパスはありません）。devtools のデバッグ線（深度テストなし）とはコードを共用しません。

## 7. 状態（A2 が実際に実装したもの — 2026-10-18 初回実装ターン）
- **実装済み**：§2 `block`・`blocks`・`height`（借りたワールドは `mods::with_view` の中でのみ読み取り可能、外は -1/0xFFFF、テスト `v2_read_sees_world_only_inside_view`）、§1 構造体レイアウト 3 種（`ItemV2`・`EffectV2`・`EntityV2`、`src/mods/abi.rs`、テスト `v2_layouts_match_abi_table`）、§4 `action`（ホストの key-down ウィンドウ + 押下 1 回のみ + 引数チェック、ゲーム側は `play.rs` `mods_action` が kind 0 ホットバー・1 右クリック・2 Q 破棄・3 インベントリを処理）、§6 境界のうち ①②（テスト）、§5 サブスクライブビット 8・9・10 は予約のみ。
- **未実装（B2 は呼び出さないこと — リンクできずロードが拒否される）**: §2 の読み取り API のうち `inventory`・`effects`・`scoreboard`・`tab`・`entities`・`entity_name`・`entity_equip`)、§3 描画・リソース全般（`hud_item`・`image_load`・`hud_image`・`world_*`・`sound_play`）、§4 `set_zoom`・`set_hold`・`freelook`・`channel_send`、§5 スクリーン API（`screen_open`、イベント 10~15）、`packet_in`・`channel_recv`・`world` イベントの配信。
- 未実装の理由と順序は `docs/ko/spec/mods-v2-host-handoff.md` を参照。
- テストで固定済み：パケット送信・ウィンドウクリック・インタラクション（`send_packet`・`window_click`・`use_entity`・`attack`・`set_look`・`move`）の import はリンクされない（`v2_forbidden_imports_are_not_linked`）。
- **2026-10-18 描画レーン（claude/mods-v2-draw）追加実装**：§3 全般（`hud_item`・`image_load`・`hud_image`・`world_line`・`world_box`・`world_text`・`sound_play`）、§5 スクリーン API（`screen_open`・`ui_button`・`ui_slider`、イベント 10・11・12・14・15、「モッド」リストの「設定」ボタン）。上記「未実装」リストからこれらは除外されます。mc_abi 1・2 の両方を受け付け、v1 モッドが v2 import を使うとロード拒否。
