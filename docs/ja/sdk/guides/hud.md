# HUD の文字とパーツ

画面上にテキスト・矩形・画像を描画する仕組みです。クライアントモッド（`mc189_mod!`）の `hud` で行います。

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

- `abi = 4` であり、`groups` に `"ui"` がある場合にリンクされます。`groups` には `base` も一緒に記述します。
- HUD およびモッド画面を描画する関数の **中でのみ** 描画されます。外で呼ぶと何も描画せず 0 を返します。

<!-- snip:hud_ui2 -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::ui2::{self, Radii};
use mc189_mod_sdk::{client, hud, mc189_mod, sub, subscribe, Mod};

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

mc189_mod!(Card, abi = 4, id = "hud_card", name = "HUD card", version = "1.0.0",
           description = "角丸カードに FPS", authors = ["me"], groups = ["base", "ui"]);
```

`ui2::rect(x, y, w, h, 角の丸み, argb)` はこちらでは（x, y, **幅, 高さ**）です。`hud::rect` と異なります。その他の図形（`stroke`・`circle`・`line`・`shadow`・`blur`・`nine`）や変換スタック（`save`・`translate`・`clip`）については、[reference.md](../reference.md) の `ui2` を参照してください。フォントファイルを読み込んで使う `ui2::Font` とアニメーション補助（`Anim`・`ease`）を使った大きな例は `mods-examples/ui_showcase` にあります。

テキストは `hud::text`（バニラフォント）が基本です。`ui2::Font` は TTF/OTF ファイルが必要で、GPOS の字間・シェーピングには対応していません。

## HUD パーツ：配置エディターで移動できるように

ゲームの HUD 配置エディターでは、ユーザーがウィジェットをドラッグして移動します。モッドが描画する塊を**パーツ**に分けておけば、パーツごとに個別に移動できます。

1. `mc189_hud_parts!("fps" = "FPS", "cps" = "CPS");` でパーツ id とエディターに表示する名前を記述します。記述した順序がパーツ番号になります。id は `[a-z0-9_]{1,32}` です。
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

## よくあるつまずき

- **`hud` が呼ばれない**：`init` で `subscribe(sub::HUD)` をしたか確認します。`tick`・`event` も同様に、購読したものだけが届きます。
- **画面サイズがわからず位置がずれる**：右端・下端に合わせるには `hud` の `gw`・`gh` を使います。固定の数値で指定すると GUI スケールが変わったときにずれます。
- **バニラ HUD の隣に配置したいのにバージョンごとに位置が違う**：接続バージョンが 1.9 以上だとホットバーの隣にオフハンド欄が現れる、といった違いがあります。`ExtendVERSION` モッドに位置を問い合わせるヘルパーが `mc189_mod_sdk::ev` にあります。`depends = ["extendversion@>=1.0"]` が必要で、abi 4 です。例：`ev_demo`。
- **フレームごとに `Vec`・`String` を新しく作っている**：`hud` はフレームごとに呼ばれます。時間制限（5〜6 ms）があり、超過するとそのモッドは無効化されます。値は `tick`（20Hz）で計算しておき、`hud` では描画のみを行います。
- **設定をユーザーが変更できるようにしたい**：[settings.md](settings.md) を参照してください。

参考になるサンプル：`fps_cps`, `keystrokes`, `armor_hud`, `potion_hud`, `minimap`, `ui_showcase`。
