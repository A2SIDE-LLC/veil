# ブロック

新しいブロックを作ります。ブロックは**サーバー（Umbra）が主**です。定義（形・硬さ・ドロップ）はデータとして書き、動作はサーバーが呼ぶフックで書きます。同じ `.wasm` がクライアントとサーバーの両方で動きます。シングルも内蔵サーバー（Umbra）で動くので同じように動作します。Paper・バニラのサーバーではこの機能はオフになります。

## モッドの雛形

マクロは同じ `veil_mod!` です。ブロックの表を `content:` 欄に、サーバーのフックを `block_hook:` 欄に書けば、マクロが版 5（クライアント＋サーバーで 1 つの wasm）を選びます。HUD のようなクライアント本体も `main:` で一緒に入れられます（サンプル `easy_block`）。旧方式は `mc189_mod_v5!` に関数を名前で差し込む形です。

| 欄 | どこで | すること |
|---|---|---|
| `content: 表` | クライアント・サーバーの両方 | ブロックの表（`decl::Content`）。登録・形・コンパイル時の検査をマクロが行う |
| `common: 関数` | クライアント・サーバーの両方 | 表を使わず直接登録するとき（`reg::block_def`）。両側が同じ結果でないと接続できない |
| `client: 関数` | クライアントのみ | 表を使わず直接形を決めるとき（`block::model`） |
| `block_hook: 関数` | サーバーのみ | ブロックのフック。`fn(&srvblock::Hook) -> i32` |
| `groups: [...]` | | 使う権限グループ（下記） |

欄の順番は自由です。名前が間違っていれば、コンパイルエラーが正しい欄名を示します。（旧 `mc189_mod_v5!` は `id, name, version, description, authors, groups, common, client, …` の順番を守る必要があり、`common` が必須でした。）

ルールがひとつ重要です。**登録（`content` の表、または `common` の中）は条件なしに、クライアント・サーバーで同じ順序で**行います。登録結果のハッシュを接続時に比べ、違えば「モッドの版がサーバーと異なります」で切断されます。`if` で片側だけ登録しないでください。

## 最小例：`decl::Content` テーブル

ブロックは**テーブルに一度だけ**記述します。登録（両側）・形状（クライアント）・フック番号がすべて同じテーブルから得られます。`mc189 mod new my_block --template block` が生成する `src/lib.rs` はこれです（光源レベル 15、右クリックで音が鳴ります。テクスチャ `assets/glow.png` は 16×16 の仮の画像です）。

<!-- snip:tpl_block -->
```rust
//! my block — ブロックモッドの雛形 (`mc189 mod new --template block`)。同じ wasm がクライアントとサーバー(シングルの内蔵サーバーを含む)で動く。
//! ブロックは [`CONTENT`] テーブルに**一度だけ**記述する — 登録(両側)・形状(クライアント)・フック番号がまとめて得られる。
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvblock::{ev, Hook};

/// 定義欄は docs/ja/sdk/guides/blocks.md (name にはテーブルの名前が入る)
const CONTENT: Content = Content::new().blocks(&[
    Block::new("glow_block", r#"{"light":15,"hardness":0.5,"sound":"glass","hooks":["use"]}"#).cube("glow.png"),
]);
const GLOW: u32 = CONTENT.block("glow_block");

/// サーバーフック — 右クリックで音を鳴らす
fn on_block(h: &Hook) -> i32 {
    if h.blk == GLOW && h.ev == ev::USE {
        srvblock::sound(h.x as f32 + 0.5, h.y as f32 + 0.5, h.z as f32 + 0.5, "note.pling", 1.0, 1.4);
        return 1;
    }
    0
}

// content があれば版は 5(クライアント+サーバー)。クライアントの HUD も入れたければ `main: 型` を足す
veil_mod! {
    id: "my_block",
    name: "my block",
    version: "0.1.0",
    description: "my block",
    authors: ["me"],
    groups: ["base", "content", "server"],
    res: ["glow.png" => include_bytes!("../assets/glow.png")],
    content: CONTENT,
    block_hook: on_block,
}
```

- `CONTENT.common()` は登録（`reg::*`）を、`CONTENT.client()` は形状（`block::model`）を呼び出します。どちらもテーブルを読むだけなので、`common` に条件が入りません。
- `content: CONTENT` 欄が表をコンパイル時に検査します（旧方式は `mc189_content!(CONTENT)`）。名前の規則 `[a-z0-9_./]{1,64}`、種類をまたいで重なる名前、定義が `{` で始まるか、`per_meta` モデル 1..16 個、登録 4096 個・レシピ 1024 個の上限を見ます。
- `const GLOW: u32 = CONTENT.block("glow_block")` は**フック番号**です。テーブルにない名前ならコンパイルエラーになります。
- 定義 JSON の `"name"` は書かなくて構いません（テーブルの名前が先頭に入ります）。書いた場合はテーブルの名前と一致していなければなりません。定義なしで名前だけなら `Block::basic("名前")` または `Block::new("名前", "")`。
- 形状：`.cube("tex.png")` は 1 枚を 6 面に、`.model("モデル", "tex.png")` はモデル 1 個、`.per_meta(&["m0","m1",…], "tex.png")` は状態ごとのモデルです。
- モッド id と実際の名前は `モッドid:名前`（`my_block:glow_block`）です。
- `groups` には使用するモジュールのグループを**すべて**書きます。`reg`・`block` は `content`、`srvblock` は `server`、そして `base`。欠けているとゲームがリンクを拒否します。

> **フック番号の罠**：フックが受け取る番号（`srvblock::Hook::blk`、`srvitem::Hook::item`、`srvent::Hook::ent`）は種類ごとの順番ではなく、**ブロック・アイテム・モブを合わせた登録順**です。ブロック 2 つ＋アイテム 1 つなら、アイテムの番号は 2 です。手で `0`・`1` を書き込まず、`CONTENT.block("…")`・`CONTENT.item("…")`・`CONTENT.mob("…")` で受け取ってください。

## 定義 JSON の欄

`reg::block_def(json)` の欄です。最大 64 KiB。正規化したバイト列が登録ハッシュに入るため、両側が同じ JSON を受け取る必要があります。

| 欄 | 既定 | 意味 |
|---|---|---|
| `name` | （必須。`decl` 表では省略可能） | `[a-z0-9_./]{1,64}` |
| `display` | なし（登録名） | 表示名 1..64 文字。下の「表示名」 |
| `states` | 1 | 1..16（meta の数） |
| `collision` | ブロック全体 | 箱のリスト `[[x0,y0,z0,x1,y1,z1], …]`（全状態）または `{"meta": リスト}`。座標 0..1、最大 16 個。空リスト = 通過 |
| `outline` | collision を包む箱 | 箱 1 つ または `{"meta": 箱}` |
| `hardness`·`resistance` | 1.5 · hardness×5 | -1 = 壊せない。`resistance` はバニラ 1.8 の blockResistance の値（石 30）— 爆発の光線はこの値 / 5 を使う（1.13+ の `explosionResistance` の値なら ×5 して書く：1.20 strength(10, 20) → 100） |
| `push` | normal | ピストンへの反応（バニラの Material mobility）：`normal` 押される・`destroy` 押すと壊れてドロップ・`block` 押されない。`hardness` -1 や `tile`・`inventory` のブロックはバニラと同じく常に押されない |
| `tool`·`harvest_level` | pickaxe · -1 | `pickaxe`/`axe`/`shovel`/`sword`/`shears`/`none`、harvest_level -1..3（-1 = 素手でもドロップ） |
| `light`·`opacity`·`translucent` | 0 · 完全なブロックで不透明なら 255 · false | |
| `sound` | stone | `stone` `wood` `gravel` `grass` `metal` `glass` `cloth` `sand` `snow` `ladder` `anvil` `slime` |
| `place` | fixed | `fixed` · `facing4` · `half` · `facing4_half`（設置時に向き・上下で meta を決める） |
| `drops` | `[{"item":"self"}]` | `{item, count: N または [最小,最大], meta, chance}` 最大 8 行。`item` は `self`·`minecraft:名前`·`モッドid:名前` |
| `fallback` | なし | バニラのクライアント向けの代わりの表示にすぎず、月蝕クライアントでの見た目ではない |
| `hooks` | `[]` | 受け取るフック：`added` `removed` `use` `neighbor` `random_tick` `scheduled_tick` `entity_inside` `placed_by` `harvested` `caught_fire`（火で燃え尽きた — そのマスはすでに火・空気） |
| `fire_spread`·`flammability` | 0 · 0 | バニラの火の性質（BlockFire setFireInfo：木材 5・20、TNT 15・100）。0..300。0・0 なら燃えない。溶岩の横の着火は flammability > 0 を燃えるものとみなす |
| `power_source` | false | レッドストーン電力の発生源 |
| `comparator` | false | コンパレーターの値を `comparator_out` で返す |
| `tile` | false | タイルエンティティ（`te_set`·`te_sync`）を使う |
| `inventory` | なし | スロットのある機械（`tile: true` と併用）。[gui.md](gui.md) |

欄に知らない**値**を入れると（`"sound":"moon"`、範囲外の数値 …）登録が失敗します。しかし表にない**欄名**はエラーなしで黙って無視されます — 欄名のタイプミス（`"ligth"`）はビルド・`mod check`・登録のどこでも捕まらないので、上の表と一文字ずつ合わせます。この表は `docs/ja/spec/mods-v5.md` から取ったもので、ソースと違えばソースが正です。

**表示名は `"display"`** です（1..64 文字、アイテムの `item_def` の `display` と同じキー）。ブロックとブロックアイテム（インベントリ・ツールチップ・クリエイティブ検索）にこの名前が表示され、なければ登録名 `モッドid:名前`（例：`my_block:glow_block`）がそのまま表示されます。ブロックアイテムはブロックの登録が一緒に作るので、同じ名前で `item_def` をもう一度出すと重複して拒否されます — ブロックの名前は必ず `block_def` の `display` で渡します。`item_display` は名前ではなく、手・GUI に持ったブロックアイテムの**形の変換**（バニラの ItemCameraTransforms）です。

名前が決まる順序（バニラ 1.8.9 の `StatCollector`/`LanguageMap` と同じ経路、サンプル `mods-examples/names_demo`）：
1. リソースパックの言語ファイルの翻訳キー — ブロックは `tile.<モッドid>:<名前>.name`、アイテムは `item.<モッドid>:<名前>.name`
2. 定義 JSON の `"display"`
3. 登録名 `モッドid:名前`

**言語ごとの名前**はリソースパックで与えます。バニラ 1.8.9 と同じく、`assets/<任意の名前空間>/lang/<言語>.lang` をすべての名前空間から読みます（`assets/minecraft/lang/ko_KR.lang`、`assets/my_block/lang/en_US.lang` …）。ファイル名は大文字・小文字そのまま（`ko_KR.lang`、`en_US.lang`）、1 行に `キー=値`。en_US を先に読み、選んだ言語が上書きし、上にあるパックが下のパックを上書きします。1.8.9 版では `.json` の lang は読みません（1.12.2 版は小文字の `ko_kr.lang`、1.16.5 版は `ko_kr.json`）。モッドの wasm が自分の lang ファイルを載せる方法はまだありません。

```
# リソースパック/assets/my_block/lang/ko_KR.lang
tile.my_block:glow_block.name=빛나는 블록
item.my_block:charm.name=부적
```

バニラのブロック名も同じ経路で上書きされます。ただしキーはバニラのままです — 石のアイテムは `tile.stone.stone.name`（石の系統は種類ごとに `tile.stone.<種類>.name`）で、`tile.stone.name` は石のアイテムの名前ではありません。

## レシピで作れるようにする

ブロックも同じ表に `.recipes(&[…])` を付けるだけです。結果の名前は `モッドid:ブロック名` です。レシピの欄（`shaped`・`shapeless`・`smelting`）は [items.md](items.md) の「レシピ」と同じです。

<!-- snip:block_recipe -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;

// 石 1 + グロウストーンダスト 4 (十字) → 月光石 1。フックがなければ block_hook・server グループも不要
const CONTENT: Content = Content::new()
    .blocks(&[Block::new("moon_stone", r#"{"light":12,"hardness":1.5,"tool":"pickaxe","harvest_level":0}"#).cube("moon_stone.png")])
    .recipes(&[r#"{"type":"shaped","pattern":[" G ","GSG"," G "],"key":{"G":"minecraft:glowstone_dust","S":"minecraft:stone"},"result":{"item":"moon_block:moon_stone","count":1}}"#]);

veil_mod! {
    id: "moon_block",
    name: "月光石",
    version: "1.0.0",
    groups: ["base", "content"],
    res: ["moon_stone.png" => include_bytes!("moon_stone.png")],
    content: CONTENT,
}
```

レシピが登録されたかは、サーバーログ `[isrv] v5 아이템 0 개 … · 조합법 1`（v5 アイテム 0 個 … · レシピ 1）で確認します。名前が見つからなかった行はログを残して捨てられます。

## フック

`hooks` に書いたイベントだけが `block_hook` に届きます。`h.ev` は `srvblock::ev::*` と比較します。戻り値は **`USE` のときだけ**見ます（1 なら設置を行いません）。

| `ev` | イベント | `a` / `b` |
|---|---|---|
| `ADDED` | ブロックが設置される | 旧状態 |
| `REMOVED` | ブロックが消える | 新状態 |
| `USE` | 右クリック | プレイヤー eid / 押した面 |
| `NEIGHBOR` | 隣接ブロックが変わる | |
| `RANDOM_TICK` | ランダムティック | |
| `SCHEDULED_TICK` | `srvblock::schedule` で予約したティック | |
| `ENTITY_INSIDE` | プレイヤーが重なる（プレイヤーのみ） | eid |
| `PLACED_BY` | 設置した人 | eid / 面 |
| `HARVESTED` | 破壊の直前 | eid |

`h.x, h.y, h.z, h.meta` が位置で、`h.blk` はこのモッドの**ブロック・アイテム・モブを合わせた登録順**です（上の罠を参照）。サーバーの状態はフックの中でだけ見られます。外で `srvblock` の関数を呼ぶと -1/None になります。ワールドを読み書きする `get`·`set`·`schedule`、レッドストーンの `power_*`、タイルのバイト列 `te_get`·`te_set`·`te_sync`、音・パーティクル・ドロップは [reference.md](../reference.md) の `srvblock` を見てください。

時間の予算があります。サーバーはモッドごとに 1 ティックあたり約 2 ms を与えます。超えるとそのティックの残りのフックを飛ばし、超え続けるとモッドを停止します。フックの中で重い処理をしないでください。

## 直接呼び出し（表なし）

`decl` は以下を代わりに呼び出してくれる薄い層です。同じ import（`mc_reg`・`mc_block`）・同じ JSON バイトを使うので手動で登録しても結果は同じであり、1 つのモッド内で混在させて使っても構いません。直接呼び出す場合は、フック番号（`h.blk`）を**登録した順に自ら数えます**。

<!-- snip:block_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvblock::{self, ev, Hook};
use mc189_mod_sdk::block;

const LAMP: &str = r#"{"name":"moon_lamp","light":15,"hardness":0.3,"tool":"pickaxe","sound":"glass","hooks":["use"],"drops":[{"item":"self"}],"fallback":"minecraft:glowstone"}"#;

fn common() {
    // 両側で同じ順序で(条件なし)
    reg::block_def(LAMP);
}

fn client() {
    // 名前、meta(None = 全ステート)、モデルファイル(空文字 = ブロック全体)、テクスチャ
    block::model("moon_lamp", None, "", "lamp.png");
}

fn on_block(h: &Hook) -> i32 {
    if h.ev == ev::USE {
        srvblock::sound(h.x as f32 + 0.5, h.y as f32 + 0.5, h.z as f32 + 0.5, "note.pling", 1.0, 1.4);
    }
    0
}

veil_mod! {
    id: "moon_lamp",
    name: "月のランプ",
    version: "1.0.0",
    description: "右クリックすると音が鳴る光るブロック",
    authors: ["me"],
    groups: ["base", "content", "server"],
    common: common,
    client: client,
    block_hook: on_block,
    res: ["lamp.png" => include_bytes!("lamp.png")],
}
```


- `reg::block_def(json)` が登録、`block::model(名前, meta, モデル, テクスチャ)` が見た目です。
- ブロック・アイテムの数値 id はワールドごとにサーバーが割り当て、接続時にクライアントへ通知します。コードに数値を埋め込まず、名前で検索してください（`srvblock::num("moon_lamp")` がこのワールドでの番号）。

## 形を直接定義する

`block::model(名前, meta, モデルファイル, テクスチャ)`。モデルファイルが空文字列の場合、ブロック全体の 6 面にテクスチャ 1 枚を貼ります。方向のあるブロックは状態ごとにモデル JSON（`ModelFileV1`、キューブのリスト）を個別に指定します。当たり判定ボックス（`collision`）とモデルキューブを同じ位置に合わせておけば、見た目と当たり判定が一致します。サンプル `blocks_basic` の `ledge` は状態が 8 個あります。

<!-- src:mods-examples/blocks_basic/src/lib.rs -->
```rust
fn client() {
    for (m, name) in MODELS.iter().enumerate() {
        block::model("ledge", Some(m as u8), name, "ledge.png");
    }
    block::model("moon_lamp", None, "", "lamp.png");
}
```

## よくあるつまずき

- **接続すると切れる「モッドの版がサーバーと異なります」**: クライアントとサーバーの wasm が異なるか（sha256）、`common` が両側で異なる結果を返しました。`common` に `if` があるか確認します。
- **リンクが拒否される（`... 은 그룹 ... 인데 매니페스트 groups 에 없다`：… はグループ … なのにマニフェストの groups にない）**：`groups` に `content`/`server` を追加します。
- **ブロックの画像が正しく出ない**：クライアントで `block::model` を呼んでいないか、テクスチャ名がリソースバンドル（`res:` 欄）の名前と違います。名前は `[a-z0-9_./-]` だけで、大文字・ハングル・`..` は使えません。
- **テクスチャはどこで入手するか**：PNG は自作のもののみ使用します（[faq.md](../faq.md) の禁止項目）。16×16 で十分です。
- **フックが呼ばれない / 違うブロックで呼ばれる**：`hooks` にイベント名を書いたか、`block_hook: …` 欄を `veil_mod!` に書いたかを確認します。ブロックとアイテムを一緒に登録すると番号がまとめて数えられる、という上の落とし穴も。
- **シングルで動かない**：Veil v5 のモッドは Umbra でだけ動きます。シングルの既定は内蔵 Umbra です（ログ `[isrv] v5 모드 N 개: …`）。環境変数 `MC189RS_SERVER_KIND=vanilla`・`paper` で Java のシングルを選んだ場合、v5 のモッドはオフになり、ログに「Veil v5 모드 … 는 Umbra 싱글에서만 돈다」（Veil v5 モッド … は Umbra のシングルでのみ動く）と出ます。

参考になるサンプル：`reg_empty`（名前のみ）、`blocks_basic`（見た目・当たり判定）、`blocks_logic`（フック・タイル・レッドストーン）、`moon_furnace`（スロット付き機械）、`p4_generator`。
