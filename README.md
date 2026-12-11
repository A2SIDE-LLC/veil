<p align="center"><img src="assets/logo.png" alt="Veil" width="256"></p>

**日本語** | [English](README.en.md) | [한국어](README.ko.md)

# Veil

**Veil は Eklise クライアントのためのモッド ABI と SDK です。モッドは 1 つの wasm ファイル（`wasm32-unknown-unknown`）で、クライアントとサーバーの両方でサンドボックスの中で動きます。このリポジトリには Rust の SDK、ドキュメント、サンプルモッドが入っています。**

月蝕 Eklise は Minecraft 1.8.9 の Rust 製クライアントで、[Umbra](https://github.com/A2SIDE-LLC/umbra) サーバーも同じ規格を使います。サンドボックスは wasmtime、SDK は Rust クレート `mc189-mod-sdk` です。**クライアントは別で非公開**で、Umbra サーバー側の実行部は Umbra のリポジトリにあります。

> ライセンス：MIT または Apache-2.0。[ライセンス](#ライセンス)を参照。

## 構成

| パス | 内容 |
|---|---|
| `mods-sdk/` | SDK クレート、テンプレート（`templates/`）、ドキュメント生成器 `sdkdoc.rs`、AI 向け案内 `aiguide.md` |
| `mods-sdk/hosttest/` | テスト用ホスト（wasmtime）— SDK を実際のホスト側で動かして確かめるツール |
| `docs/ja/sdk/` | やりたいことから引くドキュメント（quickstart・guides・reference・abi・tools・faq）、許可と禁止 `rules.md`、開発者キー `devkey.md` |
| `docs/ja/spec/` | ABI の設計・確定した表（v2・v3・v4・v5・v6 の一部）、全体の案内 `mods-overview.md` |
| `docs/en/`, `docs/ko/` | 同じ文書の英語版と韓国語の原文（一覧は `docs/README.md`） |
| `mods-examples/` | サンプルモッド 10 個（すべて旧マクロ `mc189_mod!`・`mc189_mod_v5!` で書かれている）：`sdkdx_demo`, `settings_demo`, `keystrokes`, `top_hat`, `mod_api_demo/{provider,consumer}`, `zoom_sprint`, `blocks_basic`, `items_basic`, `item_variants` |
| `tools/` | `mkmod.sh`（ビルド・検査・インストール）、`mods-check.sh`（wasm の検査） |

## ビルド

```sh
rustup target add wasm32-unknown-unknown
cd mods-examples/keystrokes
cargo build --release --target wasm32-unknown-unknown
bash ../../tools/mods-check.sh target/wasm32-unknown-unknown/release/keystrokes.wasm
```

各サンプルは独立したクレートで、SDK を `../../mods-sdk` のパスで使います。ゲームに入れるには、モッドフォルダー（`~/.config/mc189rs/mods/`）に `.wasm` をコピーします。初めての方は `docs/ja/sdk/quickstart.md` から読んでください。

`mc189 mod new/dev/build/install/check/hot/abi` コマンドは**非公開のクライアントのバイナリに入っています。**このリポジトリだけで作業するときは、上のように `cargo` と `tools/*.sh` を使います。

## 実装状況

表の値：**済** · **一部** · **未実装** · **未確認**（コード・ドキュメントはあるが、実際のゲーム画面では確認していない）。状態は元のリポジトリの `merge1112`（198ba35d、2026-12-11）時点です。「根拠」は元のリポジトリのドキュメントのパスで、`docs/ja/spec/`・`docs/ja/sdk/` にコピーがあるものもあります。`docs/state/mods-abi.md` は 2026-10-26 時点の文書なので、それ以降の変化は入っていません（その文書を根拠にした行は未確認と考えてください）。

| 領域 | 状態 | 内容 | 根拠 |
|---|---|---|---|
| ABI のバージョン | 済 | ゲームが受け付ける版は 1・2・3・4・5・7（6 は版の番号ではなく、v6 の機能は 4・5 に `groups` として付く）。同じ版の中では追加だけを行い、版を消さないという約束。SDK 0.5.2 | docs/ja/sdk/abi.md |
| モッド宣言マクロ | 済 | 新しいマクロ `veil_mod!` 1 つで HUD・ブロック・サーバーのコードを宣言し、書いた欄から版（4 または 5）を選ぶ。`use mc189_mod_sdk::prelude::*;` の 1 行で始まる。作られる wasm は旧マクロと同じ形で、旧 `mc189_mod!`・`mc189_mod_v5!` もそのまま動く。このリポジトリのサンプル 10 個はまだ旧マクロで書かれている | docs/ja/sdk/abi.md, quickstart.md |
| 読み取り・HUD・キー・チャット・設定（v1・2） | 済 | HUD の文字・箱・アイテム・画像、キーの登録、チャット、インベントリ・エンティティ・ブロックの読み取り、スコアボード、モッドの画面・バニラのボタン、型付きの設定表 | docs/ja/sdk/guides/hud·keys·settings.md, spec/mods-v2-abi.md |
| 描画・モデル・エフェクト（v3・4） | 一部 | ボーンのポーズ・エモート・装飾モデル・スキン・カメラ・リソースパック・ポストエフェクト・パーティクル・サウンド・アニメーション（`animlib` を含む）・3D メッシュ（`draw3`、版 4）・自由な UI（`ui2`）。画面・音の大半は実機での確認待ち（未確認）、マントの物理・カメラの揺れ（shake）など一部は未実装（2026-10-26 時点の文書、それ以降は未確認） | docs/state/mods-abi.md, spec/mods-v3-abi.md, mods-v4*.md |
| エンティティ・ブロック・アイテム（v5） | 済 | ブロック・アイテム・モブ・レシピを JSON の定義で登録し、同じ wasm がクライアントとサーバーの両方で動く（登録ハッシュが一致しないと接続できない。同じ id で中身だけ違う自分のモッドは、その接続の間だけサーバー版に差し替える）。サーバーのコマンド・イベント・モッドパケット・ワールドの状態 | docs/ja/sdk/guides/blocks·items·mobs·server.md, spec/mods-v5.md |
| GUI・ストレージ（v6） | 済 | スロットのあるブロックの画面（`container`）、キー・バリューのストレージ（`store`）、自由な描画。実機での画面確認は待ち | docs/ja/sdk/guides/gui·storage.md, spec/mods-v6-*.md |
| ネットワーク | 済 | クライアント↔サーバーのモッドパケット（サーバー→クライアントは 1 ティックあたり 16 通・256KiB、クライアント→サーバーは 8 通・64KiB）、モッド同士の API 呼び出し（`modapi`、権限外なら `E_PERM`（8）で拒否、公開関数は `mc189_public!`） | docs/ja/sdk/guides/network·modapi.md |
| サーバーのボディ・サウンド（v7） | 一部 | サーバーでのエンティティの配置・搭乗・衝突・予算の分割、モッドのサウンド（.ogg）、サーバーパックの読み取り。鉄道モッドの移植に合わせて作った機能なので、汎用性の検証は不十分 | docs/ja/sdk/abi.md（元は docs/lanes/mods-v7.md） |
| 権限・承認 | 一部 | 使う機能を `groups` で宣言し、書いていないグループの import はリンクを拒否。ゲーム側には署名・承認（ハッシュ単位）・サーバーのポリシー・モッドごとのティック予算があり、ゲームプレイに影響するグループ（`gameplay`・`caps`）と `server` は人による審査の対象。一般のサーバーで作成中のモッドを試す開発者キーがある（発行は運営側）。**承認キー・承認リスト・ポリシーサーバー・開発者キーの発行はこのリポジトリにはない**（運営側）。許可と禁止の基準は `rules.md` | docs/ja/sdk/abi.md·rules.md·devkey.md, spec/mods-v4.md（元は mods-v6.md・modapprove.md） |
| SDK のツール | 一部 | `mc189 mod new/build/install/dev/check/hot/abi` とホットリロード（接続中はコンテンツモッドを入れ替えない）。コマンドは非公開のクライアントに入っている。ゲーム画面への通知表示・Windows でのビルドは未確認 | docs/ja/sdk/tools.md |
| 安定性 | 一部 | SDK 0.x：minor が上がると、新しい ABI の版が出たり Rust の API が壊れたりすることがある。版 6・7 まわりの機能・`groups` の `net`（予約）は変わることがある。`srvdata`・`srvevent`・`net`（モッドパケット）は `server` グループ（人による審査）に決まった。`mc_input`・`mc_p4`・`mc_srv_anim`・`mc_plugin`（サーバープラグイン）の版・動く場所はドキュメントでも未確認 | docs/ja/sdk/abi.md |
| 既知の未実装 | — | マントのテクスチャ読み込みの一部・カメラの揺れ・モッドによる視線の操作、クロスモッドの一部の取り決め（`p4`）の画面確認、ゲームプレイ系の入力は承認なしでは使えない（2026-10-26 時点の文書、それ以降は未確認） | docs/state/mods-abi.md |

## 知っておくこと

- `docs/ja/spec/` は開発記録から持ってきた設計資料（元は `docs/lanes/`）なので、「レーン」「integ」のような内部の作業用語や、このリポジトリにないドキュメントへの参照が残っています。基準になるのは `docs/ja/sdk/` とソースコードです。
- `mods-sdk/hosttest`：このリポジトリにあるサンプルを使うテスト 6 個は通ります（先にサンプルを wasm にビルドしておく必要があります）。このリポジトリにないサンプルモッドが必要な 33 個は `#[ignore]` にしてあります。

## ライセンス

[MIT](LICENSE-MIT) または [Apache-2.0](LICENSE-APACHE) のどちらかを選べます。

- この SDK で作ったモッドのライセンスは作者が自由に決められます（非公開でも構いません）。
- 「Veil」「Eklise」の名前とロゴ（`assets/`）はすべての権利を A2SIDE LLC が保有しています。
- 詳しくは [NOTICE.md](NOTICE.md) を見てください。

---

<p align="center">
  <sub>Developed by</sub><br>
  <a href="https://a2side.com"><img src="assets/a2side.png" alt="A2SIDE" width="200"></a>
</p>
