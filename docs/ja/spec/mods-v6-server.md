# mods v6 レーン D — サーバー側アクセス（データ・イベント・モッドパケット）

ブランチ `claude/v6d`。バンドル：`server`（`mc_srv_data`・`mc_srv_event`・`mc_net` のサーバー側）、クライアント側 `mc_net` = `net`。
同じ wasm がクライアント・isrv の両方で動作でき、サーバー側 export は `mc_server_init`・`mc_server_event`・`mc_net_recv` です
（クライアント v1〜v4 の `mc_event(u32,u32,u32)` と名前が衝突しないように）。共有ファイルの修正は `---- mods v6 서버 ----`（サーバー）で示しました。

## 1. `mc_srv_data` — サーバー状態の読み書き（バンドル `server`、isrv のみ）

`mc_srv_block`（3 段階）・`mc_srv_ent`（5 段階）と同じ規則：**フック・`mc_server_tick`・`mc_server_event` の中でのみ**サーバーを見ます。
外で呼ぶと失敗値（-1/false/None）。クライアントから呼ぶとリンクはされますが、呼んだ瞬間そのモッドだけ落ちます（トラップ）。
登録系（`cmd_register`・`ench_register`）だけは `mc_server_init` でも可能です。

書き込みはバニラコードを作り直さずに **バニラの経路** を呼びます：
ダメージ = `tick::hurt_ex`/`living::hurt_mob`（バニラ `pr.a(ow,float)` attackEntityFrom）、
テレポート = `/tp`（`CommandTeleport`）、エンティティ・タイル NBT マージ = `/entitydata`・`/blockdata`、
エフェクト = `/effect`、装備 = `/replaceitem`、時間・天候・ゲームルール・スポーン・スコア・op・xp = それぞれのバニラコマンドを **コンソール（op 4）** で。
アイテム・タイル・エンティティのデータは **バイナリ NBT（ルート名 ""）** のバイトです — アイテムは `zx.b(dn)` writeToNBT 形式
`{id:"minecraft:…" または "mod_id:…", Count, Damage, tag}`。

| import | シグネチャ | 意味 |
|---|---|---|
| `block` | `(x,y,z)->i32` | state = `id<<4|meta`、読めないブロックは -1 |
| `set_block` | `(x,y,z,state,notify)->i32` | バニラ `adm.a(cj,alz,3)` setBlockState — notify なら隣接更新・S23 |
| `tile_get` | `(x,y,z,ptr,cap)->i32` | タイル NBT（全体長、なければ -1） |
| `tile_merge` | `(x,y,z,ptr,len)->i32` | `/blockdata` — キーを上書きする |
| `near` | `(x,y,z,r,mask,ptr,cap)->i32` | 半径 r（≤512）内の eid、近い順（≤256）。mask 1 プレイヤー 2 モブ 4 その他 |
| `info` | `(eid,ptr)->i32` | 96 バイト表（kind・flags・座標・速度・yaw/pitch・体力・大きさ・hurt_time・fire） |
| `type_name` | `(eid,ptr,cap)->i32` | バニラ `EntityList` 名、v5 モブは `mod_id:名前` |
| `nbt_get` / `nbt_merge` | `(eid,…)` | `writeToNBT` / `/entitydata`（プレイヤーはバニラどおり拒否） |
| `spawn` | `(np,nl,x,y,z,tp,tl)->i32` | `/summon 名前 x y z {nbt}` — 新しい eid（0 = 失敗） |
| `remove` | `(eid)->i32` | `setDead`（プレイヤーは不可） |
| `teleport` | `(eid,x,y,z,yaw,pitch)->i32` | `/tp` |
| `motion` | `(eid,mx,my,mz)->i32` | `setVelocity`（プレイヤーは S12） |
| `damage` | `(eid,amount,src,by)->i32` | バニラ `attackEntityFrom` — 1 = 通りました。src は `mc_srv_ent` と同じ番号、by = 攻撃した eid（-1） |
| `heal` | `(eid,amount)->i32` | 最大体力まで |
| `effect` | `(eid,id,secs,amp,hide)->i32` | `/effect`（secs 0 = 消去） |
| `set_name` | `(eid,ptr,len)->i32` | 名前タグ（空文字 = 消去） |
| `equip_get`/`equip_set` | `(eid,slot,…)` | 装備 0 手 1 足 2 脚 3 胸 4 頭、空欄 = 空 NBT |
| `players` | `(ptr,cap)->i32` | このディメンションのプレイヤー eid |
| `name`/`by_name` | … | 名前 ↔ eid |
| `player` | `(eid,ptr)->i32` | 48 バイト：体力・food・saturation・level・xp_bar・xp_total・gamemode・held・op（-1 ではない）・dim |
| `slot_get`/`slot_set` | `(eid,slot,…)` | ウィンドウ 0 スロット 1..44、**-1 = 持っているスロット** |
| `xp_add` / `food` / `gamemode` | … | `/xp`・food/saturation・`/gamemode` |
| `chat` / `actionbar` / `title` / `title_times` | … | S02 JSON（eid -1 = 全員）・S02 action 2・S45・S45 times |
| `score` / `team` | … | `/scoreboard players set|add`・`teams join|leave` |
| `op_level` / `op_set` | … | op 段階（-1 = ではない）・`/op`・`/deop` |
| `pdata_get`/`pdata_set` | `(eid,…)` | `playerdata` NBT の `Gesshoku.<mod_id>`（≤16 KiB、保存を往復） |
| `ench_register` | `(ptr,len,max)->i32` | モッドエンチャント（渡す名前にモッド id は付けない — isrv が `mod_id:` を付ける） |
| `ench_add`/`ench_level` | `(eid,slot,ptr,len[,lvl])` | バニラ `zx.a(aci,int)` / モッド名は `tag.Gesshoku.Ench` + 空 `ench` リスト（きらめき）。v5 アイテムを含む、スロット -1 = 持っているスロット |
| `time`/`time_set`/`weather`/`gamerule`/`gamerule_set` | … | ワールド時刻・天候（0 快晴 1 雨 2 雷）・ゲームルール |
| `spawn_get`/`spawn_set` | … | ワールドスポーン（バニラ `/setworldspawn`） |
| `explode` | `(x,y,z,power,grief)->i32` | `adm.e` newExplosion（所有者なし） |
| `sound`/`particle` | … | S29（eid -1 = 近くの全員）・S2A |
| `cmd_register` | `(ptr,len,perm)->i32` | `/名前`（perm = op 段階 0..4）。バニラコマンド名は奪えない |
| `exec` | `(ptr,len,op,cap)->i32` | バニラコマンドを 1 つコンソールで、出力（成功/失敗）まで |

## 2. `mc_srv_event` — イベントバス（バンドル `server`、isrv のみ）

`subscribe(kind, phases, priority)`（phases = PRE 1 | POST 2）→ isrv がバニラコードの各所で
`mc_server_event(kind, phase)->i32` を呼び出します。内側で `get(ptr,cap)`（イベントバイトを 2 回呼び出し：まず全体長）で読み、
PRE では `cancel`・`set_num`・`set_data`・`set_list`・`suggest`。返り値 1 = 遮断。遮断できない種類・フェーズでは `cancel` は -1。

イベントバイト（LE）: `u16 kind · u8 phase · u8 flags(1 遮断可能, 2 遮断済み) · u16 n · u16 0 · f64×n · u32 len+data · u32 count+(i32 x,y,z)×count`。

| kind | 名前 | nums | 修正可能 | 遮断 = バニラを拒否 |
|---|---|---|---|---|
| 1 | JOIN | eid, data=名前 | —（POST のみ） | — |
| 2 | QUIT | eid, data=名前 | —（POST のみ） | — |
| 3 | CHAT | eid, data=文 | data | 配信しない |
| 4 | COMMAND | eid, data=行（`/` を除く） | — | バニラ・モッドのコマンドとも実行しない |
| 5 | MOVE | eid, fx,fy,fz, tx,ty,tz, yaw, pitch | — | S08 差し戻し（バニラ「moved too quickly」） |
| 6 | INTERACT_BLOCK | eid,x,y,z,face,id,count,damage,手スロット | — | 右クリック動作なし |
| 7 | INTERACT_ENTITY | eid,target,action（0 手 1 攻撃 2 手-場所） | — | 何も起きない |
| 8 | BLOCK_BREAK | eid,x,y,z,state | — | バニラ `lg.b` tryHarvestBlock false: ブロックそのまま・ドロップなし・S23（+タイル S35） |
| 9 | BLOCK_PLACE | eid,x,y,z,state, dx,dy,dz | — | 設置キャンセル + その位置 S23・手 S2F |
| 10 | ENTITY_DAMAGE | eid, 1 プレイヤー/2 モブ, src, by, amount（, POST は被弾後の体力） | amount(4) | `attackEntityFrom` false（ダメージ・ノックバック・音なし） |
| 11 | ENTITY_DEATH | eid,1/2,x,y,z, data=種類 | —（POST のみ） | — |
| 12 | ENTITY_SPAWN | eid,x,y,z, data=種類 | — | そのモブはワールドに入らない |
| 13 | ITEM_USE | eid,手スロット,id,count,damage | — | 手スロット S2F |
| 14 | ITEM_DROP | eid,id,count,damage,全数（1） | — | 手スロット S2F |
| 15 | ITEM_PICKUP | eid,アイテム eid,id,count,damage | — | 拾わない |
| 16 | INV_CLICK | eid,window,slot,button,mode,action | — | S32 false + ウィンドウ全体再送（バニラ不一致の道） |
| 17 | CHUNK_LOAD | cx,cz, 新規作成（1） | —（POST のみ） | — |
| 18 | CHUNK_POPULATE | cx,cz | —（POST のみ, 装飾の後） | — |
| 19 | TICK_START | ティック | —（POST のみ） | — |
| 20 | TICK_END | ティック | —（POST のみ） | — |
| 21 | PROJECTILE_HIT | 矢 eid, 発射 eid, 被弾 eid(-1), bx,by,bz, 1 エンティティ/2 ブロック | — | 命中なし |
| 22 | EXPLOSION | 所有者 eid, x,y,z, size, grief | grief(5), list | 爆発全体なし（ダメージ・音・S27） |
| 23 | CMD_RUN | eid, 自コマンド番号, data=引数 | —（このモッドのみ） | — |
| 24 | CMD_COMPLETE | eid, 自コマンド番号, data=入力済み行 | `suggest` | — |
| 25 | NET_RECV | eid, data=バイト | —（このモッドのみ） | — |

`EXPLOSION.list` は破壊する位置のリストで、`set_list` は **元のリストの部分集合** のみを残します（grief 0 と異なり、エンティティへのダメージ・音はそのまま）。

### 順序・重複・予算（決定的）

- 順序：**priority 昇順 → モッド id 辞書順 → 登録順**。ファイル名・ロード順とは無関係です。
- 遮断されたイベントも後続のサブスクライバーに渡り続けます（`cancelled` フラグ）。後から `cancel(false)` で解除でき、**最後の状態** が決定します（Bukkit ルール）。
  POST は遮断できません（`cancel` = -1）。
- モッド呼び出し（フック・ティック・イベント）**の中で発生したイベントはその場では呼び出しません**：PRE はスキップし、POST のみをキューに入れ、
  外側の呼び出しが終わった後に順番に渡します（再入なし、キュー上限 `PENDING_MAX = 1024`）。
- 予算：v5 ルールのまま、モッドごとにティックウィンドウ 2 ms + トラップ・epoch 超過はそのモッドのみ下げます。加えて **種類ごと・モッドごとのティック上限**
  （`kind_cap_us`）: MOVE 500 µs、CHUNK_LOAD・CHUNK_POPULATE・INV_CLICK・ITEM_PICKUP・PROJECTILE_HIT 1000 µs、その他は 0（ティックウィンドウのみ）。
  上限を超えた種類は、そのティックの残りの間そのモッドには渡りません（`ev_skipped`）。
- 移動はバニラの `PlayerMoveEvent` 方式で **1/256 ブロック² または 10° を超えて動いた場合のみ** イベントを生成します（立ち止まっているクライアントがティックを枯渦させません）。

### ブロックされた事象が残す状態（バニラの拒否と同じ）

破壊 → ブロックそのまま・アイテムを落とさない・S23(+S35)・設置 → S23・手 S2F・捨てる/使う → 持ったスロット S2F・
移動 → S08 復帰・ダメージ → false・窓クリック → S32 false+全体再送・投射物 → 命中なし・
爆発 → 何も起きない（スロットリストだけ減らせば爆発は起きる）・拾う → 拾わない・スポーン → 世界に入りません。

## 3. `mc_net` — 同じモッドのクライアント側 ⇄ サーバー側（チャンネル `gesshoku:net`）

1 通信 = `u8 モッドid 長さ ‖ モッドid ‖ バイト`。1 通信 ≤ `NET_MAX = 32000` バイト（C17 バニラ 32767 上限から先頭を除いた分）。

- **サーバー → クライアント**：`send_to(eid, ptr, len)`（`eid -1` = v5 確認を済ませたこのディメンションの全プレイヤー）。プレイヤー・モッドごとに
  1 ティック 16 通信・256 KiB まで、溢れたら破棄。相手は v5 接続（`St::Ready`）を済ませた月蝕クライアントのみ。
- **クライアント → サーバー**：C17 `gesshoku:net` → サーバーがモッド id で検索して `NET_RECV` 事象。プレイヤー・モッドごとに 1 ティック 8 通信・64 KiB。
- **クライアント側**：`mc_net.send(ptr,len)` は v5 接続 Done の後でのみ開かれ（`NET_OPEN`）、1 秒 20 通信。受信すると export `mc_net_recv(ptr,len)`。
- サーバー事象側は `event` 関数の `kind::NET_RECV`、クライアント側はマクロ `net_recv = 関数`。

## 4. SDK(`mods-sdk`)

新しいモジュール `srvdata`・`srvevent`（kind 表・`Event::decode`）・`net`。`mc189_mod_v5!` の末尾に選択引数：

```rust
mc189_mod_v5!(id = "…", …, common = common,
    server_init = init,     // isrv のみ一度 — 購読・コマンド・エンチャント登録
    event = on_event,       // fn(&srvevent::Event) -> bool (true = 拒否)
    net_recv = on_packet);  // クライアント: fn(&[u8])
```

`mc_server_init` は `mc_common_init` の直後に isrv のみ呼びます（クライアントでは export のみ存在し呼ばれない）。

## 5. 例 `mods-examples/srv_showcase`

- `/home`・`/home set` — モッドコマンド登録・タブ補完（`/home s` → `set`）・`player_data`（f64 x,y,z）・バニラ `/tp`。
- 地域 TNT — ワールドスポーン ±24 ブロック内の `PrimedTnt` 爆発のブロックリストを `set_list` で空にします（爆発・エンティティダメージ・音はバニラ）。
- 吸血剣 `srv_showcase:leech_blade` — v5 アイテム + モッドエンチャント `srv_showcase:lifesteal`（最大 3）。
  `ENTITY_DAMAGE` POST で攻撃した側が持った剣の段階×ダメージ 25% を `heal_entity`。持った剣が吸血剣なら 2 段階を付与します。
- `/ping` — サーバー `send_to` "ping:N" → クライアント `net_recv` が "pong:N" → サーバー `NET_RECV` がチャットで往復報告。

## 6. テスト

- isrv 単体 `v5::v6_tests` 9 個：順序（priority→モッド id）、拒否/解除・POST キャンセル -1、拒否した破壊（S23 一度・ブロックそのまま）、
  爆発拒否/ブロック減らし、トラップ・種類上限、モッドコマンド・タブ補完・権限、mc_net 往復・上限、pdata 保存往復、購読なし。
- クライアント `mods::v6_tests` 5 個：NET_OPEN 前 -1、20 通信/秒・モッド id 先頭、gesshoku:net → mc_net_recv、
  サーバー専用 import トラップ（mc_srv_data・mc_srv_event・mc_net.send_to）、同じモッドからの send は実行可能。
- E2E `server/isrv/tests/v6_server.rs` 4 個（実 isrv + 47 プロトコルボット、25960~25963）: /home 保存・移動、
  地域 TNT 内/外（着火 80 ティック）、吸血剣回復+NBT、モッドパケット往復。
- 全体：isrv 423 lib + 全統合（green）、クライアント 832(+5 ignored)、SDK 0/5 ignored、`tools/mods-check.sh` 合格。
  v1~v5 登録ハッシュは v5 テスト全体合格により変わらないことを確認。

## 7. バンドル・ポリシー（v6a との連携）

- バンドル名：サーバー側 `server`（`mc_srv_data`・`mc_srv_event`・`mc_net.send_to`）、クライアント側 `mc_net` = `net`。
- ---- modgroups (11-26) ---- `v6::MODULES` に 3 つとも `server` として入れた（クライアントの `mc_net.send` も — グループ `net` は外部ネットワーク `mc_http` 用の予約で LEGACY の外なので、groups のない古いモッドがリンクを拒否されてしまう）。今はこの 3 つを使うと「使うもの」に server が入り、自動承認ではない（人間レビュー）。
- クライアント側リンカはサーバー専用 import を **トラップ** で埋めます。実際のポリシー検査（承認・allow-all・ハッシュリスト・機能別許可）は、
  v6a（`mc_v6`/ポリシー）のマージ後にこのバンドル名で接続する必要があります — このレーンではリンク拒否・トラップまでのみ行いました。

## 8. 未確認

- クリエイティブの破壊をモッドがブロックした際に S23 が二回（ヘルパー＋元のコード）送られることを、バニラ 1.8.9 クライアントで実測していません
  （重複 S23 は同じ値なので有害でないと見られますが、未確認です）。
- 爆発原因の種別名 `Bed` はバニラ `EntityList` の名前ではなく独自の名前です（PrimedTnt・MinecartTNT・Fireball・WitherSkull・
  EnderCrystal はバニラの名前です）。
- `exec` 出力の平文変換（`cmd_tr::plain`）がすべてのバニラメッセージで一致するかは、コマンドごとに確認していません。
- `tile_get` はタイル NBT をバニラ `writeToNBT` の形式で返しますが、タイルの種類によってバニラと欄の名前が異なるかは全数確認していません。
- `near` の半径 512・256 個の上限は ABI の決定値です（バニラ Bukkit getNearbyEntities と同じ値である根拠はありません）。
- ポリシー（v6a）の実際の拒否コードとの連携は未確認 — 上記 §7。
