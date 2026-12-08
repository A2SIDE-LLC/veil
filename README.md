<p align="center"><img src=".github/logo.png" width="120" alt="veil"></p>

<p align="center"><img src="assets/logo.png" alt="Veil" width="256"></p>

**日本語** | [English](README.en.md)

# Veil

**Veil は Eklise クライアントのためのモッド ABI と SDK です。モッドは 1 つの wasm ファイル（`wasm32-unknown-unknown`）で、クライアントとサーバーの両方でサンドボックスの中で動きます。このリポジトリには Rust の SDK、ドキュメント、サンプルモッドが入っています。**

Veil は、月蝕 Eklise（Minecraft 1.8.9 の Rust 製クライアント）と [Umbra](https://github.com/A2SIDE-LLC/umbra) サーバーが使う**モッドの規格（ABI）**です。モッドは `wasm32-unknown-unknown` でビルドした 1 つの wasm ファイルで、ゲームが wasmtime のサンドボックスの中で実行します。このリポジトリには SDK（Rust クレート `mc189-mod-sdk`）・ドキュメント・サンプルモッドが入っています。**クライアントは別で非公開**で、Umbra サーバー側の実行部は Umbra のリポジトリにあります。

> ライセンス未定（現在、すべての権利を保有）

## 構成

| パス | 内容 |
|---|---|
| `mods-sdk/` | SDK クレート、テンプレート（`templates/`）、ドキュメント生成器 `sdkdoc.rs`、AI 向け案内 `aiguide.md` |
| `mods-sdk/hosttest/` | テスト用ホスト（wasmtime）— SDK を実際のホスト側で動かして確かめるツール |
| `docs/ja/sdk/` | やりたいことから引くドキュメント（quickstart・guides・reference・abi・tools・faq） |
| `docs/ja/spec/` | ABI の設計・確定した表（v2・v3・v4・v5・v6 の一部）、全体の案内 `mods-overview.md` |
| `docs/en/`, `docs/ko/` | 同じ文書の英語版と韓国語の原文（一覧は `docs/README.md`） |
| `mods-examples/` | サンプルモッド 9 個：`sdkdx_demo`, `settings_demo`, `keystrokes`, `top_hat`, `mod_api_demo/{provider,consumer}`, `zoom_sprint`, `blocks_basic`, `items_basic` |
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

表の値：**済** · **一部** · **未実装** · **未確認**（コード・ドキュメントはあるが、実際のゲーム画面では確認していない）。状態は元の `merge1112`（2026-11-16）時点です。「根拠」は元のリポジトリのドキュメントのパスで、`docs/ja/spec/`・`docs/ja/sdk/` にコピーがあるものもあります。

| 領域 | 状態 | 内容 | 根拠 |
|---|---|---|---|
| ABI のバージョン | 済 | ゲームが受け付ける版は 1・2・3・4・5・7（6 は版の番号ではなく、v6 の機能は 4・5 に `groups` として付く）。同じ版の中では追加だけを行い、版を消さないという約束。SDK 0.5.0 | docs/ja/sdk/abi.md |
| 読み取り・HUD・キー・チャット・設定（v1・2） | 済 | HUD の文字・箱・アイテム・画像、キーの登録、チャット、インベントリ・エンティティ・ブロックの読み取り、スコアボード、モッドの画面・バニラのボタン、型付きの設定表 | docs/ja/sdk/guides/hud·keys·settings.md, spec/mods-v2-abi.md |
| 描画・モデル・エフェクト（v3・4） | 一部 | ボーンのポーズ・エモート・装飾モデル・スキン・カメラ・リソースパック・ポストエフェクト・パーティクル・サウンド・アニメーション・3D メッシュ（`draw3`）・自由な UI（`ui2`）。画面・音の大半は実機での確認待ち（未確認）、マントの物理・カメラの揺れ（shake）など一部は未実装 | docs/state/mods-abi.md, spec/mods-v3-abi.md, mods-v4*.md |
| エンティティ・ブロック・アイテム（v5） | 済 | ブロック・アイテム・モブ・レシピを JSON の定義で登録し、同じ wasm がクライアントとサーバーの両方で動く（登録ハッシュが一致しないと接続できない）。サーバーのコマンド・イベント・モッドパケット・ワールドの状態 | docs/ja/sdk/guides/blocks·items·mobs·server.md, spec/mods-v5.md |
| GUI・ストレージ（v6） | 済 | スロットのあるブロックの画面（`container`）、キー・バリューのストレージ（`store`）、自由な描画。実機での画面確認は待ち | docs/ja/sdk/guides/gui·storage.md, spec/mods-v6-*.md |
| ネットワーク | 済 | クライアント↔サーバーのモッドパケット（サーバー→クライアントは 1 ティックあたり 16 通・256KiB、クライアント→サーバーは 8 通・64KiB）、モッド同士の API 呼び出し（`modapi`） | docs/ja/sdk/guides/network·modapi.md |
| サーバーのボディ・サウンド（v7） | 一部 | サーバーでのエンティティの配置・搭乗・衝突・予算の分割、モッドのサウンド（.ogg）、サーバーパックの読み取り。鉄道モッドの移植に合わせて作った機能なので、汎用性の検証は不十分 | docs/ja/sdk/abi.md（元は docs/lanes/mods-v7.md） |
| 権限・承認 | 一部 | 使う機能を `groups` で宣言し、書いていないグループの import はリンクを拒否。ゲーム側には署名・承認（ハッシュ単位）・サーバーのポリシー・モッドごとのティック予算があり、ゲームプレイに影響するグループ（`gameplay`・`caps`）は人による審査の対象。**承認キー・承認リスト・ポリシーサーバーはこのリポジトリにはない**（運営側） | docs/ja/sdk/abi.md, spec/mods-v4.md（元は mods-v6.md・modapprove.md） |
| SDK のツール | 一部 | `mc189 mod new/build/install/dev/check/hot/abi` とホットリロード（接続中はコンテンツモッドを入れ替えない）。コマンドは非公開のクライアントに入っている。ゲーム画面への通知表示・Windows でのビルドは未確認 | docs/ja/sdk/tools.md |
| 安定性 | 一部 | SDK 0.x：minor が上がると、新しい ABI の版が出たり Rust の API が壊れたりすることがある。版 6・7 まわりの機能・`groups` の `net`（予約）は変わることがある。ドキュメント中の `srvdata`・`srvevent`・`net` がどのグループに属するかは未確認 | docs/ja/sdk/abi.md |
| 既知の未実装 | — | マントのテクスチャ読み込みの一部・カメラの揺れ・モッドによる視線の操作、クロスモッドの一部の取り決め（`p4`）の画面確認、ゲームプレイ系の入力は承認なしでは使えない | docs/state/mods-abi.md |

## 知っておくこと

- `docs/ja/spec/` は開発記録から持ってきた設計資料なので、「レーン」「integ」のような内部の作業用語や、このリポジトリにないドキュメントへの参照が残っています。基準になるのは `docs/ja/sdk/` とソースコードです。
- `mods-sdk/hosttest`：このリポジトリにあるサンプルを使うテスト 6 個は通ります（先にサンプルを wasm にビルドしておく必要があります）。このリポジトリにないサンプルモッドが必要な 32 個は `#[ignore]` にしてあります。

## ライセンス

ライセンス未定（現在、すべての権利を保有）
