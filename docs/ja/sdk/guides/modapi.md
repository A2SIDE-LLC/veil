# モッド間 API

あるモッドが関数を**公開し**、別のモッドが**名前で呼び出します。** 同一クライアント内での読み取り専用データのやり取り用です。`abi = 3` 以上。

## ルール

- 呼び出す側の `modapi::call(対象モッド id, 関数名, データ)` はチケット（`Option<u32>`）を返します。**答えはすぐには来ません。** 後ほど `Event::ModReply { ticket, code, data }` で届きます（購読なし、呼び出したモッドにのみ）。呼び出されたコールバックの中では届きません。
- 公開する側は `init` で `modapi::export("名前")` を行い、呼ばれると `Event::ModCall { caller, name, data }` が届きます（購読なし）。そこで `modapi::reply(バイト列)` で答えます。返さなければ空の答えになります。
- 制限：データ 16 KiB、呼び出し連鎖の深さ 4、モッドあたり 16 呼び出し（処理 1 回につき 2 ms）、名前 64 文字、公開 32 個。コードは `modapi::OK` のほか `E_NO_MOD`・`E_NO_FN`・`E_CYCLE`・`E_DEPTH`・`E_BUDGET`・`E_TOO_BIG` があります。
- **自分の持つ権限が対象より少なければ拒否されます。** 対象が、自分にない権限グループ（content・server・gameplay）や入力・送信関数を使うと、答えのコードは 8（拒否）になります。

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
- **`E_NO_FN`**: 相手が `export` していないか、名前が異なります。
- **`E_CYCLE`/`E_DEPTH`**: 互いを呼び合う輪、または 4 段を超える連鎖です。
- **v3 以前のモッドは使えません**：`abi = 3` 以上が必要です。
