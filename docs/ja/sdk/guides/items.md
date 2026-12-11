# アイテム

アイテムもブロックと同じく**サーバーが主**です。定義（最大スタック数・耐久値・ツール・食料）は JSON で書き、動作はフックで書きます。雛形はブロックと同じ `veil_mod!` の `content:` 欄です（[blocks.md](blocks.md) の「形」を参照）。

## 最小例：`decl::Content` テーブル

アイテムもレシピも一つのテーブルに記述します。`mc189 mod new my_item --template item` が生成する `src/lib.rs` です（お守り 1 個、紙+グロウストーンダストのクラフト、右クリックでパーティクル表示。画像 `assets/charm.png` はプレースホルダー画像です）。

<!-- snip:tpl_item -->
```rust
//! my item — アイテムモッド雛形 (`mc189 mod new --template item`)。同じ wasm がクライアントとサーバーで動く。
//! アイテム・レシピは [`CONTENT`] テーブルに一度だけ — 登録(両側)・画像(クライアント)・フック番号がまとめて現れる。
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvitem::{ev, Hook};

/// 定義欄・レシピ欄は docs/ja/sdk/guides/items.md
const CONTENT: Content = Content::new()
    .items(&[Item::new("charm", r#"{"display":"お守り","stack":16,"hooks":["use"],"lore":["右クリックすると光る"]}"#).texture("charm.png")])
    .recipes(&[r#"{"type":"shapeless","ingredients":["minecraft:paper","minecraft:glowstone_dust"],"result":{"item":"my_item:charm","count":2}}"#]);
const CHARM: u32 = CONTENT.item("charm");

/// サーバーフック — 空中右クリック: 周囲にパーティクル (EnumParticleTypes 10 = magicCrit)
fn on_item(h: &Hook) -> i32 {
    if h.item == CHARM && h.ev == ev::USE {
        if let Some((_, x, y, z)) = srvblock::entity(h.eid) {
            srvblock::particle(10, x as f32, y as f32 + 1.0, z as f32, 0.4, 0.6, 0.4, 0.1, 16);
        }
    }
    0
}

veil_mod! {
    id: "my_item",
    name: "my item",
    version: "0.1.0",
    description: "my item",
    authors: ["me"],
    groups: ["base", "content", "server"],
    res: ["charm.png" => include_bytes!("../assets/charm.png")],
    content: CONTENT,
    item_hook: on_item,
}
```

- `.items(&[Item::new("名前", 定義JSON).texture("png")])`、`.recipes(&[レシピJSON, …])`。定義 JSON の `name` はテーブルの名前が入るので書く必要はありません。
- レシピの結果は `"モッドid:名前"` の形で書きます（テンプレートはモッド名を id に充てます）。
- `CONTENT.item("charm")` は**フック番号**です。ブロックも一緒に登録すると番号は `ブロック数 + アイテム順番` になります（ブロック・アイテム・モブを合わせた登録順番。[blocks.md](blocks.md) の警告参照）。
- 登録順序はブロック → アイテム → モブ → レシピ → クリエイティブタブです。`.tabs(&[…])` はクリエイティブタブ JSON です。

## 定義 JSON フィールド

`reg::item_def(json)`、最大 16 KiB。

| フィールド | 既定値 | 意味 |
|---|---|---|
| `name` | （必須） | `[a-z0-9_./]{1,64}`。先頭に `モッドid:` が付く |
| `display` | 名前そのまま | 表示名 1..64 文字（ツールチップ・インベントリ・クリエイティブ検索）。リソースパックの lang キー `item.<モッドid>:<名前>.name` があればそれが優先 — 言語ごとの名前は [blocks.md](blocks.md)「表示名」 |
| `tool` | なし | `{kind, level, speed, damage}`。`kind` = `pickaxe`・`axe`・`shovel`・`sword`、`level` 0..3（木・石・鉄・ダイヤ）、`speed` 既定 2.0、`damage` 既定 0 |
| `food` | なし | `{heal 0..20, saturation 既定 0.6, always}`。`always` なら満腹でも食べられる |
| `stack` | ツール 1、その他 64 | 1..64 |
| `durability` | 0 | 0..32767。0 なら耐久が減らない |
| `fuel` | 0 | かまどの燃料ティック |
| `hooks` | `[]` | `use` · `hit_entity` · `use_on_block` · `craft` |
| `lore` | `[]` | ツールチップの灰色の行、8 行 × 128 文字 |
| `subtypes` | false | (eng4) ダメージ値が「種類」のアイテム（例：機雷 0・1・2）。ダメージ値が違えば 1 スロットにまとめず、消耗しない（バニラの hasSubtypes） |

`tool` と `food` は併用できません。定義に誤りがあると、そのモッドのロードが失敗します。ツールの挙動（採掘力・攻撃力・耐久減少）と食事（32 ティック）はバニラの計算式に従います。

`reg::item("名前")` は、値のない素材を名前だけで登録する簡易記法です（最大 64 個、耐久度 0）。

## クラフトレシピ

`reg::recipe(json)`。モッドごとに 1024 個。

| `type` | フィールド |
|---|---|
| `shaped` | `pattern`（1..3 行、すべて同じ長さ）、`key`（文字 → 素材）、`result` |
| `shapeless` | `ingredients`（1..9）、`result` |
| `smelting` | `input`、`result`、`xp`（かまど） |

素材は `"名前"` または `{"item": 名前, "meta": n}`、結果は `"名前"` または `{"item", "count" 1..64, "meta"}`。名前に `:` がない場合は `minecraft:` になります。バニラ・モッドのアイテムとブロックの両方が使えます。名前が見つからないレシピは、その行だけ破棄してログを残します。

テンプレートのレシピが `"result":{"item":"my_item:charm"}` になっているのは、アイテム名の先頭に `モッドid:` が付くためです。

## フック

`hooks` に記載したものだけが `item_hook` として届きます。引数は `Hook { ev, item, eid, x, y, z, c, damage }`。

| `ev` | 事象 | 引数 | 戻り値 |
|---|---|---|---|
| `USE` | 空中で右クリック | `eid`、`damage` | 1 ならバニラの使用・食事を行わない |
| `HIT_ENTITY` | 攻撃 | `eid`、`c` = 攻撃された eid | 参照しない |
| `USE_ON_BLOCK` | ブロックに右クリック | `eid`、`x y z`、`c` = 面 | 1 なら処理済みとみなす |
| `CRAFT` (eng3) | このアイテムが結果になるクラフトが成立した（結果スロットが埋まるたび） | `eid`、`x` = クラフト欄の幅、`y` = 結果の個数、`damage` = レシピ結果のダメージ値。材料は `srvitem::craft_slot(i)`・`craft_nbt(i)` | `srvitem::craft_out(Some(d))` = 結果のダメージ値 d・`craft_out(None)` = 結果なし・0 = そのまま |

フック内では `srvitem`（アイテムの読み取り・耐久減少・個数減少・付与）と `srvblock`（ワールドの読み書き）を使います。

<!-- src:mods-examples/items_basic/src/lib.rs -->
```rust
        ev::USE_ON_BLOCK => {
            if srvblock::get(h.x, h.y, h.z).map(|s| s >> 4) != Some(COBBLESTONE) {
                return 0;
            }
            srvblock::set(h.x, h.y, h.z, STONEBRICK << 4);
            srvblock::sound(h.x as f32 + 0.5, h.y as f32 + 0.5, h.z as f32 + 0.5, "dig.stone", 1.0, 0.8);
            srvitem::damage_held(h.eid, 1);
            1
        }
```

上記は、丸石を右クリックすると石レンガに変えて耐久度を 1 減らすフックです。ブロック状態は `id << 4 | meta` です。

## 見た目

`item::model("名前", "テクスチャ.png")` を `client` で呼びます。バニラのアイテムモデルの変換（手に持ったときの形）を借ります。ツールは同じ種類の木のツールのもの、それ以外はリンゴのものです。テクスチャは `res:` 欄（旧方式は `mc189_res!`）で wasm の中に入れます。

クリエイティブ画面には、このモッドのタブが自動的に生成されます。タブを分けたい場合は `reg::creative_tab(json)`（`id`, `title`, `icon`, `items`, `hide`）を `common` 内で呼び出します。

## 種類（variants、SDK 0.5.2）

アイテム 1 つをダメージ値で分け、種類ごとに名前・画像・クリエイティブタブの枠を別にします（Forge の `getHasSubtypes`・`getSubItems` と同じ考え方）。アイテム定義 JSON の `variants` 欄を使います。例：[`item_variants`](../../../../mods-examples/item_variants/src/lib.rs)。
表（`decl`）で書くときは `Variant` で 1 行にまとめられます。定義に `"subtypes":true`・`"variants"` を付けて登録し、`.texture()` を指定した種類は `client` で `item::model_meta` を呼びます。

```rust
Item::new("signal_lamp", r#"{"display":"信号灯"}"#)
    .texture("lamp.png")
    .variants(&[Variant::new(0, "信号灯（赤）").texture("lamp_red.png"), Variant::new(3, "信号灯（消灯）")])
```

## 直接呼び出し（表なし）

`reg::item_def`・`reg::recipe`・`item::model` を直接呼び出す方法です（`decl` はこれを代わりに呼び出してくれるので、混在しても構いません）。フック番号 `h.item` は直接呼び出すと**登録した順に自動で採番されます** — ブロック・モブと合わせた通し番号です。

<!-- snip:item_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvitem::{ev, Hook};
use mc189_mod_sdk::item;

const CHARM: &str = r#"{"name":"moon_charm","display":"月の守り符","stack":16,"hooks":["use"],"lore":["右クリックするとチリン"]}"#;
const RECIPE: &str = r#"{"type":"shaped","pattern":["GG","GS"],"key":{"G":"minecraft:glowstone_dust","S":"minecraft:stick"},"result":{"item":"moon_charm:moon_charm"}}"#;

fn common() {
    // 両側で同じ順に(条件なしで)
    reg::item_def(CHARM);
    reg::recipe(RECIPE);
}

fn client() {
    item::model("moon_charm", "charm.png");
}

fn item_hook(h: &Hook) -> i32 {
    // h.item はブロック・アイテム・モブを合わせた登録順番 (このモッドはアイテムが1つだけなので 0)
    if h.item == 0 && h.ev == ev::USE {
        if let Some((_, x, y, z)) = srvblock::entity(h.eid) {
            srvblock::sound(x as f32, y as f32, z as f32, "note.pling", 0.6, 1.6);
        }
    }
    0
}

veil_mod! {
    id: "moon_charm",
    name: "月のお守り",
    version: "1.0.0",
    description: "右クリックすると音が鳴るアイテム",
    authors: ["me"],
    groups: ["base", "content", "server"],
    common: common,
    client: client,
    item_hook: item_hook,
    res: ["charm.png" => include_bytes!("charm.png")],
}
```

`veil_mod!` の欄は順番が自由です（旧 `mc189_mod_v5!` は `item_hook` を `block_hook` の後、`ent_hook` の前に差し込む必要がありました）。

## よくあるつまずき

- **`h.item` の番号が合わない**：`h.item` はワールドの数値 id ではなく、このモッドの**ブロック・アイテム・モブを合わせた登録順の番号**（0 から）です（[blocks.md](blocks.md) の「フック番号の落とし穴」）。表を使うなら `CONTENT.item("名前")` と比べ、直接登録したなら `reg::item_def` が返した値を保存しておきます。`srvitem::num("名前")` は**このワールドのアイテム番号**（`give`・`held` に使うもの）なので、`h.item` と比べても合いません。
- **クラフトができない**：`key` の文字が `pattern` にすべて含まれているか、素材名が合っているかを、サーバーのログで確認します（`v5 조합법을 못 씀`：v5 のレシピを使えない）。
- **`item_hook` が呼ばれない**：JSON の `hooks` に名前を書いたか、マクロに差し込んだかを確認します。
- **モッドが読み込まれない**：`food` と `tool` を 1 つのアイテムに同時に使ったか、JSON の欄名が間違っています。定義が間違っているとモッド全体が読み込みに失敗します。

参考になるサンプル：`items_basic`（ツール・食料・クラフト・かまど）、`srv_showcase`（剣 + エンチャント）、`creative_tab_demo`。
