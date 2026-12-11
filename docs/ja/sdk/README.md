# Veil モッド SDK ドキュメント

月蝕（mc189rs）のモッドは **wasm ファイルひとつ** です。Rust で `wasm32-unknown-unknown` にビルドしてモッドフォルダーに入れれば、ゲームがサンドボックスの中で実行します。このドキュメントは **やりたいこと** を基準に探せるよう構成されています。

> **Java Edition のモッドではありません。** Forge・Fabric・Quilt・Bukkit・Spigot・Paper のプラグイン、Java（`.java`）・Gradle は使わず、月蝕では動きもしません。言語は Rust（`#![no_std]`、`mc189_mod_sdk`）だけです。AI にモッドを頼むときもこの一文を添えると、見当違いの Java コードが減ります。

初めてなら [quickstart.md](quickstart.md) から。`mc189 mod new` → `cd` → `mc189 mod dev` の 3 行で最初のモッドが画面に表示されます。English: [../../en/sdk/README.md](../../en/sdk/README.md) · 한국어（原文）: [../../ko/sdk/README.md](../../ko/sdk/README.md)。

自分のモッドを一般のサーバーで試すには [devkey.md](devkey.md)（開発者キー）を見てください。

## 名前の一覧

| 名前 | 意味 |
|---|---|
| **月蝕**（げっしょく、英語 **Eklise**） | このゲーム（クライアント）・サーバー・ランチャーをまとめた名前。ウィンドウのタイトル・ランチャー・宣伝で使う名前です |
| **mc189** / **mc189rs** | 同じもののリポジトリ名・実行ファイル名。Minecraft 1.8.9 クライアントを Rust に 1:1 で移したものなのでこう呼びます。コマンドは `mc189 …` |
| **Veil** | モッドがゲーム・サーバーとつながる規格（ABI）。版番号 `mc_abi` 1・2・3・4・5・7 があります（[abi.md](abi.md)） |
| **Umbra** | 月蝕のサーバー。リポジトリ内の名前は **isrv**（`server/isrv`）。シングルプレイも内部で Umbra を動かします。ブロック・アイテム・モブ・サーバーコードはここで動きます |
| `mc189-mod-sdk` | この SDK クレート。コードでは `mc189_mod_sdk` |
| `veil_mod!` | モッドを宣言するマクロ（新しい方法、これひとつで全部できる） |
| `mc189_mod!`・`mc189_mod_v5!` | 旧マクロの 2 系統。そのまま動きます（[abi.md](abi.md)「旧方式」） |
| **gesshoku** | 月蝕のローマ字。プラグインチャンネル名（`gesshoku:content` など）に残っています |

## やりたいことから探す

どの作業も同じマクロ `veil_mod!` ひとつでできます。右の列は `veil_mod!` に書く欄と、マクロが選ぶ版です。

| やりたいこと | ドキュメント | 欄・版 |
|---|---|---|
| 画面に文字・ボックス・カードを表示したい | [guides/hud.md](guides/hud.md) | `main`・4 |
| キーを登録してキーイベントを受け取りたい | [guides/keys.md](guides/keys.md) | `main`・4 |
| ユーザーに設定を変更させたい（`settings::Table`） | [guides/settings.md](guides/settings.md) | `settings`・4 |
| 新しいブロックを作りたい | [guides/blocks.md](guides/blocks.md) | `content`・`block_hook`・5 |
| 新しいアイテム・ツール・食料・レシピ | [guides/items.md](guides/items.md) | `content`・`item_hook`・5 |
| 新しいモブを作りたい | [guides/mobs.md](guides/mobs.md) | `content`・`ent_hook`・5 |
| ウィンドウを表示したい（画面・機械の GUI） | [guides/gui.md](guides/gui.md) | `main` または `container_*` |
| パーティクル・音・画面エフェクト・ポストプロセス | [guides/effects.md](guides/effects.md) | `main`・4 |
| 帽子・羽・姿勢・スキン・マント・アニメーション | [guides/models.md](guides/models.md) | `main`・4（3 で足りる） |
| カメラを上げたりズームを使いたい | [guides/camera.md](guides/camera.md) | `main`・4 |
| サーバーでコマンド・イベント・ワールド状態を扱いたい | [guides/server.md](guides/server.md) | `server_init`・`event`・5 |
| クライアントとサーバー間でデータをやり取りさせたい | [guides/network.md](guides/network.md) | `net_recv` ＋サーバーの欄・5 |
| 値を保存したい | [guides/storage.md](guides/storage.md) | 両方 |
| 他のモッドの関数を呼び出したい | [guides/modapi.md](guides/modapi.md) | `main`・4 |
| HUD とブロック（またはサーバーコマンド）をひとつのモッドに | [abi.md](abi.md) | `main` ＋ `content`（サーバーの欄）・5 |

サンプルは `mods-examples/` にあります（このリポジトリには 9 個、一覧はリポジトリ README の「構成」の表）。新しい方法（`veil_mod!`）で書いたサンプル `easy_hud`・`easy_block`・`easy_server` は、このリポジトリにはまだありません。

## リファレンス

- [tools.md](tools.md): `mc189 mod` コマンド一覧、テンプレート、ホットリロード、パニック通知の読み方。
- [reference.md](reference.md): モジュール別の関数一覧。`mods-sdk/sdkdoc.rs` がソースから抽出する内容と同じです。
- [abi.md](abi.md): 版（v1~v7）とマクロが版を選ぶ規則、旧マクロ、SDK バージョン表と約束。
- [rules.md](rules.md): **許可と禁止、そしてその理由**（基準ドキュメント）。
- [faq.md](faq.md): よく詰まる点、`no_std`、エラーメッセージの読み方。
- 以前の統合ドキュメント `docs/ja/spec/mods-overview.md` は、版の歴史順に書かれた低レベルの記録（import 名・構造体のオフセット）です。新しく作るときに読む必要はありません。

## AI でモッドを作る MCP ツール（`eklise-mods`）

ランチャーのローカル MCP サーバー（`gesshoku mcp`）は、AI ツールがプロジェクトの中だけでモッドを作って試せるよう、次のツールを提供します（判定・入力を変えるモッドは作りません）。

| ツール | すること |
|---|---|
| `read_guide` | モッド作りの案内・ドキュメント目次・`topic="sdk"` で全体の要約表 |
| `list_sdk_files`・`read_sdk_file` | ランチャーに同梱された SDK ソースの参照 |
| `list_examples`・`read_example` | サンプルモッドの一覧・ソースの参照 |
| `list_projects`・`create_project` | モッドプロジェクトの一覧・新規作成 |
| `list_files`・`read_file`・`write_file`・`delete_file` | プロジェクト内のファイル（`src/**.rs`、`assets/**`、`README.md`）の読み書き・削除 |
| `build`・`build_errors`・`permissions` | オフラインの `wasm32` ビルド・エラー確認・権限グループの要約 |
| `preview` | ランチャーの「ゲームで確認」の案内 |
| `install` | ビルドしたモッドを「マイモッド」フォルダーにインストール（未承認） |
| `run_test` | モッドをビルド・インストールし、ゲームを**ヘッドレス**でシングルのワールドとして起動して、読み込めたか・モッドのログ/エラー・スクリーンショット（パス・MCP 画像）を返す（`id`、`world?`、`secs?` 既定 20 最大 120、`shots?`） |
| `toolchain` | `cargo`・`wasm32-unknown-unknown` のインストール状態を確認 |

## コード断片について

- このドキュメントのコードは次のいずれかです。**(1)** 実際のサンプル `mods-examples/<名前>/src/lib.rs` からの抜粋（`<!-- src:… -->` の印。そのサンプルは元のリポジトリの `tools/sdk-check.sh` がビルドします — このツールはこのリポジトリにはありません）。**(2)** このドキュメント用に書いた完成モッド（`<!-- snip:… -->` の印。元のリポジトリの `tools/sdk-snips.py`（このリポジトリにはない）がすべて `wasm32-unknown-unknown` でビルドし、`tools/mods-check.sh` を通します）。
- 確認できていない部分は本文中に「未確認」と記載しています。
- ソースとこのドキュメントが異なる場合はソースが正です。SDK が変わったら `reference.md` を再抽出してください。
