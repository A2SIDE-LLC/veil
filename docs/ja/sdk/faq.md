# よくあるつまずき

## ビルド

**`std` がないと言われる / `format!`・`String`・`Vec` がない**
モッドは `#![no_std]` です。先頭の 2 行で足ります。

```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
```

`prelude` が `format!`・`vec!`・`String`・`Vec`・`Box`・`ToString`・`ToOwned` を提供します。`extern crate alloc;` は書かなくて構いません（古いサンプルのように書いても構いません — 一緒に使っても重複しません）。`prelude` にないもの（`BTreeMap` など）は `extern crate alloc;` を書いて `use alloc::collections::BTreeMap;`。

**`f32::sin`・`cos`・`sqrt`・`powf`・`floor`・`round` がない**
`no_std` にはこれらの浮動小数点メソッドがありません（`abs`・`min`・`max`・`clamp` は使えます）。代わりに：`pose::sin`・`cos`・`sqrt`（f32）、`ui2::ease::*`、手書きの近似（サンプル `fx_spell` の 7 次のテイラー展開）。`{:.1}` のようなフォーマットは使えます。

**`can't find crate for std` / ターゲットエラー**
`rustup target add wasm32-unknown-unknown`。ビルドは `cargo build --target wasm32-unknown-unknown --release` です。

**cargo が上位ワークスペースに束ねようとする**
`Cargo.toml` に空の `[workspace]` 行が必要です。サンプルはすべてそうなっています。

**`veil_mod!: 칸 \`…\` 를 못 읽었다` エラー**（欄 `…` を読めなかった）
欄の名前が間違っているか、同じ欄を二度書いたか、値の形が違います。文字列は `"…"`、リストは `["…", …]`、関数・型・定数は名前だけを書きます（`main: M,`、`block_hook: on_block,`）。使える欄は [abi.md](abi.md)「`veil_mod!` の欄」。

**`veil_mod!: … abi 5 나 7 이다` / `할 일이 없다` エラー**（… は abi 5 か 7 / することがない）
ブロック・アイテム・サーバーの欄を使いながら `abi: 1..4` を書いたか、`main` もサーバーの欄もありません。`abi:` 欄を消せば、マクロが合う版を選びます。

**`mc189_mod!`・`mc189_mod_v5!` の引数が合わないというエラー（旧方式）**
旧マクロは引数の順序が決まっています（`mc189_mod_v5!` は `id, name, version, description, authors, groups, side, common, client, server_tick, block_hook, client_te, item_hook, ent_hook, server_init, event, net_recv, container_hook, container_draw`）。`mc189_mod!` は `abi = 4` で `caps`、`groups`、`depends` の順序も決まっています（`groups` は `authors` の次、`depends` は最後）。順序が面倒なら `veil_mod!` に移しましょう — 欄の名前は同じ（`=` の代わりに `:`）で、順序は自由です。マクロ内の文字列には `"` と `\` を入れません。

**`static mut` を使いたい**
使いません。クライアントの状態は `main:` の型（モッド構造体）のフィールドに置きます。サーバーの欄の関数（`server_tick`・`event`・フック）には構造体がないので、`core::sync::atomic` か `store` を使います。

**`Event` の `match` がコンパイルは通るのに後で壊れる**
`Event` のバリアントは増え続けるので、必ず `_ => {}` を置きます。

## ロードと実行

**モッドが一覧に出ない / 赤い「読み込み失敗」**
1. まず `bash tools/mods-check.sh <ファイル>.wasm`。モッド情報・エクスポート・版・import を確認します。
2. `disabled.json` にその id があるか、`state.json` が `{"enabled": false}` か（「モッド」画面で有効化します）。
3. 版が合っているか（[abi.md](abi.md)）。`groups` に、使うグループがすべて書いてあるか。

**直したのに昔の動作をする**
`mc189 mod dev` を有効にしておけば保存するたびに自動で切り替わります（[tools.md](tools.md)）。そうでなければ「モッド」画面で「再読み込み」。それでも同じならコンパイルキャッシュを消します（`rm -rf ~/.cache/mc189rs/mods/`）。

**モッドが勝手に無効になった**
通知に表示された理由から読みます。パニックなら `패닉(ファイル:行:桁: メッセージ)으로 — 関数 (export 안)` の形です（[tools.md](tools.md) の「パニック通知の読み方」）。関数名が出ない場合は `strip = "debuginfo"`、メッセージが固定の文字列の場合は機能 `panic-message` を確認します。その他の理由：時間制限（通常の呼び出しは 5〜6 ms、`init` は 100 ms）やメモリ（64 MiB）を超えたか、トラップが発生したかです。チャットと `[mod:<id>]` のログに理由が出ます。毎フレーム呼ばれる `hud`・`world`・`ScreenDraw` で `Vec`・`String` を新しく作らないでください。読み取り API（`ents::entities`・`world::blocks`）はティックで一度読んでおきます。

**`keys::register` が `init` 外で呼ばれて無効になった**
`init` の中でのみ有効です。

**`ctl::action` が false**
実際のキー押下イベントを処理中でないか、その押下で既に一度使いました。

**`world::blocks` が -1/None**
領域が一辺 64、高さ 256 を超えました。1 呼び出し約 3.4 ms なので最大領域を毎フレーム読まないこと。

## サーバー・コンテンツ

**接続すると「モッド版がサーバーと異なります」**
クライアントとサーバーの wasm（sha256）が違うか、`common` での登録が両側で違います。`common` の中で条件分岐をしないでください。

**サーバー関数が何もしない / -1**
フック・`server_tick`・`event` の外で呼び出しています。`server_init` で使えるのは登録系だけです。

**一般サーバー（Paper 等）でブロック・アイテムが見えない**
正常です。Veil v5 のコンテンツは Umbra 専用です。Veil v1〜v4 の、見た目だけを変えるモッドはどこでも動きます。

## 許可と禁止

原則は**プレイ上の有利になる機能は作らない**ことです。禁止されたものは「使ってはいけない関数」ではなく、**そもそも存在しない関数**です。基準ドキュメントは [rules.md](rules.md) です。要約：

1. **任意のパケットを直接送ること** — ありません。あるもの：人が打ったのと同じ `chat::send`（1 秒に 1 回）、`ctl::action`（キー 1 回 = 行動 1 回）、サーバーが開いたチャンネルに限った `channel_send`。受信は読み取り専用です。
2. **実際のキー入力なしに、自動でクリック・エイム・移動すること** — ありません。`set_hold`（トグルでのダッシュ・スニーク）と `freelook`（画面のカメラだけ）はあります。
3. **ブロックを透かして描画すること** — ありません。`world::line`・`bbox`・`text` は常に深度テストを行います。

そのほか、リーチ・ヒットボックス・速度など判定の値の変更、FOV を広げること（ズームのみ）、描画範囲の外のエンティティの読み取りもありません。読み取り API は壁の向こうのブロック・エンティティも読むので、読んだ値を HUD に出して鉱石探し・レーダーになるようなモッドは作らないでください。モデル・リソースは自作します（著作権、[rules.md](rules.md) 7）。

## 公開サーバーで使うには（審査）

- 自動承認：`base`・`fx`・`render`・`ui`・`store` グループだけを使い、`chat::send`・`ctl::channel_send`・`ctl::freelook` を使わないモッド。
- 人による承認の審査が必要：`content`・`server`（サーバーの関数 `srvdata`・`srvevent`・モッドパケット `net` を含む — コマンド実行・op・爆発のような関数はここにある）・`container` グループ、入力・送信の関数（`set_hold`・`action`・`freelook`・`chat::send`・`channel_send`）、`caps`、`gameplay`。
- 自作のモッドは、シングルプレイと許可したサーバーではそのまま動きます。

## さらに詳しく見るには

- 設計の背景と表：`docs/ja/spec/mods-v5.md`（ブロック・アイテム・モブ JSON）、`mods-v6-container.md`、`mods-v6-server.md`、`mods-v6-ui.md`、`mods-v7.md`。
- サンプル：`mods-examples/`。作ったものの検査：`tools/mods-check.sh`、インストール：`tools/mkmod.sh`。
