# mods v3 コンテンツチャンネルプロトコル（B3）

この表が**基準**です。後に 189rs 専用サーバーはこのドキュメントをそのまま実装し、クライアント（`src/content/`）もこのドキュメントをそのまま実装します。表を変更する際は `PROTO_VERSION` を上げます。
通常サーバー（バニラ等）では、サーバーがこのチャンネルを REGISTER しないため**何も起きません**（正常な動作です）。

## 0. 前提

- 転送はバニラのプラグインメッセージ：S3F（サーバー→クライアント）/ C17（クライアント→サーバー）`CustomPayload`。チャンネル名は下記の 4 つのみ。
- **サーバーが REGISTER で先に通知して初めて**クライアントは送信します（v2 の `channel_send` 規則をそのまま適用：`MC|*` 禁止、1 回あたり 32767 バイト以下、モッドあたり毎秒 20 回）。
  サーバーが送る REGISTER ペイロード：`gesshoku:content\0gesshoku:veh\0gesshoku:cosm\0gesshoku:mod`（NUL 区切り、必要なもののみ）。
- 整数はすべて**ビッグエンディアン**（バニラの PacketBuffer と同じ）。`varint` = バニラの `writeVarIntToBuffer`（最大 5 バイト）。`str` = varint 長（UTF-8 バイト数、最大 32767）+ バイト列。`uuid` = 16 バイト（上位 8、下位 8）。`slot` = バニラのスロット直列化（short id, byte count, short damage, NBT）をそのまま使用。
- すべてのメッセージ：`u8 type` + 本文。未知の type、不足したバイト、上限超過は**メッセージ丸ごと破棄します**（接続は切断しません。警告ログのみ）。
- すべてのリストには上限があります：アイテム定義 4096 個、タブ 64 個、タブあたりアイテム 2048 個、ウィンドウ種類 64 個、乗り物種類 64 個、スロット定義はウィンドウあたり 256 スロット、文字列 1 個は 32767。
- 判定はサーバーが行います。クライアントが送るのは**キー状態・エモート要求・挨拶のみ**であり、アイテムを与える、ウィンドウを開くといったメッセージはクライアント→サーバーには**存在しません**。

## 1. `gesshoku:content` — 挨拶・アイテム・タブ・ウィンドウ種類

### C→S
| type | 名前 | 本文 |
|---|---|---|
| 0x00 | `Hello` | `u8 proto`（=1）· `varint n` · n × `str mod_id`（v3 コンテンツを使用する有効なモッド）。サーバーはこれを受信し、下記の S→C 定義を送信します。クライアントは REGISTER を受信した直後に 1 回送信します |

### S→C
| type | 名前 | 本文 |
|---|---|---|
| 0x00 | `HelloAck` | `u8 proto` · `str server_name` · `u32 content_rev`（定義が変わるたびにサーバーが上げる番号） |
| 0x01 | `ItemDefs` | `u8 mode`（0=追加・上書き、1=全消去して再構築）· `varint n` · n × ItemDef |
| 0x02 | `TabDefs` | `u8 mode`（0=追加・上書き、1=全消去して再構築）· `varint n` · n × TabDef |
| 0x03 | `WindowKinds` | `u8 mode` · `varint n` · n × WindowKind |
| 0x04 | `VehicleKinds` | `u8 mode`（0=追加・同一 kind は上書き、1=既存リストを消去して全置換）· `varint n` · n × VehicleKind（§2） |
| 0x05 | `Reset` | 本文なし。アイテム・タブ・ウィンドウ・乗り物・装飾の定義をすべて消去します（サーバーがモッドコンテンツを無効化した場合）。接続が切れてもクライアントは自ら消去します |

**ItemDef**
```
varint  id            4096 ~ 32000。バニラアイテム id(0~2256) と重複する場合はその定義を破棄 (data/*.json には触れない)
str     name          "gesshoku:wrench" のようなネームスペース:名前。同名が 2 つあれば後のものが優先
str     display       表示名 (§ 書式コード許可)
u8      icon_kind     0=バニラアイテムの見た目を借用 · 1=モッドパック内の PNG(16x16 正方形) · 2=なし(紫黒のスロット)
str     icon          icon_kind 0 なら "id" または "id:damage" (例 "280:0")、1 ならモッドリソースパック(mc189-res) 内のパス "assets/wrench.png" (有効なモッドの読み込み順で最初に一致したもの) または "モッドid:assets/wrench.png" (そのモッドのみ)。名前は a-z 0-9 _ . / - のみ
u8      max_stack     1~64
u16     max_damage    0 なら耐久なし
u8      lines         説明行数
lines × str           説明行 (ツールチップで名前の下、灰色)
u8      rarity        0 白 · 1 黄 · 2 水色 · 3 ピンク (バニラ EnumRarity)
```
S→C の SetSlot/WindowItems/EntityEquipment にこの id が載ってきた場合はバニラの経路をそのまま読み、描画・ツールチップのみこの表を使います。表にない id はバニラ同様「不明なアイテム」として扱います。

**TabDef**
```
str     id            "gesshoku:machines"
str     title         タブ名 (ツールチップ)
slot-less icon: varint item_id (バニラまたは ItemDef id)、u16 damage
varint  n             アイテム数 (≤2048)
n × { varint id, u16 damage }
```
タブはバニラのクリエイティブタブの後ろに連結されます。1 画面にタブ 12 個まで（上 6、下 6）— あふれた場合は Forge 式 ◀ ▶ ページ（バニラ GuiContainerCreative の位置・ページ変数とは異なるため、**Forge 式**としてドキュメント化します）。

**WindowKind**（S2D OpenWindow の `windowType` 文字列が `kind` と一致すればモッドウィンドウ）
```
str     kind          "gesshoku:machine"
i16     width, height 背景サイズ
u8      bg_kind       0=バニラインベントリスロット枠の自動配置(既定の灰色) · 1=モッド PNG
str     bg            bg_kind 1 なら PNG パス
varint  nslots        ≤256
nslots × { i16 x, i16 y }       スロット番号 = リストの順序 (バニラ Container.inventorySlots の番号)
u8      nbars
nbars × { u8 id, i16 x, i16 y, i16 w, i16 h, u8 dir(0→ 1↑ 2← 3↓), u32 argb_fill, u32 argb_back }   進捗バー
u8      ntexts
ntexts × { u8 id, i16 x, i16 y, u32 argb, str default }   テキスト行
```
バー・テキストの値はバニラの S31 `WindowProperty(window, property, value)` で届きます：property 番号 = `bar.id`（0~127、バーの充填 0~1000）または `128+text.id`（整数値。テキストに `%d` があれば置換）。テキスト文字列を丸ごと変更したい場合は `gesshoku:mod` チャンネルを使用します。
**スロットクリックはバニラの C0E のまま** — クライアントはウィンドウ種類を把握していても、クリックパケットの作成にはバニラの `Container.slotClick` 経路を使います。新しいクリックメッセージは存在しません。

## 2. `gesshoku:veh` — 乗り物

乗り物エンティティ自体は、サーバーが**バニラエンティティ**（例：トロッコ・ボート・防具立て）としてスポーンします。ヒットボックス・衝突・サーバーへの位置はそのバニラエンティティのままです。このチャンネルは**描画・予測情報**のみを提供します。

### S→C
| type | 名前 | ボディ |
|---|---|---|
| 0x01 | `Bind` | `varint eid` · `str kind` · `str model`（モッドバンドルのモデル名、空ならデフォルト）· `i16 seat_dx,seat_dy,seat_dz`（1/100 ブロック、座席補正） |
| 0x02 | `Unbind` | `varint eid` |
| 0x03 | `State` | `varint eid` · `u32 seq_ack`（サーバーが最後に処理した自分の入力番号、乗っていなければ 0）· `u32 server_tick` · `f64 x,y,z` · `f32 yaw,pitch` · `f32 vx,vy,vz`（ブロック/ティック）· `u8 flags`（bit0 地上）· `u8 nextra` · nextra × `f32`（回転数・燃料などのサーバー値、モッドが解釈） |

`State` は、**自分が乗っている乗り物は毎ティック**、他のプレイヤーが乗っているものは 5 ティックごとにサーバーが送ればよいです。バニラエンティティの移動パケット（S14/S17/S18）とともに送られ、クライアントは描画用補間にのみ使用します。`yaw,pitch` はサーバー権限の視線です。

**VehicleKind**（`VehicleKinds` の項目）
```
str     kind
f32     max_speed        ブロック/ティック (前進)
f32     accel            ブロック/ティック²
f32     brake            ブロック/ティック²
f32     drag             ティックごとの速度倍率 (例: 0.98)
f32     turn_rate        度/ティック (最大操舵角速度)
f32     gravity          ブロック/ティック² (正の値が下方向)
f32     step_height      ブロック
u8      nextra           State の extra の個数
u8      cam_mode         0=バニラ三人称 · 1=追従 · 2=運転席
```
クライアント予測（§ クライアント予測）はこの定数のみを使用します。バニラエンティティの移動・衝突定数はそのままであり、モッドはこの定数で**描画される位置**だけを先に送ります。予測は位置のみに適用し、`yaw` を予測したりモデルの向きを変えたりしません。

### C→S
| type | 名前 | ボディ |
|---|---|---|
| 0x01 | `Input` | `u32 seq`（1 から、送信順）· `i8 forward`（−1 0 1）· `i8 strafe` · `u8 flags`（bit0 ジャンプ bit1 スニーク）· `u16 extra_keys`（ビット=キー、下記） |

バニラの C0C `Input`（前後・左右・ジャンプ・降りる）は、**常にそのまま**バニラの経路で先に送られます。`veh` の `Input` はそれとは別に、**追加キーが変化したティックまたは 1 秒に 1 回**のみ、キーが押されている状態のまま送ります（自動入力禁止 — 実際のキーから来た値のみ）。`extra_keys` のビット：bit0 加速 · bit1 減速 · bit2 上 · bit3 下 · bit4 警告音 · bit5~15 モッド定義（`action` のモッドキー番号 0~10 に対応）。

### クライアント予測ルール
- 自分が乗っている乗り物（Bind された eid が自分の `ridingEntity`）の場合にのみ行います。キー入力 → 定数で 1 ティック計算 → 描画位置を先に送ります。
- サーバーの `State` が届いたら、`seq_ack` までの入力は破棄し、サーバー位置からその後の入力を再適用します（再生）。予測位置とサーバー位置の差が**8 ブロック以上ならサーバー値へ瞬間移動**、それ未満なら毎ティック差の 1/2 ずつ縮めます。
- サーバーへ送る位置・視線（C03~C06）には予測を**入れません**。予測は描画・カメラ・HUD 用です。
- `State.yaw,pitch` は保存しますが、予測回転には使用しません。レンダーエンティティのバニラ補間 yaw/pitch とサーバー権限の境界を維持します。

## 3. `gesshoku:cosm` — 装飾・HD スキン・エモート（§4）

### S→C
| type | 名前 | 本文 |
|---|---|---|
| 0x01 | `Set` | `uuid player` · `u32 rev`（そのプレイヤーの装飾版）· `varint n` · n × Cosmetic |
| 0x02 | `Clear` | `uuid player` |
| 0x03 | `Emote` | `uuid player` · `str emote_id` · `u32 start_tick`（サーバー tick）· `u8 loop`（0 一度 · 1 繰り返し） |
| 0x04 | `EmoteStop` | `uuid player` |
| 0x05 | `AssetChunk` | `str asset` · `u8 total`（1~64 片）· `u8 index` · `varint len` · bytes(≤16384)。すべての片が揃ったら `Cosmetic.hash`（SHA-1 hex 40 文字）と一致するか確認し、一致しなければ破棄する |
| 0x06 | `Policy` | `u8 flags`（bit0 HD スキン許可 · bit1 OptiFine マント許可 · bit2 エモート許可）— サーバーが有効化したものだけクライアントが受け取る |

クライアントモッドの `emote_play(id)` は、このプレイヤーの kind 3 エモート項目をサーバーが送った順序で数えて名前を選んだ場合にのみ、下記の `EmotePlay` を送信します。リストがない、または `id` が範囲外の場合は送信せず、ホストはエモートのポーズ表を計算しません。

**Cosmetic**
```
u8      kind          0=アタッチモデル(attach) · 1=スキン(skin) · 2=マント(cape) · 3=エモートリスト(emotes)
str     id            "gesshoku:wings", "skin" ...
u8      src           0=モッド同梱内の名前(id で検索) · 1=AssetChunk で送信(asset 名) · 2=URL
str     ref           src 0 なら空文字列、1 なら asset 名、2 なら https URL
str     hash          SHA-1 小文字 hex 40文字 (src 1·2 では必須。src 0 は空文字列)
u8      bone          kind 0 の場合: 0 頭 1 胴 2 右腕 3 左腕 4 右脚 5 左脚 6 マント枠 (その他は無視)
i16     ox,oy,oz      1/100 ピクセルオフセット (kind 0)
```
- スキン（kind 1）: PNG、縦横が **64 の倍数**(64~512)、縦横比 = 1:1 または 2:1、ファイル ≤ 2 MiB。バニラの UV 比率を維持。
- マント（kind 2）: PNG、22x17 比率の整数倍（22k × 17k、k=1~16）。
- 上記に反するもの、`hash` が一致しないもの、サーバー `Policy` が禁止したものは破棄します。
- `src=Bundle` の attach は `id` のすべての `:` を `/` に置き換えた後、有効なモッドのリソース同梱から同じパスの 2 つのファイルを探します。たとえば `gesshoku:wings` は `gesshoku/wings.json`（ModelFileV1）と `gesshoku/wings.png` です。各ファイルはモッドのロード順に最初に一致したものを使用し、拡張子はそれぞれ `.json` と `.png` に固定します。`bone` は 0~6、`ox,oy,oz` は 1/100 ピクセル単位で骨行列に加算します。
- `src=Bundle` の HD スキン・マント画像はモッド同梱の `<id の ':'→'/' >.png` を使用します。AssetChunk・URL 画像は内容の SHA-1(`Cosmetic.hash`)をキャッシュキーとして同じ画像を共有します。マントはバニラの `LayerCape` と同じ骨・揺れ計算を使用し、そのテクスチャを `ctx.capes` に対応するエンティティアトラスレイヤーにコピーします。アトラスの 256px 上限を超える許可マントの元画像は比率を維持して最近傍で縮小し、22×17 の論理領域全体をマント面にマッピングします。
- URL は `https://` のみ、ファイル ≤ 2 MiB、タイムアウト 5 秒。クライアントオプション「リモート装飾を受信」がオフの場合は受信しません（デフォルトはオフ）。
- OptiFine マント（`Policy.bit1` + オプション有効）: `http://s.optifine.net/capes/<名前>.png` を同じレーンで受信します。**オフにできます**。

### C→S
| type | 名前 | 本文 |
|---|---|---|
| 0x00 | `Query` | `varint n` · n × `uuid` — 初めて見えたプレイヤーの装飾を要求する（一度に ≤64） |
| 0x01 | `EmotePlay` | `str emote_id` — 自分のエモートの開始を要求する（サーバーが他の人に `Emote` で配信）。モッドが `emote_play` を呼んだ場合のみ |
| 0x02 | `Equip` | `varint n` · n × `str cosmetic_id` — 自分の装飾の選択（サーバーが検証） |

## 4. `gesshoku:mod` — モッド ↔ サーバー任意メッセージ（任意）

モッド間呼び出し（`call_mod`）は**サーバーと無関係なクライアント内の処理**であり、このチャンネルを使用しません。このチャンネルは `channel_send` のようにモッドが直接生成したバイトをサーバーとやり取りする場合のみ使用する（`mod_id` でルーティング）:

`u8 type=0x01` · `str mod_id` · `varint len` · bytes。クライアント→サーバー、サーバー→クライアントのいずれも同じ。受け取ったモッドは v2 の `channel_recv`（イベント 13）で受け取ります。

## 5. クライアントが守る上限（テストとして固定）

| 項目 | 上限 |
|---|---|
| 1 メッセージ | 32767 バイト |
| アイテム・タブ・ウィンドウ・乗り物の定義数 | §0 の数値 |
| 装飾アセット | 64 個のピース、合計 2 MiB、同一時刻に取得するアセット 8 個 |
| モッドが `call_mod` で渡すデータ | 一度に 16 KiB、呼び出し深度 4、1 ティックあたりの呼び出し時間合計 2 ms |
| サーバーメッセージ処理 | 切断時にすべての定義・状態をクリア |

## 6. 未確認（実装前メモ）

- S2D の `windowType` がバニラの文字列でない場合、バニラの `bcy.handleOpenWindow` がどう動作するか — 実装時に re/src で確認し、`docs/ko/spec/mods-v3-content-handoff.md` に記載します。
- GuiContainerCreative のタブ 12 個・ページ変数と ◀▶ の位置は、バニラ実装との比較が完了するまで未確認です。現在の実装の位置は **Forge 方式**として扱います。

## 7. B3 確定 wasm テーブル（mc_abi >= 3 のみ — abi.rs `V3_IMPORTS`、イベント 17）

C3 SDK と整合する **B3 ホスト canonical** 名・シグネチャ。v2 以下のモッドが使用した場合はロードを拒否します。呼び出しは先にチケットを返し、結果はイベント 17 `ModReply` で送られます。

| import | シグネチャ | 意味 |
|---|---|---|
| `veh_key_bind` | `(key u32, bit u32) -> u32` | `key_register` のキーを乗り物の `Input.extra_keys` ビット（0~15）に割り当てます。そのキーが **実際に押されている間のみ** ビットが立ちます。成功 1、失敗 0 |
| `export_fn` | `(name_ptr, name_len) -> i32` | モッド間 API として公開する関数名（≤32 個、1~64 バイト、空白なし）。**成功 0、失敗 -1**(SDK `export`) |
| `call_mod` | `(id_ptr, id_len, name_ptr, name_len, data_ptr, data_len) -> i32` | 他のモッドの関数を呼び出します。**非同期**：チケット（≥1）または -1（拒否：サイズ・名前・呼び出し数の上限）。返答はイベント 17 |
| `call_reply` | `(ptr, len) -> i32` | `mc_call` の処理中に返答を置きます（≤16 KiB）。成功 1、サイズ超過 0。メモリ範囲外は ABI の一般規則に従いトラップ |

| export | シグネチャ | 意味 |
|---|---|---|
| `mc_call` | `(name_ptr, name_len, data_ptr, data_len) -> u32` | `export_fn` で登録した名前をホストが呼び出します。返答は `call_reply` で置き、成功 0、失敗 0 以外 |

- イベント 17 `ModReply`（購読不要、呼び出し元モッドのみ）: `u32 ticket(LE)` · `u8 code`（0 成功 · 1 存在しないモッド · 2 存在しない関数 · 3 循環 · 4 深度 · 5 時間予算 · 6 大きすぎる · 7 失敗）· データ。
- すべてのモッド呼び出しは、現在のコールバック終了後に処理されます。`mc_call` は対象モッドの別 export 呼び出しであり、対象は caller モッドのストレージを借りません。
- チェーン内に既にあるモッドを呼ぶと循環（3）、チェーン 4 個超過は深度（4）、1 pump 全体で 2ms、モッドあたり 16 呼び出し/pump です。
- 互換性のため、既存 SDK の `mod_reply` import およびイベント 17 `ModCall`/イベント 18 `ModReply` も読み取ります。`mod_reply` を import したモッドは返答をイベント 18 で受け取り、canonical モッドはイベント 17 を受け取ります。新しいモッドは表の `call_reply` + `mc_call` を使用すること。
- エモート・装飾送信（`EmotePlay`/`Equip`/`Query`）を wasm 向けに公開する import は **存在しません**（パケット禁止原則）。`Query` エンコーダのみ `content::cosm::query` として存在します。
