# 자주 막히는 것

## 빌드

**`std` 가 없다고 한다 / `format!`·`String`·`Vec` 가 없다**
모드는 `#![no_std]` + `extern crate alloc;` 다. 쓰는 것마다 가져온다.

```rust
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
```

`vec!` 도 `use alloc::vec;` 가 필요하다. `String::from`·`to_string` 은 `ToString`(`use alloc::string::ToString;`)이 필요하다.

**`f32::sin`·`cos`·`sqrt`·`powf`·`floor`·`round` 가 없다**
`no_std` 에는 이 부동소수점 메서드가 없다 (`abs`·`min`·`max`·`clamp` 는 된다). 대신: `pose::sin`·`cos`·`sqrt` (f32), `ui2::ease::*`, 직접 근사 (예제 `fx_spell` 의 7차 테일러). `{:.1}` 같은 포맷은 된다.

**`can't find crate for std` / 타깃 오류**
`rustup target add wasm32-unknown-unknown`. 빌드는 `cargo build --target wasm32-unknown-unknown --release`.

**cargo 가 상위 워크스페이스에 묶으려 한다**
`Cargo.toml` 에 빈 `[workspace]` 줄이 있어야 한다. 예제 전부 그렇다.

**`mc189_mod!`·`mc189_mod_v5!` 인수가 안 맞는다는 오류**
인수 순서가 정해져 있다 (`mc189_mod_v5!` 는 `id, name, version, description, authors, groups, side, common, client, server_tick, block_hook, client_te, item_hook, ent_hook, server_init, event, net_recv, container_hook, container_draw`). `mc189_mod!` 는 `abi = 4` 에서 `caps`, `groups`, `depends` 의 순서도 정해져 있다 (`groups` 는 `authors` 다음, `depends` 는 맨 끝). 매크로 안 문자열에는 `"` 와 `\` 를 넣지 않는다.

**`static mut` 를 쓰고 싶다**
쓰지 않는다. 상태는 모드 구조체 필드에 둔다. v5 틀처럼 구조체가 없으면 `core::sync::atomic` 이나 `store` 를 쓴다.

**`Event` 의 `match` 가 컴파일은 되는데 나중에 깨진다**
`Event` 에 변형이 계속 늘어나니 항상 `_ => {}` 를 둔다.

## 로드와 실행

**모드가 목록에 안 뜬다 / 빨간 「불러오기 실패」**
1. `bash tools/mods-check.sh <파일>.wasm` 부터. 모드 정보·내보내기·판·import 를 본다.
2. `disabled.json` 에 그 id 가 있는지, `state.json` 이 `{"enabled": false}` 인지 (「모드」 화면에서 켠다).
3. 판이 맞는지 ([abi.md](abi.md)). `groups` 에 쓰는 묶음이 다 있는지.

**고쳤는데 옛날 동작을 한다**
`mc189 mod dev` 를 켜 두면 저장할 때마다 저절로 바뀐다 ([tools.md](tools.md)). 아니면 「모드」 화면에서 「다시 불러오기」. 그래도 같으면 컴파일 캐시를 지운다 (`rm -rf ~/.cache/mc189rs/mods/`).

**모드가 저절로 꺼졌다**
알림에 나온 까닭부터 읽는다. 패닉이면 「패닉(파일:줄:칸: 메시지) — 함수 (export 안)」 꼴이다 ([tools.md](tools.md) 의 「패닉 알림 읽기」). 함수 이름이 안 나오면 `strip = "debuginfo"`, 메시지가 고정 글이면 기능 `panic-message`. 그 밖의 까닭: 시간 한도(보통 호출 5~6 ms, `init` 100 ms)나 메모리(64 MiB)를 넘었거나 트랩이 났다. 채팅과 `[mod:<id>]` 로그에 이유가 나온다. 프레임마다 도는 `hud`·`world`·`ScreenDraw` 에서 `Vec`·`String` 을 새로 만들지 않는다. 읽기 API(`ents::entities`·`world::blocks`)는 틱에서 한 번 읽어 둔다.

**`keys::register` 가 `init` 밖에서 불려 꺼졌다**
`init` 안에서만 된다.

**`ctl::action` 이 false**
진짜 키 누름 이벤트를 처리하는 중이 아니거나 그 누름에서 이미 한 번 썼다.

**`world::blocks` 가 -1/None**
영역이 한 변 64, 높이 256 을 넘었다. 한 호출이 약 3.4 ms 라 최대 영역을 매 프레임 읽지 않는다.

## 서버·콘텐츠

**접속하면 「모드 판이 서버와 다릅니다」**
클라와 서버의 wasm(sha256)이 다르거나, `common` 의 등록이 양쪽에서 다르다. `common` 에서 조건 분기를 하지 않는다.

**서버 함수가 아무것도 안 한다 / -1**
훅·`server_tick`·`event` 밖에서 불렀다. 등록류만 `server_init` 에서 된다.

**일반 서버(Paper 등)에서 블록·아이템이 안 보인다**
정상이다. v5 콘텐츠는 isrv 전용이다. v1~v4 의 보이는 것만 바꾸는 모드는 어디서나 돈다.

## 허용과 금지

이 프로젝트의 원칙은 **플레이 이득을 주는 기능은 만들지 않는다**이다. 금지된 것은 「쓰면 안 되는 함수」가 아니라 **아예 없는 함수**다. 없는 import 를 쓰는 wasm 은 게임이 로드를 거부하고 `mods-check.sh` 도 실패시킨다. 전체 설명과 이유는 `docs/mods.md` 의 **7장 「허용과 금지, 그리고 이유」** 가 기준이다 (바꾸지 않았다). 요약만 적는다.

없는 것 셋:

1. **아무 패킷이나 직접 보내기.** 있는 것: 사람이 친 것과 같은 `chat::send`(1초 1회), `ctl::action`(키 한 번 = 행동 한 번), 서버가 연 채널만의 `channel_send`. 받기는 읽기 전용이다.
2. **진짜 키 입력 없이 저절로 클릭·조준·이동.** 오토클릭·에임봇·자동 설치는 만들 수 없다. `set_hold`(토글 스프린트·웅크리기)와 `freelook`(화면 카메라만)은 있다.
3. **블록을 뚫고 그리기.** `world::line`·`bbox`·`text` 는 항상 깊이 검사를 한다.

그 밖에 없는 것: 리치·히트박스·속도 같은 물리·판정 값 바꾸기, FOV 넓히기(줌만), 그리는 범위 밖 엔티티 읽기.

API 가 다 막지 못하는 것은 제작자에게 부탁한다. 읽기 API 는 벽 뒤 블록·엔티티도 읽는다. 읽은 값을 HUD 에 띄워 광석 찾기·레이더가 되는 모드는 만들지 않는다.

**v3 이후도 같은 원칙이다.** 모델·애니메이션·카메라·소리는 그리기 전용이라 히트박스·충돌·서버로 가는 위치는 정품 그대로다. 콘텐츠(아이템·창·탈것·블록·몹)는 **서버가 정의하고 판정한다.**

**저작권.** 종류(아이디어)는 따라 해도 된다. 모델·텍스처·소리·글은 **직접 만든다.** 다른 모드·게임·클라이언트의 PNG·모델·소리를 넣지 않고, 정품 마인크래프트 에셋도 묶음에 넣지 않는다 (정품 그림·소리는 이름으로 빌려 쓴다). 남의 스킨 PNG 를 `skin_override` 에 쓰지 않는다.

## 공개 서버에서 쓰려면 (심사)

- 자동 승인: `base`·`fx`·`render`·`ui`·`store` 묶음만 쓰고 `chat::send`·`ctl::channel_send`·`ctl::freelook` 을 안 쓰는 모드.
- 사람 승인 검토가 필요: `content`·`server`·`container` 묶음, 입력·송신 함수(`set_hold`·`action`·`freelook`·`chat::send`·`channel_send`), `caps`, `gameplay`.
- 직접 만든 모드는 싱글과 허락한 서버에서는 바로 돈다.

## 어디서 더 보나

- 설계 배경과 표: `docs/ko/spec/mods-v5.md`(블록·아이템·몹 JSON), `mods-v6-container.md`, `mods-v6-server.md`, `mods-v6-ui.md`, `mods-v7.md`.
- 예제: `mods-examples/`. 만든 것을 검사: `tools/mods-check.sh`, 설치: `tools/mkmod.sh`.
