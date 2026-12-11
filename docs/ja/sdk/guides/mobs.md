# エンティティとモブ

モブもサーバーが主です。体力・大きさ・ドロップは JSON で定義し、歩く・追う・攻撃するといった **AI はサーバーのフック（`ent_hook`）でモッドが直接書きます。** バニラのモブ AI クラスではなく、経路探索・視線・攻撃の関数を組み合わせる方式です。雛形はブロックと同じ `veil_mod!` です（[blocks.md](blocks.md)）。

## 最小例

ふらつき歩くモブを一つ。見た目（モデル）はこの例では省略しています。モデルは下の「見た目」参照。

<!-- snip:mob_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvblock as sb;
use mc189_mod_sdk::srvent::{self as se, ev, Hook};

const WISP: &str = r#"{"name":"wisp","width":0.6,"height":0.9,"health":8,"speed":0.25,"xp":3,"hooks":["tick"],"drops":[{"item":"minecraft:string","chance":0.5}]}"#;

fn common() {
    reg::entity_def(WISP);
}

fn hook(h: &Hook) -> i32 {
    // 経路がないとき 1/120 の確率で近くのどこかの座標へ歩く
    if h.ev == ev::TICK && se::nav_idle(h.eid) && sb::rand(120) == 0 {
        if let Some((x, y, z)) = se::random_pos(h.eid, 10, 7) {
            se::nav_to(h.eid, x, y, z, 1.0);
        }
    }
    0
}

veil_mod! {
    id: "wisp",
    name: "鬼火",
    version: "1.0.0",
    description: "うろつくモブ",
    authors: ["me"],
    groups: ["base", "content", "server"],
    common: common,
    ent_hook: hook,
}
```

`ent_hook` は `item_hook` の後に差し込みます。サーバーフック内では `se::spawn("wisp", x, y, z)`（モッド id なしで名前のみ）でスポーンでき、クリエイティブ画面のモッドタブには **スポーンエッグ** が自動で追加されます（無効にするには定義に `"egg": false` を指定）。

## 表で書く：`decl::Content`

モブもブロック・アイテムと同様に表に一度書けば、登録（`common`）・見た目（`client`）・フック番号がまとめて得られます。上の最小例を表に書き換えたものです。

<!-- snip:mob_decl -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvblock as sb;
use mc189_mod_sdk::srvent::{self as se, ev, Hook};

const WISP_DEF: &str = r#"{"width":0.6,"height":0.9,"health":8,"speed":0.25,"xp":3,"hooks":["tick"],"drops":[{"item":"minecraft:string","chance":0.5}]}"#;
const CONTENT: Content = Content::new().mobs(&[Mob::new("wisp", WISP_DEF)]);

const WISP: u32 = CONTENT.mob("wisp");

fn hook(h: &Hook) -> i32 {
    if h.ent == WISP && h.ev == ev::TICK && se::nav_idle(h.eid) && sb::rand(120) == 0 {
        if let Some((x, y, z)) = se::random_pos(h.eid, 10, 7) {
            se::nav_to(h.eid, x, y, z, 1.0);
        }
    }
    0
}

veil_mod! {
    id: "wisp_decl",
    name: "鬼火",
    version: "1.0.0",
    description: "表で書いたモブ",
    authors: ["me"],
    groups: ["base", "content", "server"],
    ent_hook: hook,
    content: CONTENT,
}
```

- 形があれば表に続けて付けます：`Mob::new("puff", DEF).model("puff.bbmodel", "puff.png").clips("puff.animation.json", "idle", "walk")`。大きさは `.scale(1.5)`。`content:` 欄が登録と形の両方を呼ぶので、別に書くものはありません。
- `CONTENT.mob("wisp")` がフック番号 `h.ent` です。**ブロック・アイテム・モブを合わせた登録順番**なので、ブロックやアイテムが一緒にある場合は 0 ではありません（[blocks.md](blocks.md) の警告を参照）。
- 定義 JSON の `name` は表の名前が入るため、書きません。

## 定義 JSON 欄

`reg::entity_def(json)`、16 KiB まで。ヒットボックスが 0.1 だけでも異なると接続時に切断されるため、両側に同じ JSON を渡します。

| 欄 | 既定 | 意味 |
|---|---|---|
| `name` | （必須） | `[a-z0-9_./]{1,64}`。実際の名前は `モッドid:name` |
| `width`·`height` | 0.6 · 1.8 | ヒットボックス。サーバー判定とクライアントの照準に共通で使用 |
| `eye` | 高さ × 0.85 | 目の高さ |
| `health` | 20 | 1..1024 |
| `speed` | 0.7 | 移動速度。`nav_to` の speed はこの値に掛ける倍率 |
| `follow` | 16 | 経路探索の距離 |
| `kb_resist` | 0 | ノックバック耐性 0..1 |
| `attack` | 2 | `se::attack` が使用するダメージ |
| `xp` | 0 | 死亡時の経験値 |
| `living_sound`·`hurt_sound`·`death_sound` | "" · `game.neutral.hurt` · `game.neutral.die` | バニラのサウンド名。"" = なし |
| `talk_interval` | 80 | living サウンドの間隔 |
| `fire_immune`·`despawn` | false | |
| `hanging` | false | (eng3) 掛け物専用 — バニラの絵画・額縁のように生き物ではない。素手・矢・爆発の 1 回で壊れる。`hurt` フックがなければエンジンが消して `drops` を落とし、あれば HURT だけが届き、モッドが `se::remove` で壊すか無視する（SBW の地雷・EDD）。火・落下・ポーションは受けず、矢も刺さらない |
| `drops` | `[]` | `{item, count: n または [最小,最大], meta, chance}` 最大 8 行 |
| `hooks` | `[]` | `tick` · `hurt` · `death` · `spawn` |
| `egg`·`display` | | スポーンエッグの色（`[背景, 点]`）/無効化、表示名 |

## フックと AI 関数

フック `Hook { ev, ent, eid, src, by, amount }` の `ev` は `srvent::ev::TICK`（毎ティック）`HURT` `DEATH` `SPAWN`。`ent` はこのモッドのブロック・アイテム・モブを合わせた登録順番（`decl` の表なら `CONTENT.mob("名前")`）で、`eid` がモブです。

AI で使う関数はすべて `mc189_mod_sdk::srvent` にあります。

- 経路：`nav_to`·`nav_to_entity`·`nav_stop`·`nav_idle`、即時歩行 `move_to`、`jump`、`random_pos`
- 視線・対象：`look_at`·`can_see`·`nearest_player`·`target`·`set_target`
- 戦闘：`attack`·`swing`·`heal`
- 状態：`info(eid)`（位置・体力・地上にいるか …）、`spawn`·`remove`
- **モブごとのモッドバイト**：`data_get(eid, &mut buf)`·`data_set(eid, &bytes)`。モブと共に保存されます。クールダウン・ステートマシンはここに置きます。サンプル `mob_basic` は 6 バイトに攻撃クールダウン・経路再探索ティック・被弾回数を入れます。

時間はフックの中でだけ使え、1 ティックあたり約 2 ms がモッドの予算です。モブが多いときは、重い計算（対象選び）は数ティックに 1 回だけ行います。

<!-- src:mods-examples/mob_basic/src/lib.rs -->
```rust
fn load(eid: i32) -> [u8; DATA_LEN] {
    let mut d = [0u8; DATA_LEN];
    let _ = se::data_get(eid, &mut d);
    d
}

fn bump(d: &mut [u8; DATA_LEN], at: usize) {
    let v = u16::from_le_bytes([d[at], d[at + 1]]).saturating_add(1);
    d[at..at + 2].copy_from_slice(&v.to_le_bytes());
}
```

## 見た目

形はクライアントで `ent::model_json`（または `ent::model`）で決めます。Blockbench の `.bbmodel`・テクスチャ PNG・Bedrock のアニメーション JSON をリソースバンドル（`res:` 欄または `mc189_res!`）に入れて、名前で呼びます。

<!-- src:mods-examples/mob_basic/src/lib.rs -->
```rust
mc189_res!(
    "puff.bbmodel" => include_bytes!("puff.bbmodel"),
    "puff.png" => include_bytes!("puff.png"),
    "puff.animation.json" => include_bytes!("puff.animation.json"),
);
// …
fn client() {
    ent::model_json("{\"entity\":\"puff\",\"model\":\"puff.bbmodel\",\"texture\":\"puff.png\",\"clips\":\"puff.animation.json\",\"idle\":\"idle\",\"walk\":\"walk\"}");
}
```

モデル・画像は自作のもののみ使用してください（[faq.md](../faq.md)）。

## よくあるつまずき

- **モブが動かない**：`hooks` に `"tick"` がないと `TICK` が届きません。フック関数がマクロに `ent_hook = …` で接続されているかも確認してください。
- **`nav_to` が false**: 経路が見つからない位置です。到着すると `nav_idle` が true になります。
- **`h.ent` が何か分からない**：数値 id ではなく、このモッドの**ブロック・アイテム・モブを合わせた登録順番**です。モブのみを登録して 1 つなら 0 であり、`decl` 表なら `CONTENT.mob("名前")` で受け取れます。
- **クライアントでのみ表示がおかしい**：位置はサーバーが決めます。クライアント側の描画はモデル・アニメーションが担当します。

参考になるサンプル：`mob_basic`（ターゲット検索・追跡・攻撃・徘徊・保存）。
