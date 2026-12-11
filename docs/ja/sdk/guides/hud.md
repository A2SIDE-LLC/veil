# HUD の文字とパーツ

画面の上に文字・ボックス・画像を描く作業です。`veil_mod!` の `main:` に渡した型（`Mod` トレイト）の `hud` で行います。

## 基本：テキストと矩形

`sub::HUD` を購読すると、`Mod::hud(partial, gw, gh)` がフレームごとに呼ばれます。`gw`・`gh` は GUI 倍率を適用した画面サイズです。座標はすべてこの単位です。

- `hud::text(x, y, argb, shadow, "文字列")` は描画したテキストの幅を返します。色は `0xAARRGGBB` です。
- `hud::text_width("文字列")` で幅だけを測ります。右寄せ・中央寄せに使います。
- `hud::rect(x0, y0, x1, y1, argb)` は塗りつぶし矩形です。引数は（x, y, 幅, 高さ）ではなく **2 つの角** です。
- バニラのアイテム画像は `hud::item(x, y, &item)`（abi 2）、PNG は `hud::image_load` で読み込んだ後 `hud::image`（abi 2）です。

テキスト 1 つの幅を測って中央揃えにする形は、サンプル `keystrokes` にあります。

<!-- src:mods-examples/keystrokes/src/lib.rs -->
```rust
fn cell(x: f32, y: f32, w: f32, h: f32, on: bool, label: &str, off: u32) {
    hud::rect(x, y, x + w, y + h, if on { ON } else { off });
    let tw = hud::text_width(label);
    hud::text(x + (w - tw) / 2.0, y + (h - 8.0) / 2.0, if on { TXT_ON } else { TXT_OFF }, false, label);
}
```

テキストの高さは 8 です。上のコードの `(h - 8.0) / 2.0` が垂直方向の中央揃えです。

## 角丸矩形・影・ぼかし：`ui2`

バニラの見た目に縛られずに描画するには `mc189_mod_sdk::ui2` を使います。角丸、枠線、円、グラデーション、影、背景のぼかしがあります。条件が 2 つあります。

- 版 4 以上（`veil_mod!` の既定）で、`groups` に `"ui"` がないとリンクされません。`groups` に `base` も一緒に書きます。
- HUD およびモッド画面を描画する関数の **中でのみ** 描画されます。外で呼ぶと何も描画せず 0 を返します。

<!-- snip:hud_ui2 -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::ui2::{self, Radii};

struct Card;

impl Mod for Card {
    fn init() -> Self {
        subscribe(sub::HUD);
        Card
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        // 角丸の半透明カード + テキスト
        ui2::rect(2.0, 2.0, 70.0, 14.0, Radii::all(4.0), 0x9010_1018);
        hud::text(6.0, 5.0, 0xFFFF_FFFF, true, &format!("FPS {}", client().fps));
    }
}

veil_mod! {
    id: "hud_card",
    name: "HUD カード",
    version: "1.0.0",
    description: "角の丸いカードに FPS",
    authors: ["me"],
    main: Card,
    groups: ["base", "ui"],
}
```

`ui2::rect(x, y, w, h, 角の丸み, argb)` はこちらでは（x, y, **幅, 高さ**）です。`hud::rect` と異なります。その他の図形（`stroke`・`circle`・`line`・`shadow`・`blur`・`nine`）や変換スタック（`save`・`translate`・`clip`）については、[reference.md](../reference.md) の `ui2` を参照してください。フォントファイルを読み込んで使う `ui2::Font` とアニメーション補助（`Anim`・`ease`）を使った大きな例は `mods-examples/ui_showcase` にあります。

テキストは `hud::text`（バニラフォント）が基本です。`ui2::Font` は TTF/OTF ファイルが必要で、GPOS の字間・シェーピングには対応していません。

## HUD パーツ：配置エディターで移動できるように

ゲームの HUD 配置エディターでは、ユーザーがウィジェットをドラッグして移動します。モッドが描画する塊を**パーツ**に分けておけば、パーツごとに個別に移動できます。

1. `veil_mod!` に `hud_parts: ["fps" = "FPS", "cps" = "CPS"]` 欄（旧方式は `mc189_hud_parts!("fps" = "FPS", "cps" = "CPS");`）で、パーツの id とエディターに表示する名前を書きます。書いた順番がパーツの番号です。id は `[a-z0-9_]{1,32}`。
2. 描画の前に `hud::part(0)`、次の塊の前に `hud::part(1)` のように番号を呼び出します。その呼び出しから次の呼び出しまでに描画したものがそのパーツになります。

<!-- src:mods-examples/fps_cps/src/lib.rs -->
```rust
        hud::part(0);
        if on("fps", true) {
            hud::text(2.0, 2.0, col, sh, &format!("FPS: {}", c.fps));
        }
        hud::part(1);
        if on("cps", true) {
            hud::text(2.0, 12.0, col, sh, &format!("CPS: {} | {}", c.cps_left, c.cps_right));
        }
// …
mc189_hud_parts!("fps" = "FPS", "cps" = "CPS");
```

パーツの目録は別セクション（`mc189-hud`）にあるため、これを知らない古いゲームでもモッドはそのまま動作します。

## 現在の状態の確認：`client()` と `flags`

`client()` は `ClientV1` を返します。`fps`・`cps_left`・`cps_right`・`ping_ms`・`gui_scale`・`server_addr_len` と状態ビット `flags` です。ビットは定数またはメソッドで確認します。

| ビット | 定数 | メソッド | 意味 |
|---|---|---|---|
| bit0（1） | `ClientV1::FLAG_IN_WORLD` | `in_world()` | ワールド内にいる |
| bit1（2） | `FLAG_GUI_OPEN` | `gui_open()` | GUI 画面が開いている |
| bit2（4） | `FLAG_MULTIPLAYER` | `multiplayer()` | マルチプレイ |
| bit3（8） | `FLAG_HUD_EDIT` | `hud_editing()` | HUD 配置エディターが開いている |
| bit4（16） | `FLAG_THIRD_PERSON` | `third_person()` | 三人称視点 |

普段は隠している HUD（例：ワールド外にいる、条件が合わないなど）も、`hud_editing()` のときは描画する必要があります。そうすることで配置エディターに要素として表示されます。`third_person()` は三人称視点かどうかを判定します。

## 自分の位置・向き・時計：`player()` と `now_ms()`

[reference.md](../reference.md) の 1 行説明は短く切られているので、よく聞かれる値の意味をここに書きます（ゲームで動かして確認したもの）。

| 値 | 意味 |
|---|---|
| `player().x / y / z` | 足の位置（ブロック単位、1 ティック遅れの値） |
| `player().yaw` | バニラの yaw そのまま（度）。**0 = 南（+Z）、90 = 西（−X）、180 = 北（−Z）、270 = 東（+X）**。F3 の `Facing` の括弧内の最初の数字と同じです。360 を超えたり負になったりするので、自分で 0..360 に巻き戻します |
| `player().pitch` | バニラの pitch（度）。バニラの規則では正 = 下、負 = 上（モッドで読んだ値では確認できていません。未確認） |
| `now_ms()` | **Unix エポックのミリ秒（UTC）**。タイムゾーンの情報はありません — 日本時間は自分で +9 時間します（下の例は設定で選べるようにしています） |
| ゲーム内の一日の時刻 | クライアント側の関数はありません。サーバーの欄で `srvdata::world_time()`（[server.md](server.md)） |

`no_std` なので `f32::rem_euclid` のようなメソッドがありません（[faq.md](../faq.md)）。角度は `%` で巻き戻します。

<!-- snip:hud_clock -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;

const TZ: Slider = Slider::new("tz", "タイムゾーン (UTC+)", -12.0, 14.0, 1.0, 9.0).tip("日本 = 9");
const SETTINGS: Table = Table::new(Category::Hud, Icon::Compass).items(&[TZ.item()]);

/// バニラの yaw → 8 方位 (0 = 南, 90 = 西, 180 = 北, 270 = 東)
fn dir8(yaw: f32) -> &'static str {
    const N: [&str; 8] = ["南", "南西", "西", "北西", "北", "北東", "東", "南東"];
    let y = yaw % 360.0;
    let y = if y < 0.0 { y + 360.0 } else { y };
    N[((y + 22.5) / 45.0) as usize % 8]
}

struct Clock {
    line: String,
}

impl Mod for Clock {
    fn init() -> Self {
        subscribe(sub::HUD | sub::TICK);
        Clock { line: String::new() }
    }

    // 文字列はティック(20Hz)で作っておき、hud では描くだけ
    fn tick(&mut self) {
        let secs = (now_ms() / 1000) as i64 + TZ.get_i32() as i64 * 3600; // now_ms = UTC エポック
        let day = secs.rem_euclid(86_400);
        self.line = format!("{:02}:{:02}  {}", day / 3600, day / 60 % 60, dir8(player().yaw));
    }

    // 右下: gw・gh を基準に (固定の数字で埋め込まない)
    fn hud(&mut self, _partial: f32, gw: u32, gh: u32) {
        let w = hud::text_width(&self.line);
        hud::text(gw as f32 - w - 4.0, gh as f32 - 12.0, 0xFFFF_FFFF, true, &self.line);
    }
}

veil_mod! {
    id: "hud_clock",
    name: "時刻・方角",
    version: "1.0.0",
    main: Clock,
    settings: SETTINGS,
}
```

## よくあるつまずき

- **`hud` が呼ばれない**：`init` で `subscribe(sub::HUD)` をしたか確認します。`tick`・`event` も同様に、購読したものだけが届きます。
- **`hud` は呼ばれている（ログで確認）のに画面に何もない**：F3 デバッグ画面が開いていませんか。HUD 配置の要素ごとに「F3 を開くと非表示」が**既定でオン**で、モッドの HUD も同じように隠れます（`hud_parts` を書いていないモッドも）。F3 を閉じるか、ハブのその要素の設定で「F3 を開くと非表示」をオフにします。「タブ一覧を開くと非表示」・「チャットを開くと非表示」は既定でオフです。
- **画面サイズがわからず位置がずれる**：右端・下端に合わせるには `hud` の `gw`・`gh` を使います。固定の数値で指定すると GUI スケールが変わったときにずれます。
- **バニラの HUD の隣に付けたいが、バージョンごとに位置が違う**：接続先のバージョンが 1.9 以上ならホットバーの横にオフハンドのスロットができる、といった具合です。`ExtendVERSION` モッドに位置を問い合わせるヘルパーが `mc189_mod_sdk::ev` にあります。`depends: ["extendversion@>=1.0"]` 欄が必要で、版 4 です。サンプル `ev_demo`。
- **フレームごとに `Vec`・`String` を新しく作っている**：`hud` はフレームごとに呼ばれます。時間制限（5〜6 ms）があり、超過するとそのモッドは無効化されます。値は `tick`（20Hz）で計算しておき、`hud` では描画のみを行います。
- **設定をユーザーが変更できるようにしたい**：[settings.md](settings.md) を参照してください。

参考になるサンプル：`fps_cps`, `keystrokes`, `armor_hud`, `potion_hud`, `minimap`, `ui_showcase`。
