# ネットワークとチャンネル

モッドがやり取りできる経路は三つです。**任意のパケットを直接送る経路はありません**([faq.md](../faq.md))。

| 経路 | 相手 | モッドの雛形 |
|---|---|---|
| モッドパケット `net` | 同じモッドのクライアント側 ⇄ サーバー側 | `veil_mod!` の `net_recv` ＋サーバーの欄（版 5） |
| プラグインチャンネル | サーバーが開いたチャンネルの読み取りと送信 | `veil_mod!` の `main`（版 2 以上） |
| モッド間 API | 同一クライアントの他のモッド | [modapi.md](modapi.md) |

## モッドパケット `net`（クライアント ⇄ サーバー）

1 通あたり最大 32000 バイトです。サーバーが `net::send_to(eid, bytes)`（`eid` -1 = 全員）で送ると、クライアント側の `net_recv = 関数` が受け取り、クライアントが `net::send(bytes)` で送ると、サーバーに `kind::NET_RECV` イベントが届きます（購読なし、そのモッド専用）。

制限：サーバー→クライアントはプレイヤー・モッドごとに 1 ティックあたり 16 通・256 KiB、クライアント→サーバーは 1 ティックあたり 8 通・64 KiB、クライアント側の `send` は 1 秒に 20 通で、接続が確立された後のみ利用できます。相手は 月蝕 クライアントのみです。

サーバーが "ping:N" を送るとクライアントが "pong:N" で応答する往復の例：

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
/// クライアント側: サーバー "ping:N" → "pong:N"
fn net_recv(d: &[u8]) {
    if let Ok(t) = core::str::from_utf8(d) {
        if t.starts_with("ping:") {
            let msg = format!("pong:{}", &t[5..]);
            let _ = net::send(msg.as_bytes());
        }
    }
}
```

サーバー側の `send_to` 呼び出しは `/ping` コマンド処理（`kind::CMD_RUN`）の中にあり、返ってきたバイト列は `kind::NET_RECV` で受け取ります。バイト列の形式は自分で決めます（ここでは文字列）。構造を持たせる場合は、長さ・種類を表す 1 バイトを先頭に付けるように設計します。

## プラグインチャンネル（v2）

サーバーが `REGISTER` で通知したチャンネルのメッセージを `sub::CHANNEL_RECV` で受け取ります（`Event::ChannelRecv { channel, data }`）。送信は `ctl::channel_send(チャンネル, bytes)` で、サーバーが登録したチャンネルのみ可能で、毎秒 20 回までです。`MC|*` はホストがブロックします。`channel_send` は入力・送信関数のため、公開サーバー向け審査の対象です。

月蝕のサーバー専用のチャンネル名は `content::CH_CONTENT`（`gesshoku:content`: アイテム・タブ・ウィンドウ・乗り物の定義）、`CH_VEH`（`gesshoku:veh`: 乗り物の状態）、`CH_COSM`（装飾）、`CH_MOD` です。読み取りヘルパーは `content::read_content`・`read_veh` です。

<!-- src:mods-examples/vehicle_demo/src/lib.rs -->
```rust
        let Event::ChannelRecv { channel, data } = ev else { return false };
        match channel {
            content::CH_CONTENT => match content::read_content(data) {
                Some(Content::VehicleKinds { kinds, .. }) => {
                    if let Some(i) = kinds.iter().position(|k| k.kind == KIND) {
```

それ以外のサーバー→クライアントパケットを読むだけなら `sub::PACKET_IN`（読み取り専用、キャンセル・改変不可）。**購読しているモッドが一つでもあると、パケットごとにコピーが発生します**。チャンクデータも届きます。同じ情報が読み取り API（`board::scoreboard`・`ents::entities`・`inv::effects`）にあれば、そちらのほうが安価です。

## よくあるつまずき

- **`net::send` が false を返す**：接続手続きが終わる前、または 1 秒 20 通を超えています。
- **クライアントに何も届かない**：相手が月蝕クライアントか、クライアント側の `net_recv` をマクロに組み込んだか確認します。
- **一般サーバー（Paper など）で何も起きない**：正常です。コンテンツチャンネルはサーバーが REGISTER しないと使われず、モッドパケットは Umbra 専用です。
- **チャンネル名が合わない**：チャンネル名は完全に同じ文字列である必要があります（`gesshoku:content` と `gesshoku:net` は別物です。モッドパケットは SDK が自動で処理します）。

参考になるサンプル：`srv_showcase`, `vehicle_demo`, `creative_tab_demo`, `machine_gui`。
