# 네트워크와 채널

모드가 주고받을 수 있는 길은 셋이다. **임의 패킷을 직접 보내는 길은 없다** ([faq.md](../faq.md)).

| 길 | 누구와 | 모드 틀 |
|---|---|---|
| 모드 패킷 `net` | 같은 모드의 클라 쪽 ⇄ 서버 쪽 | `veil_mod!` 의 `net_recv` + 서버 칸 (판 5) |
| 플러그인 채널 | 서버가 연 채널을 읽고 보내기 | `veil_mod!` 의 `main` (판 2 이상) |
| 모드끼리 API | 같은 클라의 다른 모드 | [modapi.md](modapi.md) |

## 모드 패킷 `net` (클라 ⇄ 서버)

한 통 최대 32000 바이트. 서버가 `net::send_to(eid, 바이트)` (`eid` -1 = 모두) 로 보내면 클라 쪽 `net_recv = 함수` 가 받고, 클라가 `net::send(바이트)` 로 보내면 서버에 `kind::NET_RECV` 사건이 온다 (구독 없이, 그 모드에만).

한도: 서버→클라는 플레이어·모드마다 틱당 16통·256 KiB, 클라→서버는 틱당 8통·64 KiB, 클라 쪽 `send` 는 1초 20통이고 접속이 끝난 뒤에만 열린다. 상대는 月蝕 클라뿐이다.

서버가 "ping:N" 을 보내면 클라가 "pong:N" 으로 답하는 왕복 예제:

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
/// 클라 쪽: 서버 "ping:N" → "pong:N"
fn net_recv(d: &[u8]) {
    if let Ok(t) = core::str::from_utf8(d) {
        if t.starts_with("ping:") {
            let msg = format!("pong:{}", &t[5..]);
            let _ = net::send(msg.as_bytes());
        }
    }
}
```

서버 쪽 `send_to` 호출은 `/ping` 명령 처리(`kind::CMD_RUN`) 안에 있고, 돌아온 바이트는 `kind::NET_RECV` 로 받는다. 바이트 모양은 직접 정한다 (여기서는 글자). 구조가 있으면 길이·종류 한 바이트를 앞에 붙이는 식으로 짠다.

## 플러그인 채널 (v2)

서버가 `REGISTER` 로 알린 채널의 메시지를 `sub::CHANNEL_RECV` 로 받는다 (`Event::ChannelRecv { channel, data }`). 보내기는 `ctl::channel_send(채널, 바이트)` 이고, 서버가 등록한 채널만 가능하며 초당 20회다. `MC|*` 는 호스트가 막는다. `channel_send` 는 입력·송신 함수라 공개 서버용 심사 대상이다.

우리 서버 전용 채널 이름은 `content::CH_CONTENT` (`gesshoku:content`: 아이템·탭·창·탈것 정의), `CH_VEH` (`gesshoku:veh`: 탈것 상태), `CH_COSM` (치장), `CH_MOD` 이다. 읽기 도우미는 `content::read_content`·`read_veh`.

<!-- src:mods-examples/vehicle_demo/src/lib.rs -->
```rust
        let Event::ChannelRecv { channel, data } = ev else { return false };
        match channel {
            content::CH_CONTENT => match content::read_content(data) {
                Some(Content::VehicleKinds { kinds, .. }) => {
                    if let Some(i) = kinds.iter().position(|k| k.kind == KIND) {
```

그 밖의 서버→클라 패킷을 읽기만 하려면 `sub::PACKET_IN` (읽기 전용, 취소·변조 불가). **구독한 모드가 하나라도 있으면 패킷마다 복사가 생긴다**. 청크 데이터도 온다. 같은 정보가 읽기 API (`board::scoreboard`·`ents::entities`·`inv::effects`) 에 있으면 그쪽이 싸다.

## 자주 막히는 것

- **`net::send` 가 false**: 접속 절차가 끝나기 전이거나 1초 20통을 넘었다.
- **클라에 아무것도 안 온다**: 상대가 月蝕 클라인지, 클라 쪽 `net_recv` 를 매크로에 꽂았는지 본다.
- **일반 서버(Paper 등)에서 아무 일도 안 일어난다**: 정상이다. 콘텐츠 채널은 서버가 REGISTER 해야 쓰이고, 모드 패킷은 Umbra 전용이다.
- **채널 이름이 안 맞는다**: 채널 이름은 정확히 같은 글이어야 한다 (`gesshoku:content` 와 `gesshoku:net` 은 다르다. 모드 패킷은 SDK 가 알아서 한다).

참고 예제: `srv_showcase`, `vehicle_demo`, `creative_tab_demo`, `machine_gui`.
