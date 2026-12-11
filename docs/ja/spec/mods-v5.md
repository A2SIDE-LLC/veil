# mods v5 — 新ブロック・アイテム・モブ・ディメンション（Java モッド方式）· 計画書

状態：2026-11-06 **第 1 段階実装**（claude/v5, §10）· **第 2 段階静的ブロック実装**（claude/v5b, §11）。第 3 段階以降は計画のみ。shino 確定：**「Java のように行こう」** — Forge/Fabric のように**同じモッドがクライアントとサーバー両方で**動きます。
まず読むべきもの：`mods-roadmap.md`（§2 v5 行・§4 順序）、`mods-v4.md`（モジュール単位 add-only 規則）、`docs/state/rust-server.md`（isrv 現状）。

## 0. 決定事項と原則
- **同じ wasm を両側で。** モッドファイル 1 つ（`.wasm`）に共通・クライアント・サーバーのコードがすべて入っています。クライアント（mc189）とサーバー（isrv）が同じ wasmtime で同じファイルを開きます。
  シングルは内蔵 isrv が同じ mods フォルダーを開く → Forge の「統合サーバー」と同じ構造。
- **v5 コンテンツは isrv 専用。** Paper・バニラサーバーでは v5 モジュールがオフになり、v1〜v4（見えるものだけ）のモッドのみ動きます。Paper 橋プラグインは作らない
  （ItemsAdder 式のブロック状態借りは衝突形状を変えられず、v5 の目標に合わない）。どうしても必要になったらその時別途設計します。
- **サーバーが主人。** ブロックの動作・モブ AI・ドロップ・クラフト結果はサーバー（isrv）が決めます。クライアントは同じ定義で予測と描画のみ行います。
- **衝突・形状はコードではなくデータ。** ブロック状態ごとの衝突ボックスは登録時に出す表（AABB リスト）でのみ決めます。両側が同じ表を読むので、
  移動予測とサーバー判定がビット単位で一致します（アンチチート誤検知 0 の根拠）。
- **add-only。** `mc_abi = 5`。v1〜v4 のモッドはそのまま動きます。v5 機能は v4 と同様に**新しい import モジュール**として追加します。
- **名前ベース id。** すべての v5 ブロック・アイテム・エンティティ・ディメンションは `モッドid:名前`。数値 id はサーバーがワールドごとに割り当て、接続時にクライアントへ通知します。
  今後のマルチバージョン（1.13+ の名前体系）と同じ方向。
- v1〜v4 の境界はそのまま：パケット直接送信・自動入力・壁越し描画は禁止。プレイルールをクライアントだけで変えるのは従来どおり `mc_caps` のみ。

## 1. モッドバンドル構造
| 部分 | どこで動くか | 役割 |
|---|---|---|
| `mc_common_init`（export） | 両側 | 登録：ブロック・アイテム・エンティティ・ディメンション・レシピ・タグ。**両側の結果が一致しなければならない** — ホストが登録結果のハッシュを比較 |
| `mc_client_init`（export、あれば） | クライアントのみ | モデル・テクスチャ・アニメ・音・空/霧・GUI |
| `mc_server_init`（export、あれば） | isrv のみ | ブロックの動作、タイルエンティティ、モブ AI、ワールド生成フック、コマンド |
- クライアント側の import モジュールはクライアントでのみ、サーバー側の import モジュールは isrv でのみリンクする（Forge の `@SideOnly` の代わりにリンク段階で切り分ける）。
  サーバー import をクライアントコード経路から呼ぶとリンクがなくトラップ → そのモッドだけ停止。
- マニフェスト（`mc189-mod` セクション）に追加する欄：`side`（`both`・`client`・`server`、デフォルト `both`）、`requires`（他のモッド id・バージョン範囲）、`id_hint`（省略可能）。

## 2. 登録表と数値 id
- ブロック：プロトコル 47 のチャンクはマスごとに `id << 4 | meta`（u16）→ ブロック id 0..4095。バニラが使うのは 0..197。
  **v5 ブロックは 256..4095** からサーバーが割り当てます（バニラの空き 198..255 は使わない — 1.12 のブロック 198..255 と衝突しないため）。
  ブロックアイテム id = ブロック番号なので、**バニラアイテム id 256..=453（1.12.2 まで）・余裕 454..=511・レコード 2256..=2267 は飛ばす → 新ワールドの最初のブロックは 512**（§17）。
- アイテム：バニラアイテム id(i16)の空き範囲 **4096..31999** から割り当てます。ブロックアイテムはブロック id と同じ（バニラの規則）。
- エンティティ：S0F のモブ種類は u8 なので足りない → §5 の「運搬エンティティ」方式。
- ワールドごとに固定：初回登録時に割り当てた番号を `level.dat` の `Gesshoku.Registry`（名前→番号）として保存。次に開くときは同じ番号を再利用します。
  モッドが抜けてもそのブロックは**空欄ではなく「存在しないブロック」のプレースホルダー**として残し、データを保持します（Forge の missing mapping 処理）。再び入れれば復活します。
- 接続時：サーバーがプラグインチャンネル `gesshoku:reg` で（モッド一覧：id・バージョン・sha256）+（名前→番号の表）を送ります。クライアントは自分の登録結果をその番号へ再マッピングします。

## 3. 接続手順（Forge ハンドシェイクと同じ役割）
1. ログイン成功直後、クライアントが `REGISTER gesshoku:reg` を送る（クライアントブランド `gesshoku` は既に送信済み）。
2. サーバー → モッド一覧。クライアントは sha256 が同じファイルが mods フォルダー/キャッシュにあるか確認します。
3. なければ受け取る：
   - **月蝕署名付きモッド**：月蝕運営サーバー（非公開）から sha256 で直接受け取ります（署名確認 → キャッシュ）。確認なし。
   - **署名なしモッド**：サーバー（`gesshoku:modfetch`）から受け取るが、リソースパックと同様に**「このサーバーがモッド N 個を送信しています — 受け取る/拒否」**画面を出します。拒否すると接続が切れます。
   - wasm はサンドボックスなのでファイル・ネットワークがありません。それでも他人のコードなので、署名なしは必ず確認します。
   - **同じ id で sha256 が違う自分のモッド**（v5swap、2026-11-26 — バージョン番号が同じでも。例：作者が番号を上げずに再ビルド）：
     切断せず **この接続の間だけサーバー版に差し替えます**。サーバー版はないモッドと同じ経路（キャッシュ `<sha>.wasm` → 月蝕署名（確認なし）→
     受け取り/拒否画面）で取得します。受け取り画面には `id: 自分の版 X → サーバー版 Y に差し替え`（同じ番号なら `(同じバージョン番号、内容が違う)`）と別に表示され、
     拒否すると `モッドのバージョンがサーバーと異なります：id — 同じバージョン番号（X）ですが内容が違います。サーバー版の受け取りを拒否したので切断しました`
     （番号が違えば `id (サーバー Y、自分 X)`）で切断します。
     - 実装：サーバー版を読み込む `Host::add_session_mod` が同じ id の自分の版（有効・停止）を見つけるとその id を `swapped` に入れて `apply_gate` —
       ホストの `v6_decide` がポリシー判定の **前で** その id を `サーバー版使用中 …` の理由で停止欄（Held）に置きます（ポリシー・承認判定 `policy.rs` はそのまま、
       サーバー版も既存のセッションモッド判定・署名確認をそのまま通ります）。接続が終わると（`drop_session_mods` = 退出・切断・サーバー変更）サーバー版を下ろし、
       `swapped` を空にして `apply_gate` → 自分の版を再読み込み。モッドフォルダの wasm は触りません（自分の版を止めるときの設定保存は他の停止と同じ）。
     - モッド画面：そのモッドの横に「サーバー版使用中」（赤ではない）、「このサーバーで停止したモッド N 個」・接続通知カードには数えません。
     - サーバー（isrv）は変わりません：登録ハッシュが違えば切断するのはそのまま — クライアントがサーバー版に差し替えればハッシュが一致します。
4. 登録表を受け取り再マッピング → 合わなければ（`mc_common_init` のハッシュ不一致）切断して「モッドのバージョンがサーバーと異なります：xxx」と表示。
   （同じ sha で登録ハッシュだけ違う場合 — 差し替えるものがないのでそのまま切断します。）
5. 終わるとサーバーがチャンクの送信を始めます（登録表が先に来ないとチャンクの v5 番号を描画できない）。
- **バニラクライアントが v5 モッドのサーバーに来た場合**：サーバー設定 `v5.vanilla_clients = refuse|fallback`。デフォルト `refuse`（「このサーバーは月蝕クライアントが必要です」）。
  `fallback` ならブロックごとに登録時に記載した `fallback`（例：`minecraft:stone`）へ置き換えて送る — 衝突形状が変わる可能性があるため、そのサーバーの移動検査を緩めにします。

## 4. ブロック
| 項目（登録データ） | 意味 |
|---|---|
| `name` | `モッドid:名前` |
| `states` | 状態属性（最大 16 = meta 4 ビット）。例：`facing`（4）·`powered`（2） |
| `collision` | 状態ごとの AABB リスト（0..1 単位、最大 16 個）。空なら通過 |
| `outline` | 選択ボックス（なければ collision） |
| `hardness`·`resistance`·`tool`·`harvest_level` | 採掘時間（バニラの公式そのまま）·爆発耐性·ツール |
| `light`·`opacity`·`translucent` | 発光 0..15·遮光·半透明 |
| `sound` | バニラのサウンドグループ名またはモッドサウンド |
| `drops` | ドロップ表（データ）またはサーバーフック |
| `fallback` | バニラクライアント向け代替ブロック |
| `item_display` | （sbwengine）ブロックアイテムの display — `{"gui": {"rotation": [30,-135,0], "translation": [0,0,0], "scale": [0.3,0.3,0.3]}, "ground": …, "fixed": …}`（キー thirdperson・firstperson・head・gui・ground・fixed、与えたキーだけがバニラの石の display を上書き） |
- クライアント：モデル（ModelFileV1·bbmodel·glb — v4 と同じ読み込み）とテクスチャを**アトラス追加レイヤー**として（v4-render の残作業をここで完了）。チャンクメッシュに焼き込みます。
- サーバーフック（`mc_srv_block`）: `on_place`·`on_break`·`on_use`·`on_neighbor`·`random_tick`·`scheduled_tick`·`on_entity_inside`·レッドストーン強度入出力。
- タイルエンティティ：モッドが NBT を定め、isrv がチャンクとともに保存。クライアントへ送るものだけ `gesshoku:te` で。

## 5. アイテム・モブ・ディメンション
- **アイテム**：登録データ（最大スタック数·耐久度·ツール種別·食料値）+ サーバーフック（`on_use`·`on_hit_entity`·`on_use_on_block`）+ クライアントモデル·テクスチャ。
  レシピ·かまど·醸造はデータ（JSON）で登録 → isrv のバニラクラフトエンジンに追加。
- **モブ**：サーバーは「運搬エンティティ」（バニラの種類を 1 つ固定して使う、例：見えない防具立て）でスポーンし、`gesshoku:ent` で `エンティティ eid → モッドエンティティ名` を通知します。
  我々のクライアントは v4 `mc_anim` モデルで描画します。AI はサーバーフック（`mc_srv_ent`: tick·被ダメージ·死亡）で実装し、経路探索·視界·移動物理は isrv モブコードのヘルパーとして公開します。
  ヒットボックスは登録データ（幅·高さ）— 両側で同じ。
- **ディメンション**：プロトコル 47 のディメンション番号は -1·0·1 のみ → 新しいディメンションは 3 つのうちいずれかの空の種類で送り、`gesshoku:dim` で名前·空·霧·光曲線を通知します。
  ワールド生成フックは isrv-worldgen に接続します。

## 6. サーバー側サンドボックス（isrv）
- クライアントと同じ wasmtime 設定（epoch 打ち切り·メモリ上限）。加えて**ティックごとの時間予算**（モッドごとに既定 2 ms、超過すればそのティックの残りの呼び出しをスキップ、継続超過ならモッドを無効化 + サーバーログ）。
- モッドがトラップしてもそのモッドだけを停止し、世界は動き続けます。そのモッドのブロックはプレースホルダーのまま残ります（§2）。
- ファイル = ワールドフォルダー内の `gesshoku/<モッドid>/` のみ、ネットワークなし。

## 7. 段階
| 段階 | 内容 | 完了基準 |
|---|---|---|
| 0 | **isrv バニラ空白埋め**（2026-11-05 開始） | バニラサーバーとの差分機能表が空になるか「意図的除外」のみ残る |
| 1 | モッドバンドル·`mc_common_init`·登録表·`level.dat` 保存·接続手順·モッド受信画面 | 空登録モッドでシングル·マルチ接続、ハッシュ不一致切断のテスト |
| 2 | 静的ブロック（モデル·テクスチャレイヤー·衝突·採掘·ドロップ·光） | 衝突一致テスト（§8）合格、スクリーンショット |
| 3 | ブロック動作·タイルエンティティ·レッドストーン | 例：パイプ·機械 1 つ |
| 4 | アイテム·クラフト·かまど | 例：新しいツール·食料 |
| 5 | モブ（運搬エンティティ·AI フック·モデル） | 例：モブ 1 つ、保存往復 |
| 6 | ディメンション·空·ワールド生成フック | 例示ディメンション |
| 7 | SDK·ドキュメント·サンプルモッドバンドル、月蝕 署名受付 Web | mods-sdk 0.5 |

## 8. テスト
- **衝突一致**：同じモッドをクライアント物理（`src/physics`）と isrv `player_phys` に入れ、ランダム入力を数千ティック両方で回して位置がビット単位で一致するか。
- 登録表：モッド挿入・削除・再挿入後のセーブ往復 — 番号固定・プレースホルダ・データ保存。
- 接続：ハッシュ不一致・モッド不在（署名/無署名）・拒否・バニラクライアント refuse/fallback。
- サンドボックス：無限ループ・メモリ超過・トラップモッドが世界を止めないか。
- テストは 127.0.0.1 ローカルのみ。

## 9. 決めること（shino）
- 署名なしモッドの自動受信を完全に拒否するか（現在はしない：問い合わせて受信）。
- バニラクライアントのデフォルトを `refuse` のままにするか。
- モッドごとのサーバーティック予算のデフォルト値。
- デフォルトシングルサーバーをバニラ（Java）→ isrv に切り替えるタイミング（v5 をシングルで動かすには isrv である必要がある）。

## 10. 第一段階実装（2026-11-06, claude/v5）
### 場所
| 項目 | ファイル |
|---|---|
| 共通（クライアント・isrv）: マニフェスト v5 欄・版 範囲・登録ハッシュ・export 走査 | `server/isrv/src/v5/mod.rs`（`mc189_isrv::v5`） |
| 世界番号表 `level.dat` `Gesshoku.Registry` | `server/isrv/src/v5/table.rs` |
| 接続メッセージ `gesshoku:reg`・`gesshoku:modfetch` 形式 | `server/isrv/src/v5/wire.rs`（形式表はファイル冒頭） |
| isrv wasm 実行器（epoch・64 MiB・ティック予算・ファイル） | `server/isrv/src/v5/run.rs`（feature `mods`、デフォルト有効） |
| isrv 接続（ワールドオープン・接続手順・バニラ refuse・チャンク保留） | `server/isrv/src/v5/srv.rs`、`server.rs` 呼び出し数行、`Options.mods_dir`、`serve --mods フォルダー` |
| クライアントホスト（v5 リンカー・`mc_reg`・`mc_srv` トラップ・順序） | `src/mods/v5.rs`、`src/mods/host.rs`（`instantiate`、末尾の `impl Host` v5 窓口） |
| クライアント接続手順 | `src/v5_join.rs`、`src/pkt.rs`（`on_payload` 前の横取り）、`src/play.rs`（受信画面・切断理由）、`src/pkt_gui.rs` `ModPromptScreen` |
| シングル | `src/single.rs` `preferred_kind`・`v5_mods`、`src/single_rust.rs` `start` |
| SDK・例・検査 | `mods-sdk/src/reg.rs`・`srv.rs`・`mc189_mod_v5!`、`mods-examples/reg_empty`、`tools/mods-check.sh` |

### import 表（第一段階）
| モジュール | 関数（I=i32） | 場所 | 意味 |
|---|---|---|---|
| `mc_reg` | `block(II)->I`・`item(II)->I` | 両側、`mc_common_init` 内のみ（外は -1） | 名前 `[a-z0-9_./]{1,64}` を登録、返り値 = このモッド内の順番 |
| `mc_srv` | `log(II)->I`・`file_read(IIII)->I`・`file_write(IIII)->I` | isrv のみ（クライアントはトラップ） | ログ（ティックごとに 16 行）、`gesshoku/<モッドid>/` 内のファイル（各欄 `[a-z0-9_.-]`、深さ 4、4 MiB） |
export: `mc_abi`（=5）・`memory`・`mc_alloc`・`mc_common_init` が必須、`mc_client_init`・`mc_server_init`・`mc_server_tick`・`mc_init` は任意。
サーバーではクライアントモジュール（`mc`・`mc_fx`・`mc_anim`・`mc_render`・`mc_caps`）を、クライアントでは `mc_srv` をトラップとしてリンクします。その他のモジュール・名前はロード失敗。

### 計画書との相違点・決定事項
- **月蝕クライアントの認識**：計画書は「クライアントブランド gesshoku はすでに送信済み」としたが、我々のクライアントブランドは `vanilla` です（net.rs、変更せず）。
  代わりにサーバーが S3F `REGISTER gesshoku:reg\0gesshoku:modfetch` を送ると、我々のクライアントが C17 `REGISTER` で応答します。
  200 ティック（10 秒）以内に応答がなければバニラクライアントと判断して `refuse`。`fallback` はプレースホルダのみ — ログを残し refuse と同様に切断します。
- **順序**：サーバーは join をそのまま（S01・ブランド・位置・インベントリ …）送り、その末尾に REGISTER + Hello。**チャンクのみ** Ready まで保留する
  （`PlayerV5::holds_chunks`）。登録表は最初のチャンクより必ず先に送ります（テスト）。
- **Ready にハッシュ**：クライアントは Ready にモッドごとの登録ハッシュを載せて送り、サーバーが再照合します（不一致ならサーバーも切断）。メッセージは両方
  「モッド版がサーバーと異なります：id」。クライアントは **同じ id・異なる sha256** のモッドがあれば受信せず即座に切断します（版表示を添える）。
- **requires**: `{"id": "版範囲"}` オブジェクトまたは `["id", "id@範囲"]` 配列。範囲は `>=1.0,<2`・`^1.2`・`=1.0`・`*`。満たせない場合はそのモッドのみロード失敗（連鎖として）。
- **id_hint**: `{"名前": 番号}` — 初めて番号を割り当てる際、その番号が空欄で範囲内なら使います。すでに割り当て済みの番号は変更しません。
- **番号表の保存形式**：`Data.Gesshoku.Registry` の一つのコンパウンド `{"モッドid:名前": Int}`。ブロック（256..4095）・アイテム（4096..31999）の範囲が重ならないため
  種別は番号で分かります。表が空で元のキーが存在しなかったワールドでは書き込みません（バニラワールドの level.dat をそのまま）。
- **プレースホルダ**：モッドが欠けた番号は表から削除せず（Hello に `missing` 表示）、チャンクのその欄は番号のまま残します。
  番号表のあるワールドのみチャンク読み込みで 256..4095 を保護し（`World.v5_keep`）、ないワールドは従来通り空気で消します（ビットそのまま — テスト）。
- **ティック予算**：モッドごとに `mc_server_tick` 一回の時間が 2 ms(`v5.tick_budget_ms`)を超えたティックが 20 回続けば停止します。無限ループは
  epoch デッドライン（6 ms、予算×3 の大きい方）で打ち切られ、即座に停止します。第一段階ではティックごとの呼び出しは一つだけなので「そのティックの残り呼び出しスキップ」は該当なし。
  停止したモッドも登録は残り、接続リスト・番号表にそのまま（ブロックデータ保存）。
- **署名モッドの受信**：サーバーはモッドの隣の `<wasm>.sig`（またはマニフェスト `sig`）を Hello に載せて渡し、クライアントが `caps::verify_mod_sig` で
  信頼する鍵で再確認します（サーバーの言葉を信用しない）。第一段階では eklise の代わりに `MC189RS_V5_SIGNED_SRC` フォルダーの `<sha256>.wasm` のみ参照 —
  なければ署名なしモッドと同様に問い合わせます。受信済みモッドのキャッシュ `~/.cache/mc189rs/v5mods/<sha256>.wasm`（読み込み時に sha を再確認）。
- **受信モッド**：モッドフォルダーには入れず、その接続中のみロードする（`Host::add_session_mod`、退出すれば停止、設定ファイルには残さない）。
- **シングル**：`MC189RS_SERVER_KIND` を選択しておらず、モッドフォルダーに v5 モッドがあれば isrv で開きます（§9 の「デフォルトシングルサーバー」決定を v5 モッドがある場合のみ前倒し）。
  直接 java/paper を選ぶと v5 無効ログ。内蔵 isrv はクライアントと同じ mods フォルダー（`mods_dir()`）を開きます。
- **side = server** モッドはクライアントでロードせず（モッド画面に「サーバー専用」の失敗として表示）、Hello リストにも入れません（番号は割り当てられる）。
- 受信画面の文言：「このサーバーはモッド N 個を送信します」+ 説明 + リスト（5 行、超過分は「他 N 個」）+「受信」「拒否」（Esc = 拒否）。見た目はバニラ GuiYesNo(awy)。

### テスト（すべて 127.0.0.1）
- isrv `tests/v5.rs`（25990~25995）: マルチ接続・レジストリがチャンクより先・Ready 前チャンクなし / ハッシュ不一致切断 / バニラ refuse・v5 なしサーバーそのまま /
  署名なしモッド受信（断片組み立て・sha）・拒否切断 / 削除・別モッド・再投入の保存往復（番号固定・プレースホルダ・スロット保持・番号札がなければ従来どおり消去）/
  トラップ・無限ループのモッドがあってもティック継続。`v5::run` 単体：ロード拒否規則・トラップ・無限ループ・クライアント import トラップ・予算 20 ティック・ファイルパス。
- クライアント `src/mods/v5_tests.rs`（25996~25998）: クライアントホストと isrv ランナーのレジストリハッシュ一致（テストモッド・`reg_empty` 例）、ロード規則
  （mc_init 選択・abi 4 拒否・`mc_srv` をクライアントパスから呼ぶとそのモッドのみ失敗・side=server）、接続手順(同一モッド・版違い・受信/拒否・破損・キャッシュ・
  月蝕 署名（テスト用新キー）・他人のキー署名は問い合わせ)、実 net コード + 同一プロセス isrv（single_rust::options パス）通し 4 件。
- ヘッドレス実バイナリ（serve 25999 + `mc189 play --headless`）: 受信 → 受け取り → Ready → チャンク 1369、拒否 →「モッド受信を拒否しました」、
  同一 id 別ファイル →「モッドの版がサーバーと異なります：reg_empty（サーバー 1.0.0、自分のもの 1.0.0）」。

### 未確認
- タイトル → シングルプレイ画面パス（同一プロセス isrv + 同一 mods フォルダー）は画面上で未確認 — SHOTS-TODO「シングルで v5 モッド」。同じパスをテストでは `single_rust::options` で模擬しました。
- 受信画面の絵（SHOTS-TODO「モッド受信画面」）。
- チャンクに v5 番号（256+）スロットが実際にある場合の自クライアント描画・物理：第 1 段階ではブロックを置く手段がなく未確認。isrv 側はテーブルが `id & 255` で
  読むため v5 スロットがバニラブロック（id&255）のように振る舞いうる — 第 2 段階で v5 ブロック固有の行（衝突・光・硬さ）を追加する際に一緒に直すこと。
- 実 eklise 署名の受信（なし、場所のみ）。

## 11. 第 2 段階実装 — 静的ブロック（2026-11-06, claude/v5b）
### 場所
- isrv: `server/isrv/src/v5/block.rs`（定義 JSON 読み込み・正規バイト・ボックス・ツールテーブル・ドロップ・設置 meta・`BlockSet`・スレッドごとのインストール）、
  `block.rs`（row/item が 256 以上なら v5 行または `UNKNOWN`）、`mob/blocks.rs`（衝突 v5 分岐 — isrv 物理はプレイヤーもこの一つ）、`dig.rs`・`drops.rs`・
  `place.rs`・`cmd_build.rs`・`cmd_item.rs`・`cmd_tr.rs`（give メッセージ名）・`proto.rs`（名前空間ありの名前に `minecraft:` を付けない）・`server.rs`（インストール）。
- クライアント：`src/v5_blocks.rs`（接続 Done 後にインストール・メッシャーテーブルパッチ・形状ベイク・ブロックアイテムモデル）、`src/mods/v5.rs`（`mc_block.model`・`mc_reg.block_def` リンク）、
  `src/physics/blocks.rs`（衝突 v5 分岐）、`src/mod_render.rs`（block_variant 先頭に v5 分岐）、`src/assets.rs`（`push_layer_png`、load 終了時に v5 レイヤー・アイテムモデル）、
  `src/item.rs`（model_name・display_name v5 分岐）、`src/play.rs`（`v5_enter`・採掘回数）、`src/pkt.rs`（`v5_done`）、`src/sound.rs`。
- SDK: `mods-sdk/src/reg.rs` `block_def(json)`、`mods-sdk/src/block.rs` `model(name, meta, model, tex)`、`mc189_mod_v5!` に `client = 関数` スロット。
- 例：`mods-examples/blocks_basic` — `ledge`（状態 8: 向き 4 × 上/下半スラブ + 背もたれ、facing4_half、ツルハシ等級 0）・`moon_lamp`（光 15、glass の音）。

### ブロック定義 JSON（`mc_reg.block_def`、最大 64 KiB）
| スロット | 既定 | 意味 |
|---|---|---|
| `name` | （必須） | モッド内の名前 `[a-z0-9_./]{1,64}` |
| `states` | 1 | 1..16 (meta) |
| `collision` | 満杯ボックス | ボックスリスト `[[x0,y0,z0,x1,y1,z1], …]`（全状態）または `{"meta": リスト, …}`（欠けている状態は満杯ボックス）。0..1、16 個まで。空リスト = 通過 |
| `outline` | collision を包むボックス | ボックス 1 個（全状態）または `{"meta": ボックス}` |
| `hardness`・`resistance` | 1.5・hardness×5 | -1 = 破壊不能 |
| `push` | normal | （engfix）ピストンへの反応 normal・destroy・block（バニラ Material mobility）。normal なら正規バイト列はそのまま |
| `fire_spread`・`flammability` | 0・0 | （engfix）バニラ BlockFire setFireInfo の値。フック `caught_fire`（ev 10）= 火に焼かれて消える |
| `tool`・`harvest_level` | pickaxe・-1 | pickaxe/axe/shovel/sword/shears/none、harvest_level -1..3（-1 = 素手でもドロップ） |
| `light`・`opacity`・`translucent` | 0・（満杯ボックスで不透明なら 255、さもなくば 0）・false | |
| `sound` | stone | バニラサウンドグループ名（stone/wood/gravel/grass/metal/glass/cloth/sand/snow/ladder/anvil/slime） |
| `place` | fixed | fixed · facing4 · half · facing4_half |
| `drops` | `[{"item":"self"}]` | `{"item": "self"/"minecraft:名前"/"モッドid:名前", "count": N または [最小,最大], "meta", "chance"}` 8 行まで。harvest_level を満たせない場合はドロップなし |
| `fallback` | なし | 場所のみ（バニラクライアント代替はまだしない） |
- 正規バイト（`canon`）はレジストリハッシュ `blocks-v2` スロットに入り、両側が同じ定義かを接続時に照合します。`mc_reg.block(name)` は上記の既定値による定義。

### import テーブル（2 段階追加）
| モジュール | 関数 | どこで | 意味 |
|---|---|---|---|
| `mc_reg` | `block_def(II)->I` | 両側、`mc_common_init` 内 | JSON 定義でブロック登録、番号（失敗 -1） |
| `mc_block` | `model(IIIIIII)->I` | クラ `mc_client_init` 内（サーバーはトラップ） | （名前、meta または -1、モデルファイル、テクスチャファイル）— ファイルは `mc189_res!` バンドルから。1 = 成功 |
| `mc_block` | `res_put(IIII)->I` | クラ `mc_client_init` 内（サーバーはトラップ） | ---- rtmorig ----（名前、PNG バイト列）— このモッドのリソースバンドルの PNG 1 つをこの実行の間だけ差し替えるか追加（ユーザーのパックから読んだ元の画像）。`model` より先に。0 = 成功（docs/ko/spec/rtm-orig.md） |

### 計画書と違う点・決めたこと
- **ブロック番号はバニラアイテム id を飛ばす**：ブロックアイテム id = ブロック id なので 256..=431・2256..=2267 は使いません。最初のブロックは **432**（1 段階期待値 256 → 432 に修正）。
  → 11-15 §17 で 1.12.2 アイテムまで飛ばすよう **512** に修正（432.. は 1.12 の後韻・スペクトル矢・盾…と重なった）。
- **isrv `& 255` 修正**：256 以上は v5 行、バンドルがないか抜けている番号は `UNKNOWN`（空気のように、known=false）。クラメッシャーは v5 raw を返す RawInfo コピーから修正します。
- **プレースホルダー**（モッドが抜けている番号）：満タンのブロック・破壊不可・ドロップなし・石の形に抜けたテクスチャ。計画書は「存在しないブロック」の絵だけを言っていました。
- **隣接依存ブロック**（フェンス・板ガラス・レッドストーンダストなどバニラの隣接形状）は v5 ブロックを空気と見なします — 第 3 段階のフックで対応します。
- **破壊オーバーレイ**は満タン形状のまま。
- **シルクタッチ・幸運**は v5 ドロップにまだ入っていません。
- **fallback**: 場所だけ（バニラクラが接続すれば 1 段階のように refuse）。
- **ブロックアイテムの絵**：ブロック形状（meta 0）をバニラの石アイテムの display 変換でアイテムモデルに追加。名前は翻訳表がないので `モッドid:名前` のまま（クラのツールチップ・サーバー give メッセージ）。
- サンプルテクスチャ（`ledge.png` 64×48・`lamp.png`）は UV をピクセル単位で合わせるため python で直接描いた（menimg ではない）。

### テスト（すべて 127.0.0.1）
- isrv `v5::block` 単体 7 個、`dig::tests::v5_블록_캐기_시간_드롭_빛`（相対硬さ・遅い破壊 5 ティック・ドロップ・素手空ドロップ・名前検索・設置 meta・光 15/14/13・解除後 known=false）、`tests/v5.rs` 6 個。
- クラ `v5_phys_tests`: **衝突一致** — 同じ `blocks_basic` 定義をクラ Host と isrv Runner に載せて登録ハッシュが同じか確認した後、48×48 の野原（16% ledge 8 状態・4% lamp）で
  シード 4 個 × 1500 ティックのランダム入力（ジャンプ・方向 8〜20 ティック保持）をクラ `physics::Player` と isrv `mob::phys::Body` で回し、位置・速度ビット・着地・衝突が毎ティック同じか確認
  （v5 ブロックに触れたティック 1182/6000）。**対照群**：サーバー側のバンドルを外すと裂けます。**光**：クラ relight で lamp 15・隣接 14・13。
- ヘッドレス E2E（unshare -rn、serve 25990 + `mc189 play --headless`、`MC189RS_V5_AUTO=accept`）: サーバーからモッドを受信 → 番号表 432/433 → `/setblock blocks_basic:ledge N`・`moon_lamp`・`/give` 成功、
  画像で 8 状態の形・テクスチャ・ランプのブロック光（F3 `7 block` = 15 − 距離 8）を確認。画像は `.scratch/v5b-*.png`（コミットしない）。

### 未確認
- ウィンドウでの：選択ボックス形状、掘る音・破壊片、手に持ったブロックアイテム 3D、インベントリツールチップ — SHOTS-TODO「mods v5 2 段階」。
- 実際のプレイヤーがサーバーで v5 ブロックを設置・採掘する最後まで（パケット経路）はヘッドレスでしない — isrv 単体テスト（place/dig）と /setblock のみ。
- 保存往復：v5 ブロックのチャンクへの保存・再読み込みは 1 段階テスト（番号固定・チャンク保存）に期待し、2 段階ブロックとして別途回し直しません。
- glb・bbmodel ブロック形状はコードだけでサンプル・テストなし（ModelFileV1 のみテスト）。

### 他のレーンと重なるファイル
- perf レーン（レンダ・チャンクメッシング）: `src/mod_render.rs`（block_variant 先頭 4 行）、`src/assets.rs`（load 末尾・`push_layer_png`）、`src/play.rs`（apply_packs 内 1 行・v5_enter）、`src/physics/blocks.rs`（add_boxes 先頭）。
  `src/mesh.rs`・`src/render.rs`・`src/net.rs`・relay は触りません。

## 12. 3 段階実装 — ブロック動作・タイルエンティティ・レッドストーン（2026-11-06、claude/v5c）
### どこに
- isrv: `server/isrv/src/v5/logic.rs`（フック呼び出し [`fire`]・順番待ち・タイルエンティティ・電力/コンパレータ値読み取り・`block_changed`）、
  `v5/srvblock.rs`（import モジュール `mc_srv_block`、feature `mods`）、`v5/run.rs`（`mc_block_hook` export・`call_hook`・`tick_with`・予算ウィンドウ）、
  `v5/block.rs`（定義チャンク `hooks`・`power_source`・`comparator`・`tile`、`hook` 番号、`neighbor_full`）、`v5/srv.rs`（`owner` 表・`pending`・`busy`）、
  `v5/logic_tests.rs`（単体）、`tests/v5_logic.rs`（本物のサーバー + ボット）、`v5/testkit.rs` `example_wasm`（サンプルをテスト時にビルド）。
- バニラの位置に差し込んだ v5 分岐（すべて `---- mods v5 3단계 ----` コメント、v5 ブロックがなければ素通り）:
  `tick.rs`（set_block・set_block_quiet の breakBlock/onBlockAdded、neighbor_changed、world_tick 予約ティック、place の onBlockActivated・onBlockPlacedBy、
  break_block の onBlockHarvested）、`redstone.rs`（update_consumer）、`redstone_power.rs`（can_provide_power・weak_power・strong_power_from）、
  `redstone_diode.rs`（has_override・override_value）、`randtick.rs`（ticks_randomly・random_tick）、`player_env.rs`（after_move doBlockCollisions）、
  `tileticks.rs`（v5 名前の書き込み・読み取り）、`tile.rs`（remove が v5 タイルを残す・チャンク送信時 `gesshoku:te`）、`mob/blocks.rs`（フェンス・壁・板ガラス）。
- クラ：`src/mods/v5.rs`（`mc_srv_block` トラップリンク・`decode_te`）、`src/mods/host.rs` `v5_te`（→ `mc_client_te`）、`src/mods/mod.rs` `v5_te`、
  `src/pkt.rs`（on_payload `gesshoku:te`）、`src/physics/blocks.rs`（フェンス・壁・板ガラス）、`src/v5_blocks.rs`（透明な満タンチャンク `mat_solid` オフ）。
- SDK: `mods-sdk/src/srvblock.rs`、`mc189_mod_v5!` に `block_hook = 関数`・`client_te = 関数`。`tools/mods-check.sh` に `mc_srv_block` 表。
- サンプル：`mods-examples/blocks_logic` — `lamp`/`lamp_lit`・`dial`・`counter`・`breaker`（テクスチャ 16×16 は python で直接描いた）。

### 定義 JSON の欄（ステップ 3 追加）
| 欄 | 既定 | 意味 |
|---|---|---|
| `hooks` | `[]` | 受け取るイベント名：`added`·`removed`·`use`·`neighbor`·`random_tick`·`scheduled_tick`·`entity_inside`·`placed_by`·`harvested` |
| `power_source` | false | バニラの canProvidePower — レッドストーンダストが付着し、満欄でも normal cube ではありません（電力がブロックを越えて通らない）。出力は `power_out` 値 |
| `comparator` | false | バニラの hasComparatorInputOverride — コンパレータが `comparator_out` 値を読む |
| `tile` | false | タイルエンティティ（`te_set`·`te_sync` を許可） |
- 4 つすべて空なら正規バイトはステップ 2 と同じです（ステップ 2 のブロック・登録ハッシュのまま）。1 つでもあれば末尾に `logic-v3` ‖ hooks u16be ‖ フラグ u8。

### フック（export `mc_block_hook(ev, blk, x, y, z, meta, a, b) -> i32`、任意）
| ev | 名前 | バニラ | a / b | 呼び出し箇所 |
|---|---|---|---|---|
| 1 | added | afh.c onBlockAdded | 旧状態 | tick::set_block·set_block_quiet（ブロックの**種類**が変わるとき、隣接通知の前 — バニラ Chunk.setBlockState） |
| 2 | removed | afh.b breakBlock | 新状態 | 同じ箇所、その直後 v5 タイル削除（BlockContainer.breakBlock） |
| 3 | use | afh.a onBlockActivated | プレイヤー eid / 押した面 | tick::place、スニーク・素手ルールそのまま、バニラ activate の前。1 なら設置しない |
| 4 | neighbor | afh.a onNeighborBlockChange | 0 | tick::neighbor_changed + redstone::update_consumer（ダスト・ソース両方の周囲） |
| 5 | random_tick | afh.b randomTick | | randtick（セクション `ticks` 数にも計上） |
| 6 | scheduled_tick | afh.b updateTick | | world_tick 予約ティック(その欄ブロック = 予約したブロックのときのみ、le.a(boolean)) |
| 7 | entity_inside | afh.a onEntityCollidedWithBlock | eid | player_env::after_move（pk.Q, 0.001 縮小したボックス）— **プレイヤーのみ** |
| 8 | placed_by | afh.a onBlockPlacedBy | eid / 面 | tick::place の set_block の直後 |
| 9 | harvested | afh.a onBlockHarvested | eid | tick::break_block、破壊の直前 |
- `blk` = そのモッドが `reg::block_def` で受け取った通し番号。返り値は use だけ参照します。
- **重なった呼び出し**：フック内でワールドを変更して別の v5 フックが起きた場合（同じ wasm の再入は不可）、キューに入れて外側のフックが終わった後に順に呼びます。
  バニラ側ブロックの反応（ダスト・ピストンなど）はその場ですぐ実行 — 順序がバニラと異なるのは v5→v5 の連鎖だけ。外側呼び出し 1 回あたり最大 1024 個（超えた分は破棄してログ）。
- 予算・トラップ：ステップ 1 のルールそのまま。予算ウィンドウ = 前回の `mc_server_tick` から今回までのフック + ティック呼び出し。ウィンドウ内で 2 ms を使い切ると残りのフックはスキップ（0）、
  ウィンドウが溢れたティックが 20 回続くと降格。1 呼び出しが 6 ms(epoch)を超えた場合・トラップした場合は即降格 — ブロックはワールドにそのまま残り、フックだけ動きません。

### import `mc_srv_block`（isrv のみ — クライアントはトラップ。フック・`mc_server_tick` 内でのみサーバーを参照でき、外では -1）
| 関数 | 意味 |
|---|---|
| `get(x,y,z)->I` · `set(x,y,z,raw)->I` · `set_quiet(x,y,z,raw)->I` | 状態 raw 読み取り / setBlockState 3（隣接通知）/ 2（通知なし）。バニラ表にある状態・生きている v5 状態のみ |
| `schedule(x,y,z,delay,prio)->I` | その欄の現在ブロックに予約ティック（updateBlockTick、prio −3..3）— TileTicks として保存 |
| `powered(x,y,z)` · `power_in(x,y,z)` · `side_power(x,y,z,side)` | adm.z isBlockPowered · adm.A 六面の最大 · adm.c(pos.offset(side), side) |
| `power_out(x,y,z,weak,strong,mask)` | 面別出力（mask ビット k = cq の k 側の欄へ）。変わったら notify（箇所）+ 強電力が変わった面の欄 notify + ダスト更新 |
| `comparator_out(x,y,z,v)` | コンパレータ値 0..15、変わったら updateComparatorOutputLevel |
| `te_get(x,y,z,ptr,cap)->len` · `te_set(x,y,z,ptr,len)` · `te_sync(x,y,z,ptr,len)` | タイルサーバーバイト（64 KiB）/ クライアントバイト（30 KiB、即送信） |
| `sound(x,y,z f32, 名前, vol, pitch)` · `particle(id, x,y,z, dx,dy,dz, speed, count)` | S29 / S2A（粒子 0..41、データが付く 36..38 を除く、距離² 256） |
| `drop_item(x,y,z f32, item, count, meta)` · `break_block(x,y,z,drop)` | spawnAsEntity / destroyBlock（破壊不能ブロックは -1） |
| `entity(eid, ptr)` | 32 バイト：種類 i32（1 プレイヤー 2 モブ 3 アイテムなど）·0·x·y·z f64 — それ以外は渡しません |
| `rand(n)` · `time()->i64` · `num(名前 ptr,len)` | ワールド乱数（isrv の無作為ティックと同じ JRand）/ ワールド時刻 / 自分のブロック名 → このワールドの番号 |

### タイルエンティティ
- チャンク `TileEntities` の 1 行 `{id:"gesshoku:te", x,y,z, B: ブロック名, D: サーバーバイト, K: クライアントバイト, W·S: 面別 弱・強 6バイト, C: コンパレーター}`。
  isrv のチャンク保存・読み込みがそのまま持ち運びます。B がそのマスのブロックと異なる場合は存在しないものとして扱います（ブロックが別の物に変わった残骸）。書き込む際は空にして新規作成します。
- `tile::remove`（バニラタイルの削除）は v5 タイルを残し、ブロックの種類が変わった後の removed フックの後に削除する — フックが最後の値を読めるようにするため。
- クライアント：S3F `gesshoku:te` = x·y·z i32be ‖ ブロック名（u16be+utf8）‖ K。`te_sync` 時に v5 の確認を終えたプレイヤー全員へ、チャンク送信時はそのチャンクのものを送ります。
  クライアントはそのブロックモッドの export `mc_client_te(blk, x, y, z, ptr, len)` を呼び出します（なければ破棄、トラップすればそのモッドのみアンロード）。
- **チェスト式インベントリ（設計のみ、今回は実施しない）**: isrv `container::tiles` の Tile 種別に `V5 { slots: N }` を追加し、定義マス `inventory: {slots, title}` →
  右クリック（use が 0 を返した場合）で isrv がバニラチェスト画面（S2D `minecraft:chest`、9 の倍数）を開き、スロットをそのまま扱います（C0E のクリック規則は isrv のチェストコード）。
  保存は同じタイル行にバニラ `Items` リストとして行い、コンパレーター値はバニラ calcRedstoneFromInventory。モッドには `inv_get/inv_set(x,y,z,slot)` import と
  `inventory_changed` フック。ホッパー・ドロッパーが入出力するのもバニラ IInventory 経路に組み込めばよい — パイプはこの上に作ります。

### サンプル `blocks_logic`（末尾時点の「パイプ・機械ひとつ」）
- （a）`lamp`/`lamp_lit`: バニラ ajr BlockRedstoneLight をそのまま — 2 ブロック（光 0/15）、onBlockAdded・onNeighborBlockChange で点灯は即時（set_quiet = flag 2）、
  消灯は予約ティック 4 → updateTick でまだ消えていれば消します。点灯ランプのドロップは消灯ランプ。
- （b）`dial`: 右クリックごとに状態 0→3→0、状態×5 の弱電力を全ての面へ（`power_source`）、レバーの音。
- （c）`counter`: タイルに u32、予約ティック 20 ごとに +1、コンパレーター値 = 値 % 16、`te_sync` でクライアントへ、右クリック = 0。
- （d）`breaker`（機械）: バニラ agg のディスペンサー信号規則 — isBlockPowered（自位置または上）が立ち上がったら triggered(bit 4) を立てて予約ティック 4、その際に前方マスを destroyBlock。
  アイテムパイプは上述チェスト式インベントリ設計の後回し（アイテムエンティティ取得・コンテナ import が必要）。

### 第 2 段階の残り対応
- **フェンス・塀・板ガラス ↔ v5**: バニラ agt/akn canConnectTo(`material.isOpaque && isFullCube`)、aiq canPaneConnectToBlock(`isFullBlock`) — v5 はいずれも
  `opaque_cube()`（満杯マスで不透明）。isrv・クライアント物理 add_boxes とクライアントメッシャー（RawInfo: 満杯不透明 v5 は石コピー、透明満杯マスは `mat_solid` 無効）も同じ規則。
- **保存往復**：単体（チャンク保存後に空へ、再読み込み — ブロック・タイル D・TileTicks `blocks_logic:counter`）と最後まで（サーバー終了後に再起動 — 番号・ダイヤル状態・カウンター値が引き継がれる）。
- **プレイヤーパケットフロー**：ボットが C10 クリエイティブマス → C08 設置 → C08 右クリック（use）→ `/gamemode 0` → C07 0・2 破壊（素手 9 ティック）→ 落下エンティティ、クリエイティブ C07 0 即時破壊。

### 計画書からの変更点・決定事項
- フックは import ではなく **export 一つ**(`mc_block_hook`) — isrv が呼び出す側であるため。サーバーが提供する側が import モジュール `mc_srv_block`。
- レッドストーン出力はコールバック（バニラ getWeakPower）ではなく **書き込んでおいた値** です。パウダー更新内で wasm を再呼び出ししないため。そのため出力が周囲の状況に応じて
  その場で変わるブロック（バニラパウダーのように）は、モッドが neighbor フックで再計算して `power_out` しなければなりません。
- 重なった v5 フックは直列化（前述）。バニラブロックはそのまま即時。
- `entity_inside` はプレイヤーのみ（モブ・アイテムエンティティの doBlockCollisions 経路は未対応）。
- `neighbor` の a（通知元ブロック）は isrv neighbor_changed が発生源を知らないため常に 0。
- バニラクライアント `fallback` は依然として位置のみ。

### テスト（すべて 127.0.0.1）
- isrv `v5::logic_tests` 8 件：ランプ（バニラレバー → v5 ランプ・バニラランプとティック毎に同じ点灯/消灯列、消灯中の再点灯、電源の隣に設置、光 15→14）・
  ダイヤル（バニラパウダー強度 = 状態×5、バニラピストンの押し出し/引き込み）・カウンター（20 ティック毎、バニラコンパレーター出力、17%16、右クリック 0、保存往復、破壊時はタイル削除）・
  破壊機械（バニラレッドストーンブロック、4 ティック遅延、落下、再破壊しない、triggered 解除）・フェンス 85・鉄格子 101・塀 139 ↔ 満杯/透明/半マス v5（対照群 石・空気）・
  トラップ・無限ループフック（そのモッドのみ、500 ms 以内）・互いに起こし合うブロック連鎖（遮断、ワールド継続）・フック外 -1。
- isrv `tests/v5_logic.rs`（25980·25981）: 上述「プレイヤーパケットフロー」+ サーバー再起動。
- クライアント `v5_tests::v5_3단계_블록_동작_모드_클라`: サンプルがクライアントにロードされる（外見 8）・登録ハッシュが isrv と一致・`mc_client_te` の受け渡し・トラップ時はそのモッドのみ・クライアント経路で `mc_srv_block` を呼ぶと失敗。
- 全体：isrv `cargo test --release`（unshare -rn）合格 502・失敗 0（38 バンドル）・クライアント `cargo test --release --bin mc189` 813 合格
  (サンプル wasm を `target/mod-examples` に事前ビルドする必要があるテスト 3 件はビルド後に合格、`sound::tests::ticker_switches_menu_game` は初回のみ失敗し
  再実行すると合格 — このレーンが触っていないファイル、時間のかかるテストと判断)・mods-sdk 19 合格・`tools/mods-check.sh` 合格。
- ヘッドレス E2E（unshare -rn、serve 25982 + `mc189 play --headless --still`、`MC189RS_V5_AUTO=accept`、`/setblock` でシーン構築）: スクリーンショット `.scratch/v5c-scene.png`（コミットしない）。
  見えるもの — バニラレバー両隣のバニラランプ・v5 ランプ両方点灯、電源のない v5 ランプは消灯（隣パウダー消灯）、v5 ダイヤル（状態 2）の隣のバニラパウダー点灯・バニラ粘着ピストンが
  石を押してアームが伸びる、カウンター前のバニラコンパレーター・パウダー点灯、フェンス・鉄格子が v5 ブロック側に接続。クライアントログ `gesshoku:te 38 バイト → モード 1`（カウンター数値毎秒）。
  サーバー `/testforblock` でピストンヘッド・押し出された石の位置を確認。注意：シーン構築時にピストンの前のブロックをピストンより遅く設置すると、ピストンが先に空きマスへ押し出して
  ヘッドが塞がれます（バニラと同じ挙動、バグではない）。
- 未確認（窓）: パウダーが v5 電源側に「接続した見た目」で描画されるか（クライアントメッシャー mesh.rs は perf レーンのファイルのため触らない — スクリーンショットでダイヤル隣のパウダーは点の見た目）、
  音（クリック）、カウンター数値の描画（サンプルは値を受け取るのみ）— SHOTS-TODO「mods v5 第 3 段階」。

## 13. フェーズ 4 実装 — アイテム・クラフト・かまど（2026-11-07, claude/v5d）
### 場所
- isrv: `server/isrv/src/v5/item.rs`(定義・レシピ JSON 読み取り、正規バイト、`ItemSet` = 番号表 + 定義 + 解析済みレシピ、スレッド設置 `install/with/def/row/tool/food`、
  バニラツール対比 `tool_vs_block`)、`v5/srvitem.rs`（import モジュール `mc_srv_item`・フック呼び出し、feature `mods`）、`v5/run.rs`(`mc_item_hook` export・`call_item_hook`、
  `mc_reg.item_def/recipe`)、`v5/mod.rs`（`Reg.items/recipes`・ハッシュ）、`v5/srv.rs`（`items`・`item_owner`）、`v5/item_tests.rs`（単体）。
- バニラの位置に差し込んだ v5 分岐（すべて `---- mods v5 4단계 ----` コメント、v5 アイテムがなければ通過しない）:
  `block.rs`（item 表・item_by_name）、`craft.rs`（find・remaining・smelt・info）、`dig.rs`（tool・tool_wear）、`drops.rs`（pick_level・is_shovel）、
  `items.rs`（food・attack_damage・use_item・use_on_block 先頭フック）、`mob/living.rs`・`tick.rs`（攻撃 hit_entity フック、剣・工具の消耗）、`v5/block.rs`（v5 ブロック採掘ツール）。
- クライアント：`src/v5_items.rs`（接続バンドル・テクスチャ焼き込み）、`src/mods/v5.rs`（`link_items`: `mc_reg.item_def/recipe`、クライアント専用 `mc_item.model`、`mc_srv_item` トラップ）、
  `src/mods/host.rs`・`mod.rs` `v5_item_vis`、`src/item.rs`（最大数・耐久値・モデル名・名前・ツールチップ説明行・F3+H 耐久値/登録名）、
  `src/assets.rs`（append）、`src/play.rs`（v5_enter・採掘力 tool_strength）、`src/act/item_use.rs`（剣ガード・食事）、`src/pkt.rs`（切断時 leave）。
- SDK: `mods-sdk/src/reg.rs`（`item_def`・`recipe`）、`mods-sdk/src/item.rs`（`model`）、`mods-sdk/src/srvitem.rs`、`mc189_mod_v5!` に `item_hook = 関数`。
  `tools/mods-check.sh` に `mc_item`・`mc_srv_item`・新規 `mc_reg` 関数。
- 例：`mods-examples/items_basic` — `moon_shard`（素材）・`moon_pickaxe`（新ツール）・`moon_bun`（新食料）+ レシピ 3（テクスチャ 16×16 は python で直接描画）。

### アイテム定義 JSON（`mc_reg.item_def`、16 KiB まで）
`mc_reg.item(名前)`（フェーズ 1）はそのまま「見た目だけの素材」（最大 64、耐久値 0）。`item_def` は同じ番号枠（4096..31999）に値を持つアイテム。
| 項目 | 既定 | 意味（バニラ） |
|---|---|---|
| `name` | （必須） | `[a-z0-9_./]{1,64}`、前に `モッドid:` が付く |
| `tool` | なし | `{kind, level, speed, damage}` — kind `pickaxe`（aag）・`axe`（yl）・`shovel`（aaq）・`sword`（aay）、level 0..3(zw.a d() 木・石・鉄・ダイヤ)、speed 既定 2.0（素材効率）、damage 既定 0(素材 c()) |
| `food` | なし | `{heal 0..20, saturation 既定0.6, always}` (zs(int, float, boolean) — always = 満腹でも食べられる) |
| `stack` | ツール 1、その他 64 | 1..64（zw.h maxStackSize） |
| `durability` | 0 | 0..32767（zw.d setMaxDamage）— 0 なら消耗しない |
| `fuel` | 0 | かまど燃料ティック（aks.b getItemBurnTime） |
| `hooks` | `[]` | `use`・`hit_entity`・`use_on_block`・（eng3）`craft` — このアイテムが結果のレシピが一致したとき、モッドが結果の損傷値（材料の損傷値・NBT から）を決めるか結果を消す（バニラ xq/xy onCraftMatrixChanged の結果スロット） |
| `display` | 名前そのまま | 1..64 文字（表示名、翻訳キーなしでそのまま） |
| `lore` | `[]` | 最大 8 行 × 128 文字、ツールチップ灰色行 |
| `subtypes` | false | （eng4）サブタイプ（zw.k getHasSubtypes）：損傷値が「種類」— Shift 移動（xi.a mergeItemStack）・クライアントのまとめは損傷値が違えばまとめない、F3+H ツールチップ `#番号/損傷値`、消耗しない（zw.m isDamageable = 最大耐久 > 0 && !hasSubtypes — 耐久バー・Durability 行・消耗・金床修理なし）。クリエイティブタブの一覧はタブ定義の（アイテム、損傷値）そのまま |
- tool と food は併用できません（バニラアイテムクラスは 1 つ）。定義が誤るとそのモッドのロードに失敗。
- **ツール動作はバニラの公式どおり**：ブロックごとの「効果あり」は、同種のバニラ木ツールが効果を持つブロック（dig_table ダンプ：木ツール値 == 2.0 なら効果あり）と同じ →
  そのブロックなら力 = speed、otherwise 1.0。剣はバニラ剣の値（クモの巣 15、植物・蔓・葉・カボチャ 1.5）を使います。採掘可否（canHarvestBlock）は同ランクのバニラツールと同じ
  （ツルハシ：黒曜石 == 3、ダイヤ・エメラルド・金 ≥ 2、鉄・ラピス ≥ 1 — aag.b）。消耗：za.a onBlockDestroyed（硬さ ≠ 0 なら 1）、剣は aay 2。
  攻撃力 = 1 + 種類既定（剣 4・斧 3・ツルハシ 2・シャベル 1）+ damage（za/aay の attribute modifier）。テスト `도구는_정품_도구와_같다` が 4 種 × 5 素材 × ブロック 256 をダンプと比較。
- **食事はバニラ zs どおり**：32 ティック、`heal`・`heal×saturation×2` の満腹度（zr.a）、1 個減ります。開始条件 = wn.j（always || 空腹度 < 20）。
- **番号固定**：フェーズ 1 の番号表（`Gesshoku.Registry`）がそのまま担当。モッドを外すとプレースホルダー（最大 64、ツール・食料ではない、名前のみ）— インベントリのアイテムは消えず、再導入すれば同じ番号。

### レシピ JSON（`mc_reg.recipe`、モッドごとに 1024 個、16 KiB まで）
| type | 項目 | バニラ |
|---|---|---|
| `shaped` | `pattern`（1..3 行、すべて同じ長さ 1..3、空白 = 空欄）、`key`（文字 → 素材）、`result` | abt.a(zx, Object...) — 幅 = 行の長さ、素材がブロックなら meta 32767（なんでも）、アイテムなら 0。鏡像も一致（abr） |
| `shapeless` | `ingredients`（1..9）、`result` | abt.b — 素材 meta 0（ブロック・アイテムとも） |
| `smelting` | `input`、`result`、`xp` | abo.a — 入力 meta 32767 |
- 素材 = `"名前"` または `{"item": 名前, "meta": n}`、結果 = `"名前"` または `{"item", "count" 1..64, "meta"}`。名前に `:` がなければ `minecraft:`。バニラアイテム・ブロック・v5 アイテム・v5 ブロックすべて可。
- **バニラエンジンに接続**：isrv craft.rs のバニラレシピ表の後に連結（フォージ GameRegistry.addRecipe の位置 — バニラのものが先に一致）。番号 = バニラ数 + k。
  かまど表はバニラになければ v5。名前が見つからないレシピはその行だけ破棄してログに `v5 조합법을 못 씀`（v5 レシピを使えない）を出します — モッドはそのまま動きます。
- クライアントはレシピを解釈しません（結果スロットはサーバーが送る、バニラクライアントも同様）。定義バイトは登録ハッシュに入ります。

### 登録ハッシュ
- アイテム定義（`item_def`）やレシピが**一つもなければハッシュ公式は第 3 段階と同じ**です（`item(名前)` のみを使う第 1~3 段階モッドはハッシュそのまま — テスト `등록_해시는_아이템이_있을_때만_바뀐다`）。
  あれば末尾に `items-v4` ‖（全アイテム正規バイト）‖ `recipes-v4` ‖（レシピ正規バイト、登録順）。

### フック（export `mc_item_hook(ev, item, eid, x, y, z, c, damage) -> i32`、任意、isrv のみ）
| ev | 名前 | バニラの位置 | 引数 | 戻り値 |
|---|---|---|---|---|
| 1 | use | zw.a(zx, adm, wn) onItemRightClick — items::use_item の先頭 | eid, damage | 1 ならバニラの使用・摂取をしない |
| 2 | hit_entity | zw.a(zx, pr, pr) hitEntity — 攻撃後、バニラのダメージ前 | eid, c = 被弾 eid | 無視 |
| 3 | use_on_block | zw.a(zx, wn, adm, cj, cq, ...) onItemUse — items::use_on_block の先頭 | eid, x·y·z, c = 面 | 1 なら処理済み（設置しない） |
- `item` = そのモッドが `item_def` を呼んだ順番。予算・トラップ・epoch・停止規則は第 3 段階のブロックフックと同じです。フック内では `mc_srv_block` も使え、ブロックフック枠もその後に空けます。

### import `mc_srv_item`（isrv のみ — クライアントはトラップ。フック内のみ、外なら -1）
| 関数 | 意味 |
|---|---|
| `held(eid, ptr)->I` | 持ちスロット 8 バイト：id i16le·count u8·0·damage i16le·0·0、素手なら id -1 |
| `damage_held(eid, n)->I` | zx.a(int, pr) damageItem — クリエイティブは損ティブは損傷しない、破壊時は stat.breakItem・スロットを空に、スロットを送信 |
| `consume_held(eid, n)->I` | 個数を減らす（クリエイティブはそのまま）、残り個数 |
| `give(eid, item, count, meta)->I` | インベントリに入れる（wm.a addItemStackToInventory）、入れられなかった分は足元に落とす |
| `num(名前 ptr, len)->I` | 登録名 → この世界のアイテム番号 |

### クライアント
- 接続完了（`v5_join` Done）時にサーバー番号表 + 自モッドの定義で `ItemSet` を作ってインストール — 最大個数・耐久バー・名前・ツールチップ・採掘速度（予測）・摂取（32 ティック姿勢・音・パーティクル）・剣ガードが見えます。
- 描画：`mc_item.model(名前, テクスチャ PNG)`（`mc_client_init` 内）→ 第 2 段階と同じアトラス追加レイヤー生成 + バニラ ItemModelGenerator（bgp: 前面板 + ピクセル枠）でベイク。
  1 人称・3 人称・GUI 変換はバニラモデルから借用 — 道具は同種の木の道具（`wooden_pickaxe` …）、その他は `apple`。

### 計画書からの変更点・決定事項
- 食料・道具はバニラクラス分類のみ（道具種類 4 個、クワ・弓・防具・ポーション効果付き食料は未対応 — 必要なら kind を追加）。
- v5 アイテムはエンチャント不可（isrv info: エンチャント耐性 0）。金床修理は durability > 0 ならバニラルール。
- レシピはサーバー側でのみ解釈、クライアントのレシピ本・NEI 等はバニラ 1.8.9 にも存在しません。

### テスト
- isrv `v5::item::tests` 5 件（定義読み・正規バイト・レシピ読み・バニラのデフォルト meta・道具 = バニラ道具ダンプ照合）+ `v5::item_tests` 7 件
  （ハッシュそのまま・サンプル番号/表/削除再登録・クラフト（ツルハシ・パン・不足・バニラ木ツルハシ）・かまど終点まで 200 ティック・採掘公式/ドロップ/損傷/攻撃力・摂取・サンプルフック・WAT フック/トラップ/フック外 -1）。
- クライアント `v5_tests::v5_4단계_아이템_모드_클라`: サンプルがクライアントに載る（描画 3）・登録ハッシュが isrv と一致・接続バンドル内の最大個数/耐久/食料・クライアントでの `mc_srv_item` は失敗。
- クライアント `v5_items::tests` 2 件：生成モデル面数（バニラ bgp は同一直線の枠を一つに統合）・接続バンドル照会/leave。
- 全体（ビルドサーバー、unshare -rn）: isrv `cargo test --release` 521 成功・1 失敗(`mt_save::server_autosave_tick_900` — 保存ワーカー時間テスト、ビルドサーバー負荷中の失敗、
  単独実行では 2/2 成功、このレーン外のファイル) · クライアント `cargo test --release --bin mc189` 826 成功(一度だけ `v3_call_mod_roundtrip_and_errors`・`v3_call_cycle_is_blocked`
  が負荷時に R5 で失敗、再実行で成功 — v3 呼び出し予算テスト、このレーンは触れていない) · mods-sdk 19 成功 · `tools/mods-check.sh items_basic.wasm` 成功。
- 未確認：実接続（ボットパケット C08/C0E・ヘッドレスクライアント）によるクラフト結果スロット・摂取・フックを通しで回した E2E は未実施 — 単体テストは同じ wasm を isrv サーバー構造体とクライアントホストに載せて確認済み。
- 未確認（窓）: インベントリ・ホットバー描画、手持ち表示、ツールチップ、耐久バー、摂取姿勢 — SHOTS-TODO「mods v5 第 4 段階」。

### 未確認・バニラとの相違点（このレーンの外、修正せず）
- isrv はクリエイティブモードでも食べ始める（バニラ wn.j は disableDamage なら偽）、食べ終わりの random.burp 音なし、クライアントは canEat を見ません。
- isrv にサーバー側の刀防御（被ダメージ半減）がない — バニラの刀・v5 刀は同じ。
- 攻撃力 attribute ツールチップ行（「+5 攻撃ダメージ」）はバニラアイテムにもまだ描画しません。

## 14. 第 5 段階実装 — モブ（2026-11-07, claude/v5e）
### 場所
- isrv: `server/isrv/src/v5/ent.rs`（定義 `EntDef`・束 `EntSet`・モブ状態 `V5Mob`・保存・運搬パケット・`spawn`/`summon_cmd`・フック呼び出し）、
  `v5/srvent.rs`（import モジュール `mc_srv_ent`、feature `mods`）、`v5/run.rs`（`mc_reg.entity_def`・`mc_ent_hook` export・`call_ent_hook`）、
  `v5/mod.rs`（`Kind::Entity` 32000..32767・`Reg.ents`・ハッシュ `ents-v5` 枠）、`v5/srv.rs`（`V5.ents`、owner テーブルにエンティティ）、`v5/logic.rs` `drain_pending`、
  `v5/ent_tests.rs`（単体）、`tests/v5_ent.rs`（実サーバー + ボット）。
- バニラモブコードに挟んだ v5 分岐（すべて `---- mods v5 5단계 ----`、v5 モブがなければ素通り）: `mob/kinds.rs`（`Kind::V5` — ALL にはなし）、
  `mob/mod.rs`（`Extra::V5`・目の高さ・サイズ・`mob::tick` 前後フック）、`mob/living.rs`(attack_base → hurt イベント・定義サウンド、on_death → death イベント、drop_few → 定義 drops、
  経験値・talk・living サウンド・炎耐性・despawn・死亡メッセージ名)、`mob/track.rs`（初回追跡時に `gesshoku:ent` + S0E 78、メタ = carrier_meta）、
  `mob/store.rs`（タグ読み書き）、`cmd_item.rs`（/summon 冒頭）、`server.rs`（スレッドに `ent::install`）。
- クライアント：`src/v5_ents.rs`（新規ファイル：番号表 → 束、形状アップロード、`gesshoku:ent` ペア、描画学習）、`src/mods/v5.rs`（`mc_ent.model`・`entity_def`・`mc_srv_ent` トラップ）、
  `src/entity.rs`（スタンド 78 + v5 ペアなら生物として：補間・hurt/death チック・四肢、登録サイズ・目の高さ、描画分岐）、`src/mod_anim_draw.rs` `push_body_red`、
  `src/pkt.rs`（チャンネル・切断時に leave）、`src/play.rs`（v5_enter から enter）。
- SDK: `mods-sdk/src/srvent.rs`（`mc_srv_ent` ラッパー・`ev`・`src`・`Hook`・`Info`）、`mods-sdk/src/ent.rs`（`mc_ent.model`）、`reg::entity_def`、
  `mc189_mod_v5!` に `ent_hook = 関数`、`res` 名前規則に `.glb`・`.bbmodel`（クライアント読み込みは既に受けていたもの）。`tools/mods-check.sh` に `mc_srv_ent`・`mc_ent` 表、リソース `.bbmodel`・`.glb`・`.animation.json`。
- 例：`mods-examples/mob_basic` — モブ `puff`（モデル・クリップ・テクスチャを直接作成、テクスチャは python で描画）。

### エンティティ定義 JSON（`mc_reg.entity_def`、16 KiB まで、`mc_common_init` 内）
| 枠 | 既定（バニラ） | 意味 |
|---|---|---|
| `name` | （必須） | `[a-z0-9_./]{1,64}`、実名 `モッドid:name` |
| `width`·`height` | 0.6·1.8（pk.<init> setSize） | ヒットボックス 0.1..4 · 0.1..8 — サーバー衝突・被弾・クライアント照準すべてこの値 |
| `eye` | 高さ×0.85（pk.aS） | 目の高さ（視界・経路探索の視線・クライアント名札） |
| `health` | 20 (pr.aX maxHealth) | 1..1024 |
| `speed` | 0.7（pr.aX movementSpeed） | 移動速度属性 — `nav_to` の speed はここに掛ける倍率（バニラ PathNavigate と同じ意味） |
| `follow` | 16（ps.aX followRange） | 経路探索距離 |
| `kb_resist` | 0 | knockbackResistance 0..1 |
| `attack` | 2（vv.aX attackDamage） | `mc_srv_ent.attack` が使う値（効果含む、vv.r と同じ計算） |
| `xp` | 0（ps.b_） | 死亡時の経験値 |
| `living_sound`·`hurt_sound`·`death_sound` | ""·`game.neutral.hurt`·`game.neutral.die`（ps.z·pr.bo·pr.bp） | バニラサウンド名、"" = なし |
| `talk_interval` | 80（ps.w） | living サウンドの間隔 |
| `fire_immune`·`despawn` | false | pk.ab / ps.C canDespawn |
| `hanging` | false | （eng3）掛け物専用（バニラ un EntityHanging）：生き物ではないエンティティ — 素手・矢・爆発・雷・落下ブロック・奈落に一度当たると壊れる（`hurt` フックがなければエンジンが消して drops、あれば HURT イベントだけ — モッドが `remove` で壊すか無視）。火・溶岩・水・落下・ポーション・自分自身からのダメージは受けない、矢が刺さらず火も付かない、`death` フックなし。素手はバニラ wn.f → un.l(pk) と同じくダメージ 0・空腹・耐久消費なし |
| `drops` | `[]` | `{item, count: n または [最小,最大], meta, chance}` 8 行まで — item は `minecraft:名前` または v5 ブロック・アイテム `モッドid:名前`（第 4 段階と結合後）。落ちた時にこのワールド番号で探し、存在しない名前・モッドが欠けたプレースホルダーアイテムはスキップ |
| `hooks` | `[]` | `tick`·`hurt`·`death`·`spawn` |
- 正規バイト（名前・サイズ・属性・サウンド・フラグ・フック・ドロップ）が登録ハッシュの `ents-v5` 枠 — **エンティティを持つモッドのみ**その枠が付きます。第 1〜3 段階のモッドハッシュはそのまま
  （テスト `엔티티_없는_등록_해시는_그대로` が第 2 段階の式を別途計算して比較）。ヒットボックスが 0.1 だけ違っても接続時に切断されます（両側同じ値）。
- 番号表：`Kind::Entity` = 32000..32767（ブロック 256..4095・アイテム 4096..31999 の次）。level.dat `Gesshoku.Registry` に一緒に保存、モッドが欠けてもプレースホルダー。

### 運搬エンティティ — 見えない防具立て（S0E 78）
- プロトコル 47 の S0F モブ種類は u8 であり、バニラクライアントは知らない番号だとエンティティを作らない → モッドモブを直接送ることはできません。バニラの種類を一つ借ります。
- **防具立て（um、物体 78）を選んだ理由**：① pr(EntityLivingBase) なのでバニラクライアントで体力・hurt メタ・S19 状態 2/3・S12 速度・S18/S15~17 移動がすべて通る
  ② メタ 0 フラグ 0x20（見えない）ならバニラ bjl RendererLivingEntity.a(renderModel) は `!ax()` が偽のため体を描かない（スペクテイターのみ 0.15 半透明 — バニラルールのまま）、スタンドレンダラー big のアーマー・手レイヤーは装備がなく空 — バニラクライアントに奇妙なモブは見えない
  ③ AI・音がクライアントにない（um は bo/bp を上書きせず pr デフォルト、クライアントは音をサーバー S29 でのみ扱う）④ バニラ lh.c はスタンドを S0E(fk(pk, 78)、データ 0)で送るため、こちらもそのまま。
  代替案：コウモリ・シルバーフィッシュ（S0F、見えるモブなのでバニラクライアントに奇妙な見た目）、アイテムエンティティ（生物ではない — 体力・被弾なし）→ スタンド。
- メタはスタンド（um.h）が持つ枠のみ：pk 0~4・pr 6~9・um 10(=0)。**ps 15（NoAI バイト）は送らない** — スタンドは 15 を Rotations（回転リスト）として登録してあるため、
  バイトが来るとバニラクライアントが ClassCastException で切断します。0 フラグに 0x20 を常に立てます。
- 順序：初回トラッキング時に v5 確認（St::Ready）を済ませたプレイヤーにのみ S3F `gesshoku:ent` = eid i32be ‖ 番号 u16be ‖ 名前（u16be+utf8）、**その後** S0E。
  自クライアントは S0E が来る時点ですでに対応を知っているため、最初からスタンドではなくモッドモブとして生成します（サイズ = 登録幅・高さ、再び中心合わせ）。
- バニラクライアント（サーバー専用モッドの時のみ入り得る）はスタンドのみ受け取る：見えず、狙い用ボックスはバニラスタンド 0.5×1.975（未確認 — 以下）。

### フック（export `mc_ent_hook(ev, ent, eid, src, by, amount: f32) -> i32`、任意）
| ev | 名前 | バニラの位置 | src / by / amount |
|---|---|---|---|
| 1 | tick | ps.bK updateEntityActionState のタスク（tasks）位置 | — |
| 2 | hurt | pr.a(ow, float) attackEntityFrom が真の時（無敵ティックで阻まれたダメージは来ない） | 原因番号・攻撃側 eid(-1)・ダメージ（アーマー込み） |
| 3 | death | pr.a(ow) onDeath（定義 drops はすでに落ちた） | 原因・攻撃側 |
| 4 | spawn | `mc_srv_ent.spawn`・/summon で世界に初めて入る時（セーブから読み込む時は来ない） | — |
- `ent` = このモッドが `reg::entity_def` で受けた通し番号。返り値はまだ見ません。原因番号：0 その他・1 プレイヤー・2 モブ・3 矢・4 爆発・5 火・6 溶岩・7 溺死・8 落下・9 奈落・10 魔法・11 壁挟み。
- **呼ぶタイミング**：`mob::tick` のモブティック前（`before_mobs`: 蓄積された spawn/hurt/death イベント → tick フック）・モブティック後（`after_mobs`: そのティックに生じたイベント）。
  hurt・death は isrv モブコードの真っ最中（モブリストを借りたまま）で生じるため、その場で wasm を呼ばずモブの `events` に蓄積してから（モブ毎に最大 64 個）呼ぶ —
  **通知**であって阻止ではありません（ダメージを取消・変更はできない、未確認ではなく確定事項）。tick フック後も同じティックに isrv が経路・移動・視線・ジャンプ・物理（moveEntityWithHeading）を回します。
- 予算・トラップ：3 段階ブロックフックと同じ窓・ルール（`call_ent_hook` は `call_hook` と同じ計算）。エンティティフック内でブロックを変更して壊したブロックフックは行に積んでおき終了後に
  （`drain_pending`）処理します。フック内で他のエンティティフックは呼ばない（`busy`）。降りたモッドのモブは体だけ残りバニラモブコード（ダメージ・物理・セーブ）で生きます。

### import `mc_srv_ent`（isrv のみ — クライアントはトラップ。フック・`mc_server_tick` 内でのみ、外なら -1）
動かす関数は**このモッドが登録した生存するモブ**にのみ可能（バニラモブ・他モッドのモブは -1）。読み取り（`info`・`can_see` 対象）は任意のエンティティ。
ヘルパーはすべて isrv モブコードをそのまま呼ぶ（バニラモブと同じコード、再作成しない）:
| 関数 | バニラ | 意味 |
|---|---|---|
| `spawn(名前 ptr,len, x,y,z f64)->eid` | ps コンストラクタ + adm.d spawnEntityInWorld | 自モブを一つ（yaw = rand×360、チャンクが読み込まれている必要あり） |
| `remove(eid)` | pk.J setDead | ドロップ・経験値なしで |
| `info(eid, ptr)` | — | 64 バイト LE: 種類（1 プレイヤー 2 モブ 3 その他）・自通し番号（-1）・x・y・z f64・yaw・pitch・体力・最大・幅・高さ f32・フラグ（1 地上 2 水中 4 生存 8 クリエイティブ/スペクテイター）・hurtTime |
| `nav_to(eid,x,y,z,speed)->1/0`・`nav_to_entity(eid,t,speed)` | sw.a tryMoveToXYZ / tryMoveToEntityLiving | 経路探索（isrv `mob::path`） |
| `nav_stop`・`nav_idle` | sw.n clearPathEntity / sw.m noPath | |
| `move_to(eid,x,y,z,speed)` | qq.a EntityMoveHelper.setMoveTo | 経路なしで直進 |
| `look_at(eid,x,y,z,dyaw,dpitch)` | qp.a EntityLookHelper.setLookPosition | |
| `jump(eid)` | qo.a EntityJumpHelper.setJumping | |
| `can_see(eid,t)` | ta.a EntitySenses.canSee（pr.t キャッシュ） | |
| `nearest_player(eid,range)` | adm.a(pk,double) | 生存するサバイバルプレイヤーのみ（range<0 無限） |
| `target`・`set_target(eid,t)` | ps.u / ps.d(pr) | |
| `attack(eid,t)` | vv.r attackEntityAsMob | 定義 attack + 効果 — 距離チェックは呼び出し側（バニラも rl が見る） |
| `swing(eid)` | pr.bw のサーバー側 | S0B 動作 0 |
| `data_get(eid,ptr,cap)->len`・`data_set(eid,ptr,len)` | — | モッドバイト 4 KiB、セーブ D |
| `heal(eid,amount)` | pr.h heal | |
| `random_pos(eid,xz,y,ptr)->1/0` | tc.a(py,int,int) findRandomTarget | x・y・z f64（EntityAIWander rz が使うもの） |

### 保存
- チャンク `Entities` の 1 行 `{id:"gesshoku:ent", E:"モッドid:名前", D: モッドバイト, …バニラの生物フィールド(Pos·Motion·Rotation·Health·HurtTime·DeathTime·UUID·Attributes など store::write のまま)}`。
  読み込み時の番号は **E（名前）→ この世界の番号表** で再検索します — 数値は保存しないので番号が変わることはありません（番号表自体が固定）。
- モッドが欠けた世界：`is_live_tag` が偽 → モブとして取り出さずチャンクリストにそのまま残します（保存しても残る）。モッドを入れ直すと生き返ります。
  バニラサーバーは EntityList にない id なので読み込み時にスキップします（ログ）— バニラサーバーで開くと消えます（ブロックプレースホルダーと同じ限界）。

### クライアント描画
- 見た目：`mc_ent.model(json)`（`mc_client_init` 内）— `{"entity","model":".bbmodel|.glb","texture":".png","clips"?:".animation.json","idle"?,"walk"?,"death"?,"scale"?}`。
  v4 の mc_anim ローダー（`mods::anim::load`·`load_clips`）をそのまま使います。接続終了（`v5_enter`）時に番号表と対応付けてアップロードします。
- スタンド（78）+ v5 ペアなら entity.rs が **生物として** 扱います：補間·hurtTime/deathTime·limbSwing（バニラ pr.l のクライアント側）、サイズ = 登録幅·高さ、目の高さ = 定義。
  描画：idle·walk を limbSwingAmount(0..1) でブレンド（独自ルール）、ヒット時は赤（バニラ RendererLivingEntity の hurt 色 — 頂点アルファで渡す、m3d と同じ方法）、
  死亡時は death クリップ、なければバニラ rotateCorpse（deathTime で 90°横倒し、sqrt 曲線）。

### 例 `mob_basic`（末尾基準「モブ 1 体、保存往復」）
- `puff`: 0.6×0.9、体力 8、速度 0.25、攻撃 2、経験値 3、ドロップ スライムボール 0..2·肉 50%、フック tick·hurt·spawn。
- tick フックがバニラのタスク 2 つを再現：**rl** EntityAIAttackOnCollide.e — 対象注視（30,30）、見えたら 4+rand(7) ティックごとに経路再計算（距離² >1024 +10、>256 +5、経路失敗 +15）、
  距離² ≤（幅×2）²+対象幅 かつ クールダウン 0 なら 20 ティッククールダウンで攻撃 / **rz** EntityAIWander — 経路がなければ 1/120 で tc.a(10,7) の場所へ。
  対象 = 8 マス内で見えていない最寄りのサバイバルプレイヤー（EntityAINearestAttackableTarget を簡略化したもの）。
- モッドバイト 6: [0] 攻撃クールダウン · [1] 経路再計算ティック · [2..4] 被ダメ回数 · [4..6] 攻撃ヒット回数 — 保存往復テストはこの値を見ます。

### 計画書からの変更点·決定事項
- tick フックはバニラ updateEntityActionState のタスク位置に入りますが、**すべてのモブティックの前にまとめて** 呼びます（モブリストを借りたまま wasm を呼べないため）。そのため同一ティック内の
  モブ間の順序（バニラ：モブごとに AI → 移動）が「すべてのモッドモブ AI → すべてのモブ移動」になります — 他のモブの位置を見る AI は 1 モブ分の差でバニラと異なる場合があります。
- hurt·death は通知（上記）。バニラのサブクラスのように attackEntityFrom をオーバーライドしてダメージを変更する道はありません。
- AI タスクリスト（tasks·targetTasks）は空です — バニラタスクの断片（rl·rz など）を import で開かず、ヘルパーだけ開きます。サンプルが rl·rz をモッド側で再現して示します。
- ドロップは定義表のみ（Looting ボーナス·レアドロップなし、recentlyHit に関係なく増加）。v5 アイテム名は `block::item_by_name`（第 4 段階が v5 アイテムまで探せるように）で。
- 登録ハッシュ：`blocks-v2` の後に第 4 段階の `items-v4`·`recipes-v4`（アイテム定義·レシピがある場合のみ）、その後に `ents-v5`（エンティティがある場合のみ）。3 つのルールが別々に立つため、第 1~3 段階のモッドはそのまま、アイテムのみのモッドは第 4 段階のハッシュのままです。

### テスト（すべて 127.0.0.1）
ビルド·テストはビルドサーバー（`nice -n 19`、MemoryMax=16G、`unshare -rn` ネット隔离）で実行しました。integ（第 4 段階）マージ後の結果：
- isrv `v5::ent_tests` 9 件（定義デフォルト·誤った定義、エンティティなしハッシュそのまま、番号·フック·保存往復、モッド欠落時にタグ残留、輸送パケット、トラップ·無限ループ隔离、経路探索ヘルパー、バニラドロップ、モッドアイテムドロップ）
- isrv `tests/v5_ent.rs` 2 件（ポート 25970~25972）: 本物のサーバー+ボットで summon→`gesshoku:ent`→S0E 78（S0F ではない）→C02 攻撃→S1A 状態 2→保存（D 被ダメ回数 1）→再起動で同じ番号→モッドを外すとタグ残留→入れ直すと生き返ります。バニラボットはスタンドのみを受け取りメタ 15·`gesshoku:ent` なし、切断されません。
- isrv 全体 533 合格 / 0 失敗（39 バンドル）、SDK 19 合格、クライアント `--bin mc189` 827 合格 / 0 失敗（`v5_5단계_몹_모드_클라` 含む）。
- ヘッドレスで最後まで（ビルドサーバー GTX 750、Vulkan）: serve 例 + `mob_basic.wasm` + `mc189 play --headless`。クライアントログ「[v5] エンティティ 1 体（見た目 1 つ）」·「gesshoku:ent 22 バイト → モッドモブ」。最初はモブが描画されませんでした — `Ent::invisible()` が輸送スタンドの 0x20 をそのまま読み、描画フックでスキップしていました。v5 にマッピングされたスタンドが 0x20 を無視するよう修正した後、紫色のモブの上半身が見えました。地形（Roofed Forest）に遮られて全身写真は撮れず → SHOTS-TODO。
- マージ前の 1 回、並列実行で `render::tests::end_sky_box_drawn_dark_and_overworld_not` が 1 回失敗（単独実行では合格、このレーンが触れていないファイル）。最後の実行では合格。

### 未確認
- バニラクライアント（サーバー専用モッド）での照準·攻撃ボックスはスタンド 0.5×1.975 — 登録ヒットボックスと異なります（サーバー判定は登録値）。バニラクライアントの窓では未確認。
- スタンドのメタ 15 を外してもバニラクライアントが切断されないかは、バニラコード（um.h·pz 登録）との対照とボット（プロトコルレベル）まで — 本物のバニラ 1.8.9 クライアントでは未確認。
- 死亡メッセージの名前は登録名（`mob_basic:puff`）そのまま（翻訳キーなし）。
- EntityMob 側のルール（ピースフルで消滅·光レベルスポーン·自然スポーン）なし — モブは /summon·`spawn` でのみ出現します。
- クライアントの歩行ブレンド重み（limbSwingAmount そのまま）は独自ルール、赤は頂点アルファで渡す（m3d と同じ前提）— 窓での確認は SHOTS-TODO「mods v5 第 5 段階」。
- 乗り物·リード·名札付け·モッドモブ同士の押し合いの詳細は未確認。
- モッドモブを本当に透明にする道がありません（輸送スタンドは常に 0x20、自社クライアントは v5 スタンドの 0x20 を無視）。透明化ポーション効果は未確認。
- 自社クライアントでモッドモブの全身が正しく描画されるか（見た目·テクスチャ·歩行·赤）は、ヘッドレスで上半身のみ確認 — 全身は未確認。

## 16. クリエイティブタブ・スポーンエッグ（2026-11-15, ctab）
Forge でモッドを入れるとクリエイティブ画面にそのモッドのタブが生まれるように、isrv が v5 モッド登録でタブを作成して送信します。クライアント側のタブ・◀ ▶ の描画（`src/content/tabs.rs`・`src/inventory.rs`）は v3 の時点で既に存在しており、欠けていたのは **isrv が TabDefs を送っていなかったこと**でした。

### 対象箇所
- isrv `server/isrv/src/v5/ctab.rs`（新規ファイル：タブ分割 JSON・タブ作成・TabDefs バイト・送信）、`v5/srv.rs`（ワールドを開いた時に `V5.tabs` を作成、Ready 直後に送信、C17 `gesshoku:content` を握りつぶし）、
  `v5/mod.rs`（`Reg.tabs`・`add_tab`、`REG_IMPORTS` に `creative_tab`）、`v5/run.rs`（import）、`v5/ent.rs`（`egg`・`display`）、`spawn_egg.rs`・`dispenser.rs`（モッド mob エッグ）。
- クライアント `src/mods/v5.rs`（import — 検査・保持のみ）、`src/v5_ents.rs` `egg`、`src/item.rs`（エッグの色・名前）、`src/inventory.rs`（テスト用参照 3 件）、`src/play.rs` `--test ctab`。
- SDK `mods-sdk/src/reg.rs` `creative_tab`、`tools/mods-check.sh`。サンプル RTM:タブ `RTM`（アイコンは電車、レール本体ブロックを非表示）、車体 `egg: false`（列車はレール上に電車アイテムとしてのみ — RTM train_tick がアイテムの外で生まれた車両を即座に削除するため）。エッグテストは mob_basic（自動タブ、デフォルト色の puff エッグ）。

### 送信するもの
- ワールドを開いた時にクライアントに表示するモッド（`side` ≠ server）ごとに：ブロック →（ブロック番号、0）・アイテム →（番号、0）・エンティティ → スポーンエッグ（383, エンティティ番号）。登録順のまま、meta 0 のみ（バニラ getSubBlocks のデフォルト）。
- 接続確認（Ready）の直後に S3F `REGISTER gesshoku:content` → `gesshoku:content` 0x02 TabDefs（最初のものは mode 1 = 全て置き換え、30000 バイトを超えると mode 0 で分割送信）。タブ 64・タブあたり 2048 の上限（クライアントと同じ）。
- モッドを付け外しすると（シングルはワールドを開き直す）接続ごとに新しい表を送ります。接続が切れるとクライアントが自ら空にします。クライアントが REGISTER への応答として送るコンテンツ Hello は isrv が受信して破棄します。
- `ctab::resend_all` は実行中モッドの状態が変わった時に使う想定で用意しましたが、現状呼び出し箇所はありません（isrv には実行中モッドの付け外しがありません。トラップで降ろしたモッドもアイテムはそのまま残り、タブもそのまま）。

### タブ分割 `mc_reg.creative_tab(json) -> 順番`（`mc_common_init` 内のみ、外は -1、モッドあたり 16 個、16 KiB）
| 項目 | デフォルト | 意味 |
|---|---|---|
| `id` | （必須） | `[a-z0-9_./]{1,64}`、実際のタブ id は `モッドid:id`（自動タブの id は `モッドid`） |
| `title` | マニフェスト `name` | 1..64 文字 |
| `icon` | タブの最初の項目 | 名前 1 つ |
| `items` | なし = このモッドで他のタブが取得しなかった残り全て | 名前リスト — このモッドの名前・`モッドid:名前`（他モッドのものも）・`minecraft:名前`、エンティティ名ならそのエッグ |
| `hide` | `[]` | `items` がない時に除外する名前（技術ブロック） |
- 一度も呼ばなければ自動タブ 1 つ。登録ハッシュには **入りません**（表示のみ — テスト `탭은_등록_해시를_안_바꾼다`）。見つからない名前はその項目だけ破棄し isrv ログに出力。

### スポーンエッグ
- バニラ aax(ItemMonsterPlacer)と同じ枠：spawn_egg 383 + ダメージ値 = **このワールドのエンティティ番号**（32000..32767、番号表で固定）。新しいアイテム番号を使わないため、登録ハッシュ・番号表はそのままです。
- `entity_def` 新規項目（どちらもハッシュ外）:`egg` = なし/true（名前の FNV ハッシュで選んだ 2 色）・`false`（エッグなし — バニラのジャイアント・エンダードラゴン・ウィザーのようにタブにも表示されない）・`[ベース、点]`（0xRRGGBB 整数または `"#rrggbb"`）、`display` = 表示名（デフォルトは登録名）。
- クライアント描画：名前 = バニラ aax.a(zx) のように「スポーン」（item.monsterPlacer、meta 0 の行）+ " " + `display`、色 = aax.a(zx, int) のように pass 0 がベース・1 が点。
- 使用（isrv `spawn_egg.rs`、バニラ aax.a onItemUse と対照）:クリックした面の向こう側の中央（上面 + フェンス・ネザーフェンスなら y+0.5）に `v5::ent::spawn`（yaw = rand×360、spawn フック）、
  名前付きエッグなら CustomName、**クリエイティブでなければ 1 個減らします**。モブスポンナーに使っても何もしません（バニラスポンナーはモッド mob を作れない — バニラは pm.b 名を書き込む欄）。ディスペンサーも同じ経路。
- バニラ aax の空中右クリック（水上スポーン、onItemRightClick）は isrv にバニラエッグすら存在しない — モッドエッグもなし。

### C10（クリエイティブスロット）
- isrv `server.rs` 0x10 は既にバニラ lm.a の通り **クリエイティブのみ**を受け付け、`block::item` は v5 のブロック・アイテム番号を知っている — 修正箇所はありませんでした。スポーンエッグはバニラ 383 なのでそのまま通過します。
  テスト `tests/v5_ctab.rs`（RTM + mob_basic）が実サーバーでモッドアイテムの C10 → `/clear` 成功、エッグの C10 → C08 スポーン、サバイバルの C10 無視・エッグ 1 個減少を確認します。

### 未確認・バニラとの相違点
- バニラ lm.a の itemDropThreshold（窓の外への破棄 200 上限）は isrv にありません（このレーン以前から）。
- RTM 原版のクリエイティブタブ構成（タブ名・非表示）は原版と照合していません — レール本体ブロックを非表示にしたのは私たちの判断です。
- RTM 原版に列車エッグがあるかどうかは原版と照合していません（ないと見なして `egg: false`）。

## 17. モッド番号と 1.12 バニラアイテム番号の重複（2026-11-15、modid）
### 症状
1.12.2 で接続するとクリエイティブ「RTM」「RTM 鉄道」タブのモッドブロック欄が コーラスフルーツ・ポップドコーラス・ビートスープ・ドラゴンブレス・スペクトラル矢・ポーション矢・残留性ポーション・シールド・エリトラ・不死のトーテム・シュルカーの殻… に見えました。

### 原因（コード確認）
- isrv `v5/block.rs` `VANILLA_ITEMS = [(256, 431), (2256, 2267)]` — ブロック番号が **1.8.9 バニラアイテムまで**しかスキップしておらず、v5 ブロックは **432** から振られていた（`v5/table.rs` `assign`）。
- ブロックアイテム id = ブロック番号なので、v5 ブロックアイテム 432..=453 が 1.12 バニラアイテム（aip 登録 432 chorus_fruit … 453 knowledge_book、`data/items1122.json`）と同じ番号。
- 1.12 系はどちらもバニラテーブルを先に見る：クライアント `src/item.rs` の `model_name`・`display_name`・`color` は `ver::v1122::items/names` を v5 より先に、isrv `block::item` も `v1122::item::row` を v5 より先に見ます（コメントに「重複するため先に見る」とある）。
- v5 アイテム（4096..）・エンティティ（32000..）はバニラと重複しません。v5 ブロック欄自体（256..）も 1.12 バニラブロック（0..255）とは重複しない — 重複したのは **ブロックアイテム番号**だけ。

### 修正した内容
- （ア）`VANILLA_ITEMS = [(256, 511), (2256, 2267)]`、`FIRST_FREE = 512`。モッド id ヒント（`id_hint`）も同じ検査なので 432..511 のヒントは無視されます。
- 旧世界の移行（`v5/table.rs`）: `Table::from_level` が読んだ番号テーブルから、現在の規則ではブロック番号になれないブロック（旧 432..511）を最小の空き番号へ移し、
  `level.dat` の `Gesshoku.Moved { "432": 512, … }` に残します（削除はしない）。isrv `World.v5_moved` → `Chunk::from_nbt_v5` がチャンクを読むとき旧番号欄を新番号に置き換え、そのチャンクを dirty にして次の保存で新番号で書き込みます。
  旧番号は二度とブロック番号にならないため、何度読んでも同じ結果になります。アイテムスタック・ピストン（`blockId`）・落下中ブロック（`Block`）は **名前**で保存されているため移す必要はありません。
- （イ）クライアント側防御 `ver::v1122::items::v5_owned`: 現在のサーバーの v5 ブロック番号なら 1.12 テーブル（`def`・`display_name`・`color`）をスキップする — まだ旧 isrv を使うサーバーに接続してもモッドの絵が出ます（そのサーバーでは同じ番号のバニラ 1.12 アイテムがモッドブロックとして見える — サーバーを修正しないと解消しない）。

### 番号範囲表（モッド番号 = 世界番号テーブル、数字 id バージョン共通）
| 範囲 | 用途 |
|---|---|
| 0..=197 / 0..=255 | バニラブロック（1.8.9 / 1.12.2 — 198..255 は 1.12 のオブザーバー・シュルカーボックス・コンクリート等）。v5 では不使用 |
| 256..=453 | バニラアイテム（1.7.10 ..=422、1.8.9 ..=431、1.12.2 ..=453）。v5 ブロックでは不使用 |
| 454..=511 | 予備（v5 ブロックでは不使用） |
| **512..=4095**（2256..=2267 を除く） | **v5 ブロック**（= そのブロックアイテム番号）。1.12 チャンクパレットのグローバル 13 ビット（4096 ブロック × メタ 16）に収まる |
| 2256..=2267 | バニラレコード |
| **4096..=31999** | **v5 アイテム** |
| **32000..=32767** | **v5 エンティティ**（卵は 383 + 損傷値） |

### 1.13 ~ 1.16.5 への対応時（1.16.5 は content1165 で実施 — 下の「1.16.5 コンテンツ」）
1.13 のフラット化以降、ブロック・アイテムに数字 id・メタはありません（ブロック状態 id・アイテムプロトコル id は版ごとに異なる登録順）。その際は世界番号テーブル（名前→内部番号）はそのままにし、
そのバージョン系は **接続ごとに内部番号 → その版のプロトコル id テーブルを別途作って** 送ります（バニラ登録の末尾にモッド名を連結する Forge 方式）。内部番号がバニラの数字 id と重複しないことは 1.12.2 までの問題であり、1.13+ では重複は発生し得ません。

### 1.16.5 の現状（2026-11-26、v1165fix）
- 接続手順は 1.16.5 のワイヤでも動きます：isrv `v1165::wire` が S3F `REGISTER`↔pk `minecraft:register`、C17↔sm の名前空間付きチャンネル（`gesshoku:*`）を本文そのままで移し、
  クライアント `ver::v1165::proto` も受け取った `minecraft:register`/`minecraft:brand` を 1.8 の名前に、送る `REGISTER` を `minecraft:register` に変えます。
  修正前は両側ともこのチャンネルを捨てていたので Hello・REGISTER の返事が届かず、チャンクを抱えたまま（`holds_chunks`）10 秒後に「このサーバーは月蝕クライアントが必要です」で切断されていました。
- **コンテンツモッド（ブロック・アイテム・エンティティ・レシピ・タブを登録したモッド）は 1.16.5 ではまだ使えません**：ワイヤに v5 番号 → 1.16 の状態・アイテム・エンティティ番号の表がなく、
  `v1165::tables::state16` がモッドのブロックを空気（0）に、`item16` がモッドのアイテムを None にして送ります（サーバー内ではそのままなので当たり判定・採掘がずれます）。
  そのためシングルの 1.16.5 ワールドは `v5.content = off`（src/single_rust.rs options）で開き、isrv はコンテンツモッドとそれを requires するモッドを読み込まず（`Runner::drop_content`）、
  入るときにチャットで「1.16.5 ワールドではコンテンツモッド N 個（…）がオフになります」と表示します。コンテンツのない v5 モッド（gesshoku:net だけを使うものなど）はそのまま有効です。
  番号表はそのまま残すので、そのワールドに保存されたモッドのブロックは「存在しないブロック」の代替として残ります。専用 1.16.5 サーバーはオフにせず、起動ログに警告だけ出します（`v5.content=off` でオフにできる）。

### 1.16.5 コンテンツ（2026-11-26、content1165 — docs/ko/spec/content1165.md）
- v1165fix の「シングル 1.16.5 コンテンツモッドのオフ＋通知」と専用サーバーの警告は取り除きました。1.16.5 のワイヤは v5 番号を **バニラの番号の末尾の後ろ** に移します
  （`server/isrv/src/v1165/v5map.rs`、サーバー・クライアントで同じ計算）：ブロック状態 17112 + (raw − 4096)、ブロックレジストリ 763 + (id − 256)、アイテム 976 + (番号 − 256)（卵はエンティティ番号）。
- 1.16.5 ワールドの番号範囲：ブロック **1024..3072**（クライアントエンジンの 1.16 新ブロック 256..926・サーバー拡張 3072.. を避ける）、アイテム **..29999**（クライアントの 1.16 新アイテム 30000..）。古い番号は `Moved` で移し、`Moved` は今ではどのバージョンで開いても守られます。
- `v5.content = off` は管理者の選択肢として残ります（自動でオンにする箇所はなし）。

### テスト
- 単体：`v5::block` 番号検査、`v5::table` の `번호_고정과_자리표시`（512/513/514）・`힌트와_종류_바뀜`（440 ヒント無視）・`옛_세계_번호_옮기기`（432→512・433→513、Moved 往復・二重移動なし）。
- 統合 `tests/v5.rs` の `옛_규칙_세계의_432번_블록은_512로_옮겨진다`: 旧番号テーブル（432）+チャンク 432 欄 → サーバー起動 → Hello 512・ボットが受信したチャンク 512・level.dat Moved・保存チャンク 512。
- isrv lib 616/624（並列）、失敗 8 個のうち一行ずつ再実行すると `램프는_정품_램프와_같은_지연으로_켜지고_꺼진다` の一つだけが残り、これは修正前の merge1112 でも失敗します（この修正とは無関係）。
  統合 v5_ctab 11・v5 7・v1122 1、クライアント `v1122` 37 合格。
- ヘッドレス（rtm + mob_basic、`play --single … --test ctab` / `--test ctab12`、960x540）: 1.12.2・1.8.9・1.7.10 の「RTM」タブ 44 個がすべて同じモッド名・番号（519..、4164..）、
  1.12.2「RTM 鉄道」79 個（マーカー 512..、レール 4096..）。1.12 バニラタブ（`ctab12` — シングルでも /gamemode 1、432..453 行を出力）: モッド有効・モッド無効・**Paper 1.12.2 バニラサーバー** の三ケースで
  スペクトラル矢・ポーション矢・投擲/残留性ポーション・ドラゴンブレス・シールド・不死のトーテムの 108 行が文字まで一致、シールド C10 → ホットバー・オフハンド。
  ビルドサーバー GTX750(1GB)は RTM の絵を追加した後 wgpu の Out of Memory になるため、開発 PC でビルドサーバー用ビルドバイナリによりヘッドレス（ウィンドウなし）撮影を実施。

### 未確認・限界
- 修正前に **1.12 isrv** として保存したワールドでは、432..453 番のモッドブロック・アイテムスタックは isrv `block::item` がバニラ 1.12 の行を先に参照するため、`minecraft:shield` など **バニラの名前で保存されている可能性がある** — 本物のシールドと区別がつかないため移行しません。
- モッドが自身のストレージ（v6 store など）にブロック **番号** を直接書き込んでいた場合は移行されません（モッドは名前で番号を問い合わせるのが規約）。
