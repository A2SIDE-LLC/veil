# 設定画面

モッド設定をユーザーが編集できるようにする方法は 3 つあります。どれを使うかは以下の順序で選んでください。

1. **ハブ設定テーブル**（`settings::Table` + `mc189_settings!`）: チェック・スライダー・色選択程度ならこれで十分です。項目を定数として書くと、ゲームの「モッド」設定が画面を自動生成します。コード量がほぼなく、コンパイル時に検査されます。JSON で書く旧方式もそのまま使えます。
2. **自前で描画する設定画面**（`ui::open` + `ScreenDraw`）: ハブのテーブルで実現できない見た目が必要な場合。
3. いずれも値の読み書きは `config::get`/`config::set` を使います。

## 値の読み書き：`config`

`config::get("キー")` は `Option<String>` を返し、`config::set("キー", "値")` は保存を行います。値はすべて**文字列**で、1 値あたり最大 1024 バイトです。ファイルはモッドフォルダー内の `<id>.json` で、終了時・モッド無効化時・再読み込み時に保存されます。数値・ブーリアンは直接パースします。

## ハブ設定テーブル：`settings::Table`

設定項目を**定数として 1 行ずつ**書き、`Table` にまとめます。コンパイル時に検査され、値を読むときも同じ定数を使うため、キーのタイプミスが起こりません。`mc189 mod new` の hud テンプレートがこの形式です。

<!-- snip:settings_table -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::settings::{Category, Check, Choice, Color, Icon, Slider, Table};
use mc189_mod_sdk::{client, hud, mc189_mod, mc189_settings, sub, subscribe, Mod};

const SHOW: Check = Check::new("show", "FPS 表示", true);
const COLOR: Color = Color::new("color", "文字色", 0xFFFFFF).tab(1);
const SHADOW: Check = Check::new("shadow", "文字の影", true).tab(1);
const SIZE: Slider = Slider::new("size", "文字サイズ", 50.0, 200.0, 10.0, 100.0).unit("%").tab(1).tip("100 = 標準");
const CORNER: Choice = Choice::new("corner", "位置", &[("tl", "左上"), ("tr", "右上")], "tl").dropdown();

const SETTINGS: Table = Table::new(Category::Hud, Icon::Gauge)
    .tabs(&["一般", "外観"])
    .items(&[SHOW.item(), CORNER.item(), COLOR.item(), SHADOW.item(), SIZE.item()]);
mc189_settings!(SETTINGS);

struct Fps;

impl Mod for Fps {
    fn init() -> Self {
        subscribe(sub::HUD);
        Fps
    }

    // 設定は hud 内で読み取る。ユーザーが変更すると即時反映される。
    fn hud(&mut self, _partial: f32, gw: u32, _gh: u32) {
        if !SHOW.get() {
            return;
        }
        let text = format!("FPS: {}", client().fps);
        let x = if CORNER.get() == "tr" { gw as f32 - hud::text_width(&text) - 2.0 } else { 2.0 };
        hud::text(x, 2.0, COLOR.argb(0xFF), SHADOW.get(), &text);
        let _ = SIZE.get_i32(); // スライダーは f32。整数が必要なら get_i32
    }
}

mc189_mod!(Fps, abi = 4, id = "fps_tbl", name = "FPS 表示設定", version = "1.0.0",
           description = "settings::Table の例", authors = ["me"], groups = ["base", "ui"]);
```

- 項目の定数には `.tab(番号)`（内側のタブ、`Table::tabs` リストの番号）と `.tip("ヘルプ")` を付けられます。定数は `const` なので、`SHOW.item()` も const としてテーブルに入ります。
- 値は設定ファイルの文字列そのものです（`config`）。`get` は未変更の値ならデフォルト値を返すため、コードにデフォルト値を重ねて書く必要はありません。

項目の種類ごとの読み書き：

| 種類 | 作成 | 読み取り | 書き込み | 保存形式 |
|---|---|---|---|---|
| `Check` | `Check::new(キー, 名前, デフォルト bool)` | `get() -> bool` | `set(bool)` | `"1"`/`"0"` |
| `Choice` | `Choice::new(キー, 名前, &[(値, 表示)], デフォルト値)`, `.dropdown()` でドロップダウン | `get() -> &str`, `index() -> usize` | `set(&str) -> bool`（リストにない場合は false） | 値の文字列 |
| `Slider` | `Slider::new(キー, 名前, min, max, step, デフォルト)`, `.unit("%")` | `get() -> f32`, `get_i32()` | `set(f32)` | 数値の文字列 |
| `Color` | `Color::new(キー, 名前, 0xRRGGBB)` | `get() -> u32` (RGB), `argb(アルファ u8) -> u32` | `set(0xRRGGBB)` | `"#rrggbb"` |
| `Key` | `Key::new(キー, 名前, LWJGL キーコード)` | `get() -> i32` | `set(i32)` | 番号の文字列 |

共通：`reset()` がデフォルト値で書き戻し、`raw() -> Option<String>` が保存された値を、`key()` がキーを返します。

**Category**（ハブタブ）: `Hud` `Combat` `Screen` `Util`。

**Icon**: `Gauge` `Keyboard` `Shirt` `Flask` `Pin` `Run` `Zoom` `Clock` `Crosshair` `Waves` `Chat` `Film` `Map` `Compass` `Signal` `Bolt` `Eye` `Cube`。ハブが知っている名前だけを列挙型としているため、タイポはコンパイルエラーになります。

コンパイル時に検査されるもの（違反するとビルドが停止します）: 項目 64 個・タブ 8 個以下、選択肢 1..12 個、キー 1..64 文字 `[a-z0-9_.]`、キーの重複なし、タブ番号が `tabs` の範囲内、choice のデフォルトがリスト内、slider は `min < max`・`step > 0`・デフォルトが範囲内。ゲームが設定を読むときに見る限度と同じです。

分類・アイコンを指定しない場合は `Table::plain()` で始めます（ハブの「全体」タブにのみ表示されます）。

## 以前の方式：JSON の文字列

`mc189_settings!` に JSON をそのまま書くこともできます（以前のモッドはすべてこの形式で、今でも動作します）。リテラルを渡すと JSON として、定数のパスを渡すと上記のテーブルとして受け取られます。タイポはゲームが読み込むときに初めて判明します。

 値の欄に `"#` が含まれる場合（色のデフォルト）、文字列を `r##"…"##` で囲みます。raw 文字列内では引用符を `\"` と書きません。そのまま JSON に入ります。

<!-- snip:settings_cfg -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::{client, config, hud, mc189_mod, mc189_settings, sub, subscribe, Mod};

struct Fps;

/// "1" または "true" ならオン。値がなければデフォルト `d`。
fn on(k: &str, d: bool) -> bool {
    config::get(k).map(|s| s.trim() == "1" || s.trim() == "true").unwrap_or(d)
}

/// "#rrggbb" → 0xFFrrggbb
fn color(k: &str, d: u32) -> u32 {
    config::get(k)
        .and_then(|s| u32::from_str_radix(s.trim().trim_start_matches('#'), 16).ok())
        .map(|c| 0xFF00_0000 | (c & 0xFF_FFFF))
        .unwrap_or(d)
}

impl Mod for Fps {
    fn init() -> Self {
        subscribe(sub::HUD);
        Fps
    }

    // 設定は hud 内で読む。ユーザーが変更すると即時反映される (init で一度だけ読むと次回の実行から反映される)。
    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if on("show", true) {
            hud::text(2.0, 2.0, color("color", 0xFFFF_FFFF), on("shadow", true), &format!("FPS: {}", client().fps));
        }
    }
}

mc189_settings!(r##"{"category":"hud","icon":"gauge","items":[
{"key":"show","name":"FPS 表示","type":"check","default":"1"},
{"key":"color","name":"文字色","type":"color","default":"#ffffff"},
{"key":"shadow","name":"文字の影","type":"check","default":"1"}
]}"##);

mc189_mod!(Fps, id = "fps_cfg", name = "FPS 設定", version = "1.0.0",
           description = "ハブ設定テーブルの例", authors = ["me"]);
```

JSON の欄：

| 欄 | 意味 |
|---|---|
| `category` | ハブタブ：`hud` · `combat` · `screen` · `util` |
| `icon` | `gauge` `keyboard` `shirt` `flask` `pin` `run` `zoom` `clock` `crosshair` `waves` `chat` `film` `map` `compass` `signal` `bolt` `eye` `cube` |
| `tabs` | （任意）内部タブ名のリスト。項目の `tab` はこのリストの番号 |
| 項目 `key`·`name`·`type`·`default` | `type` は `check`（"1"/"0"）· `choice` · `slider` · `dropdown` · `color`（"#rrggbb"）· `key`（LWJGL 番号） |
| 項目 `options` | `choice`·`dropdown` の `[["値","表示"],…]` |
| 項目 `min`·`max`·`step`·`unit` | `slider` |
| 項目 `tab`·`tip` | 内部タブ番号、マウスオーバー時のヘルプ（なくてもよい） |

`choice` と `slider` を使った形はサンプル `keystrokes`・`zoom_sprint` にあります（`mc189_settings!` 呼び出し）。

このセクション（`mc189-settings`）は `mc189-mod` とは別なので、これを知らない古いゲームでもモッドはそのまま動きます。

## 自分で描く設定画面

「モッド」リストのモッド行には「設定」ボタンがあります。押すとモッドに `Event::OpenSettings` が届きます（購読なしで届きます）。ここで `ui::open(番号)` を呼ぶとモッド画面が開き、開いている間イベントが届きます。

| イベント | タイミング |
|---|---|
| `ScreenDraw { gw, gh, mx, my, partial }` | フレームごと。ここで描画し `ui::button`・`ui::slider` を呼びます |
| `ScreenMouse { button, down, x, y }` | クリック（ホイールは button 8/9） |
| `ScreenKey { code, ch }` | キー |
| `ScreenClose` | Esc で閉じられたとき。ここで保存します |

`ui::button(x, y, w, h, ラベル)` はクリックを通知しません。**マウスが乗っていれば true** を返すだけなので、クリックは `ScreenMouse` で直前の `ScreenDraw` の値を見て判定します。`ui::slider` はドラッグ中なら新しい値を返します。

<!-- src:mods-examples/settings_demo/src/lib.rs -->
```rust
    fn event(&mut self, ev: Event<'_>) -> bool {
        match ev {
            Event::OpenSettings => ui::open(SCREEN),
            Event::ScreenDraw { gw, gh, .. } => {
                let cx = gw as i32 / 2;
                let y0 = gh as i32 / 4;
                let title = "Settings Demo";
                hud::text(cx as f32 - hud::text_width(title) / 2.0, (y0 - 20) as f32, 0xFFFF_FFFF, true, title);
                self.pos = ui::slider(cx - 100, y0, 200, 20, &format!("文字位置: {}%", (self.pos * 100.0) as i32), self.pos).clamp(0.0, 1.0);
                self.hover.color = ui::button(cx - 100, y0 + 24, 200, 20, &format!("色: {}", COLORS[self.color].0));
                self.hover.show = ui::button(cx - 100, y0 + 48, 200, 20, if self.show { "表示: オン" } else { "表示: オフ" });
                self.hover.reset = ui::button(cx - 100, y0 + 72, 200, 20, "リセット");
            }
            Event::ScreenMouse { button: 0, down: true, .. } => {
                if self.hover.color {
                    self.color = (self.color + 1) % COLORS.len();
                } else if self.hover.show {
                    self.show = !self.show;
                } else if self.hover.reset {
                    self.pos = 0.1;
                    self.color = 0;
                    self.show = true;
                }
            }
            Event::ScreenClose => self.save(),
            _ => {}
        }
        false
    }
```

このモッドは `abi = 2` です（`ui`・`hud::text` は v2）。見た目だけきれいに描きたい場合は `ScreenDraw` の中で `ui2` を使います（[gui.md](gui.md)、サンプル `ui_showcase`）。

## よくあるつまずき

- **ハブで変えたのに反映されない**：`init` だけで読んでいませんか。即時反映したい場合は `hud`・`tick` で `config::get` を呼びます。コストが気になるなら `tick`（20Hz）で読んでフィールドに置きます。
- **`config::get` が `None` を返す**：ユーザーが一度も変更していなければ値はありません。表の `default` は画面表示用なので、コード側にも同じデフォルト値を置いてください。
- **JSON が壊れて設定が表示されない**：最後の項目の後のカンマ、`"#` を含む文字列を `r#"…"#` で囲んだ場合（`r##"…"##` である必要がある）がよくあります。
- **もっと大きなデータを保存したい**：`config` は 1 KiB までの文字列の値のためのものです。バイト塊は [storage.md](storage.md) を参照してください。

参考になるサンプル：`fps_cps`, `keystrokes`, `zoom_sprint`, `settings_demo`。
