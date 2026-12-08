# モッド SDK ドキュメント

月蝕（mc189rs）のモッドは **wasm ファイルひとつ** です。Rust で `wasm32-unknown-unknown` にビルドしてモッドフォルダーに入れれば、ゲームがサンドボックスの中で実行します。このドキュメントは **やりたいこと** を基準に探せるよう構成されています。

初めてなら [quickstart.md](quickstart.md) から。`mc189 mod new` → `cd` → `mc189 mod dev` の 3 行で最初のモッドが画面に表示されます。

## やりたいことから探す

| やりたいこと | ドキュメント | マクロ・版 |
|---|---|---|
| 画面に文字・ボックス・カードを表示したい | [guides/hud.md](guides/hud.md) | `mc189_mod!` |
| キーを登録してキーイベントを受け取りたい | [guides/keys.md](guides/keys.md) | `mc189_mod!` |
| ユーザーに設定を変更させたい（`settings::Table`） | [guides/settings.md](guides/settings.md) | `mc189_mod!` |
| 新しいブロックを作りたい | [guides/blocks.md](guides/blocks.md) | `mc189_mod_v5!` |
| 新しいアイテム・ツール・食料・レシピ | [guides/items.md](guides/items.md) | `mc189_mod_v5!` |
| 新しいモブを作りたい | [guides/mobs.md](guides/mobs.md) | `mc189_mod_v5!` |
| ウィンドウを表示したい（画面・機械の GUI） | [guides/gui.md](guides/gui.md) | 両方 |
| パーティクル・音・画面エフェクト・ポストプロセス | [guides/effects.md](guides/effects.md) | `abi = 4` |
| 帽子・羽・姿勢・スキン・マント・アニメーション | [guides/models.md](guides/models.md) | `abi = 3` |
| カメラを上げたりズームを使いたい | [guides/camera.md](guides/camera.md) | `abi = 2~3` |
| サーバーでコマンド・イベント・ワールド状態を扱いたい | [guides/server.md](guides/server.md) | `mc189_mod_v5!` |
| クライアントとサーバー間でデータをやり取りさせたい | [guides/network.md](guides/network.md) | 両方 |
| 値を保存したい | [guides/storage.md](guides/storage.md) | 両方 |
| 他のモッドの関数を呼び出したい | [guides/modapi.md](guides/modapi.md) | `abi = 3` |

## リファレンス

- [tools.md](tools.md): `mc189 mod` コマンド一覧、テンプレート、ホットリロード、パニック通知の読み方。
- [reference.md](reference.md): モジュール別の関数一覧。`mods-sdk/sdkdoc.rs` がソースから抽出する内容と同じです。
- [abi.md](abi.md): 版（v1~v7）ごとの違い、今使うべき版の選び方、SDK バージョン表と約束。
- [faq.md](faq.md): よく詰まる点、`no_std`、作成できること・できないこと（許可と禁止）。
- 以前の統合ドキュメント `docs/mods.md` は版の歴史順に書かれています。許可と禁止（第 7 章）の基準ドキュメントとして残されています。

## コード断片について

- このドキュメントのコードは次のいずれかです。**(1)** 実際のサンプル `mods-examples/<名前>/src/lib.rs` から抽出した抜粋（行がソースと一致することを確認済みで、そのサンプルはビルドされます）。**(2)** このドキュメント用に書いた完成モッド（ビルドサーバーで `wasm32-unknown-unknown` として実際にビルドし、`tools/mods-check.sh` を通過させています）。
- 確認できていない部分は本文中に「未確認」と記載しています。
- ソースとこのドキュメントが異なる場合はソースが正です。SDK が変わったら `reference.md` を再抽出してください。
