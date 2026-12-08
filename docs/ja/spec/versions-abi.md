# 互換モード エンジン↔バージョンモジュール ABI 草案

この文書はステップ 0 の境界草案です。まだ C ABI を実装したりモッドをダウンロードしたりしません。まず Rust 内部の静的モッドとして動作を固定した後、以下のレイアウトを `cdylib` と WASM の両方に適用します。すべての数値・パケットフィールドがバニラ jar との照合を終えたわけではなく、バージョン表の `未確認` は公開プロトコルの知識だけに基づいて記した部分です。

## 境界原則

* エンジンはウィンドウ、入力、時間、wgpu デバイス、オーディオデバイス、ファイル/HTTP、アカウント保存、モッドホストを所有します。
* モッドはハンドシェイクからプレイまでのバイト解釈、バージョン別ワールド/エンティティ/インベントリ状態、物理・当たり判定、モデル/マテリアル選択を所有します。
* エンジンがモッドに渡すのは、受信したバイト、正規化した入力、単調時刻とティック時間、読み取り専用リソース識別子です。モッドはソケット・GPU・ファイルを直接開きません。
* モッドがエンジンに渡すのは、サーバー送信バイト、ワールド読み取りビュー、チャンクメッシュ/マテリアル・エンティティ姿勢・HUD・サウンド命令です。
* C ABI には Rust の slice、`String`、`Vec`、trait object、Rust enum を露出しません。ポインタ+長さ、固定幅整数、`#[repr(C)]` 構造体と明示的な tag のみを使用します。
* 1 接続の関数呼び出しは直列化します。ネットワーク読み取りスレッドはバイトをエンジンキューに入れ、モッド状態を触る `receive/tick/input/poll` はゲームスレッドから順番に呼び出します。モッドが別スレッドを立てた場合でも、ABI ポインタをゲームスレッドの外に保持しません。

## 共通 C データレイアウト

以下は C 表記と同一の Rust `#[repr(C)]` 設計です。`bool` の代わりに `uint8_t`、enum の代わりに `uint32_t` を使用します。すべての整数は little-endian メモリ順序であり、構造体アラインメントは各フィールドの C ABI デフォルトアラインメントに従います。`size` フィールドは、将来フィールドを追加する際の下位互換のため、常に構造体の先頭に置きます。

| データ型 | レイアウト | 寿命/所有権 |
|---|---|---|
| `McSlice` | `const uint8_t *ptr; uint32_t len;` | 呼び出し中は読み取り専用。呼び出しが終わったらモッドは保持しません。 |
| `McMutSlice` | `uint8_t *ptr; uint32_t cap; uint32_t len;` | エンジンが割り当てた出力バッファ。モッドは `cap` 以下のみ書き込み、`len` を埋めます。 |
| `McStr` | UTF-8 バイト `ptr/len`（NUL なし） | 呼び出し中のみ有効。文字列内部の NUL は許可しません。 |
| `McHandle` | `uint64_t value` | 0 は無効。接続/バッチ/リソースハンドルはモッドが発行し、同じモッド内でのみ使用します。 |
| `McStatus` | `uint32_t code; McStr message;` | code 0=成功。message は次の ABI 呼び出しまで読み取り専用であり、シークレットトークンを含みません。 |
| `McUuid` | `uint8_t bytes[16]` | ネットワーク UUID の 128 ビット原形。文字列フォーマットを ABI に入れません。 |
| `McVersionId` | `McStr name; int32_t protocol; uint32_t feature_bits;` | 接続生成時にコピーされます。モッドが定める名前は `minecraft:1.8.9` のような不変文字列です。 |

### モッド記述とホスト表

モッドファイルは署名検証後、以下のシンボルをエクスポートします。

```c
const McModuleV1 *mc_version_module_v1(const McHostV1 *host);
```

`McModuleV1` と `McHostV1` はともに `#[repr(C)]` 構造体であり、`size` より後ろのフィールドは、その `size` が足りなければ存在しないものと見なします。

| 関数/フィールド | シグネチャ（概念的） | 呼び出しタイミングと失敗規則 |
|---|---|---|
| `McModuleV1.abi_major/minor` | `uint16_t` 2 つ | major が 1 でなければ拒否。minor はエンジンがサポートする範囲のみ使用します。 |
| `info` | `McStatus (*)(McModuleInfo *out)` | グローバルモッドを開いた直後に 1 回。バージョン名、protocol 範囲、機能ビットを埋めます。 |
| `open` | `McStatus (*)(const McConnectionConfig *, McHandle *out)` | 接続直前の接続状態を作ります。ソケットは作りません。成功したハンドルは `close` まで有効。 |
| `close` | `void (*)(McHandle)` | 接続終了後に 1 回。エンジンはこの後、当該ハンドルの全バッチを解放します。 |
| `receive` | `McStatus (*)(McHandle, uint8_t phase, McSlice framed_bytes)` | サーバーから受信した 1 フレームまたは複数フレームの束。`phase` は handshake/login/configuration/play を表します。モッドはバイトをコピーしてもよいし、次の呼び出し前までだけ読んでもよいです。 |
| `tick` | `McStatus (*)(McHandle, const McTick *)` | 20Hz 論理ティックごとに 1 回。`dt_ns` は固定 50,000,000ns を基本としつつ、エンジンが実際の経過時間も併せて記録します。 |
| `input` | `McStatus (*)(McHandle, const McInput *)` | 1 ティックで収集したキー・マウス・視線・ウィンドウ操作を渡します。位置・速度を直接指定するフィールドはありません。 |
| `poll` | `McStatus (*)(McHandle, McPollOut *)` | `receive/tick/input` の後に呼び出します。サーバー送信バイト、イベント、world view、draw batch を返します。返却バッファは次の `poll` または `release` まで有効。 |
| `release` | `void (*)(McHandle, uint32_t kind, uint64_t token)` | エンジンが `poll` で受け取ったバッチ/バイトを使い終わったときに呼び出します。モッド内部の allocator を C ABI の外に露出しません。 |
| `world_view` | `McStatus (*)(McHandle, McWorldView *out)` | 現在のティックの読み取りスナップショットをピン留めします。次の `tick/receive` までのみ有効。 |
| `set_resource` | `McStatus (*)(McHandle, const McResourceRef *)` | エンジンが準備したリソースパックファイルの名前・ハッシュのみ渡します。モッドはファイルパスを開かず、host の `read_resource` コールバックを呼び出します。 |
| `capabilities` | `uint64_t` | オフハンド、動的レジストリ、チャット署名、アイテム構成要素など、モッドが実際にサポートする機能を示します。 |

`McHostV1` は以下のコールバックのみ提供します。

```c
typedef uint64_t (*mc_now_ns_fn)(void *ctx);
typedef McStatus (*mc_read_resource_fn)(void *ctx, McStr name, McMutSlice out);
typedef void (*mc_log_fn)(void *ctx, uint32_t level, McStr msg);
typedef struct McHostV1 {
    uint32_t size;
    void *ctx;
    mc_now_ns_fn now_ns;
    mc_read_resource_fn read_resource;
    mc_log_fn log;
} McHostV1;
```

モッドエントリポイントと上表のすべての関数ポインタは C 呼び出し規約に固定します。Rust 実装での対応する宣言は次のとおりです（実装コードはこのステップでは追加しません）。

```rust
#[no_mangle]
pub unsafe extern "C" fn mc_version_module_v1(
    host: *const McHostV1,
) -> *const McModuleV1;
```

`McModuleV1` の `info`、`open`、`close`、`receive`、`tick`、`input`、`poll`、`release`、`world_view`、`set_resource` もそれぞれ `unsafe extern "C" fn` ポインタであり、構造体とすべての payload は先に定義した `#[repr(C)]` レイアウトに従います。呼び出し側は `size` を先に書き込み、モッドは自分が理解できる `size` までのみ読み取ります。

`read_resource` は、エンジンが許可したモッド/バージョンのリソースパックのみ読み取れるようにします。ネットワーク送信や GPU ハンドルを host callback に入れないことで、モッドが境界を回避できないようにします。

## 接続データとライフタイム

```c
typedef struct McConnectionConfig {
    uint32_t size;
    McVersionId version;
    McStr server_host;       /* handshake に入れる原文 host */
    uint16_t server_port;
    uint8_t online_mode;
    uint8_t view_distance;
    McUuid player_uuid;
    McStr player_name;
    McStr access_token;      /* 必要な時のみ、poll 結果に再び現れない */
} McConnectionConfig;

typedef struct McTick {
    uint32_t size;
    uint64_t tick_no;
    uint64_t now_ns;
    uint64_t dt_ns;
    uint32_t partial_num;
    uint32_t partial_den;
} McTick;

typedef struct McInput {
    uint32_t size;
    uint32_t key_bits[4];
    uint32_t mouse_buttons;
    int32_t mouse_dx, mouse_dy;
    float yaw, pitch;
    uint8_t focused, window_open, chat_open;
    uint8_t reserved[5];
} McInput;
```

* モッドファイルは、エンジンプロセスの起動時に署名・ABI・ファイルハッシュを確認し、一度だけロードします。
* `open` から `close` までが**接続単位**です。接続中のバージョン切り替えは禁止します。
* 新しいモッドの版は、隣にロードして新しい `open` から使用します。既存の接続が `close` されるまで、以前の版を降ろしません。`dlclose`/WASM instance drop は、すべての接続とバッチが解放された後、次の実行で整理します。
* `poll` の戻り値は `release` までモッドが所有します。エンジンが非同期 GPU upload やオーディオキューに入れる際は、即座に自前のバッファへコピーします。
* 接続エラーは、`McStatus.code` とモッドイベントの `MC_EVENT_DISCONNECT` で一度だけ報告します。access token と署名秘密鍵は、エラー文字列や draw/text コマンドに入れません。

## `poll` 出力とイベント

```c
typedef struct McByteBuffer { const uint8_t *ptr; uint32_t len; uint64_t token; } McByteBuffer;
typedef struct McEvent { uint32_t kind; uint32_t size; const void *ptr; } McEvent;
typedef struct McPollOut {
    uint32_t size;
    const McByteBuffer *to_server;
    uint32_t to_server_count;
    const McEvent *events;
    uint32_t event_count;
    const struct McWorldView *world;
    const struct McDrawBatch *draw;
    uint32_t draw_count;
} McPollOut;
```

イベント payload は tag ごとの固定レイアウトです。最小セットは `JOIN`, `DISCONNECT`, `CHAT`, `CHUNK_CHANGED`, `BLOCK_CHANGED`, `ENTITY_CHANGED`, `INVENTORY_CHANGED`, `SOUND`, `SCREEN`, `RESOURCE_PACK_REQUEST` です。パケット番号をエンジンイベント名として公開せず、モジュール内でバージョンごとの番号を正規化します。モッドが生パケットを購読する既存機能は、別の `RAW_PACKET` イベントとして明示的に有効化します。

## ワールド読み取りビュー

モジュールがエンジンとモッド/devtools に渡す読み取り専用スナップショットです。巨大なチャンクを毎ティックコピーせず、関数ポインタで照会し、関数ポインタは `world_view` スナップショットの寿命の間のみ有効です。

```c
typedef struct McBlockValue {
    uint32_t size;
    uint32_t state_id;       /* そのモジュール版でのみ安定な値 */
    McStr namespaced_id;     /* 例: minecraft:stone */
    uint16_t legacy_id;      /* 無ければ 0xffff */
    uint8_t legacy_meta;
    uint8_t flags;           /* loaded/opaque/solid/liquid */
} McBlockValue;

typedef McStatus (*mc_get_block_fn)(void *ctx, int32_t x, int32_t y, int32_t z, McBlockValue *out);
typedef McStatus (*mc_get_light_fn)(void *ctx, int32_t x, int32_t y, int32_t z, uint8_t *sky, uint8_t *block);
typedef McStatus (*mc_get_chunk_fn)(void *ctx, int32_t cx, int32_t cz, uint8_t *loaded);
typedef McStatus (*mc_get_entity_fn)(void *ctx, int32_t id, void *out, uint32_t out_cap, uint32_t *out_len);

typedef struct McWorldView {
    uint32_t size;
    void *ctx;
    int32_t min_y, max_y;
    uint32_t flags;           /* has_sky, has_biome, has_namespaced_ids ... */
    mc_get_block_fn get_block;
    mc_get_light_fn get_light;
    mc_get_chunk_fn get_chunk;
    mc_get_entity_fn get_entity;
} McWorldView;
```

1.8.9 実装は `min_y=0`、`max_y=255` を設定し、`legacy_id/meta` を埋め、`state_id` を内部の raw/state 番号として設定します。1.18+実装は `min_y=-64` などの値を設定し、`legacy_id=0xffff` のままとすることができます。`namespaced_id` は次の呼び出しまでモジュールが保持する静的文字列であり、モッドが数値 ID を保存することは禁止され、名前による参照を優先します。`get_block` はチャンクがまだ到着していない場合に `loaded=0` を返し、空気と混同しません。

## 描画・サウンドコマンド

`McDrawBatch` は `kind`、`size`、`count`、`ptr`、`token` を持つ tagged array です。エンジンはコマンドをコピーして GPU/オーディオキューに入れ、`release` します。

| kind | `#[repr(C)]` payload に入る値 | モッドが決定すること | エンジンが行うこと |
|---|---|---|---|
| `MC_DRAW_CHUNK_MESH` | chunk `(cx,sy,cz)`、`layer`、vertex/index slice、`McMaterialRef`、bounds、generation | 面・AO・液体・ブロック状態・マテリアル/ティント | wgpu バッファ割り当て、upload、frustum/ソート、draw |
| `MC_DRAW_ENTITY_POSE` | entity id、namespaced model key、位置/回転/スケール、limb/swing/use 値、装備 item handles、light | エンティティ種類・メタデータ・姿勢・モデル選択 | `QuadSink`/GPU 頂点、スキンテクスチャ、culling |
| `MC_DRAW_HUD_RECT` | x/y/w/h、ARGB、blend、z、clip id | ハート/経験値/ボーダー/ポータルなどの表示状態 | 画面座標変換と quad encode |
| `MC_DRAW_HUD_TEXT` | UTF-8 text、x/y、ARGB、scale、shadow、clip id | 文字列/書式/チャット・タブ・スコアボードの内容 | フォント atlas と glyph vertex |
| `MC_DRAW_HUD_ICON` | resource key または material handle、UV/rect、tint | アイテム・GUI・スペクテイターアイコンの選択 | atlas lookup と draw |
| `MC_DRAW_SOUND` | namespaced event、category、位置、volume、pitch、seed | 1.8 sound event/バリエーション・効果音のタイミング | mixer spatialization、channel 制限 |
| `MC_DRAW_SCREEN` | 画面 id、ボタン/入力モデル、child stack token | バージョン専用画面（クラフトレシピ本、設定段階など） | 共通画面スタック/入力転送 |

主要な payload の例は以下の通りです。

```c
typedef struct McMaterialRef {
    uint32_t size;
    McStr namespaced_id;
    uint32_t atlas_layer;
    uint8_t render_layer;     /* solid/cutout/translucent */
    uint8_t tint_mode;
    uint16_t flags;
} McMaterialRef;

typedef struct McChunkMeshCmd {
    uint32_t size;
    int32_t cx, section_y, cz;
    uint64_t generation;
    const void *vertices; uint32_t vertex_count, vertex_stride;
    const uint32_t *indices; uint32_t index_count;
    McMaterialRef material;
    float bounds[6];
} McChunkMeshCmd;

typedef struct McEntityPoseCmd {
    uint32_t size;
    int32_t entity_id;
    McStr model_key;
    double pos[3];
    float yaw, pitch, head_yaw, scale;
    float limb_swing, limb_amount, swing_progress, partial;
    uint32_t flags;
    const void *items; uint32_t item_count;
} McEntityPoseCmd;

typedef struct McSoundCmd {
    uint32_t size;
    McStr event_name;
    double pos[3];
    float volume, pitch;
    uint32_t category, seed;
} McSoundCmd;
```

チャンクメッシュの vertex stride は、エンジンがサポートする頂点 ABI とネゴシエーションします。モッドが wgpu buffer や shader pointer を渡すことは禁止されています。エンティティの姿勢はモデル名と pose のみを渡すため、エンジンのモデルシステムが異なるバージョンのモデルを追加できます。HUD では、モッドは画面ピクセルを直接書かず、コマンドのみを発行します。

## バージョン差分の受け入れ性チェック

表のプロトコル番号と大きな構造差分は、wiki.vg レベルの公開知識として記載しました。バニラの別バージョン jar・デコンパイルは入手していないため、正確なフィールド順序、例外パケット、レンダー数値は `未確認` です。

| バージョン | 公開的に知られている差分 | ABI で扱う位置 | チェック結果/未確認 |
|---|---|---|---|
| **1.7.10（protocol 5）** | ブロック状態パレットがなく、数値 block id+metadata および `Add` 拡張配列を使用します。ログイン圧縮ステップが 1.8 以降と異なり、チャンクは 16 セクションの Blocks/Meta/BlockLight/SkyLight/biome 系です。ブロック形状はコード内蔵 `RenderBlocks` 系です。 | `McVersionId.feature_bits` の `LEGACY_BLOCK_META`, `NO_CONFIGURATION`, `NO_ITEM_COMPONENTS`; `McBlockValue.legacy_id/meta`; モジュールの `receive` チャンク decoder; `MC_DRAW_CHUNK_MESH` material。 | **受け入れ可能。** `state_id` を使わず legacy pair を埋めればよいです。正確な圧縮/Chunk Data フィールドと 1.7 リソースパックのパスは **未確認**。 |
| **1.12.2（protocol 340）** | 1.9 の戦闘クールダウン・なぎ払い、オフハンドと手スロット、エリトラ、レシピブック/実績。チャンクはパレットベースの状態を使うが、1.13 の平坦化以前の数値/メタ体系が残っています。リソースパック format 3。 | `feature_bits` の `OFFHAND`, `ATTACK_COOLDOWN`, `RECIPE_BOOK`, `ADVANCEMENTS`; `McInput` には両手使用/クールダウン入力を追加できるよう `size` 拡張; `McWorldView` は state/legacy を同時提供; `McEntityPoseCmd.items` は可変数。 | **受け入れ可能。** オフハンドのない 1.8 モッドも count=1/slot 0 で動作します。正確な 1.12 のスロット/パレットフィールドと戦闘アニメーション数値は **未確認**。 |
| **1.16.5（protocol 754）** | 1.13 の平坦化により namespaced block/item state が中心となり、数値 legacy ID は消えます。水泳/這い、Brigadier コマンド、ネザー改変と光源の変化があります。高さは通常 0..255 です。 | `McBlockValue.namespaced_id/state_id`, `legacy_id=0xffff`; `McWorldView.min_y=0,max_y=255`; `McInput`/`McEntityPoseCmd.flags` の swimming/crawling 拡張; `MC_DRAW_SOUND` の namespaced event。 | **受け入れ可能。** ABI は名前ベースの参照と可変 flags を持っています。1.16.5 の正確な光源配列・コマンド/プレイパケットフィールドは **未確認**。 |
| **1.19.x（protocol 759–762 範囲）** | 1.18 以降、高さ範囲が Overworld -64..319（ビューの max は 320 境界で表現可能）、洞窟/地形・光源の変化。チャット署名と Mojang プロファイルキー、secure-chat 検証状態が追加されます。 | `McWorldView.min_y/max_y` を接続ごとに設定; `McEvent::CHAT` payload に signed body、signature、sender key id、verified flag を `size` 拡張で格納; `McConnectionConfig.player_uuid` と host profile key。 | **受け入れ可能。** 高さは固定定数ではなく、チャット payload も拡張可能です。1.19.x の各 minor protocol/チャット署名フィールドの正確な順序は **未確認**。 |
| **1.20.2+（1.20.2 protocol 764 から）** | ログイン後に Configuration ステップが生まれ、レジストリ・タグ・リソースパック/feature flag をサーバーが動的に送ります。ブロック/アイテムの数値 ID をモッドにハードコードしてはなりません。 | `receive` の `phase=CONFIGURATION`; `McEvent::REGISTRY_BEGIN/ENTRY/END`, `McVersionId.feature_bits=DYNAMIC_REGISTRY`; `McBlockValue.namespaced_id`; `set_resource` と `McWorldView.flags`。 | **受け入れ可能。** `phase` と可変 event/文字列レイアウトがあります。レジストリ codec の全フィールドと再接続時の configuration 再入は **未確認**。 |
| **1.20.5（protocol 766 系）** | Item Stack の NBT 中心表現が data components へ移行し、構成要素ごとのタイプ/削除/パッチ規則が生まれます。オフハンド・クールダウン・動的レジストリも継続します。 | `McEvent::ITEM_STACK` は固定 `(id,count,damage)` ではなく、`McSlice component_blob` と namespaced item key を使うよう拡張; `McEntityPoseCmd.items` も `McItemRef` 配列に置き換え可能; `feature_bits=ITEM_COMPONENTS`。 | **部分受け入れ。** ポインタ+長さ blob と `size` 拡張で運搬可能だが、構成要素の canonical serialization/patch semantics は **未確認**。1.8 モッドは従来の legacy/NBT path のみを使用します。 |

### ABI であえて固定しなかったもの

パケット番号、状態 ID のグローバル数値、ブロック高さ、インベントリスロット数、チャット署名アルゴリズム、アイテム構成要素の内部 tag 番号は ABI の固定フィールドではありません。これらの値はモッドが `McEvent` と `McWorldView` の `size/feature_bits` で宣言します。エンジンとモッドは名前参照と長さ検査を先に行い、未知の拡張はスキップします。

## ネイティブ cdylib と WASM のコスト測定計画

実際の測定は次の段階で行います。ここでは再現可能な方法と合格基準のみを定めます。基準数値は現在の値ではなく **判定閾値** です。

### 共通機材・ビルド

* 同じコンピュータ/カーネル/電源モードで release ビルド、CPU governor 固定、バックグラウンド負荷を記録。
* native は `cdylib` + `libloading`、WASM は現在の `wasmtime` host と同じ最適化段階（`OptLevel::Speed` と `OptLevel::SpeedAndSize` をそれぞれ測定）でビルドします。
* モッド内部のログ/デバッガー/ネットワークを切り、`MC189_PROF` の monotonic timestamp を使用します。一度に一つのビルドのみ実行します。
* 両形式が同じ 1.8.9 静的モッドロジックと同じ入力を受け、`to_server` バイト、world hash、draw command hash が同じかを先に確認します。値が異なる場合はコスト比較を無効とし、原因を修正します。

### 固定リプレイとシナリオ

1. **空の境界呼び出し**：接続 1 つを開き、20Hz で空の `tick/input/poll` を 120,000 回呼び出します。call count、平均、p50/p95/p99、context switch を測ります。
2. **パケット decode**: protocol 47 login→play リプレイと 10 分プレイキャプチャを使用します。小さいパケット 100,000 個と 64KiB チャンクパケット 10,000 個を別々に入れます。`receive` から `poll` までの CPU 時間を測ります。
3. **チャンク大量処理**：16×16×256 の 1.8 チャンク 20 個/ティック、10 ティックを再生し、`decode_column`、world update、mesh command 生成時間を測ります。1.8.9 既存の `mesh-bench` データも併用します。
4. **戦闘/物理**：`physics/vref` シナリオの全部と、600 ティックの移動・ジャンプ・水中・はしご・ブロック設置・攻撃リプレイを使用します。結果 bit hash が静的モッドと同じか、ティック p95/p99 を測ります。
5. **描画境界**：チャンクメッシュ 2,000 個、エンティティ 200 個、HUD text 2,000 行、サウンド 200 個を 1 フレームに返します。コマンド直列化/コピー バイト、allocation 数、frame CPU 時間を測ります。
6. **寿命/入れ替え**：モッドを 100 回開いて閉じ、接続中に新しい版を横にロードします。ロード時間、peak RSS、ファイルハンドル、old instance が `close` の後にのみ解放されるかを確認します。
7. **エラーパス**：切り詰められたパケット・不正な UTF-8・最大サイズ超過・不正な draw count を 10,000 回入れます。native の crash/UB と WASM trap の両方が `McStatus` として回収されるかを確認します。

### 記録する指標と基準数値

| 指標 | 測定単位 | 一次合格基準 |
|---|---|---:|
| 空 `tick+poll` 境界オーバーヘッド | 呼び出しあたり ns、p99 | native ≤ 2µs、WASM ≤ 10µs |
| 20Hz ティック追加コスト | ティック CPU ms、p99 | native ≤ 0.05ms、WASM ≤ 0.25ms |
| 64KiB パケット decode | MiB/s および p99 | 両形式とも ≥ 200MiB/s、p99 ≤ 2ms |
| 20 チャンク大量処理 | ティック CPU ms、p99 | 静的 1.8 baseline 比 native +1% 以内、WASM +5% 以内; p99 ≤ 8ms |
| draw command コピー | フレーム CPU ms、p99 | 2,000 mesh/200 entity/HUD 条件で native ≤ 0.50ms、WASM ≤ 2.0ms |
| 追加 RSS | モッドロード後 MiB | native ≤ 16MiB、WASM runtime 込み ≤ 32MiB |
| cold load | ms、p95 | native ≤ 100ms、WASM compile/cache miss ≤ 500ms; cache hit ≤ 100ms |
| 接続入れ替え | old handle use-after-close | 0 件; old の版は最後の接続 close 前に解放禁止 |
| 決定性 | output/world/draw hash | 同じ入力で 100 回すべて同一 |

基準を超えた場合は、まず呼び出しの束ね（`receive` 複数フレーム、一回の `poll`）、borrowed batch のコピー回数、WASM linear-memory の再割り当てをプロファイルします。それでも WASM がティック p99 0.25ms またはチャンク p99 8ms を超える場合、1.8.9 既定のモッドは native cdylib を使用し、WASM は隔離されたモッド/ツールモッドに限定します。逆に両形式が基準内で決定性が同じであれば、セキュリティ・デプロイコストを別表で比較して最終形式を決めます。この文書には測定結果を記録しません。

## 失敗・互換ルール

* `abi_major`、`size`、必須関数ポインタ、モジュール署名/ハッシュが一致しない場合はロードしません。
* `McWorldView.min_y/max_y`、component blob、draw count がモジュールが宣言した範囲を超えた場合、当該接続を安全に切断してエラーを記録します。
* モジュールはエンジンが渡した `McSlice` を保持しません。保持が必要な場合はモジュール内部のコピーを作成し、`release` 時点と接続ライフタイムを明示します。
* サーバー接続中にモジュールを切り替えません。バージョン選択は `open` 前に完了させ、自動選択はステータス ping の protocol をモジュール一覧と比較した上で推薦のみ行います。
* バニラの他バージョン jar をこの段階で取得しません。公開プロトコルの知識で可能なレイアウトのみを含んでおり、各バージョンの正確な数式・フィールド・アセットは当該バージョンの照合作業が完了するまで `未確認` です。
