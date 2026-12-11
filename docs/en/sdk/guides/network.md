# Networking and Channels

There are three channels a mod can use to exchange data. **There is no way to send arbitrary packets directly** (see [faq.md](../faq.md)).

| Channel | With whom | Mod template |
|---|---|---|
| Mod packets `net` | Between the client side ⇄ server side of the same mod | `net_recv` + server fields of `veil_mod!` (version 5) |
| Plugin channels | Reading from and sending to channels the server opened | `main` of `veil_mod!` (version 2 or higher) |
| Mod-to-mod API | Other mods on the same client | [modapi.md](modapi.md) |

## Mod packet `net` (client ⇄ server)

Up to 32000 bytes per message. When the server sends via `net::send_to(eid, bytes)` (`eid` -1 = everyone), the client-side `net_recv = function` receives it; when the client sends via `net::send(bytes)`, a `kind::NET_RECV` event arrives on the server (no subscription needed, delivered only to that mod).

Limits: server→client is 16 messages and 256 KiB per tick per player·mod, client→server is 8 messages and 64 KiB per tick, and the client-side `send` is capped at 20 messages per second and only opens after login. The counterpart is only the Eklise client.

Example round trip: server sends "ping:N" and the client replies "pong:N":

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
/// Client side: server "ping:N" → "pong:N"
fn net_recv(d: &[u8]) {
    if let Ok(t) = core::str::from_utf8(d) {
        if t.starts_with("ping:") {
            let msg = format!("pong:{}", &t[5..]);
            let _ = net::send(msg.as_bytes());
        }
    }
}
```

The server-side `send_to` call is inside `/ping` command handling (`kind::CMD_RUN`), and the returned bytes arrive via `kind::NET_RECV`. The byte format is up to you (text here). With structured data, a common design is to prepend a one-byte length·type header.

## Plugin channels (v2)

Messages on channels the server announced via `REGISTER` are received through `sub::CHANNEL_RECV` (`Event::ChannelRecv { channel, data }`). Sending uses `ctl::channel_send(channel, bytes)`, only on channels the server has registered, up to 20 times per second. `MC|*` is blocked by the host. `channel_send` is an input·output function and is subject to review for public servers.

Channel names used only by our own server are `content::CH_CONTENT` (`gesshoku:content`: item·tab·window·vehicle definitions), `CH_VEH` (`gesshoku:veh`: vehicle state), `CH_COSM` (cosmetics), and `CH_MOD`. Reading helpers are `content::read_content`·`read_veh`.

<!-- src:mods-examples/vehicle_demo/src/lib.rs -->
```rust
        let Event::ChannelRecv { channel, data } = ev else { return false };
        match channel {
            content::CH_CONTENT => match content::read_content(data) {
                Some(Content::VehicleKinds { kinds, .. }) => {
                    if let Some(i) = kinds.iter().position(|k| k.kind == KIND) {
```

To merely read other server→client packets, use `sub::PACKET_IN` (read-only; cannot cancel or alter). **If even one mod subscribes, a copy is made for every packet**. Chunk data also arrives. If the same information is available via read APIs (`board::scoreboard`·`ents::entities`·`inv::effects`), those are cheaper.

## Common Issues

- **`net::send` returns false**: the connection handshake hasn't finished, or you exceeded 20 packets per second.
- **Nothing arrives on the client**: check that the other side is a 月蝕 client and that the client-side `net_recv` is plugged into the macro.
- **Nothing happens on ordinary servers (Paper, etc.)**: this is normal. Content channels are only used if the server REGISTERs them, and mod packets are Umbra-only.
- **Channel names don't match**: channel names must match exactly (`gesshoku:content` and `gesshoku:net` are different. Mod packets are handled by the SDK automatically).

See the examples: `srv_showcase`, `vehicle_demo`, `creative_tab_demo`, `machine_gui`.
