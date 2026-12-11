# サーバーモッド（Umbra）

月蝕のサーバー Umbra（内部名 isrv）で動くコードです。コマンドの追加、チャット・ブロック・ダメージのような**イベントの横取り**、プレイヤー・ワールドの状態の読み書き、爆発・召喚・メッセージがここにあります。雛形は `veil_mod!` のサーバーの欄（`server_init`・`event`・`server_tick`）で、同じ `.wasm` がクライアントとサーバーで一緒に動きます（クライアントではサーバー関数の呼び出しがトラップなので、サーバー関数はサーバーのフックの中でだけ呼びます）。

- サーバーモッドは Umbra でだけ動きます。Paper・バニラのサーバーではオフになります。
- シングルでは内蔵サーバーがクライアントの mods フォルダーを開きます。専用サーバーは `serve <ワールドフォルダー> … --mods <モッドフォルダー>` でフォルダーを指定します（`server/isrv/examples/serve.rs`）。
- 公開サーバーで使うには月蝕による人の審査が必要です（[faq.md](../faq.md)）。自分の PC と許可したサーバーではそのまま動きます。

## 雛形

<!-- snip:srv_cmd -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::srvdata as sd;

/// isrv のみ、1回。コマンド登録とイベント購読はここで行う。
fn server_init() {
    // 名前は [a-z0-9_]{1,32}、バニラのコマンド名は上書きできない。perm 0 = 誰でも
    let _ = sd::register_command("hello", 0);
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &Event) -> bool {
    match e.kind {
        // コマンドは購読なしで届く: int(0) = 実行者の eid、int(1) = 自コマンド番号、text() = 引数行
        kind::CMD_RUN => {
            let who = sd::player_name(e.int(0)).unwrap_or_default();
            let _ = sd::tell(e.int(0), &format!("こんにちは {who}, 引数: {}", e.text()));
        }
        kind::JOIN => {
            let _ = sd::tell(e.int(0), "ようこそ");
        }
        _ => {}
    }
    false // true を返すと (PRE イベントで) ブロックする
}

veil_mod! {
    id: "hello_srv",
    name: "サーバーの挨拶",
    version: "1.0.0",
    description: "/hello コマンドと接続時の挨拶",
    authors: ["me"],
    server_init: server_init,
    event: event,
}
```

### テンプレート：`mc189 mod new my_srv --template server`

コマンド番号を保存しておいて引数を読む形です（`register_command` が返した番号で自分のコマンドかどうかを判定します）。接続のたびに何番目かも数えます。

<!-- snip:tpl_server -->
```rust
//! my srv — サーバーモッドの雛形 (`mc189 mod new --template server`)：コマンド 1 つ + イベント 1 つ。Umbra(シングルの内蔵サーバーを含む)で動く。
#![no_std]
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{self as se, kind, Event as ServerEvent};

static HELLO: AtomicU32 = AtomicU32::new(u32::MAX);
static JOINS: AtomicU32 = AtomicU32::new(0);

fn server_init() {
    if let Some(n) = srvdata::register_command("hello", 0) {
        HELLO.store(n as u32, Ordering::Relaxed);
    }
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &ServerEvent) -> bool {
    match e.kind {
        kind::CMD_RUN if e.int(1) as u32 == HELLO.load(Ordering::Relaxed) => {
            let args = se::args(e);
            let who = args.first().map(|s| s.as_str()).unwrap_or("世界");
            let _ = srvdata::tell(e.int(0), &format!("こんにちは、{who}!"));
        }
        kind::JOIN => {
            let n = JOINS.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = srvdata::tell(e.int(0), &format!("ようこそ — このサーバーに {n} 番目の参加です (/hello と打ってみてください)"));
        }
        _ => {}
    }
    false
}

// サーバーの欄があれば版は 5。登録するブロック・アイテムがなければ common は書かなくてよい
veil_mod! {
    id: "my_srv",
    name: "my srv",
    version: "0.1.0",
    description: "my srv",
    authors: ["me"],
    groups: ["base", "server"],
    server_init: server_init,
    event: event,
}
```

`veil_mod!` の欄は順番が自由で、必要なものだけを書きます。サーバーの欄がひとつでもあれば版 5 になり、登録するブロック・アイテムがなければ `common` は書かなくて構いません。（旧 `mc189_mod_v5!` は `common`、`client`、`server_tick`、`block_hook`、`client_te`、`item_hook`、`ent_hook`、`server_init`、`event`、`net_recv`、`container_hook`、`container_draw` の順番が決まっていて、`common` が必須でした。）

## イベントバス `srvevent`

`se::subscribe(種類, 段階, 優先度)`。段階は `se::PRE`（発生前、阻止可能）・`se::POST`（発生後）。`PRE` のない種類は POST のみを受け取ります。

- イベント数値スロット：`e.int(k)` / `e.num(k)`、テキストは `e.text()`。スロットの順序は種類ごとに決まっており、[reference.md](../reference.md) の `srvevent::kind::*` の説明 `[ ]` 内にあります。例えば `CHAT` = `[eid]` + テキスト、`ENTITY_DAMAGE` = `[eid, 1 プレイヤー/2 モブ, 原因, 攻撃した eid, ダメージ, …]`。
- **阻止**：`event` 関数が `true` を返すか、`se::cancel(true)`。阻止するとバニラが拒否した場合と同じ挙動になります（ブロック破壊はブロックそのまま、移動は巻き戻し …）。POST は阻止できません。
- **変更**：表に ✎ 印のあるスロットのみ `set_num`・`set_text`・`set_list` で変更します（CHAT テキスト、ダメージ量、爆発するブロックのリスト）。
- 順序：優先度が小さいものから、同じ場合はモッド id 順。フック・イベント内で発生したイベントはその場で呼び出さず、キューに入れて外側の呼び出しが終わった後に配送します。
- 予算：モッドごとのティック枠はおよそ 2 ms。MOVE は 500 µs、チャンクのロード・画面のクリック・拾う・投射物は 1 ms が別に上限です。移動イベントは 1/256 マス² または 10° を超えて動いたときだけ作られます。詳しい規則は下の「ティック予算の規則」。
- **画面のクリック `INV_CLICK`** は PRE で止められます。止めるとサーバーがクリックを拒否し、その画面全体をクライアントに送り直します（バニラのクリック拒否と同じ形、`server/isrv/src/container/mod.rs`）。
- **ワールドの保存 `WORLD_SAVE`**（29、POST のみ）— 自動保存（900 ティック）・`/save-all`・サーバー終了の直**前**に来ます。数値の欄 `[flush]`：1 ならディスクまで書き切って終わる保存（終了・`/save-all flush`）。このイベントの中で `store` に書いた値は、今回の保存に一緒に入ります。ホスト 0.46.17 までは、この種類を購読すると -1 です。

## コマンド

`sd::register_command("名前", 権限)` は番号を返し、`CMD_RUN` が購読なしで届きます。引数は `se::args(e)` で空白分割。タブ補完は `CMD_COMPLETE` で `se::suggest("候補")`。権限は op 段階 0..4。

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
        kind::CMD_COMPLETE => {
            // `/home s` → set
            let t = e.text();
            if (t.starts_with("home ") || t == "home") && "home set".starts_with(t) {
                se::suggest("set");
            }
        }
```

## 状態の読み書き `srvdata`

バニラのコード経路を呼び出します（バニラの `/tp`・`/effect`・`/summon` と同じ効果）。主なまとまり：

| やりたいこと | 関数 |
|---|---|
| ブロック | `block_at`・`set_block_at`・`tile`・`tile_set` |
| エンティティ検索・読み取り | `near_entities`・`entity`・`entity_type`・`entity_nbt`・`player_list`・`player_name`・`player_by_name` |
| エンティティ変更 | `summon`・`kill_silent`・`teleport_to`・`set_motion`・`hurt`・`heal_entity`・`potion`・`custom_name`・`equipment`・`set_equipment` |
| プレイヤー | `player_info`・`slot`・`set_slot`・`add_xp`・`set_food`・`set_gamemode` |
| 発言 | `tell`・`action_bar`・`show_title`・`set_title_times`（`text_json`・`tell_json` は JSON チャット） |
| スコア・チーム | `score_set`·`score_add`·`score_get`·`team_join`·`team_of`·`same_team`（sbwengine 11 の読み取り） |
| プレイヤー保存 | `player_data`・`set_player_data`（モッドごと 16 KiB、保存して読み戻せる） |
| エンチャント | `register_enchant`・`enchant`・`enchant_level` |
| ワールド | `world_time`・`set_world_time`・`set_weather`・`game_rule`・`set_game_rule`・`world_spawn`・`set_world_spawn`・`explosion`・`play_sound`・`particles` |
| バニラコマンド実行 | `run_command("tp @a 0 70 0")` → `Result<String, String>` |

アイテム・エンティティ・タイルデータはバイナリ NBT バイトです。

### 一日の時刻：`world_time()`

`srvdata::world_time()` はバニラの `WorldInfo` の**一日の時刻**（DayTime、ティック）です。`/time set` で変わり、`doDaylightCycle false` なら止まります。一日が過ぎても 0 に戻らず増え続けるので、**`rem_euclid(24000)`** で今日の中の時刻を得ます。20 ティック = 1 秒、一日 = 24000 ティック = 20 分。

| 一日の時刻 | バニラでは |
|---|---|
| 0 | 日の出（`/time set day` は 1000） |
| 6000 | 正午 |
| 12000 | 日の入り開始 |
| 13000 | 夜（`/time set night`） |
| 18000 | 真夜中 |
| 23000 | 夜明け開始 |

どこから「夜」とみなすかはモッドが決めます（バニラでベッドで寝られるのはおおよそ 12541..23458）。クールタイムのように常に 1 ずつ増える時計が必要なら、`world_time` ではなくワールドの年齢 `srvblock::time()` を使います（`world_time` が 0 で止まっているワールドはよくあります）。

<!-- snip:srv_moon -->
```rust
#![no_std]
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{kind, Event};

static MOON: AtomicU32 = AtomicU32::new(u32::MAX);

fn server_init() {
    if let Some(n) = srvdata::register_command("moon", 0) {
        MOON.store(n as u32, Ordering::Relaxed);
    }
}

fn event(e: &Event) -> bool {
    if e.kind == kind::CMD_RUN && e.int(1) as u32 == MOON.load(Ordering::Relaxed) {
        let t = srvdata::world_time().rem_euclid(24_000); // 一日の中の時刻
        let msg = if (13_000..23_000).contains(&t) {
            let s = (23_000 - t) / 20; // 20 ティック = 1 秒
            format!("日の出まで {}分 {}秒", s / 60, s % 60)
        } else {
            let s = (13_000 - t).rem_euclid(24_000) / 20;
            format!("夜まで {}分 {}秒", s / 60, s % 60)
        };
        let _ = srvdata::tell(e.int(0), &msg);
    }
    false
}

veil_mod! {
    id: "srv_moon",
    name: "残りの夜",
    version: "1.0.0",
    groups: ["base", "server"],
    server_init: server_init,
    event: event,
}
```

ゲームで確認した値：新しいワールド（一日の時刻 約 80）で「夜まで 10分 46秒」、`/time set 18000` の後で「日の出まで 4分 10秒」。

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
fn home(eid: i32, args: &str) {
    if args.trim() == "set" {
        let Some(me) = sd::entity(eid) else { return };
        let mut b = [0u8; HOME_LEN];
        b[0..8].copy_from_slice(&me.x.to_le_bytes());
        b[8..16].copy_from_slice(&me.y.to_le_bytes());
        b[16..24].copy_from_slice(&me.z.to_le_bytes());
        if sd::set_player_data(eid, &b) {
            let _ = sd::tell(eid, &format!("ホーム保存: {:.1} {:.1} {:.1}", me.x, me.y, me.z));
        }
        return;
    }
```

## ティック予算の規則

Umbra はモッドごとに時間を測ります。時間は**サーバースレッドの CPU 時間**です（負荷で遅れた実時間は数えません）。ソース：`server/isrv/src/v5/run.rs`・`v7/mod.rs`。

| 何 | 値 | 超えると |
|---|---|---|
| ティック枠の予算（モッドひとつの 1 ティック中のフック・イベント・`server_tick` の合計） | 既定 **2 ms** | そのティックの残りのフック・イベントはそのモッドに行かない（フックは 0 を受け取ったものとして扱う） |
| 貯金 | 使わなかった分を貯めておく、上限 = 予算 × 10 | 超えたティックは貯金で返す。貯金が尽きたティックが「超過ティック」 |
| 超過ティックの連続 | **20 ティック**（`STRIKES_MAX`） | モッドを降ろす。一度でも予算内なら 0 に戻る |
| 呼び出しひとつの締め切り（epoch） | 6 ms と予算×3 の大きいほう | その呼び出しだけが切られる（失敗）。10 秒に 3 回または 10 分に 10 回なら降ろす |
| イベント種類ごとの上限（モッドごと・1 ティック） | MOVE 500 µs · CHUNK_LOAD·CHUNK_POPULATE·INV_CLICK·ITEM_PICKUP·PROJECTILE_HIT 1 ms | そのティックの残りの間、その種類だけがそのモッドに行かない |
| トラップ（`unreachable`・不正なメモリ・クライアント専用の関数） | — | すぐに降ろす。サーバーのティックは動き続ける |

版 7 のモッドは `body::budget_left_us()` で今の枠に残った µs（貯金を含む）を見て、仕事を分けられます（`body::Jobs`）。

**サーバーの持ち主が変える方法**（`server.properties`）：

```
v5.tick_budget_ms=2              # すべてのモッドの既定 (ms)
v6.tick_budget_ms.<モッドid>=8   # このモッドだけ (0.05..50 ms に丸める)。締め切りも max(6, 切り上げ(ms)×3) ms に一緒に変わる
```

モッドの側から予算を増やしてほしいと頼むことはできません。重いモッドは説明書に「`v6.tick_budget_ms.<id>` を何 ms に」と書いて、サーバーの持ち主に決めてもらいます。「計測している間だけ猶予」のような規則はありません（EK-06、新機能の候補）。

## サーバーでの `config::get`・`set`

クライアントの関数の大半は、サーバーで呼ぶとトラップです。`config::get`・`config::set` は例外でサーバーにもあります（EK-10、ホスト 0.46.17 まではトラップ）。サーバーの値はクライアントの設定とは**別のファイル**です：`<ワールド>/gesshoku/<モッドid>/config.json`（JSON オブジェクトひとつ、サーバーの持ち主が手で書く）。

- `get(キー)`：値が文字列ならそのまま、数値・真偽値のような他の JSON なら JSON の文字列で返します。ファイルやキーがなければ `None`。ファイルは最初に呼んだときに一度読みます（サーバーを再起動すると読み直します）。
- `set(キー, 値)`：キー 256 バイト・値 1024 バイトまで。ファイルにすぐ書きます（一時ファイル ＋ 名前の変更）。値は文字列として入ります。
- 同じ wasm が、クライアントではクライアントの設定を、サーバー（アイテムの `use_on_block` フックのような場所）ではこのファイルを読みます。両方を合わせたければ、サーバーの持ち主が同じ値を書きます。

## サーバーティックと長時間処理

`server_tick: 関数` は毎ティック Umbra が呼びます（予算 2 ms）。1 ティックで終わらない仕事は分割します。版 7（`abi: 7`）には、残りの予算を見ながら仕事を分けて行う `body::Jobs` があります。エンティティを直接置いて乗せ、衝突を扱う `body` モジュール（`set_pos`・`mount`・`overlap` …）も abi 7 のサーバー側です（サンプル `rtm`）。この部分のコードは確認できていません（未確認）。

搭乗関係の読み取り：`body::rider(乗り物)` は乗っている人、`body::vehicle(eid)` はそのエンティティが乗っている乗り物を返します（プレイヤー・モブ・バニラのエンティティすべて、なければ `None`）。`vehicle` は EK-01 で追加したもので、ホスト 0.46.17 まではありません — 呼ぶモッドは古いサーバーではリンクされません。

## よくあるつまずき

- **サーバー関数が -1/None しか返さない**：フック・`server_tick`・`event` の外で呼び出しています。`server_init` で使えるのは登録系（`register_command`・`register_enchant`）だけです。
- **クライアントでモッドが無効になる**：サーバー関数をクライアント経路（`client`、クライアントティック）から呼び出しました。同じ wasm が両側で動くため、サーバーコードはサーバー専用関数にのみ置きます。
- **購読したのにイベントが来ない**：`server_init` で購読したか、`event: …` 欄を `veil_mod!` に書いたか、POST 専用の種類なのに PRE で購読していないかを確認します。
- **モッドがサーバーで停止された**：予算超過かトラップです。サーバーログに理由が残ります。
- **`groups` に何を書くか / `mod check` の「사람 심사 필요 — 그룹 `server`」（人間レビューが必要 — グループ `server`）**：`srvdata`・`srvevent`・`net` は `server` グループです（[abi.md](../abi.md)「権限グループ」）。`groups` にはテンプレートのように `["base", "server"]` を書きます（抜けるとリンク拒否）。サーバーの関数を使うモッドは、公開サーバー向けに上げるとき人が審査します（[faq.md](../faq.md)）— 自動承認にならないのが正常です。
- **コマンドが効かない（「不明なコマンド」）**：`register_command` は `server_init` の中でだけ使えます。返された番号を保存しておき、`CMD_RUN` の `e.int(1)` と比べます（コマンドが 2 つ以上なら、この番号で分けます）。

参考になるサンプル：`srv_showcase`（コマンド・地域 TNT・エンチャント・モッドパケット）、`blocks_logic`、`mob_basic`。
