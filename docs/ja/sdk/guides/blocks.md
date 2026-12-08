# ブロック

新しいブロックを作ります。ブロックは**サーバー（isrv）が主体**です。定義（形状・硬さ・ドロップ）はデータとして記述し、動作はサーバーが呼び出すフックに実装します。同じ `.wasm` がクライアントとサーバーの両方で動きます。シングルプレイでも内蔵サーバー（isrv）で動くため同じように機能します。Paper・バニラサーバーではこの機能は無効になります。

## モッドの雛形

モッドの雛形が異なります。クライアント用モッドの `mc189_mod!` ではなく **`mc189_mod_v5!`** を使い、関数をいくつか名前で渡します。

| 引数 | 場所 | 役割 |
|---|---|---|
| `common = 関数` | クライアント・サーバー両方 | **必須。** 登録（`reg::block_def`）。両側が同じ結果でないと接続できません |
| `client = 関数` | クライアントのみ | 形状・テクスチャ（`block::model`） |
| `block_hook = 関数` | サーバーのみ | ブロックフック。`fn(&srvblock::Hook) -> i32` |
| `groups = [...]` | | 使用する権限グループ（下記） |

引数は**この順序どおり**に書きます（`id, name, version, description, authors, groups, common, client, …`）。順序が違うと、マクロは理由を示さずに「合わない」とだけ報告します。

重要なルールが一つあります。**`common` 内の登録は条件なしに、クライアント・サーバーで同じ順序で**行います。登録結果のハッシュを接続時に比較し、異なれば「モッドの版がサーバーと異なります」で切断されます。`if` で片側だけ登録しないでください。

## 最小例：`decl::Content` テーブル

ブロックは**テーブルに一度だけ**記述します。登録（両側）・形状（クライアント）・フック番号がすべて同じテーブルから得られます。`mc189 mod new my_block --template block` が生成する `src/lib.rs` はこれです（光源レベル 15、右クリックで音が鳴ります。テクスチャ `assets/glow.png` は 16×16 の仮の画像です）。

<!-- snip:tpl_block -->
```rust
//! my block — ブロックモッドの雛形 (`mc189 mod new --template block`)。同じ wasm がクライアントとサーバー(シングルの内蔵サーバーを含む)で動く。
//! ブロックは [`CONTENT`] テーブルに**一度だけ**記述する — 登録(両側)・形状(クライアント)・フック番号がまとめて得られる。
#![no_std]
extern crate alloc;

use mc189_mod_sdk::decl::{Block, Content};
use mc189_mod_sdk::srvblock::{self, ev, Hook};
use mc189_mod_sdk::{mc189_content, mc189_mod_v5, mc189_res};

mc189_res!("glow.png" => include_bytes!("../assets/glow.png"));

/// 定義欄は docs/ja/spec/mods-v5.md §11・§12 (name にはテーブルの名前が入る)
const CONTENT: Content = Content::new().blocks(&[
    Block::new("glow_block", r#"{"light":15,"hardness":0.5,"sound":"glass","hooks":["use"]}"#).cube("glow.png"),
]);
mc189_content!(CONTENT);
const GLOW: u32 = CONTENT.block("glow_block");

fn common() {
    CONTENT.common();
}

fn client() {
    CONTENT.client();
}

/// サーバーフック — 右クリックで音を鳴らす
fn on_block(h: &Hook) -> i32 {
    if h.blk == GLOW && h.ev == ev::USE {
        srvblock::sound(h.x as f32 + 0.5, h.y as f32 + 0.5, h.z as f32 + 0.5, "note.pling", 1.0, 1.4);
        return 1;
    }
    0
}

mc189_mod_v5!(id = "my_block", name = "my block", version = "0.1.0", description = "my block", authors = ["me"],
    groups = ["base", "content", "server"], common = common, client = client, block_hook = on_block);
```

- `CONTENT.common()` は登録（`reg::*`）を、`CONTENT.client()` は形状（`block::model`）を呼び出します。どちらもテーブルを読むだけなので、`common` に条件が入りません。
- `mc189_content!(CONTENT)` がテーブルをコンパイル時に検証します。名前規則 `[a-z0-9_./]{1,64}`、種類をまたいで重複する名前、定義が `{` で始まるか、`per_meta` モデル 1..16 個、登録 4096 個・レシピ 1024 個の上限をチェックします。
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
| `states` | 1 | 1..16（meta の数） |
| `collision` | ブロック全体 | 箱のリスト `[[x0,y0,z0,x1,y1,z1], …]`（全状態）または `{"meta": リスト}`。座標 0..1、最大 16 個。空リスト = 通過 |
| `outline` | collision を包む箱 | 箱 1 つ または `{"meta": 箱}` |
| `hardness`·`resistance` | 1.5 · hardness×5 | -1 = 破壊不可 |
| `tool`·`harvest_level` | pickaxe · -1 | `pickaxe`/`axe`/`shovel`/`sword`/`shears`/`none`、harvest_level -1..3（-1 = 素手でもドロップ） |
| `light`·`opacity`·`translucent` | 0 · 完全なブロックで不透明なら 255 · false | |
| `sound` | stone | `stone` `wood` `gravel` `grass` `metal` `glass` `cloth` `sand` `snow` `ladder` `anvil` `slime` |
| `place` | fixed | `fixed` · `facing4` · `half` · `facing4_half`（設置時に向き・上下で meta を決める） |
| `drops` | `[{"item":"self"}]` | `{item, count: N または [最小,最大], meta, chance}` 最大 8 行。`item` は `self`·`minecraft:名前`·`モッドid:名前` |
| `fallback` | なし | バニラのクライアント向けの代わりの表示にすぎず、月蝕クライアントでの見た目ではない |
| `hooks` | `[]` | 受け取るフック：`added` `removed` `use` `neighbor` `random_tick` `scheduled_tick` `entity_inside` `placed_by` `harvested` |
| `power_source` | false | レッドストーン電力の発生源 |
| `comparator` | false | コンパレーターの値を `comparator_out` で返す |
| `tile` | false | タイルエンティティ（`te_set`·`te_sync`）を使う |
| `inventory` | なし | スロットのある機械（`tile: true` と併用）。[gui.md](gui.md) |

未知の値を入れると登録が失敗します。この表は `docs/ja/spec/mods-v5.md` から持ってきたもので、ソースと違う場合はソースが正しいです。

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

use mc189_mod_sdk::srvblock::{self, ev, Hook};
use mc189_mod_sdk::{block, mc189_mod_v5, mc189_res, reg};

mc189_res!("lamp.png" => include_bytes!("lamp.png"));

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

mc189_mod_v5!(
    id = "moon_lamp",
    name = "月光ランプ",
    version = "1.0.0",
    description = "右クリックすると音が鳴る発光ブロック",
    authors = ["me"],
    groups = ["base", "content", "server"],
    common = common,
    client = client,
    block_hook = on_block,
);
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
- **ブロックの見た目が正しく表示されない**：クライアントで `block::model` を呼んでいないか、テクスチャ名が `mc189_res!` の名前と異なります。名前は `[a-z0-9_./-]` のみで、大文字・ハングル・`..` は使えません。
- **テクスチャはどこで入手するか**：PNG は自作のもののみ使用します（[faq.md](../faq.md) の禁止項目）。16×16 で十分です。
- **フックが呼ばれない / 関係ないブロックで呼ばれる**：`hooks` にイベント名を書いたか、`block_hook = …` をマクロに渡したか確認します。ブロックとアイテムを同時に登録すると番号が合算して数えられるという上記の落とし穴にも注意。
- **シングルで動作しない**：v5 モッドは isrv でのみ動作します。シングルが内蔵 isrv で動くかどうかはこのドキュメントでは確認できていません（未確認）。

参考になるサンプル：`reg_empty`（名前のみ）、`blocks_basic`（見た目・当たり判定）、`blocks_logic`（フック・タイル・レッドストーン）、`moon_furnace`（スロット付き機械）、`p4_generator`。
