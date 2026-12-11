# Veil の版と、いま使う版

Veil（モッドの規格）の版番号は、モッドが `mc_abi()` で自分の版を申告するものです。新しい方法の `veil_mod!` を使えば **版を知らなくても構いません** — 下の「版はマクロが選ぶ」を見てください。ゲームは **1·2·3·4·5·7** を受け付けます（`tools/mods-check.sh` の `ABI_VERSIONS`、`mc189 mod abi`）。6 は版番号ではありません。v6 で追加された機能は、版 4 と 5 のモッドが `groups` で利用します。

ルールは二つです。

1. **自分の版より高い版の関数を使うとロードが拒否されます。** `mods-check.sh` も同じ理由で失敗させます。例：旧 `mc189_mod!` で `abi` を書いていないモッド（v1）が `ctl::set_zoom`（v2）を使ってはいけません。
2. 高い版は低い版の関数を **すべてそのまま** 使えます。低い版のモッドは高い版のゲームでもそのまま動作します。

## 版はマクロが選ぶ

新しい方法の `veil_mod!` では版を書かなくて構いません。書いた欄を見てマクロが決めます。

| 書いた欄 | マクロが選ぶ版 | 理由 |
|---|---|---|
| `main` だけ（クライアント本体） | **4** | クライアントの機能（HUD・キー・インベントリ・エンティティ・ポーズ・モデル・カメラ・fx・render・anim・ui2・modapi）をすべて使える最も低い版 |
| `content`・`common`・`client`・`server_init`・`server_tick`・`event`・`net_recv`・`*_hook`・`container_*` のどれかひとつでも | **5** | ブロック・アイテム・モブ・サーバーコードは、クライアント＋サーバーで 1 つの wasm（v5 の雛形）である必要がある。`main` も一緒に使える |
| 上記 ＋ サーバーのボディ（`body`）・モッドのサウンド（`sound`）・サーバーパック（`srvpack`） | `abi: 7` を書く | マクロは関数本体の中を見られない。書かないと `mods-check`・ゲームが「mc_abi を 7 に」と教えてくれる |

版を自分で決めるには `abi: N` 欄を書きます（1・2・3・4・5・7）。以前のように HUD モッドを版 1 で出したいなら `abi: 1`。高い版は低い版の関数をすべて使え、ゲームは受け付けた版を消さないので、4・5 のままでも損はありません。版より高い関数を使うと、`mc189 mod build`・`tools/mods-check.sh` がどの関数が何版か、どの欄を直せばよいかを教えてくれます。

<!-- snip:veil_hello -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
struct M;
impl Mod for M {
    fn init() -> Self {
        subscribe(sub::HUD);
        M
    }
    fn hud(&mut self, _p: f32, _gw: u32, _gh: u32) {
        hud::text(4.0, 4.0, 0xFFFF_FFFF, true, "안녕");
    }
}

veil_mod! {
    id: "hello",
    name: "Hello",
    version: "0.1.0",
    main: M,        // 판 4 (abi 칸 없음)
}
```

### `veil_mod!` の欄

欄の順番は自由です。名前を間違えたり二度書いたりすると、コンパイルエラーがその欄の名前を示します。

| 欄 | 意味 |
|---|---|
| `id`・`name`・`version` | **必須**。id は `[a-z0-9_]{1,32}` |
| `description`・`authors` | なければ空 |
| `main: 型` | `Mod` トレイトを実装したクライアント本体（`init`・`tick`・`hud`・`event`・`world`・`input`・`shutdown`） |
| `abi: N` | 版を直接指定 |
| `groups: [..]` | 権限グループ（下の表）。`ui`・`container`・`store`・`gameplay` を使うなら必ず書く |
| `caps: [..]`・`depends: [..]`・`side: ".."`・`category: ".."` | マニフェストの欄そのまま |
| `settings: 表` | ハブの設定表（`settings::Table` 定数、または JSON の文字列）— `mc189_settings!` と同じ |
| `hud_parts: ["id" = "名前", …]` | HUD 配置エディターのパーツ — `mc189_hud_parts!` と同じ |
| `res: ["a.png" => include_bytes!(..), …]` | リソースバンドル — `mc189_res!` と同じ |
| `content: 表` | `decl::Content` 定数。登録・形・コンパイル時の検査をマクロが行う（`mc189_content!`・`CONTENT.common()`・`client()` を別に書かない） |
| `common: f`・`client: f` | 登録関数（両側）・形の関数（クライアントのみ）を追加で差し込むとき |
| `server_init`・`server_tick`・`event`・`net_recv` | サーバー起動・サーバーティック・サーバーのイベントバス・モッドパケットの受信 |
| `block_hook`・`item_hook`・`ent_hook`・`client_te`・`container_hook`・`container_draw` | ブロック・アイテム・モブ・タイルバイト・コンテナのフック |

`veil_mod!` が作る wasm は、旧マクロが作るものと **同じ形** です（同じ export 名・シグネチャ、同じ `mc189-mod` JSON の欄）。ゲーム側は何も変わっていません。

## 旧方式：`mc189_mod!` と `mc189_mod_v5!`

以前のモッドとサンプルの大半は、下の 2 つのマクロで書かれています。**そのまま動き、今後も消しません。** 新しく作るときだけ `veil_mod!` を使います。

| やりたいこと | 版 | 旧マクロ |
|---|---|---|
| HUD の文字・ボックス、キー、チャット、設定、自分の状態（`player`・`client`） | 1（`abi` 省略） | `mc189_mod!(M, id = …)` |
| インベントリ・エンティティ・ブロックの読み取り、スコアボード、バニラのアイテム画像、ズーム・フリールック、モッド画面、チャンネル | 2 | `mc189_mod!(M, abi = 2, …)` |
| ボーンのポーズ、装飾モデル、スキン・マント、カメラ、リソースバンドル（`mc189_res!`）、コンテンツチャンネル、モッド間 API | 3 | `abi = 3` |
| パーティクル・サウンド・ビーム（`fx`）、ポストプロセス（`render`）、骨格アニメーション、`ui2`、`groups`、`depends`、`draw3`、入力（`input`） | 4 | `abi = 4`（`groups` でグループを宣言） |
| ブロック・アイテム・モブ・サーバーコード・コンテナ・ストレージ・サーバーイベント・モッドパケット | 5 | **`mc189_mod_v5!`**（`abi` 省略 = 5） |
| サーバーのボディ（`body`：配置・搭乗・衝突）・モッドのサウンド（`sound`）・サーバーパックの読み取り（`srvpack`） | 7 | `mc189_mod_v5!(abi = 7, …)` |

旧方式と新方式の違い：

- 旧方式は 2 系統です。`mc189_mod!` は `Mod` トレイト、`mc189_mod_v5!` は `Mod` トレイトなしで関数名を差し込みます。そのため HUD とブロックをひとつのモッドに入れるには、v5 の雛形で `mc_tick`・`mc_hud` を手で export する必要がありました。`veil_mod!` は `main` と `content` を一緒に受け取ります。
- 旧マクロは欄の順番が決まっています（`groups` は `authors` の次、`depends` は最後、v5 は `common` が必須など）。`veil_mod!` は順番が自由で、`common` がなくても構いません。
- 旧方式は `#![no_std]` の後に `extern crate alloc;` と `use alloc::format;`・`use alloc::string::String;` … を書きます。新方式は `use mc189_mod_sdk::prelude::*;` の 1 行です。旧マクロも `prelude` と一緒に使えます。

## 版ごとに増えたもの

### v1

`log`·`subscribe`·`now_ms`·`player`·`client`、`hud::text/rect/text_width`、`chat::show/send`、`config::get/set`、`keys::register/is_down`。イベント：チャット受信・キー・GUI を開く・接続・退出・タイトル画面。ティック・HUD は `Mod::tick`・`hud`。

### v2

`inv`（インベントリ・効果・装備）·`ents`（エンティティ）·`world`（ブロックの読み取り・ワールド空間の線・ボックス・文字）·`board`（スコアボード・タブ）·`ctl`（ズーム・フリールック・サウンド・チャンネル送信）·`ui`（モッド画面・バニラのボタン・スライダー）·`hud::item/image`。イベント：パケット受信（読み取り専用）・モッド画面の描画/マウス/キー/閉じる・プラグインチャンネル受信・設定を開く。`Mod::world`。接続中のバージョン `ver::game()` も 2 以上です。

### v3

`pose`（ボーンのポーズ・エモート）·`model`（モデル・装飾の取り付け・スキン・エンティティモデル）·`cam`（カメラ・ループ再生のサウンド）·`content`（サーバーのコンテンツチャンネルの読み取り）·`modapi`（モッド間 API）·`res`（リソースバンドル）。すべて **見た目だけ**。

### v4

`fx`·`render`·`anim`·`caps`（権限機能 — 許可がある場合のみリンク）·`ui2`·`ev`（ExtendVERSION ヘルパー）·`draw3`。マニフェストに `groups`·`depends`·`caps` が追加されました。`mc189_mod!` では `abi = 4` がこれらを受け付けます。

### v5

`reg`·`block`·`item`·`ent`（登録と形）と、サーバー側の `srv`·`srvblock`·`srvitem`·`srvent`。雛形が `mc189_mod_v5!` に変わります。同じ wasm がクライアントとサーバーで動きます。登録ハッシュが両側で一致しないと接続できません。

### v6（版番号なし、5 と 4 に付く機能）

- `ui2`：自由な描画。版 4、`groups` に `ui`。
- `container`·`store`：スロットのあるブロックの画面、キー・バリューのストレージ。版 5、`groups` に `container`·`store`。
- `srvdata`·`srvevent`·`net`：サーバーの状態・イベントバス・モッドパケット。版 5、`groups` に `server`（人間レビュー）。
- `input`：汎用の入力プリミティブ（`groups` に `gameplay`、人間レビュー）。
- `groups` の宣言：使うモジュールの権限グループをマニフェストに書きます。書いたなら **使うものすべて** を書きます。抜けているとリンクが拒否されます。書かなければ v1~v5 のグループ（`base`·`fx`·`render`·`caps`·`content`·`server`）だけを使ったものとみなします。`ui`·`container`·`store`·`gameplay`·`net` は書く必要があります。

### v7

`body`（サーバーでエンティティを置く・乗せる・衝突ボックスの重なりを見る・長い処理を予算内で分割する）·`sound`（クライアント：モッドの .ogg を 1 回・ループ再生）·`srvpack`（サーバーのモッドパック zip の読み取り）。`mc189_mod_v5!(abi = 7, …)` でのみ使えます。`mc189_mod!` は `abi = 7` を受け付けません。`abi = 5` のモッドが v7 の関数を使うとロードが拒否されます（`mc_abi 를 7 로` —「mc_abi を 7 に」）。

## import モジュール × 版の表

モッドが使う import モジュールごとの最も低い版と、どこで動くか。この表より低い `mc_abi` で使うとロードが拒否されます。「クライアント」のモジュールをサーバー（Umbra）で呼ぶとトラップ、「サーバー」のモジュールをクライアントで呼ぶとトラップです（リンクは両側でできます — 同じ wasm が両側で動くため）。

| import モジュール | SDK モジュール | 最も低い版 | 動く場所 | グループ |
|---|---|---|---|---|
| `mc`（v1 の関数） | `hud`·`keys`·`chat`·`config`·`player`·`client` | 1 | クライアント（`mc.log` と `config_get`·`config_set` はサーバーでも） | base |
| `mc`（v2 の関数） | `inv`·`ents`·`world`·`board`·`ctl`·`ui`·`ver` | 2 | クライアント | base |
| `mc`（v3 の関数） | `pose`·`model`·`cam`·`content`·`modapi`·`res` | 3 | クライアント | base |
| `mc_anim` | `animlib` | 1（すべての版） | クライアント | base |
| `mc_fx`·`mc_render`·`mc_ui2`·`mc_draw3` | `fx`·`render`·`ui2`·`draw3` | **4** | クライアント | fx·render·ui·render |
| `mc_caps` | `caps` | 4 | クライアント（許可・署名がある場合のみリンク） | caps |
| `mc_reg`·`mc_block`·`mc_item`·`mc_ent` | `reg`·`block`·`item`·`ent` | 5 | 両側（登録は `common` の中でのみ） | content |
| `mc_srv`·`mc_srv_block`·`mc_srv_item`·`mc_srv_ent`·`mc_srv_data`·`mc_srv_event` | `srv`·`srvblock`·`srvitem`·`srvent`·`srvdata`·`srvevent` | 5 | サーバー | server |
| `mc_net` | `net` | 5 | 両側（`send` はクライアント、`send_to` はサーバー） | server |
| `mc_container` | `container` | 5 | サーバー（クライアントではトラップ — 画面の描画は `container_draw` 欄） | container |
| `mc_store` | `store` | 5 | 両側（サーバーはワールドごと、クライアントはクライアント自身のもの） | store |
| `mc_srv_body`·`mc_srv_pack` | `body`·`srvpack` | **7** | サーバー | server |
| `mc_sound` | `sound` | **7** | クライアント | fx |

- 表にない `mc_input`（gameplay、人間レビュー）·`mc_p4`·`mc_srv_anim`·`mc_plugin`（サーバープラグイン）の版・動く場所は、この表を書いたときに確認していません（未確認）。
- `draw3` は **版 4** です（クライアントの `src/mods/v4.rs` の v4 モジュール — `mc_abi >= 4` ならリンクされます）。SDK ドキュメントの `(v7)` の印は、その機能が入った **時期**（v7 の作業）を指すもので、使うべき版ではありません。
- 版 5・7 のモッドもクライアントのモジュール（`hud`·`draw3` …）を使えます。`veil_mod!` に `main` と `content`（またはサーバーの欄）を一緒に書けば、HUD とブロックがひとつの wasm に入ります —「v5 の雛形には HUD がない」は旧 `mc189_mod_v5!` の話です。
- モッド間呼び出し（`modapi`）が `E_PERM`（8）で拒否されたら、呼び出し側にないグループの関数を相手が使っているという意味です（[guides/modapi.md](guides/modapi.md)「権限による拒否」）。

## 権限グループ（`groups`）

| グループ | 含まれるもの |
|---|---|
| `base` | `mc` モジュール全部（hud·keys·chat·config·inv·ents·world·board·ctl·ui·pose·model·cam·content·modapi·res·anim） |
| `fx` | `fx`, `sound` |
| `render` | `render`, `draw3` |
| `ui` | `ui2` |
| `content` | `reg`·`block`·`item`·`ent`·`p4` |
| `server` | `srv`·`srvblock`·`srvitem`·`srvent`·`srvdata`·`srvevent`·`net`（クライアントの `send` も）·`body`·`srvpack`（人間レビュー） |
| `container` | `container` |
| `store` | `store` |
| `caps` | 権限機能（人間レビュー・署名） |
| `gameplay` | `input`（人間レビュー） |
| `net` | 予約（まだ関数なし） |

`srvdata`·`srvevent`·`net` は `server` グループです（ソース：`server/isrv/src/v6/mod.rs` の `MODULES`）。`groups` を書いたなら `server` を必ず一緒に書きます — 抜けているとリンクが拒否されます。クライアント側の `net::send` だけを使うモッドも同じです。`groups` を書いていない古いモッド（サンプル `srv_showcase`）は、`server` が v1~v5 のグループに含まれるのでそのまま動きます。グループの `net` は外部ネットワーク（`mc_http`）のための予約で、モジュールの `net`（`mc_net`）とは別物です。

## SDK バージョンと約束

SDK クレート（`mc189-mod-sdk`）のバージョンは `mods-sdk/Cargo.toml` の値で、現在は **0.5.2** です。v4 以降のマクロはマニフェストの `sdk` 欄にこのバージョンを書きます（以前は v4 `0.4.0`・v5 `0.5.0-pre` と分かれていましたが、現在は同じです）。`mc189 mod abi` が同じ表を表示します。

| mc_abi | 初回リリースの SDK | マクロ | 内容 |
|---|---|---|---|
| 1 | 0.1.0 | `mc189_mod!(T, …)` | HUD・キー・チャット・設定・ティック |
| 2 | 0.2.0 | `mc189_mod!(T, abi = 2, …)` | + インベントリ・エンティティ・ワールド描画・モッド画面・チャンネル |
| 3 | 0.3.0 | `mc189_mod!(T, abi = 3, …)` | + ポーズ・モデル・カメラ・コンテンツチャンネル・モッド間呼び出し |
| 4 | 0.4.0 | `mc189_mod!(T, abi = 4, …, groups = [..])` | + fx・render・anim・ui2・draw3・caps、groups・depends |
| 5 | 0.5.0 | `mc189_mod_v5!(…, common = f)` | クライアント＋サーバーで 1 つの wasm：ブロック・アイテム・モブ・レシピ・サーバーフック |
| 7 | 0.5.0 | `mc189_mod_v5!(abi = 7, …)` | v5 ＋ ボディ（`mc_srv_body`）・モッドのサウンド（`mc_sound`）・サーバーパック（`mc_srv_pack`） |

6 は空です。v6 は Veil の版ではなく、マニフェストの `groups` 欄として実装されました。

**同じ版の中で追加した import**（版の番号はそのまま。古いゲームにはその import がないため、モッドの読み込みが「インスタンス失敗：unknown import」で失敗します）：

| SDK | import | 使う SDK 関数 |
|---|---|---|
| 0.5.2 | `mc_item.model_meta`（i32×5 → i32、クライアント専用。サーバー isrv ではトラップとしてリンク） | `item::model_meta`。この関数を呼ばないモッドは 0.5.2 でビルドしても古いゲームでそのまま動きます |
| 0.5.2 | `mc_reg.item_alias`（i32×2 → i32、両側。クライアントは検査のみ、サーバーがワールドを読むときに置き換える） | `reg::item_alias`。古いゲームは「import `mc_reg.item_alias` はホストにない」、古い isrv も同じ文言でそのモッドを読み込みません |
| 0.5.2 | （import ではない）64 バイトの `mc.player` の以前のパディング @58 `held_slot` · @59 `ext` · @60 `held_damage` | `PlayerV1::held()`。古いゲームではこのバイトが 0 なので `ext` フラグ 0 → None。モッドの読み込みは古いゲームでもそのまま |
| 0.5.2 | `mc_container.ent_get_item` · `ent_set_item`（i32×4 → i32、サーバー専用。クライアントはトラップとしてリンク） | `container::ent::get_item`・`set_item`。古いゲーム・古い isrv は「import `mc_container.ent_get_item` はホストにない」でそのモッドを読み込みません |
| 0.5.2 | （import ではない）エンティティのコンテナ定義（`ent_open_def`）の `rules` | 古い isrv はその定義を拒否し、ウィンドウが開きません（-1）。古いクライアントは定義画面を読めず、バニラのチェストのウィンドウで描きます |
| 0.5.2 | `mc_item.model_bytes`（i32×5 → i32、クライアント専用。サーバー isrv ではトラップとしてリンク） | `item::model_bytes`。古いゲームは「インスタンス失敗：unknown import」（＋アップデートの案内） |

**約束**

1. ゲームは受け付けた Veil の版を消しません。同じ版内では import・イベント・構造体の欄を**追加のみ**行います（名前・引数・意味・オフセットを変更しません）。
2. SDK バージョンは semver です。0.x の間は **minor** が上がると新しい Veil の版の追加または Rust API の破壊的変更で、**patch** は修正・追加です。1.0 からは major が破壊的変更です。
3. v4 以降のマクロはマニフェストの `sdk` 欄に SDK の版を書きます。
4. モッドの `mc_abi` がゲームに存在しない場合は有効になりません。
5. SDK の `compat::HOST_ABIS`、ゲームの受け付け版一覧、`mods-sdk/Cargo.toml` の `[package.metadata.mc189] abis` は一致している必要があり、テストがこれを検証します。

**「このゲームより新しい SDK で作られたモッドです。ゲームをアップデートしてください」** は、モッドの `mc_abi` がこのゲームが知っている最も高い版より大きいという意味です。モッドを直す必要はなく、ゲーム側が古い版です。通知には SDK のバージョンも一緒に表示されます。

## モッドが表示されないとき

`bash tools/mods-check.sh ファイル.wasm` は `mc_abi` を読み取り、使っている import のうち最も高い版と合っているかを教えてくれます。代表的なメッセージ（ツールは韓国語で表示します）：

- `v1 모드(mc_abi=1)가 v2 import 'mc.…' 를 쓴다`（v1 モッド（mc_abi=1）が v2 の import 'mc.…' を使っている）→ `veil_mod!` なら `abi:` 欄を消します（マクロが 4 にする）。旧 `mc189_mod!` なら `abi = 2` 以上。
- `mc_abi = 5 모드가 v7 import … 를 쓴다`（mc_abi = 5 のモッドが v7 の import … を使っている）→ `veil_mod!` に `abi: 7`、旧方式なら `mc189_mod_v5!(abi = 7, …)`。
- `v5 모드(...)인데 mc_abi() 가 4 다`（v5 モッド（...）なのに mc_abi() が 4）→ v5 の雛形（ブロック・サーバーの欄）なのに版が 5・7 ではありません。`veil_mod!` はこのようなモッドをコンパイル時に止めます。
- `mc_abi 가 상수 하나를 돌려주는 꼴이 아니다`（mc_abi が定数を 1 つ返す形になっていない）→「未確認」と書き、import から推測します。実際の判定はゲームが行います。
