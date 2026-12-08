# 最初のモッド 5 分

`mc189 mod` コマンドはモッドクレートを作成し、ビルド・検査・インストールを行い、保存するたびにそれを繰り返します。3 行です。

```
mc189 mod new my_hud
cd my_hud
mc189 mod dev
```

ゲームは起動したままにしておきます。`mc189` はゲーム実行ファイルであり、`mod` コマンドはウィンドウを開きません。

必要なもの：Rust(`rustup`) と wasm ターゲット、そしてこのリポジトリ（SDK ソース）一式。

```
rustup target add wasm32-unknown-unknown
```

## 1. 新しいモッドを作る

```
mc189 mod new my_hud                       # HUD 雛形 (デフォルト)
mc189 mod new my_block --template block    # ブロック
mc189 mod new my_item  --template item     # アイテム
mc189 mod new my_srv   --template server   # サーバーコマンド・イベント
```

名前がそのままクレート名およびモッド id になります（`[a-z0-9_]{1,32}`, 数字で始めない）。オプションは `--dir 親フォルダー`, `--sdk SDKフォルダー`, `--author 名前`。SDK は `--sdk` > 環境変数 `MC189_MOD_SDK` > 現在のフォルダーまたは実行ファイルのフォルダーから上方向に探した `mods-sdk/` の順で探します。見つからない場合は `mc189-mod-sdk = "0.5.0"` と記述して警告しますが、crates.io にはまだ公開されていないため、`--sdk` でリポジトリの `mods-sdk` を指してください。

| テンプレート | 生成されるもの | ABI |
|---|---|---|
| `hud` | キーで切り替える FPS カード、型付き設定テーブル、HUD 配置パーツ | 4 |
| `block` | 右クリックで音が鳴る光るブロック（仮の画像 `assets/glow.png`） | 5 |
| `item` | 護符アイテム + レシピ + 右クリックフック（画像は `assets/charm.png`） | 5 |
| `server` | `/hello` コマンド + 接続時の挨拶 | 5 |

`mc189 mod templates` で一覧が表示されます。生成されるファイルは以下の通りです。

- `Cargo.toml`（cdylib、release プロファイル、空の `[workspace]`）
- `.cargo/config.toml`（`build.target = wasm32-unknown-unknown` — 単に `cargo build` と打つだけで wasm になる）
- `.gitignore`, `src/lib.rs`、ブロック・アイテムの場合は `assets/*.png`（16×16 の仮画像、描き直します）

`Cargo.toml`:

```toml
[package]
name = "my_hud"
version = "0.1.0"
edition = "2021"
publish = false

# 単独で動くクレート (他のワークスペース内に作っても混ざらないように)
[workspace]

[lib]
crate-type = ["cdylib"]

[dependencies]
mc189-mod-sdk = { path = "<リポジトリ>/mods-sdk", features = ["panic-message"] }

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
# 関数名(name セクション)は残す — モッドが死んだときにゲームが「どの関数で」を表示する。さらにサイズを減らすなら "symbols"
strip = "debuginfo"
```

`.cargo/config.toml`:

```toml
# `cargo build` だけで wasm にビルドされます（`mc189 mod build` も同じものを呼び出します）
[build]
target = "wasm32-unknown-unknown"
```

`src/lib.rs`（hud テンプレート。`my_hud` という名前で作成した場合のそのままの内容です）：

<!-- snip:tpl_hud -->
```rust
//! my hud — HUD モッドの雛形 (`mc189 mod new --template hud`)。
//! 編集して `mc189 mod dev` を起動しておけば、保存のたびにビルド・インストールされ、ゲームが即座に再読み込みします。
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::settings::{Category, Check, Color, Icon, Slider, Table};
use mc189_mod_sdk::{client, hud, keys, mc189_hud_parts, mc189_mod, mc189_settings, sub, subscribe, ui2, Mod};

// ---- ハブ設定（コンパイル時に検証されるテーブル — キーを定数として読むためタイポがない）
const SHOW: Check = Check::new("show", "表示", true);
const COLOR: Color = Color::new("color", "文字色", 0xFFFFFF).tab(1);
const ALPHA: Slider = Slider::new("bg_alpha", "背景の濃さ", 0.0, 100.0, 5.0, 55.0).unit("%").tab(1);
const SETTINGS: Table = Table::new(Category::Hud, Icon::Gauge).tabs(&["一般", "外観"]).items(&[SHOW.item(), COLOR.item(), ALPHA.item()]);
mc189_settings!(SETTINGS);
// ---- HUD 配置エディターに表示されるパーツ
mc189_hud_parts!("main" = "my hud");

struct M {
    key: keys::KeyId,
    was: bool,
    on: bool,
}

impl Mod for M {
    fn init() -> Self {
        subscribe(sub::HUD | sub::TICK);
        M { key: keys::register("my hud オンオフ切り替え", 0), was: false, on: true }
    }

    fn tick(&mut self) {
        let d = keys::is_down(self.key);
        if d && !self.was {
            self.on = !self.on;
        }
        self.was = d;
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if !self.on || !SHOW.get() {
            return;
        }
        hud::part(0);
        let c = client();
        let a = (ALPHA.get() * 2.55) as u32;
        ui2::rect(2.0, 2.0, 74.0, 14.0, ui2::Radii::all(4.0), a << 24 | 0x10_1018);
        hud::text(6.0, 5.0, COLOR.argb(0xFF), true, &format!("FPS {}", c.fps));
    }
}

mc189_mod!(M, abi = 4, id = "my_hud", name = "my hud", version = "0.1.0", description = "my hud", authors = ["me"], groups = ["base", "ui"]);
```

- `#![no_std]` + `extern crate alloc;`：モッドは標準ライブラリなしで動作します。`format!` などは `use alloc::format;` で取り込みます（[faq.md](faq.md)）。
- `mc189_settings!(SETTINGS)` はハブ設定画面のテーブルです。コンパイル時に検証され、同じ定数で値を読み取ります（[guides/settings.md](guides/settings.md)）。
- `mc189_hud_parts!` は HUD 配置エディターで移動できるパーツです（[guides/hud.md](guides/hud.md)）。
- モッド情報の文字列には `"` や `\` を入れないでください。JSON にそのまま挿入されます。

## 2. 開発ループ：`mc189 mod dev`

```
cd my_hud
mc189 mod dev
```

保存するたびにビルドし（`cargo build --target wasm32-unknown-unknown --release`）、検査し、モッドフォルダーに `<id>.wasm` としてインストールします。そしてゲームの **ホットリロード** をオンにします。ゲームは 1 秒以内に変更されたモッドを再読み込みします（[tools.md](tools.md)）。Ctrl+C で終了します。モッドフォルダーを変更するには `--to フォルダー` を使います。

一度だけ行う場合：

```
mc189 mod build              # ビルド + 検査
mc189 mod install            # ビルド + 検査 + モッドフォルダーへのインストール
```

モッドフォルダーは、次のうち最初に当てはまる場所です。

1. 環境変数 `MC189RS_MODS_DIR`
2. `MC189RS_OPTIONS` が指す `options.txt` の隣の `mods/`
3. デフォルト：Linux `~/.config/mc189rs/mods/`、Windows `%APPDATA%\mc189rs\mods\`

## 3. ゲーム内で確認

1. タイトル画面またはポーズメニューの「モッド」を開きます。
2. リストでモッドが有効になっているか確認します。読み込みに失敗した場合は赤い文字で理由が表示されます。
3. ホットリロードがオフの場合は「再読み込み」を押します（フォルダーの変化は 1 秒ごとに検出され、黄色い「変更されたモッドあり」が表示されます）。再読み込みするとすべてのモッドが `shutdown` の後 `init` からやり直します。
4. 操作設定の「モッド」カテゴリーでモッドが登録したキーを変更できます。

ログは `log("…")` で出力でき、ターミナルからゲームを起動した場合は `[mod:my_hud]` 接頭辞付きで stderr に出ます。モッドがクラッシュした場合は原因が通知に表示されます（[faq.md](faq.md) の「パニック通知の読み方」）。

## コマンドを使わず手作業で行う

`mc189 mod` が行うことは普通の cargo ビルドです。クレートを自分で作った場合：

```
cargo build --target wasm32-unknown-unknown --release
bash <リポジトリ>/tools/mods-check.sh target/wasm32-unknown-unknown/release/my_hud.wasm
bash <リポジトリ>/tools/mkmod.sh ~/my_hud      # ビルド + 検査 + モッドフォルダーへコピー
```

`tools/mods-check.sh`·`tools/mkmod.sh` は以前と同じ場所に残っています。サンプルの名前でも呼び出せます（`bash tools/mkmod.sh fps_cps`）。

## 次のステップ

- やりたいことが決まったら、[guides/](guides/) でその作業を探します。
- コマンド全体とホットリロード：[tools.md](tools.md)。
- 使える関数の一覧は [reference.md](reference.md)。詰まったら [faq.md](faq.md)。
