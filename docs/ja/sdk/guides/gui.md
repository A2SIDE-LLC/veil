# GUI ウィンドウ

モッドが表示するウィンドウは 3 種類あります。まず、どれが必要かを選びます。

| やりたいこと | 方法 | モッドの雛形 |
|---|---|---|
| ユーザーが開いて見る**自分の画面**（設定・リスト・パネル） | モッド画面 `ui::open` + `ScreenDraw` | `mc189_mod!` |
| **ブロックを右クリックすると開く機械ウィンドウ**（スロット・進捗バー） | ブロック定義の `inventory` + `gui` | `mc189_mod_v5!` |
| サーバーが定義したウィンドウの描画（独自サーバーコンテンツ） | `gesshoku:content` の `WindowKinds` | `mc189_mod!` abi 3 |

## 1. モッド画面

1. 画面を開くタイミングを決めます。**人間の入力処理中にのみ**開けます（キー押下イベント、「モッド」リストの「設定」ボタン `OpenSettings`、モッド画面内の入力）。`tick` から呼んでも開きません。
2. `ui::open(番号)`。番号はモッドが決めます。画面が複数ある場合は番号で区別します。
3. 開いている間は `ScreenDraw`（フレーム毎）・`ScreenMouse`・`ScreenKey` が届きます。Esc はホストが閉じ、`ScreenClose` が届きます。モッド自身が閉じるには `ui::close()`。
4. 描画は `ScreenDraw` 内で `hud::*` または `ui2::*` で行います。バニラ風のボタン・スライダーが必要なら `ui::button`・`ui::slider`（[settings.md](settings.md)）。

以下の例は J キーで開くパネルです。影と角丸カードは `ui2` のため、`abi = 4` に `groups = ["base", "ui"]` が必要です。

<!-- snip:screen_ui2 -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::ui2::{self, Radii};
use mc189_mod_sdk::{hud, keys, mc189_mod, sub, subscribe, ui, Event, Mod};

const SCREEN: u32 = 1;

struct Panel {
    key: keys::KeyId,
    clicks: u32,
    hover: bool,
}

impl Mod for Panel {
    fn init() -> Self {
        subscribe(sub::KEY);
        Panel { key: keys::register("パネルを開く", 36), clicks: 0, hover: false } // 36 = J
    }

    fn event(&mut self, ev: Event<'_>) -> bool {
        match ev {
            Event::Key { down: true, .. } if keys::is_down(self.key) => ui::open(SCREEN),
            Event::OpenSettings => ui::open(SCREEN),
            Event::ScreenDraw { gw, gh, .. } => {
                let (w, h) = (160.0, 80.0);
                let (x, y) = ((gw as f32 - w) / 2.0, (gh as f32 - h) / 2.0);
                ui2::shadow(x, y, w, h, 6.0, 8.0, 0x8000_0000);
                ui2::rect(x, y, w, h, Radii::all(6.0), 0xF020_2030);
                hud::text(x + 8.0, y + 8.0, 0xFFFF_FFFF, true, "パネル");
                hud::text(x + 8.0, y + 22.0, 0xFFC0_C0C0, false, &format!("クリック {}", self.clicks));
                // ボタン: マウスが乗っているかは描画時に分かる(クリックは ScreenMouse で)
                self.hover = ui2::hit(x + 8.0, y + 48.0, 60.0, 22.0);
                let col = if self.hover { 0xFF6C_8CFF } else { 0xFF40_60C0 };
                ui2::rect(x + 8.0, y + 48.0, 60.0, 22.0, Radii::all(4.0), col);
                hud::text(x + 20.0, y + 55.0, 0xFFFF_FFFF, false, "押す");
            }
            Event::ScreenMouse { button: 0, down: true, .. } if self.hover => self.clicks += 1,
            _ => {}
        }
        false
    }
}

mc189_mod!(Panel, abi = 4, id = "panel", name = "パネル", version = "1.0.0",
           description = "J キーで開く小さなパネル", authors = ["me"], groups = ["base", "ui"]);
```

`ui2::hit` はモッド画面の中でのみ意味を持ちます。角丸のボックス・影・ぼかし・クリップされたスクロールリスト・動くトグルまで見るには、サンプル `ui_showcase` を開いてください（右 Shift キーで開き、ホイールでリストをスクロールします）。

## 2. ブロックの機械ウィンドウ

スロットを持つブロック（かまど・チェスト・機械）は、ブロック定義に `inventory` を追加します。このとき `"tile": true` が必要です。ホストがスロットのルール・シフトクリック・ホッパー・コンパレーター・破壊時のドロップをバニラのように処理するため、モッドコードは**機械が行うこと**（製錬・電気）だけを書きます。

主要なスロットのみ記載します（`docs/ja/spec/mods-v6-container.md` §2 から取得しました）。

| `inventory` の欄 | 意味 |
|---|---|
| `slots` | スロット数 1..54 |
| `title` | ウィンドウのタイトル（32 文字） |
| `rules` | スロットごとに `{"accept": "any"/"none"/"fuel"/"smeltable"/[名前…], "extract": bool, "max": n}`。`none` は結果スロット（投入不可） |
| `faces` | 面ごとにどのスロットがホッパーに開かれるか。キーは `down up north south west east side` |
| `props` | ウィンドウの進行値の数（火・製錬などのバー） |
| `hooks` | `tick` · `changed` · `open` · `close` |
| `comparator` | コンパレーターの値 |
| `gui` | 自クライアント向けの外観：`width`·`height`、`background`（PNG 名）、`slots` の座標、`bars`（進行バー）、`texts`（進行値の文字列） |

`container_hook = 関数`（`fn(&container::Hook) -> i32`）が `hooks` のイベントを受け取ります。フック内では `mc189_mod_sdk::container` でスロットを読み書きし（`get`·`set`）、進行値を設定し（`prop`）、かまどのレシピ表・燃料時間を問い合わせます（`smelt`·`fuel`·`max_stack`）。`groups` に `"container"` が含まれている必要があり、ワールド全体の状態を保存するには `"store"` も必要です（[storage.md](storage.md)）。

<!-- src:mods-examples/moon_furnace/src/lib.rs -->
```rust
fn hook(h: &Hook) -> i32 {
    match h.ev {
        ev::TICK => tick(h),
        ev::CHANGED => changed(h),
        _ => {}
    }
    0
}

mc189_mod_v5!(
    id = "moon_furnace",
    name = "月光かまど (v6 例)",
    version = "1.0.0",
    description = "v6 コンテナ: バニラのかまどルールを移植した機械 — 燃料・入力・結果スロット、進行矢印、ホッパー、保存",
    authors = ["shino"],
    // ---- mods v6 ポリシー ---- 使用するグループ (mc = base, mc_reg·mc_block = content, mc_srv_block = server, mc_container, mc_store)
    groups = ["base", "content", "server", "container", "store"],
    common = common,
    client = client,
    container_hook = hook,
);
```

ウィンドウの背景の上に文字や図形をさらに描きたい場合は、`container_draw = 関数`（`fn(&container::Draw)`）を差し込みます。背景とスロットの後、アイテムの前に呼び出され、`hud::*` を使用できます。サンプルがないため、この行はコードで確認できませんでした（未確認）。

## 3. サーバー定義ウィンドウを描いてみる（v3）

専用サーバーが `gesshoku:content` チャンネルで `WindowKinds`（スロット座標・進行バー・テキスト行）を送ると、クライアントモッドがそれを読み取って画面に描画できます。サンプル `machine_gui` はモッド画面にそのレイアウトを描いてみます。このサンプルは一般サーバーでは何もしないのが正常です。読み取りヘルパーは `mc189_mod_sdk::content`（`read_content`・`Content::WindowKinds`）です。チャンネルを受け取る側は [network.md](network.md) を参照してください。

## よくあるつまずき

- **`ui::open` を呼んだのに開かない**：プレイヤー入力処理の外（`tick`・`hud`）です。キーイベントや `OpenSettings` の中で呼びます。
- **`ui2` がリンク拒否される**：`abi = 4` と `groups = [..., "ui"]` の両方が必要です。
- **ブロックウィンドウがバニラのチェストに見える**：`gui` は月蝕 Eklise クライアント用です。バニラクライアントではバニラのチェスト画面として見えます。
- **ウィンドウのスロットをクリックしたのにモッドに伝わらない**：スロットクリックはホストがバニラと同様に処理します。モッドは `CHANGED` フックで結果を確認します。

参考になるサンプル：`settings_demo`, `ui_showcase`, `moon_furnace`, `machine_gui`, `creative_tab_demo`。
