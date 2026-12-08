# サーバーモッド（isrv）

月蝕サーバー isrv 上で動くコードです。コマンドの追加、チャット・ブロック・ダメージなどの **イベントのインターセプト**、プレイヤー・ワールド状態の読み書き、爆発・スポーン・メッセージがここにあります。雛形は `mc189_mod_v5!` で、同じ `.wasm` がクライアントとサーバーの両方で動きます（クライアント側ではサーバー関数の呼び出しはトラップになるため、サーバー関数はサーバーフック内でのみ呼び出します）。

- サーバーモッドは isrv 上でのみ動きます。Paper・バニラサーバーでは無効化されます。
- シングルでは内蔵サーバーがクライアントの mods フォルダーを開きます。専用サーバーは `serve <ワールドフォルダー> … --mods <モッドフォルダー>` でフォルダーを指定します（`server/isrv/examples/serve.rs`）。
- 公開サーバーで使用するには月蝕による人の審査が必要です（[faq.md](../faq.md)）。自分の PC および許可されたサーバーではそのまま動作します。

## 雛形

<!-- snip:srv_cmd -->
```rust
#![no_std]

extern crate alloc;

use alloc::format;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::{mc189_mod_v5, srvdata as sd};

fn common() {}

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

mc189_mod_v5!(
    id = "hello_srv",
    name = "サーバーの挨拶",
    version = "1.0.0",
    description = "/hello コマンドと接続の挨拶",
    authors = ["me"],
    common = common,
    server_init = server_init,
    event = event,
);
```

### テンプレート：`mc189 mod new my_srv --template server`

コマンド番号を保存しておいて引数を読む形です（`register_command` が返した番号で自分のコマンドかどうかを判定します）。接続のたびに何番目かも数えます。

<!-- snip:tpl_server -->
```rust
//! my srv — サーバーモッドの雛形 (`mc189 mod new --template server`)：コマンド一つ + イベント一つ。isrv(シングル内蔵サーバー含む)で動きます。
#![no_std]
extern crate alloc;

use alloc::format;
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::srvdata as sd;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::mc189_mod_v5;

static HELLO: AtomicU32 = AtomicU32::new(u32::MAX);
static JOINS: AtomicU32 = AtomicU32::new(0);

/// 登録するブロック・アイテムがなくても common は必要です (両側で同じ順序で — なければ空の関数)
fn common() {}

fn server_init() {
    if let Some(n) = sd::register_command("hello", 0) {
        HELLO.store(n as u32, Ordering::Relaxed);
    }
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &Event) -> bool {
    match e.kind {
        kind::CMD_RUN if e.int(1) as u32 == HELLO.load(Ordering::Relaxed) => {
            let args = se::args(e);
            let who = args.first().map(|s| s.as_str()).unwrap_or("世界");
            let _ = sd::tell(e.int(0), &format!("こんにちは、{who}!"));
        }
        kind::JOIN => {
            let n = JOINS.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = sd::tell(e.int(0), &format!("ようこそ — このサーバー{n}番目の参加です (/hello を打ってみてください)"));
        }
        _ => {}
    }
    false
}

mc189_mod_v5!(id = "my_srv", name = "my srv", version = "0.1.0", description = "my srv", authors = ["me"],
    groups = ["base", "server"], common = common, server_init = server_init, event = event);
```

マクロ引数の順序：`common`, `client`, `server_tick`, `block_hook`, `client_te`, `item_hook`, `ent_hook`, `server_init`, `event`, `net_recv`, `container_hook`, `container_draw`。**この順序のままで**、必要なものだけを書きます。`common` は必ず必要です（登録するものがなければ空の関数）。

## イベントバス `srvevent`

`se::subscribe(種類, 段階, 優先度)`。段階は `se::PRE`（発生前、阻止可能）・`se::POST`（発生後）。`PRE` のない種類は POST のみを受け取ります。

- イベント数値スロット：`e.int(k)` / `e.num(k)`、テキストは `e.text()`。スロットの順序は種類ごとに決まっており、[reference.md](../reference.md) の `srvevent::kind::*` の説明 `[ ]` 内にあります。例えば `CHAT` = `[eid]` + テキスト、`ENTITY_DAMAGE` = `[eid, 1 プレイヤー/2 モブ, 原因, 攻撃した eid, ダメージ, …]`。
- **阻止**：`event` 関数が `true` を返すか、`se::cancel(true)`。阻止するとバニラが拒否した場合と同じ挙動になります（ブロック破壊はブロックそのまま、移動は巻き戻し …）。POST は阻止できません。
- **変更**：表に ✎ 印のあるスロットのみ `set_num`・`set_text`・`set_list` で変更します（CHAT テキスト、ダメージ量、爆発するブロックのリスト）。
- 順序：優先度が小さいものから、同じ場合はモッド id 順。フック・イベント内で発生したイベントはその場で呼び出さず、キューに入れて外側の呼び出しが終わった後に配送します。
- 予算：モッドごとにティック枠 約 2 ms。MOVE は 500 µs、チャンク読み込み・ウィンドウのクリック・拾得・発射物は 1 ms が別途上限です。移動イベントは 1/256 ブロック² または 10° を超えて移動したときのみ生成します。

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
| スコア・チーム | `score_set`・`score_add`・`score_get`・`team_join` |
| プレイヤー保存 | `player_data`・`set_player_data`（モッドごと 16 KiB、保存して読み戻せる） |
| エンチャント | `register_enchant`・`enchant`・`enchant_level` |
| ワールド | `world_time`・`set_world_time`・`set_weather`・`game_rule`・`set_game_rule`・`world_spawn`・`set_world_spawn`・`explosion`・`play_sound`・`particles` |
| バニラコマンド実行 | `run_command("tp @a 0 70 0")` → `Result<String, String>` |

アイテム・エンティティ・タイルデータはバイナリ NBT バイトです。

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

## サーバーティックと長時間処理

`server_tick = fn` はティックごとに isrv が呼び出します（予算 2 ms）。1 ティックで終えられない処理は分割します。`abi = 7` には残り予算を見ながら処理を分割実行する `body::Jobs` があります。エンティティを直接配置・搭乗させ、衝突を処理する `body` モジュール（`set_pos`・`mount`・`overlap` …）も abi 7 のサーバー側です（サンプル `rtm`）。この部分のコードは確認できていません（未確認）。

## よくあるつまずき

- **サーバー関数が -1/None しか返さない**：フック・`server_tick`・`event` の外で呼び出しています。`server_init` で使えるのは登録系（`register_command`・`register_enchant`）だけです。
- **クライアントでモッドが無効になる**：サーバー関数をクライアント経路（`client`、クライアントティック）から呼び出しました。同じ wasm が両側で動くため、サーバーコードはサーバー専用関数にのみ置きます。
- **購読したのにイベントが来ない**：`server_init` で購読したか、`event = …` をマクロに差し込んだか、種類が POST 専用なのに PRE で購読していないかを確認します。
- **モッドがサーバーで停止された**：予算超過かトラップです。サーバーログに理由が残ります。

参考になるサンプル：`srv_showcase`（コマンド・地域 TNT・エンチャント・モッドパケット）、`blocks_logic`、`mob_basic`。
