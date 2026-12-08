# 保存

モッドが値を保存する場所は 4 つあります。サイズと所有者が異なります。

| 何を | どこに | 関数 |
|---|---|---|
| ユーザー設定（文字列 1 個、1 KiB 以下） | モッドフォルダー `<id>.json` | `config::get`・`config::set` |
| バイトの塊（ワールド全体の状態、クエスト・スコアボード・ディスク） | キー・バリューストア | `store::get`・`set`・`del`・`keys` |
| プレイヤー 1 人のモッドデータ（サーバー） | プレイヤーデータ `Gesshoku.<モッドid>` | `srvdata::player_data`・`set_player_data`（16 KiB） |
| モブ 1 体のモッドバイト / 機械ブロックのバイト | モブ・タイルの NBT の項目 | `srvent::data_get/data_set`, `srvblock::te_get/te_set` |

## 設定：`config`

値は文字列です。読み込む際にパースし、なければデフォルト値を置きます。保存はホストの終了・モッド無効化・再読み込み時に行われます。設定画面と併用する形は [settings.md](settings.md) を参照してください。

## キー・バリューストア：`store`

`groups` に `"store"` が必要です。キーはバイト列 1..128 バイト、値は 256 KiB、合計 4 MiB、キーは 16384 個までです。超過する書き込みは `Err` となり、何も変更されません。

- **サーバー（isrv）から呼ぶとワールドごとに**保存されます（`<ワールド>/gesshoku-store/<モッドid>.kv`、ワールド保存時に一緒に）。
- **クライアントから呼ぶとこの PC 上でモッドごとに** `<モッドフォルダー>/<モッドid>.kv` に保存されます。（ソースのコメントに基づきます。クライアント側はこのドキュメントでは実行確認していません。未確認。）
- `store::keys(prefix)` は接頭辞で始まるキーをソート順で返します。キーを `b"smelted"` のような名前にするか、`b"p/<名前>/…"` のようにグループ化します。

使い方の形はサンプル `moon_furnace` のワールド全体カウンターから取っています。

<!-- src:mods-examples/moon_furnace/src/lib.rs -->
```rust
    let n = store::get(b"smelted").and_then(|v| v.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap()))).unwrap_or(0) + 1;
    let _ = store::set(b"smelted", &n.to_le_bytes());
```

以下はコンパイルを確認した最小形です。サーバーティックごとに数えた値をストアに書き込みます。

<!-- snip:store_min -->
```rust
#![no_std]

use mc189_mod_sdk::{mc189_mod_v5, store};

fn common() {}

fn tick() {
    let n = store::get(b"ticks")
        .and_then(|v| v.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap())))
        .unwrap_or(0)
        + 1;
    // 上限を超えると Err になる。失敗してもモッドは停止しない。
    let _ = store::set(b"ticks", &n.to_le_bytes());
}

mc189_mod_v5!(
    id = "tick_count",
    name = "ティックを数える",
    version = "1.0.0",
    description = "サーバーのティック数をワールドに保存",
    authors = ["me"],
    groups = ["base", "store"],
    common = common,
    server_tick = tick,
);
```

（毎ティックディスクに書くことを勧めるものではなく、呼び出しの形を示しただけです。頻繁に変わる値はメモリに置き、たまに書き出します。）

## プレイヤーデータ

サーバー関数 `sd::set_player_data(eid, bytes)` がそのプレイヤーのモッドデータを保存し、`sd::player_data(eid)` が読み込みます（モッドごとに 16 KiB）。`/home` 位置の保存がその例です（[server.md](server.md) 抜粋）。

## モブ・ブロックデータ

モブは `srvent::data_set(eid, bytes)` でモブと一緒に保存され、タイルブロックは `srvblock::te_set(x, y, z, bytes)`（サーバー用 64 KiB）・`te_sync`（クライアント用、30 KiB、すぐ送信）で保存されます。ブロック定義に `"tile": true` が必要です。

## ファイル

サーバーには `srv::file_read`・`file_write` があります。ワールドフォルダー内の `gesshoku/<モッドid>/` でのみ動作し、パス名は `[a-z0-9_.-]`、深さ 4、4 MiB までです。クライアントモッドはファイルを扱えません。

## よくあるつまずき

- **`store::set` が Err**: キー・値・合計の上限を超えました。`store::used()` と `quota()` で確認します。
- **リンク拒否（`mc_store` グループ）**: `groups` に `"store"` を追加します。
- **設定が消える**：`config::set` を呼んだだけで、モッドが異常終了しています。重要な値は、変わったときだけでなく `shutdown` でも書き込みます。
- **ワールドを消したのに値が残る/逆**：サーバーストレージはワールドと一緒に動きます。クライアントストレージはコンピューターに残ります。
