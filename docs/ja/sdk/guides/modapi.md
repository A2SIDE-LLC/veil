# モッド間 API

あるモッドが関数を**公開し**、別のモッドが**名前で呼び出します。** 同一クライアント内での読み取り専用データのやり取り用です。版 3 以上（`veil_mod!` の既定は 4）。

## ルール

- 呼び出す側の `modapi::call(対象モッド id, 関数名, データ)` はチケット（`Option<u32>`）を返します。**答えはすぐには来ません。** 後ほど `Event::ModReply { ticket, code, data }` で届きます（購読なし、呼び出したモッドにのみ）。呼び出されたコールバックの中では届きません。
- 公開する側は `init` で `modapi::export("名前")` を行い、呼ばれると `Event::ModCall { caller, name, data }` が届きます（購読なし）。そこで `modapi::reply(バイト列)` で答えます。返さなければ空の答えになります。
- 制限：データ 16 KiB、呼び出し連鎖の深さ 4、モッドあたり 16 呼び出し（処理 1 回につき 2 ms）、名前 64 文字、公開 32 個。コードは下の表。
- **自分の持つ権限が対象より少なければ拒否されます（`E_PERM` = 8）。** 下の「権限による拒否」の節。
- 対象が**公開**として出した関数は、権限の判定なしに呼べます。下の「公開関数」の節。

## 答えのコード（`Event::ModReply { code, .. }`）

| コード | 定数 | 意味 |
|---|---|---|
| 0 | `modapi::OK` | 答えた（`data` = 相手が `reply` したバイト列、置かなければ空の答え） |
| 1 | `E_NO_MOD` | その id のモッドが今は動いていない（オフ・このサーバーで停止・まだ受け取っていない） |
| 2 | `E_NO_FN` | モッドはあるが、その名前を `export` していない |
| 3 | `E_CYCLE` | 連鎖にすでにあるモッドをもう一度呼んだ（循環） |
| 4 | `E_DEPTH` | 連鎖が 4 を超えた |
| 5 | `E_BUDGET` | 今回の処理の時間予算（2 ms）を使い切った — 次のティックでもう一度 |
| 6 | `E_TOO_BIG` | データが 16 KiB を超えた |
| 7 | `E_FAILED` | 相手のモッドが処理中に落ちた |
| 8 | `E_PERM` | **拒否：呼び出し側の権限の外**（下記） |

## 権限による拒否（`E_PERM` = 8）

依存や呼び出しで他人の権限を借りられないよう、ホストは**呼び出し側の権限**で判定します（`deps::call_allowed`）：

- 対象のモッドが使う**人間レビューのグループ**（自動承認の `base`・`fx`・`render`・`ui`・`store` 以外 = `caps`・`content`・`server`・`container`・`gameplay`・`net`）が、
  **呼び出し側にもすべてある必要があります。**
- 「ある」とは、そのグループのモジュールの関数を**実際に import している**という意味です。マニフェストの `groups` に名前だけ書いて、そのグループの関数をひとつも使わなければ、
  リンク結果の「使うグループ」に入らず、やはり拒否されます（`mc189 mods groups 自分のモッド.wasm` が表示する「使うグループ」が判定に使われる値）。
- 対象が入力・送信の関数（`chat_send`・`channel_send`・`action`・`set_hold`・`freelook` …）を使うなら、呼び出し側もそうした関数を使う必要があります。
- 連鎖（A → B → C）なら、連鎖のすべてのモッドが通る必要があります。
- 対象が自動承認のグループだけを使うなら（ExtendVERSION など）、誰でも呼べます。

拒否されると、ゲームのログに**一度だけ**（同じ 2 つのモッドの組は接続ごとに一度）足りないものが書かれます：

```
[mods] my_addon → big_mod 호출 거절 (code=8 E_PERM): 부르는 쪽에 없는 권한 그룹 content, server, container — …
```

`content`・`server` の関数（`mc_reg`・`mc_block`・`mc_srv*`・`mc_net` …）を import するモッドは、**abi 5 以上**でないとリンクされません。
旧 `mc189_mod!(…, abi = 4, …)` は「mc_abi を 5 に」エラーで有効になりません。`veil_mod!(…, main: 自分の型, abi: 7, groups: [...])` で書けば、
`Mod` トレイト（ティック・`Event::ModReply`）をそのまま使いながら、そのグループを import できます（ビルドサーバーで確認）。

それらのグループを使うと、呼び出すモッドも人による承認審査の対象になります（承認制・サーバーのポリシーはそのままかかります —「すべて許可」のサーバーやシングルではそのまま動きます）。

## 公開関数（権限なしで呼べる関数）

対象のモッドは、関数ひとつひとつを**公開・読み取り専用**として出せます。公開関数は上の「権限による拒否」の判定を飛ばして、**誰でも**（`base` だけを使うモッドでも）呼べます。
権限ロンダリング（権限のないモッドが、権限のあるモッドに仕事をさせること）ができないよう、公開関数が動いている間、ホストはそのモッドの手を縛ります。

公開する側 — `export` はそのまま行い、公開する名前をマクロ 1 行で書きます（モジュールの先頭のどこでも、一度だけ）：

```rust
use mc189_mod_sdk::modapi;

mc189_mod_sdk::mc189_public!("info", "version");

// init で
modapi::export("info");
modapi::export("version");
modapi::export("teleport"); // 公開ではない — 以前と同じく呼び出し側の権限で判定
```

- マクロは wasm のカスタムセクション `mc189-public`（JSON `{"public":["info","version"]}`）を作ります。新しい import がないので、このセクションを知らない古いクライアントでもモッドはそのまま有効になります（古いクライアントでは公開でないものとして判定 → `E_PERM` になることがあります）。
- 公開として書いても `export` していない名前は `E_NO_FN`。名前の規則・個数は `export` と同じです（64 バイト・空白なし・32 個）。
- 呼び出し側は何も変わりません：`modapi::call(対象, "info", &[])` のまま。

**公開関数が動いている間に止められるもの**（そのモッドの `Event::ModCall` の処理または `mc_call` の中）：

| 止められるもの | 例 |
|---|---|
| 人間レビューのグループのモジュールの関数すべて | `caps`（`mc_caps`）・`content`（`mc_reg`·`mc_block`·`mc_item`·`mc_ent`·`mc_p4`）・`server`（`mc_srv*`·`mc_net`）・`container`（`mc_container`）・`gameplay`（`mc_input`·`mc_collide`）・`net`（`mc_http`） |
| `mc` の入力・送信の関数 | `chat_send` · `channel_send` · `action` · `set_hold` · `freelook` · `stop_sprint` · `pos_set` · `wheel_grab` |
| グループが分からないモジュール | （閉じる側に倒して止める） |

開いているのは自動承認のグループ（`base`・`fx`・`render`・`ui`・`store`）の関数です — 状態の読み取り（`player()`・`client()`…）、答えを置く（`modapi::reply`）、ログ、他のモッドの呼び出し（`modapi::call`）など。

止められた関数を呼ぶと**実行せずにトラップ**します：そのモッドは今回の実行中はオフになり、呼び出し側は `E_FAILED`（7）を受け取ります。ゲームのログ：

```
[mods] 대상 공개 함수 `이름` 안에서 사람 심사 import `mc.chat_send` 를 불러 막음 (부른 모드 부른쪽) — 공개 함수는 읽기 전용: …
```

エラーコードを返さずトラップで切る理由：ホストの関数ごとに返す形が違うので「拒否」を知らせる共通の場所がなく、その関数の結果を信じて動き続けるモッドが中途半端に変わった状態で残るより、すぐ止めるほうが安全だからです。公開関数は最初から読み取り専用であるべきなので、ここに引っかかるのはそのモッドのバグです。

- 公開関数の中から別のモッドを呼ぶと（`modapi::call`）、その呼び出しは**最初に呼んだモッドの権限まで連鎖で判定**します（A → B.公開 → C：C が公開でなければ A の権限も見る）。
- 止めるのは「その呼び出しの中で直接すること」です。公開関数で受け取ったデータをモッドがメモリに置いておき、後で自分の権限で使うことまではホストは止められません — 公開関数では受け取ったデータで仕事をせず、答えだけを返してください。
- 公開でない関数は以前のままです（権限の判定、その中では何でも呼べる）。

例：大きなモッドが `info`・`version` のような読み取り専用の関数だけを公開として出す。

## サンプル 1 組

公開する側（`mod_api_demo/provider`）:

<!-- src:mods-examples/mod_api_demo/provider/src/lib.rs -->
```rust
    fn init() -> Self {
        subscribe(sub::TICK | sub::CHAT_RECV | sub::JOIN);
        modapi::export(F_SESSION);
        modapi::export(F_ECHO);
        Provider { ticks: 0, chats: 0 }
    }
// …
            Event::ModCall { name: F_SESSION, .. } => {
                modapi::reply(&session_bytes(self.ticks, self.chats));
            }
            Event::ModCall { name: F_ECHO, data, .. } => {
                modapi::reply(data);
            }
```

呼び出す側（`mod_api_demo/consumer`）:

<!-- src:mods-examples/mod_api_demo/consumer/src/lib.rs -->
```rust
        if self.n % 20 == 1 {
            self.want = modapi::call(PROVIDER, "session", &[]);
            if self.want.is_none() {
                self.line = none();
            }
        }
// …
        if let Event::ModReply { ticket, code, data } = ev {
            if self.want == Some(ticket) {
                self.want = None;
                self.line = if code == modapi::OK { session_line(data).unwrap_or_else(none) } else { none() };
            }
        }
```

バイト表現は 2 つのモッドが決めます（サンプルではビッグエンディアンの u32 を 2 つ）。相手のモッドがない場合や拒否された場合、`call` が `None` になるか、`code != OK` で答えが届きます。

## その他のサーバー側のモッド間の経路

ブロック・機械が互いにアイテム・エネルギーをやり取りする取り決めは P4(`mc_p4`、`p4::energy`・`p4::item`)です。サンプルは `p4_generator`・`p4_battery` です。コンテナ間では `container::insert`・`extract`・`transfer` でアイテムを移動します。この 2 つについては本ドキュメントでコードを別途確認できていません（サンプルがビルドできることだけを確認、未確認）。

## よくあるつまずき

- **返信が来ない**：チケットを保持しておき `ModReply` で照合する構造にする必要があります。`call` の直後には返信はありません。
- **`E_NO_FN`**：相手が `export` していないか、名前が違います。（権限が足りなければ `E_NO_FN` より `E_PERM` が先に来ます。）
- **`E_PERM`（8）**：ゲームのログの `호출 거절`（呼び出し拒否）の行に足りないグループがあります。そのグループの関数を自分のモッドが実際に使う必要があります（上の「権限による拒否」）。そうでなければ、対象がその関数を公開（`mc189_public!`）として出す必要があります（上の「公開関数」）。
- **公開関数を呼んだら 7 で、対象がオフになった**：対象が公開関数の中で止められた関数を呼びました（ゲームのログの `공개 함수 … 막음`（公開関数 … を止めた）の行）。対象のモッドの側を直す必要があります。
- **`E_CYCLE`/`E_DEPTH`**: 互いを呼び合う輪、または 4 段を超える連鎖です。
- **v3 より前のモッドは使えない**：版 3 以上（`veil_mod!` の既定は 4）。
