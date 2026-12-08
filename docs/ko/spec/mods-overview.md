> **새 문서는 [`docs/ko/sdk/`](../sdk/README.md) 에 있다.** 이 파일은 판(v1→v2→v3) 역사 순서로 쓰인 옛 통합 문서이고, v4 이후(서버·블록·UI 등)가 빠져 있다. 처음 만들거나 할 일로 찾으려면 `docs/ko/sdk/` 를 보고, 이 파일은 7장 「허용과 금지」의 기준으로 남긴다.

# mc189rs 모드 만들기 (모드 제작자용 안내)

> 이 문서는 모드를 만드는 사람을 위한 안내다. 설계 배경은 `docs/ko/spec/mods.md`(v1)·`docs/ko/spec/mods-v2.md`(v2)에 있다.
> 레이아웃·시그니처의 **기준은 `docs/ko/spec/mods-v2-abi.md`**(v2 확정 표)·`docs/ko/spec/mods-v3-abi.md`(v3 모델·애니메이션)·`docs/ko/spec/mods-v3-protocol.md`(v3 콘텐츠 채널)이다. 이 문서와 다르면 그 표가 맞다. v3 설계 배경은 `docs/ko/spec/mods-v3.md`.
> 「(…확정 후 채움)」은 해당 레인이 아직 정하지 않은 세부다. 지어내지 않고 비워 둔다.

## 1. 모드가 뭔가

모드는 **wasm 파일 1개**다. `wasm32-unknown-unknown` 으로 빌드한 WebAssembly 모듈이고, 게임은 이 모듈을 샌드박스 안에서 실행한다.

- 모드는 게임을 죽이거나 파일·네트워크를 마음대로 쓸 수 없다. 쓸 수 있는 것은 이 문서의 ABI 함수뿐이다.
- ABI 는 두 판이 있다. 모드의 `mc_abi()` 가 돌려주는 값으로 고른다.
  - **v1** (`mc_abi() == 1`): HUD 그리기·채팅·키·내 플레이어 상태 (§4).
  - **v2** (`mc_abi() == 2`): v1 전부 + 인벤토리·효과·스코어보드·탭·블록·엔티티 읽기, 아이템·그림·월드 공간 그리기, 「키 한 번 = 행동 한 번」 조작, 모드 설정 화면, 플러그인 채널 (§5).
  - **v3** (`mc_abi() == 3`): v2 전부 + 뼈 자세·이모트·치장 모델·HD 스킨·커스텀 엔티티 모델·카메라·반복 소리(**보이는 것만** 바꾼다), 그리고 우리 전용 서버와 같이 도는 아이템·탭·창·탈것 콘텐츠(**서버가 판정**) (§6). integ 호스트·SDK·예제에 구현돼 있다.
  - v1 모드는 v2·v3 에서도 그대로 돈다. **모드가 자기 `mc_abi()` 보다 높은 판의 import 를 쓰면 로드를 거부한다** (v1 이 v2·v3, v2 가 v3).
- 모드는 **이득을 주는 기능을 만들 수 없게** 설계됐다. 무엇이 없고 왜 없는지는 §7 을 본다.
- 모드가 하나도 없으면(또는 모드 로더를 끄면) 게임 동작은 정품 1.8.9 와 같고 추가 비용은 분기 하나다.

## 2. 설치 · 켜기 · 끄기

### 2.1 모드 폴더

다음 순서로 처음 맞는 곳을 쓴다.

1. 환경변수 `MC189RS_MODS_DIR` 가 있으면 그 폴더
2. `MC189RS_OPTIONS` 가 가리키는 options.txt 와 같은 폴더의 `mods/`
3. 기본: `~/.config/mc189rs/mods/`

이 폴더에 `.wasm` 파일을 넣는다. 파일 이름은 아무거나 된다. 모드 식별자는 파일 이름이 아니라 모드 안의 `id` 다.
여러 모드의 그리기 순서와 이벤트 순서는 **파일 이름 순서**다.

### 2.2 「모드」 화면

타이틀 화면 또는 일시정지 메뉴의 「모드」 버튼으로 연다.

- 줄마다 켜짐/꺼짐을 바꾼다. 「다시 불러오기」를 누르면 바로 적용되고, 안 누르면 다음 실행부터 적용된다.
- 맨 위 왼쪽 「모드 로더: 켜짐/꺼짐」: 끄면 모든 모드를 내리고 순수 바닐라로 돈다. 다음 실행에도 유지된다.
- 맨 위 오른쪽 「다시 불러오기」(핫 리로드): 폴더를 다시 훑고 바뀐 모드를 새로 불러온다. 게임이 폴더를 1초마다 보고 있다가 파일이 바뀌면 노란 「바뀐 모드 있음」을 띄운다. 자동으로 적용하지는 않는다.
  - 다시 불러오면 **모든 모드가 `mc_shutdown` → 새 인스턴스 → `mc_init` 부터 다시 시작**한다. 안 바뀐 모드도 마찬가지다.
  - 컴파일은 그동안 백그라운드에서 하고, 그사이에도 옛 모드는 계속 돈다.
- 불러오기에 실패한 모드는 빨간 「불러오기 실패: 이유」로 보인다. 나머지 모드는 계속 불러온다.
- v2: 줄마다 「설정」 버튼이 생기고, 누르면 그 모드에 `open_settings` 이벤트가 간다 (§5.7, 아직 미구현 — §5.9).

### 2.3 모드 폴더 안의 파일

| 파일 | 형식 | 뜻 |
|---|---|---|
| `disabled.json` | 꺼 둔 모드 id 의 JSON 문자열 배열, 이름순. 예: `["chat_time", "keystrokes"]` | 「모드」 화면에서 끈 모드. 없거나 읽지 못하면 빈 목록(전부 켬) |
| `state.json` | `{"enabled": true}` 또는 `{"enabled": false}` | 모드 로더 켜짐/꺼짐 |
| `keys.json` | `{"모드id:키이름": 키코드, …}` | 조작 화면 「모드」 분류에서 사용자가 바꾼 키. 모드가 사라졌다 다시 나타나도 이 값을 쓴다 |
| `<id>.json` | 키 → 문자열 값 JSON 객체 | 그 모드의 설정 (`config_get`/`config_set`). 값은 모두 문자열로 저장된다 |

설정 파일은 종료할 때, 로더를 끌 때, 다시 불러올 때, 그 모드가 오류로 꺼질 때 저장된다.

### 2.4 모드 정보 (커스텀 섹션 `mc189-mod`)

모드 정보는 wasm 안의 커스텀 섹션 `mc189-mod` 에 JSON 으로 들어간다. SDK 의 `mc189_mod!` 가 만들어 준다.

```json
{"id":"keystrokes","name":"Keystrokes","version":"1.0.0","description":"WASD 와 마우스 키 표시","authors":["shino"]}
```

- `id`: `[a-z0-9_]{1,32}` 만 허용한다. 같은 id 가 둘이면 뒤의 모드는 불러오지 않는다.
- `name`, `version`: 모드 목록에 보인다. 이름이 비면 id 를 쓴다.
- `description`, `authors`: 선택 항목이다.

## 3. 러스트로 만드는 순서

1. 대상 추가: `rustup target add wasm32-unknown-unknown`
2. 새 라이브러리 크레이트를 만든다. `Cargo.toml`:

   ```toml
   [package]
   name = "my_mod"
   version = "1.0.0"
   edition = "2021"

   [workspace]                # 다른 워크스페이스와 분리

   [lib]
   crate-type = ["cdylib"]

   [dependencies]
   mc189-mod-sdk = { path = "<저장소>/mods-sdk" }

   [profile.release]          # 크기 줄이기 (예제들과 같음)
   opt-level = "z"
   lto = true
   codegen-units = 1
   panic = "abort"
   strip = "debuginfo"
   ```

3. `Mod` 트레이트를 구현하고 `mc189_mod!` 로 모드 정보와 진입점을 선언한다. SDK 는 `no_std` + `alloc` 이다.

   ```rust
   #![no_std]
   extern crate alloc;

   use alloc::format;
   use mc189_mod_sdk::{client, hud, mc189_mod, sub, subscribe, Mod};

   struct FpsCps;

   impl Mod for FpsCps {
       fn init() -> Self {
           subscribe(sub::HUD);          // 받을 이벤트를 init 에서 등록
           FpsCps
       }
       fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
           let c = client();
           hud::text(2.0, 2.0, 0xFFFF_FFFF, true, &format!("FPS: {}", c.fps));
       }
   }

   mc189_mod!(FpsCps, id = "fps_cps", name = "FPS/CPS", version = "1.0.0",
              description = "FPS 표시", authors = ["shino"]);
   ```

   - `Mod` 의 메서드: `init() -> Self`(필수), `tick`, `hud(partial, gw, gh)`, `event(ev) -> bool`(true = 취소), `shutdown`.
   - `mc189_mod!` 는 `mc_abi`·`mc_alloc`·`mc_init`·`mc_tick`·`mc_hud`·`mc_event`·`mc_shutdown` export 와 `mc189-mod` 섹션을 만든다.
   - 매크로 안의 문자열에는 `"` 와 `\` 를 넣지 마라. JSON 에 그대로 들어간다.
   - 키 등록(`keys::register`)은 **`init` 안에서만** 된다. 밖에서 부르면 그 모드가 꺼진다.
   - **v2 모드**: `mc189_mod!(MyMod, abi = 2, id = …, …)` 처럼 `abi = 2` 를 맨 앞에 쓴다. 그러면 `mc_abi()==2` 이고 `mc_world(partial: f32)` export 가 생겨 `Mod::world(&mut self, partial)` 이 불린다. `abi` 를 안 쓰면 예전과 똑같은 v1 이다.
   - v2 래퍼 모듈: `inv::{inventory, effects, equipment}`, `ents::{entities, name}`, `world::{block, blocks, height, line, bbox, text}`, `board::{scoreboard, tab, strip_codes}`, `ctl::{set_zoom, set_hold, freelook, action, channel_send, sound}`, `ui::{open, button, slider}`, `hud::{item, image_load, image}`, 작은 JSON 읽개 `json`. 화면·패킷·채널 이벤트는 `Event::{PacketIn, ScreenDraw, ScreenMouse, ScreenKey, ScreenClose, OpenSettings, ChannelRecv}` 로 온다.
   - `Event` 에 변형이 계속 늘어나므로 `match` 에는 `_ =>` 를 꼭 둔다.
4. 빌드: `cargo build --target wasm32-unknown-unknown --release`
5. 검사: `bash tools/mods-check.sh target/wasm32-unknown-unknown/release/<이름>.wasm`
6. 설치: `bash tools/mkmod.sh <예제 이름 또는 크레이트 경로>` 가 빌드·검사·복사를 한 번에 한다. 복사 위치는 `${MC189RS_MODS_DIR:-~/.config/mc189rs/mods}/<크레이트 이름>.wasm` 이다. 직접 복사해도 된다. 예제 이름은 §8 을 본다.

## 4. ABI v1

모든 정수는 리틀엔디언이다. 문자열은 UTF-8 이고, `(ptr: u32, len: u32)` 로 모드의 선형 메모리를 가리킨다.

### 4.1 모드가 내보내는 함수 (exports)

| 이름 | 시그니처 | 필수 | 뜻 |
|---|---|---|---|
| `memory` | 메모리 | 예 | 호스트가 읽고 쓰는 선형 메모리 |
| `mc_abi` | `() -> u32` | 예 | ABI 버전 `1` 또는 `2`. 그 밖의 값이면 로드를 거부한다 |
| `mc_alloc` | `(len: u32) -> u32` | 예 | 호스트가 이벤트 데이터를 넣을 자리를 받는다 |
| `mc_init` | `()` | 예 | 로드 직후 한 번 호출. 키 등록·설정 읽기·구독을 여기서 한다 |
| `mc_tick` | `()` | | 20Hz 클라이언트 틱마다 (구독했을 때만) |
| `mc_hud` | `(partial: f32, gw: u32, gh: u32)` | | HUD 를 그릴 때. F1 로 숨겼거나 화면이 열려 있으면 부르지 않는다 |
| `mc_event` | `(kind: u32, ptr: u32, len: u32) -> u32` | | 이벤트. 반환값 bit0 = 취소 (취소할 수 있는 이벤트만 효과 있음) |
| `mc_shutdown` | `()` | | 종료·모드 끄기·다시 불러오기 직전 |
| `mc_world` | `(partial: f32)` | | **v2 만.** 월드 공간 그리기 때 (§5.4). 구독 bit9 를 켠 모드만 불린다 |

선택 export 가 **있는데 시그니처가 틀리면 로드를 거부**한다. 조용히 무시하지 않는다.

데이터가 있는 이벤트는 매번 `mc_alloc(len)` → 호스트가 씀 → `mc_event(kind, ptr, len)` 순서다. 데이터가 0바이트인 이벤트는 `mc_alloc` 없이 `mc_event(kind, 0, 0)` 이다. SDK 의 이벤트 버퍼는 하나를 재사용하므로 **다음 `mc_alloc` 전까지만 유효**하다.

### 4.2 호스트 함수 (imports, 모듈 이름 `mc`)

| 이름 | 시그니처 | 뜻 |
|---|---|---|
| `log` | `(ptr, len)` | stderr 에 `[mod:<id>] …` 로 남긴다 |
| `subscribe` | `(mask: u32)` | 받을 이벤트 비트 (§4.3, §5.6) |
| `hud_text` | `(x: f32, y: f32, argb: u32, shadow: u32, ptr, len) -> f32` | 글자 그리기. **그린 폭**을 돌려준다 (끝 x 가 아니다) |
| `hud_rect` | `(x0, y0, x1, y1: f32, argb: u32)` | 채운 사각형 |
| `text_width` | `(ptr, len) -> f32` | 글자 폭 (GUI 픽셀) |
| `player` | `(out_ptr, out_len) -> u32` | 내 플레이어 `PlayerV1`(64바이트). 쓴 바이트 수를 돌려준다 |
| `client` | `(out_ptr, out_len) -> u32` | `ClientV1`(32바이트) |
| `key_register` | `(name_ptr, name_len, default_lwjgl: i32) -> u32` | 조작 화면 「모드」 분류에 키를 더하고 id 를 돌려준다. **`mc_init` 안에서만** |
| `key_down` | `(id) -> u32` | 그 키가 지금 눌려 있는지 |
| `chat_show` | `(ptr, len)` | 내 채팅창에만 보이는 줄 (색 코드 허용, 한 줄 최대 4096바이트). 다시 `chat_recv` 를 일으키지 않는다 |
| `chat_send` | `(ptr, len)` | 서버로 채팅·명령. 사람이 친 것과 같은 패킷. 모드마다 **1초에 1번**, 앞뒤 공백을 잘라 100글자까지. `§`·제어 문자가 있거나 비어 있으면 버린다 |
| `config_get` | `(key_ptr, key_len, out_ptr, out_len) -> i32` | 설정 값. 값의 전체 바이트 수를 돌려준다 (out 보다 길면 잘라 씀). 없으면 -1 |
| `config_set` | `(key_ptr, key_len, val_ptr, val_len)` | 설정 값 쓰기 (파일 저장은 §2.3 때) |
| `now_ms` | `() -> u64` | 유닉스 에포크 밀리초 (UTC 벽시계) |

**`PlayerV1`** (64바이트): `x, y, z: f64` @0/8/16 (프레임 보간된 발 위치), `yaw, pitch: f32` @24/28 (정품 rotationYaw/Pitch, 도, yaw 는 감기지 않은 값), `health, max_health: f32` @32/36, `food: i32` @40, `xp_level: i32` @44, `xp_progress: f32` @48, `gamemode, on_ground, sprinting, sneaking: u8` @52..56, `held_item_id: i16` @56 (빈손 -1), 나머지는 패딩이다.

**`ClientV1`** (32바이트): `fps u32` @0, `cps_left u32` @4, `cps_right u32` @8, `ping_ms i32` @12 (모르면 -1), `gui_scale u32` @16, `server_addr_len u32` @20, `flags u32` @24 (bit0 월드 안, bit1 GUI 열림, bit2 멀티, bit3 HUD 배치 편집기 열림 — 평소 숨기는 HUD 도 이때는 그려야 편집기에 요소로 나온다, bit4 3인칭 시점 — RTM-B), `_reserved u32` @28.

### 4.3 이벤트 (v1)

| kind | 구독 비트 | 이름 | 데이터 | 비고 |
|---|---|---|---|---|
| — | bit0 | tick | — | `mc_tick` 호출 |
| — | bit1 | hud | — | `mc_hud` 호출 |
| 2 | bit2 | chat_recv | `§` 색 코드가 남은 평문 UTF-8 | 취소할 수 있다. **처음 취소한 모드에서 멈추고** 뒤 모드는 그 채팅을 받지 않는다. 액션바는 오지 않는다 |
| 3 | bit3 | key | `code: i32, down: u8` (5바이트) | 화면이 열려 있지 않을 때만. 마우스 단추는 code -100(왼)·-99(오른)·-98(가운데) |
| 4 | bit4 | gui_open | 화면 이름 UTF-8 | 열리거나 바뀔 때만 (닫힐 때는 없음). 이름: mods, resourcepacks, options, achievements, stats, game_over, pause, inventory, chat, sign, book, disconnected, credits, demo, confirm_link, resourcepack_prompt, download_terrain |
| 5 | bit5 | join | 접속 주소 | Join Game 패킷마다 |
| 6 | bit6 | leave | — | 끊김·게임 끝 (join 이 있었을 때 한 번) |
| 7 | bit7 | title_screen | — | 타이틀 화면이 열릴 때마다 |

화면이 열리면 호스트가 모든 모드 키의 눌림을 뗀다.

## 5. ABI v2

v2 는 v1 에 **더하기만** 한다. 아래 import 는 `mc_abi() == 2` 인 모드만 쓸 수 있다.

### 5.1 공통 규칙

- 모든 값은 리틀엔디언이다. 구조체는 아래 오프셋 그대로이고 사이에 패딩이 없다.
- out 버퍼를 받는 함수는 `(out_ptr: i32, out_len: i32) -> i32` 다.
  - 성공하면 **쓴 바이트 수(0 이상)** 를 돌려준다.
  - 버퍼가 모자라면 **필요한 바이트 수를 음수로** 돌려준다. 예: -40 이면 40바이트가 필요하다. 그만큼 키워서 다시 부른다.
  - 포인터가 메모리 범위 밖이면 트랩이 나고 그 모드는 꺼진다.

### 5.2 구조체

**`ItemV2`** (8바이트)

| 오프셋 | 타입 | 뜻 |
|---|---|---|
| 0 | i16 | 아이템 id (빈 칸 0) |
| 2 | u8 | 개수 (빈 칸 0) |
| 3 | u8 | 인첸트 있음 1/0 |
| 4 | i16 | 내구도 (damage/meta) |
| 6 | i16 | 최대 내구도 (모르면 0) |

**`EffectV2`** (8바이트): `id u8` @0, `amplifier u8` @1, `duration_ticks i32` @2 (남은 틱), `ambient u8` @6, `particles u8` @7.

**`EntityV2`** (52바이트)

| 오프셋 | 타입 | 뜻 |
|---|---|---|
| 0 | i32 | 엔티티 id |
| 4 | u16 | kind: 플레이어 `0xFFFF`, 몹 = 스폰 타입, 물체 = `0x8000 \| 타입` |
| 6 | u16 | flags: bit0 불붙음, bit1 웅크림, bit2 달리기, bit3 투명, bit4 땅 위 |
| 8·16·24 | f64 | x, y(발), z |
| 32·36·40 | f32 | yaw, pitch, head_yaw (도) |
| 44 | f32 | health (모르면 -1) |
| 48 | f32 | max_health (모르면 -1) |

### 5.3 읽기

| 함수 | 결과 |
|---|---|
| `inventory(out, len) -> i32` | 내 인벤토리 0..44칸 × `ItemV2` = 360바이트, 창 0 번호 순서 |
| `effects(out, len) -> i32` | 내 물약 효과 `EffectV2` 배열. 개수 = 반환값 / 8 |
| `scoreboard(out, len) -> i32` | 사이드바 JSON: `{"title":"§…","lines":[{"text":"§…","score":n}]}`. 팀 접두·접미가 붙은 정품 표시 문자열 |
| `tab(out, len) -> i32` | 탭 목록 JSON: `{"header":"…","footer":"…","players":[{"name":"…","display":"§…","ping":n,"gamemode":n}]}` |
| `block(x, y, z: i32) -> i32` | 불러온 청크의 블록 `id<<4 \| meta`. 청크가 없으면 -1 |
| `blocks(x0,y0,z0, x1,y1,z1: i32, out, len) -> i32` | 상자 영역의 u16 배열. 끝 좌표 포함. 순서는 y 바깥, z 가운데, x 안쪽(x 가 가장 빠름). 한 변 최대 64, y 최대 256이고, 넘으면 -1. 필요 바이트 = 칸 수 × 2 |
| `height(x, z: i32) -> i32` | 그 기둥에서 가장 높은 불투명 블록의 y. 없으면 -1 |
| `entities(out, len) -> i32` | **우리 클라가 그리는 범위 안**의 엔티티 `EntityV2` 배열. 개수 = 반환값 / 52 |
| `entity_name(id: i32, out, len) -> i32` | 표시 이름 UTF-8 (`§` 포함 가능). 없으면 -1 |
| `entity_equip(id: i32, out, len) -> i32` | 장비 `ItemV2` 5개 = 40바이트. 순서: **손, 신발, 바지, 갑옷, 투구**. 모르면 빈 칸 |

### 5.4 그리기 · 자원

| 함수 | 결과 |
|---|---|
| `hud_item(x, y, id, damage, count, ench: i32)` | 정품 아이템 그리기 (RenderItem.renderItemAndEffectIntoGUI + 개수·내구도 막대 renderItemOverlays, 핫바와 같은 길). `mc_hud`·화면 그리기 안에서만, 한 프레임 256개. `ench` 는 받지만 반짝임이 게임에 아직 없어 그리지 않는다 |
| `image_load(png_ptr, len: i32) -> i32` | 모드가 가진 PNG 를 텍스처로 만든다. 핸들(0 이상) 또는 실패 -1. **모드당 16장, 한 장 512×512 이하, PNG 2MB 이하.** 모드를 내리거나 다시 불러오면 칸을 돌려받는다 |
| `hud_image(h, x, y, w, h: i32, u0, v0, u1, v1: f32, argb: u32)` | 그 텍스처를 HUD 에 그린다 (uv 0..1 = 그 그림 전체). `mc_hud`·화면 그리기 안에서만 |
| `world_line(x0,y0,z0, x1,y1,z1: f64, argb: u32, width: f32)` | 월드 공간 선 — **깊이 검사 켜짐**. 굵기 1..10 px (화면 공간). 선·상자 합쳐 한 프레임 8192개 |
| `world_box(x0,y0,z0, x1,y1,z1: f64, argb: u32)` | 월드 공간 상자 테두리 12모서리 — **깊이 검사 켜짐**, 1px (F3+B renderDebugBoundingBox 굵기) |
| `world_text(x, y, z: f64, argb: u32, ptr, len: i32)` | 월드 공간 이름표 — **깊이 검사 켜짐**. 정품 renderLivingLabel 과 같은 빌보드·크기·검정 0.25 배경, `§` 색 코드. 한 프레임 512개, 한 줄 256바이트. 벽 너머로 흐리게 보이는 판은 없다 |
| `sound_play(name_ptr, len: i32, vol, pitch: f32)` | 나에게만 들리는 정품 소리 (위치 없음, 예: `random.orb`). 이름은 64바이트 이하의 영숫자·`._:-/`. 볼륨은 0..1, 피치는 0.5..2 로 자른다. 1초 20회 |

`world_*` 는 **`mc_world` 안에서만** 그려진다. `mc_world` 는 구독 bit9 를 켠 모드만 불린다. `mc_world` 밖에서 부른 `world_*`·HUD 밖에서 부른 `hud_*` 가 어떻게 되는지(무시인지 트랩인지)는 미확인이다.

### 5.5 조작

| 함수 | 규칙 |
|---|---|
| `set_zoom(mul: f32)` | FOV 배율 0.1..1.0. **좁히기(줌)만** 되고 넓히기는 안 된다. 매 프레임 유지된다 |
| `set_hold(kind, on: i32)` | kind 0 토글 스프린트, 1 토글 웅크리기. 사람이 그 키를 누르고 있는 것과 똑같이 취급한다 (정품 KeyBinding.pressed) |
| `freelook(on: i32)` | 카메라만 따로 돌린다. 서버로 가는 시선(C05)은 그대로다 |
| `action(kind, arg: i32) -> i32` | **진짜 키 누름 이벤트(kind 3, down=1)를 처리하는 중에만, 그 누름 한 번에 1회** 성공(1). 그 밖에는 -1. kind 0 핫바 슬롯 선택(arg 0..8), 1 아이템 사용(우클릭 한 번), 2 아이템 버리기(Q), 3 인벤토리 열기, 4 HUD 배치 편집기 열기(月蝕 확장 — 이것만 모드 화면의 클릭·키 처리 중에도 받고, 열린 모드 화면은 닫힌다). **공격·이동·시선 회전은 없다** |
| `channel_send(name_ptr, name_len, data_ptr, data_len)` | 플러그인 채널(C17). **반환값 없음.** 규칙은 §5.8 |

- 「키 누름」에는 마우스 단추(code -100·-99·-98)의 누름도 들어간다. 같은 키 이벤트 경로로 오기 때문이다.
- 1회 제한은 **모드마다** 센다. 한 누름에 모드 A 와 모드 B 가 각자 한 번씩 부를 수 있다.
- 호스트는 key 이벤트를 보내기 **전에** 그 모드 키의 눌림 상태(`key_down`)를 먼저 갱신한다. 그래서 이벤트 안에서 `key_down` 으로 「새로 눌림」을 판정해도 된다.

### 5.6 이벤트 (v2 에서 더한 것)

| 구독 비트 | kind | 이름 | 데이터 |
|---|---|---|---|
| bit8 | 8 | packet_in | `id u8` + 원본 본문. 서버→클라 패킷 **읽기 전용**, 취소할 수 없다 |
| bit9 | 9 | world | 없음. `mc_world` 호출 시점 |
| bit10 | 13 | channel_recv | 채널 이름 길이 `u16` + 이름 + 데이터 |
| (구독 없음) | 10 | screen_draw | `gw u32, gh u32, mx i32, my i32, partial f32` (20바이트) |
| (구독 없음) | 11 | screen_mouse | `button i32, down u8, x i32, y i32` (13바이트) |
| (구독 없음) | 12 | screen_key | `code i32, char u32` (8바이트, 글자가 없으면 0) |
| (구독 없음) | 14 | screen_close | 없음 (Esc 로 닫힘) |
| (구독 없음) | 15 | open_settings | 없음 (「모드」 목록의 「설정」 버튼) |

화면 이벤트 10·11·12 는 그 모드의 화면이 열려 있을 때만 간다.

- screen_mouse 13바이트 오프셋: 0 button, 4 down, 5 x, 9 y (비정렬).
- **화면 이벤트(10·11·12·14·15)는 구독 비트로 보내지 않는다.** 화면을 연 모드(10·11·12·14)와 「설정」을 누른 모드(15)에게만 간다. 구독 비트 10 은 `channel_recv` 하나뿐이다.

### 5.7 모드 설정 화면

1. 사용자가 「모드」 목록에서 그 모드의 「설정」을 누른다 → 모드에 `open_settings`(15).
2. 모드가 `screen_open(id: u32)` 을 부른다 → 호스트가 모드 화면을 연다. 정품 GuiScreen 처럼 배경이 어두워진다.
3. 열린 동안 `screen_draw`(10) 마다 그린다. 그 안에서 `hud_*`·`hud_item`·`hud_image`·`ui_button`·`ui_slider` 를 쓴다.
   - `ui_button(x, y, w, h: i32, ptr, len: i32) -> i32`: 정품 GuiButton 모양(widgets.png). 마우스가 위에 있으면 1, 아니면 0. 높이는 20 으로 그린다.
   - `ui_slider(x, y, w, h: i32, ptr, len: i32, value: f32) -> f32`: 정품 GuiSlider 모양. 손잡이를 끌고 있으면 그 프레임 마우스로 구한 새 값 `(mx-(x+4))/(w-8)`(0..1)을, 아니면 받은 값을 0..1 로 잘라 돌려준다.
   - 클릭 처리는 `screen_mouse`(11)에서 모드가 직접 판정한다. 단추 위에서 누르면 호스트가 정품 클릭음(gui.button.press)을 낸다.
4. Esc 는 호스트가 닫고 `screen_close`(14)를 보낸다. 설정 저장은 여기서 `config_set` 으로 하면 된다.

- `screen_open(id: u32)`:
  - `id` 는 모드가 쓰는 화면 번호다. 호스트는 그 값을 그대로 둔다.
  - **사람 입력을 처리하는 중에만** 받는다: key down(kind 3, down=1), `open_settings`(15), 모드 화면 안의 마우스·키. 틱·HUD 에서 부르면 무시한다. 모드가 조작을 저절로 뺏지 못하게 하려는 것이다.
  - 게임 중에 열면 껍데기 화면이 뜨고, 닫으면 게임으로 돌아간다. 「모드」 목록에서 열면 그 화면 안에 그린다.
- 모드 화면이 열려 있는 동안에는 모드 HUD(`mc_hud`)를 그리지 않는다.

### 5.8 플러그인 채널

- 받기: 구독 bit10 → `channel_recv`(13).
- 보내기: `channel_send`. 다음 규칙을 모두 지켜야 한다.
  - **서버가 `REGISTER` 로 알린 채널만** 보낼 수 있다.
  - 모드마다 **초당 20회**까지다.
  - `MC|` 로 시작하는 정품 채널은 금지다 (`MC|BEdit`·`MC|BSign`·`MC|ItemName` 등은 정품 동작을 흉내 낸 위조가 된다).
- 데이터는 32767바이트 이하여야 한다.
- 어긴 호출은 **조용히 버려지고** 로그에 `channel_send 거부` 가 남는다. 반환값으로는 알 수 없다.
- **아직 게임이 C17 을 실제로 보내지 않는다 (미연결).** 호스트는 허용된 요청을 모아 두지만, 게임 쪽 송신 경로가 없다. REGISTER/UNREGISTER 받기는 연결돼 있다.

### 5.9 구현 상태 (integ e1fa71b 기준)

`docs/ko/spec/mods-v2-abi.md` §7 과 `mods-v2-host-handoff.md` 6차를 따른다. v2 import 25개는 **모두 링크된다.** 그래서 v2 예제 11개(v1 3·v2 8)가 모두 로드된다.

| 묶음 | 상태 |
|---|---|
| §5.2 레이아웃, §5.3 읽기 전부 | 구현 |
| §5.4 그리기·자원 전부, `mc_world` | 구현 |
| §5.7 화면 (`screen_open`·`ui_*`·이벤트 10~15·「설정」 버튼) | 구현 |
| `action`, `set_zoom`·`set_hold`·`freelook` | 구현 (줌은 FOV, 홀드는 이동 입력, 프리룩은 카메라에 연결) |
| `packet_in`·`world`·`channel_recv` 이벤트, REGISTER/UNREGISTER 받기 | 구현 |
| `channel_send` | 제한 검사는 구현. **게임 쪽 C17 송신은 미연결** (§5.8) |

## 6. ABI v3 — 보이는 모습과 서버 콘텐츠

v3 는 두 갈래다.

- **모델·애니메이션** (§6.2~§6.8): 뼈 자세, 이모트, 치장(붙이는 모델), HD 스킨, 커스텀 엔티티 모델, 카메라, 반복 소리. **보이는 것만 바꾼다.**
- **콘텐츠** (§6.9~§6.11): 아이템·크리에이티브 탭·모드 창·탈것·모드끼리 API. 우리 전용 서버와 같이 돈다. **서버가 판정하고, 클라 모드는 그리기·예측·키 전달만 한다.**

기준 표는 두 개다. 이 문서와 다르면 그 표가 맞다.

- 모델·애니메이션: `docs/ko/spec/mods-v3-abi.md` (A3, b2e49ad)
- 콘텐츠 채널: `docs/ko/spec/mods-v3-protocol.md` (B3, 61b07c8)

> 현재 integ 에 A3·B3·C3 변경이 합쳐져 있다. v3 호스트는 A3 13개와 B3 4개, 모두 17개 import 를 링크한다. 실제 예제 wasm 11개는 `target/mod-examples` 에 빌드해 호스트 시험에서 로드한다.

### 6.1 공통 규칙

- `mc_abi()` 가 **3** 을 돌려준다. v1·v2 모드는 그대로 돈다.
- v1 모드는 v2·v3 import 를, v2 모드는 v3 import 를 쓰면 로드를 거부한다. `tools/mods-check.sh` 도 실패시킨다.
- 레이아웃 규칙은 v2 와 같다: 리틀엔디언, `#[repr(C)]` 순서·패딩 없음, out 버퍼가 모자라면 필요한 바이트 수를 음수로.
- 메모리 범위 밖을 가리키면 트랩이다 (그 모드만 꺼짐). 값이 범위 밖이면(틀린 뼈 번호 등) -1 이다.
- v3 기능을 쓰는 모드가 없으면 v3 비용은 분기 하나다.
- v3 모드인데 v3 import 의 **wasm 시그니처**가 호스트와 다르면 링크에 실패한다. `tools/mods-check.sh` 는 v3 import 의 시그니처도 본다 (v1·v2 는 이름만).
- SDK (C3 `claude/mods-v3-sdk` 05b3bee): `mc189_mod!(MyMod, abi = 3, id = …, …)` 로 `mc_abi()==3` 이 되고 `mc_world` export 가 생긴다. `abi` 를 안 쓰면 v1, `abi = 2` 는 v2 그대로다.

  | 모듈 | 들어 있는 것 | 호스트 import |
  |---|---|---|
  | `pose` | 뼈 번호 상수 0..12, `Pose`(PoseV3 읽기·`FLAG_*`·`is_player`), `Bone{rot,pos}`, `set`, `emote_play`, 정품 MathHelper 표와 같은 `sin`/`cos`, 정품 ModelBiped 걷기 자세를 다시 계산하는 `biped(&Pose)` | `pose_set`, `emote_play` |
  | `model` | `Cube`·`Model`(ModelFileV1 쓰개 `to_json`), `load`·`free`, `Place`·`attach`·`detach`, `skin::{SKIN,CAPE}`·`skin_override`(None = 정품으로), `entity_model`(None = 해제) | `model_load`, `model_free`, `attach`, `detach`, `skin_override`, `entity_model` |
  | `cam` | `mode::{VANILLA,FOLLOW,SEAT}`·`camera_set`, `sound_loop`·`sound_loop_stop` | `camera_set`, `sound_loop`, `sound_loop_stop` |
  | `content` | `gesshoku:*` 채널 이름, 빅엔디안 `Reader`/`Out`, `read_content`·`read_veh`·`read_mod_frame` (§6.10) | 없음 (v2 `channel_recv` 로 받은 바이트를 읽는다) |
  | `modapi` | `export`·`reply`·`call`, `Event::ModCall`·`Event::ModReply` | `export_fn`, `mod_reply`, `call_mod` |

  - 이벤트는 `sub::POSE`(bit11) · `kind::POSE`(16) · `Event::Pose(pose::Pose)` 다.
  - SDK 에는 `res::image`·`res::model`(§6.9)·`veh_key_bind` 래퍼가 있다.

### 6.2 뼈 자세 (pose_override)

구독 비트 **bit11 `SUB_POSE`** 를 켜면 이벤트 **kind 16 `pose_override`** 가 온다.

- 언제: 정품 `setRotationAngles` 가 끝난 뒤, 그 엔티티를 그리기 직전.
- 누구: 카메라에서 가까운 순 **64 플레이어**. 현재 게임 연결은 플레이어만이다.
- 취소할 수 없다. 그리기 순서는 정품과 같다.

데이터 `PoseV3` (32바이트):

| 오프셋 | 타입 | 뜻 |
|---|---|---|
| 0 | i32 | 엔티티 id |
| 4 | u16 | kind (플레이어 0xFFFF, 몹 = 스폰 타입. v2 `EntityV2` 와 같음) |
| 6 | u16 | flags: bit0 웅크림 · bit1 예약(현재 0) · bit2 땅 위 · bit3 휘두르는 중 · bit4 물건 쓰는 중(활·먹기·막기) · bit5 망토 보임 |
| 8 | f32 | limbSwing (정품 인자 그대로) |
| 12 | f32 | limbSwingAmount |
| 16 | f32 | ageInTicks |
| 20 | f32 | headYaw (도) |
| 24 | f32 | headPitch (도) |
| 28 | f32 | swingProgress (0..1) |

이벤트 안에서 `pose_set(bone, rx, ry, rz, px, py, pz) -> i32` 로 뼈를 바꾼다.

- 회전은 **라디안**, 위치는 **픽셀**(1/16 블록).
- 성공 0. 이벤트 밖이거나 뼈 번호가 틀리면 -1.
- 한 이벤트에 최대 **12번**. 같은 뼈를 여러 번 부르면 마지막 값.

뼈 번호:

| 번호 | 뼈 | 정품 |
|---|---|---|
| 0 | head | `bipedHead` |
| 1 | body | `bipedBody` |
| 2 / 3 | right_arm / left_arm | `bipedRightArm` / `bipedLeftArm` |
| 4 / 5 | right_leg / left_leg | `bipedRightLeg` / `bipedLeftLeg` |
| 6 | head_overlay (모자층) | `bipedHeadwear` |
| 7 | body_overlay (겉옷층) | `ModelPlayer.jacket` |
| 8~11 | 오른팔·왼팔·오른다리·왼다리 겉옷층 | `rsleeve` / `lsleeve` / `rpants` / `lpants` |
| 12 | cape (망토) | 정품 LayerCape 자리 |

- 0~5 는 biped 몹에도 있다. **6~12 는 플레이어 전용**이고, 몹에 쓰면 -1.

### 6.3 이모트

`emote_play(id) -> i32`: 내 캐릭터가 이모트를 한다.

- `id` 는 0..=15. 모르는 id 면 -1.
- **40틱** 재생 뒤 저절로 끝난다. 움직이면 바로 끝난다.
- `id` 는 서버 이모트 목록의 순번이다. 이모트 동작은 모드가 `pose_override` 이벤트에서 `pose_set` 으로 직접 그린다 (예: `emote_wave` 는 `emote_play(0)` 뒤 오른팔·소매만 흔든다).
- 다른 사람에게 보이는 전파는 서버 채널(§6.11 `gesshoku:cosm`) 몫이다.
- 성공 0, id 가 16 이상이거나 음수면 -1.
- 호스트 시험은 `emote()` 값으로 현재 번호를 확인한다.

### 6.4 모델 파일과 치장 (attach)

모델은 **ModelFileV1** JSON 이다. 블록벤치 JSON 은 v3 에서 받지 않는다.

```json
{"v":1,"tex":[64,32],"cubes":[{"from":[-4,-8,-4],"size":[8,8,8],"uv":[0,0],"pivot":[0,0,0],"rot":[0,0,0],"mirror":false}]}
```

- 단위는 **픽셀**(1/16 블록). 큐브 하나 = 정품 `ModelRenderer` 상자 하나.
- `tex` 는 이 모델의 텍스처 크기 (가로·세로 1..=512). 면이 `tex` 밖으로 나가면 그 면은 버린다.
- 한도: 큐브 **2048**개, `size` 각 변 0..=256, JSON **256 KiB**.

함수:

| 함수 | 하는 일 |
|---|---|
| `model_load(ptr, len, tex) -> i32` | 메모리의 ModelFileV1 JSON 을 읽는다. `tex` 는 v2 `image_load` 핸들. 성공 핸들(≥0), 실패 -1 |
| `model_free(h)` | 모델 해제. 그 모델로 붙인 치장도 떼어진다 |
| `attach(entity, bone, model, ox, oy, oz, rx, ry, rz, scale) -> i32` | 뼈에 모델을 붙인다. 위치는 픽셀, 회전은 **도**, `scale` 은 0.1..=4 로 자른다. 성공 붙임 핸들(≥0), 실패 -1. 붙인 모델도 그 뼈 자세를 따른다 |
| `detach(h)` | 붙임 해제 |

- 동시에 붙일 수 있는 것은 **256개**다.
- 한 프레임에 그리는 붙임 큐브는 모든 모드 합쳐 **16384개**다. 넘치면 그 프레임엔 붙임 모델만 안 그린다. 정품 모델은 그린다.
- `pose_set` 의 회전은 라디안, `attach` 의 회전은 도다. 헷갈리기 쉽다.
- 현재 호스트는 플레이어 그리기 경로에서 `attach` 모델을 실제로 그린다. 몹에는 플레이어 뼈 경로가 없어 붙이지 않는다.

### 6.5 HD 스킨·망토 바꾸기

`skin_override(kind, tex) -> i32`

- `kind` 0 = 스킨, 1 = 망토. `tex` = `image_load` 핸들. `tex = -1` 이면 정품으로 되돌린다.
- **자기 플레이어만** 바꾼다. 스킨(kind 0)·망토(kind 1) 모두 호스트의 플레이어 그리기에 연결되어 있다. 망토는 정품 LayerCape 와 같은 자세 식으로 그리고, 망토 고르기 순서는 **모드 override > 마크 서버 `gesshoku:cosm` > 치장 서버(cosmo) > Mojang 정품** 이다(`entity::pick_cape`). 게임 옵션의 망토 부분(모델 부분 bit 0)을 끄거나 투명이면 안 그린다.
- 망토 그림 배치: 가로:세로가 22:17 이면 망토 칸만 담은 그림(정품 64×32 배치의 왼쪽 위 22×17 칸, 그 배수)으로 보고 UV 를 늘린다. 그 밖은 정품 64×32 배치(의 배수)로 본다.
- 크기: `image_load` 처럼 한 장 512×512 이하. 서버로 받는 스킨은 64 의 배수(64~512)·가로:세로 1:1 또는 2:1, 망토는 22k×17k (k=1~16) 다 (B3 표 §3). `skin_override` 에 직접 넣는 그림에도 같은 규칙을 거는지는 A3 표에 없다 (미확인).
- 성공 0, 실패 -1.
- HD 스킨 UV 는 모델 텍스처 크기로 나누어 정품 UV 를 비례시킨다 (`entity.rs`의 플레이어 그리기 경로).
- 직접 `skin_override` 하는 그림도 호스트의 512×512 한도를 적용한다. 서버 망토 크기 규칙은 `gesshoku:cosm` 수신 에셋에만 적용한다.

정품 망토(LayerCape)의 자세 계산은 정품 `bkp` 식을 옮겨 그린다. `skin_override(kind=1)` 그림도 이 자세 식 그대로 모드 그림 텍스처(`mod_model_gpu`, 최근접 필터)로 그린다.

月蝕 「망토 물리」(options.txt `gesshokuCapePhysics`, 기본 켬)가 켜져 있으면 어느 망토든 16 마디 천(`cape::Cloth`, 정품 LayerCape 입력만 씀)으로 그린다. 모드가 `pose_override` 로 망토 뼈(12)를 움직인 프레임은 천 대신 정품 판에 모드 자세 그대로 그린다. 끄면 정품 판과 비트 단위로 같다.

### 6.6 커스텀 엔티티 모델

`entity_model(kind, model) -> i32`: 서버가 알려 준 커스텀 엔티티 종류(탈것·펫)를 이 모델로 그린다.

- `model = -1` 이면 해제. 성공 0, 실패 -1.
- 그리기용 상태만 바뀐다. 히트박스·충돌은 서버가 스폰한 정품 엔티티 그대로다. Bind 된 탈것 종류의 순번을 찾아 일반 엔티티 그리기 경로에서 모드 모델을 그린다.

### 6.7 카메라

`camera_set(mode, ox, oy, oz, shake) -> i32`

- mode 0 = 정품 3인칭에 보정. mode 1·2(탈것 따라가기·운전석)는 호스트가 아직 거부한다.
- `ox..oz` 는 픽셀, `shake` 는 0..1. 모르는 mode 면 -1.
- **매 프레임 다시 불러야 유지된다.** 안 부른 프레임은 정품 카메라다.
- mode 0의 오프셋은 렌더 행렬에 적용된다. `shake`는 현재 값만 저장하고 렌더에는 적용하지 않는다. 조준과 서버로 가는 시선(C05)은 정품 그대로다.

### 6.8 반복 소리

`sound_loop(name_ptr, name_len, entity, vol, pitch) -> i32` / `sound_loop_stop(h)`

- 엔티티 위치에서 소리를 반복한다 (엔진음 등).
- 이름 규칙은 v2 `sound_play` 와 같다 (정품 소리 이름). 볼륨은 0..1, 피치는 0.5..2 로 자른다.
- **매 프레임 다시 불러야 이어진다.** 한 프레임 빠지면 멈춘다.
- 모드당 최대 **4개**. 성공 루프 핸들(≥0), 실패 -1.

### 6.9 자원 묶음 (커스텀 섹션 `mc189-res`)

모드 wasm 안에 PNG·모델을 넣는 칸이다.

| 항목 | 값 |
|---|---|
| 형식 | `u32 개수` 다음 항목마다 `u8 이름길이` · `이름` · `u32 길이` · `바이트` |
| 이름 | ASCII 1..=64자, `a-z 0-9 _ . / -` 만 |
| 종류 | `.png`(텍스처·스킨·망토) 또는 `.json`(ModelFileV1). **소리는 넣지 않는다** (정품 이름만 쓴다) |
| 개수 | 최대 **64** |
| 크기 | 섹션 전체 최대 **8 MiB**, PNG 한 장 512×512 이하 |
| 다시 불러오기 | 묶음도 새로 읽고 옛 핸들은 무효(-1). 모드를 내리면 전부 해제 |

- `u32` 는 **리틀엔디언**이다 (A3 `src/mods/res.rs`, 73cd601).
- 이름에 `..` 이 있거나 `/`·`.` 로 시작하거나 끝나면 안 된다. 같은 이름이 두 번 나와도 안 된다.
- 묶음이 하나라도 틀리면 **그 모드만 올라가지 않는다** (「모드」 화면 정보 칸에 이유). `mc189-res` 섹션이 여럿이면 첫 번째만 읽는다.
- 묶음은 v1·v2 모드에 있어도 검사는 한다. 하지만 아래 두 import 가 v3 전용이라 쓸 수는 없다.

이름으로 여는 import (이름은 **확정**):

| 함수 | 하는 일 |
|---|---|
| `res_image(name_ptr, name_len) -> i32` | 묶음의 `.png` 를 그림 핸들로 (v2 `image_load` 와 같은 핸들·칸 수 한도). 없거나 `.png` 가 아니면 -1 |
| `res_model(name_ptr, name_len, tex) -> i32` | 묶음의 `.json` 을 모델 핸들로 (`model_load` 와 같다. `tex` 는 그림 핸들). 없거나 `.json` 이 아니면 -1 |

- 다시 불러오면 새 묶음을 읽는다. 옛 핸들은 옛 인스턴스와 함께 사라진다.
- SDK 방법: `mc189_res!` 매크로로 섹션을 만들고 `res::image`·`res::model`로 연다. v3 예제 5개가 이 경로를 사용한다.
- `tools/mods-check.sh` 가 위 한도를 모두 본다.

### 6.10 콘텐츠: 아이템·탭·창·탈것

콘텐츠는 **서버가 정의를 보내 주고, 클라는 그리기만** 한다. 서버가 채널을 REGISTER 하지 않으면(일반 서버) 아무 일도 없다. 그게 정상이다.

**아이템**

- 서버가 `ItemDefs` 로 보낸다. id 는 4096~32000 이고, 정품 아이템 id(0~2256)와 겹치면 버린다.
- 슬롯 패킷(SetSlot·WindowItems·EntityEquipment)은 정품 경로 그대로 읽는다. 그리기·툴팁만 정의 표를 쓴다.
- 아이콘: 정품 아이템 모양 빌리기 · 모드 묶음의 16×16 PNG · 없음.

**크리에이티브 탭**

- 정품 탭 뒤에 붙는다. 한 화면 12개(위 6, 아래 6). 넘치면 ◀ ▶ 페이지.
- (ctab) **v5 모드는 자동으로 탭이 생긴다.** 내장 서버 isrv 가 모드가 등록한 블록·아이템·엔티티(소환 알)를 모아 모드마다 탭 하나를 보낸다.
  나누고 싶으면 `mc_common_init` 에서 `reg::creative_tab(json)` 을 부른다. 몹 알 색·이름은 `entity_def` 의 `egg`·`display`. 자세한 것은 `docs/ko/spec/mods-v5.md` §16.

**모드 창**

- 서버의 정품 S2D OpenWindow 에서 `windowType` 이 모드 창 종류와 같으면 모드 창으로 그린다.
- 칸 배치·진행 막대·글 줄은 `WindowKinds` 정의대로. 막대·글 값은 정품 S31 WindowProperty 로 온다.
- **칸 클릭은 정품 C0E 그대로다.** 새 클릭 패킷은 없다.

**탈것**

- 탈것 엔티티는 서버가 **정품 엔티티**(카트·보트 등)로 스폰한다. 히트박스·충돌·서버로 가는 위치는 그 정품 엔티티 그대로다.
- 정품 C0C(앞뒤·좌우·점프·내리기)는 항상 정품 경로로 먼저 나간다. 추가 키(가속·감속·경적 등)는 `gesshoku:veh` `Input` 으로, 키가 바뀐 틱 또는 1초에 한 번 보낸다. **진짜 키에서 온 값만.**
- 클라 예측: 내가 탄 탈것만. 서버 `State` 가 오면 확인된 입력까지 버리고 다시 적용한다. 8블록 이상 어긋나면 서버 위치로 순간 이동, 그 밑이면 틱마다 차이의 1/2 씩 줄인다.
- **예측 위치는 그리기·카메라·HUD 에만 쓴다.** 서버로 가는 C03~C06 에는 넣지 않는다.

**모드가 쓰는 것** (B3 `claude/mods-v3-content` eba6e58, 프로토콜 §7):

- 아이템·탭·창·탈것을 **정의하는 import 는 없다.** 정의는 서버만 보낸다.
- 탭·창 그리기는 게임이 한다. 모드가 끼어드는 갈고리는 없다.
- 모드는 v2 `channel_recv`(이벤트 13)로 `gesshoku:*` 메시지를 **그대로** 받는다. 게임이 콘텐츠로 처리하기 전에 구독한 모든 모드에 먼저 넘긴다. SDK `content::read_content`·`read_veh` 로 읽는다. 읽어서 미리보기·HUD 를 그리는 것까지다 (예: `creative_tab_demo`·`machine_gui`·`vehicle_demo`).
- 탈것 추가 키만 import 가 있다:

| 함수 | 하는 일 |
|---|---|
| `veh_key_bind(key, bit) -> i32` | v1 `key_register` 로 만든 키를 탈것 `Input.extra_keys` 의 비트(0~15)에 묶는다. 그 키가 **실제로 눌린 동안만** 비트가 켜진다. 성공 1, 실패 0 |

- `veh_key_bind`와 B3 채널 수신은 abi 3 전용으로 호스트와 검사 도구가 함께 거부한다.
- 현재 SDK 예제는 탭·창·탈것을 미리보기/HUD로 읽는다. 게임은 `mc189-res`의 PNG 아이콘과 창 배경도 경로(`res_png`)로 찾아 그리며, 탈것 예측 위치 자체는 정품 엔티티 경로를 따른다.

### 6.11 치장 동기화와 모드끼리 API

**치장 동기화** (`gesshoku:cosm`)

- 남의 치장·스킨·이모트는 **서버가 알려 줄 때만** 보인다. 클라는 처음 보인 플레이어의 치장을 `Query` 로 묻고, 내 이모트·치장 선택만 보낸다.
- 받은 에셋은 SHA-1 이 맞아야 쓴다. 서버 `Policy` 가 막은 것(HD 스킨·옵티파인 망토·이모트)은 버린다.
- 외부 URL 은 `https://` 만, 2 MiB 이하, 5초 제한. 클라 옵션 「원격 치장 받기」가 켜져 있을 때만 받는다 (**기본 꺼짐**).
- 옵티파인 망토 서버는 선택이다. 서버 정책과 클라 옵션이 둘 다 켜져야 받고, **끌 수 있다**.

**모드끼리 API**

한 모드가 내보낸 함수를 다른 모드가 부른다. 클라 안 일이라 서버와 무관하다. SDK·호스트·검사 도구가 B3 §7 확정표를 함께 쓴다.

| 함수 | 하는 일 |
|---|---|
| `export_fn(name_ptr, name_len) -> i32` | 내 함수 이름을 내놓는다 (모드당 32개, 이름 1~64바이트, 공백 없음) |
| `call_mod(mod_ptr, mod_len, fn_ptr, fn_len, data_ptr, data_len) -> i32` | 다른 모드(id)의 함수를 부른다. **티켓**(≥1) 또는 -1(거부). 답은 나중에 이벤트 18 로 온다 |
| `mod_reply(ptr, len)` | `Event::ModCall` 처리 안에서 답을 둔다 (16 KiB 이하, 돌려주는 값 없음) |

- 불리는 쪽은 `Event::ModCall`(kind 17)을 받고 `modapi::reply`를 부른다. 이벤트 본문은 `u16 caller 길이` · caller · `u16 name 길이` · name · 데이터다.
- 이벤트 **18 `ModReply`** (구독 비트 없음, 부른 모드에만): `u32 ticket`(LE) · `u8 code` · 답 데이터.
  - 번호 규칙 (protocol §7 호환): `mod_reply` 를 import 한 모드는 ModReply 를 18 로, 부르기만 하는 모드는 canonical 17 로 받는다. SDK 는 `modapi::export` 를 한 적이 있는지로 17 을 ModCall/ModReply 로 가른다 — 함수를 내놓으면서 `reply` 를 한 번도 안 쓰는 모드는 다른 모드를 부르지 말 것.
  - code: 0 성공 · 1 없는 모드 · 2 없는 함수 · 3 순환 · 4 깊이 · 5 시간 예산 · 6 너무 큼 · 7 실패.
- 한도: 데이터 한 번 **16 KiB**, 호출 사슬 **4**, 한 번 처리(pump) 전체 **2 ms**, 모드당 처리 한 번에 **16호출**. 사슬에 이미 있는 모드를 부르면 순환(3)이다.
- 호출은 지금 콜백이 끝난 뒤에 처리된다. 그래서 **같은 콜백 안에서는 답이 오지 않는다.**
- `mod_api_demo/provider`·`consumer`가 이 왕복을 사용한다. 호출 한도는 데이터 16 KiB, 사슬 4, pump 2 ms, 모드당 16회다.

**모드 ↔ 서버 임의 메시지** (`gesshoku:mod`): `mod_id` 로 나눠 받는다. 받는 쪽은 v2 `channel_recv` 이벤트(13)다.

채널 4개(`gesshoku:content`·`veh`·`cosm`·`mod`)의 바이트 형식은 `docs/ko/spec/mods-v3-protocol.md` 를 본다. 서버를 만드는 사람용이다.

### 6.12 구현 상태 (integ 7f40dbe 기준)

| 묶음 | 상태 |
|---|---|
| 정품 망토 | 구현 (A3). LayerCape 자세 계산 + 정품 망토 텍스처 그리기 |
| `mc_abi` 3 받기, v3 import 를 v1·v2 모드가 쓰면 거부 | 구현 (A3) |
| `pose_override` (구독 bit11, 이벤트 16) · `pose_set` | 구현·플레이어 그리기 연결. 카메라에서 가까운 64명까지, flags bit1은 사용하지 않고 정품 flags bit0·2~5를 채운다 |
| `model_load`·`attach`·`detach`·`model_free` | 호스트 값 검사·상태와 시험 접근자 구현. 플레이어 그리기 경로에 붙임 모델 연결 |
| `skin_override` | kind 0 스킨·kind 1 망토 모두 플레이어 그리기에 연결 (망토는 모드 > gesshoku:cosm > 운영 서버 치장 > 정품) |
| `entity_model` | 호스트 값 검사·상태와 시험 접근자 구현. VehicleKinds 순번을 통한 일반 엔티티 그리기 연결 |
| `camera_set`·`sound_loop`·`emote_play` | mode 0 카메라 오프셋·반복 소리·이모트 상태는 게임 경로에 연결. camera shake·mode 1/2는 아직 없다 |
| 자원 묶음 `mc189-res` 읽기, `res_image`·`res_model` | 구현 (A3 73cd601, 핫 리로드 포함) |
| `gesshoku:content` 아이템·탭(◀ ▶ 쪽)·모드 창(C0E 상자 창과 바이트 같음) | 구현 (B3). v3 예제는 채널을 받아 미리보기 화면을 연다. 묶음 PNG 아이콘·창 배경도 `res_png`로 그린다 |
| 탈것 추가 키·내 탈것 예측·보정 | 구현 (B3). vehicle_demo가 종류 순번 모델·mode 0 카메라·엔진음·속도 HUD를 사용한다 |
| 치장 받기 (`gesshoku:cosm`) | 받기·검증 상태까지 (B3). https 내려받기·옵션 화면·그리기는 미구현. 옵션 키 `gesshokuRemoteCosmetics`·`gesshokuOptifineCape` (기본 꺼짐) |
| 모드끼리 API | 구현 (B3 §7). `export_fn`·티켓 `call_mod`·`mod_reply`·이벤트 17/18, abi 3 전용 |
| SDK v3 | A3·B3 확정표에 맞춤. `mc189_res!`, `res::image/model`, `modapi`를 포함한다 |
| A3·B3 합치기 | 완료 (integ 7f40dbe). 실제 호스트 시험에서 v3 예제 11개를 모두 로드한다 |
| `tools/mods-check.sh` v3 검사 | 구현 (mc_abi 3, import 17개 이름·시그니처, 자원 묶음 = 호스트 `res.rs` 규칙) |

- 위 상태는 합쳐진 호스트 코드와 실제 호스트 시험을 기준으로 적었다. GPU 없는 환경이라 화면 사진은 `.scratch/SHOTS-TODO.md`에 남긴다.

## 7. 허용과 금지, 그리고 이유

이 프로젝트의 원칙은 **플레이 이득을 주는 기능은 만들지 않는다**이다. 금지된 것은 「쓰면 안 되는 함수」가 아니라 **아예 없는 함수**다. 없는 import 를 쓰는 wasm 은 게임이 로드를 거부하고, `tools/mods-check.sh` 도 실패로 판정한다.

### 7.1 영원히 없는 것 세 가지

**1. 아무 패킷이나 직접 보내기**

- 왜 없나: 위치·공격·창 클릭 패킷을 마음대로 만들면 리치, 블링크(순간 이동), 넉백 무시, 인벤토리 조작 핵이 된다. 서버의 안티치트는 바로 이런 패킷을 잡아서 **밴**한다. 모드 하나 때문에 사용자 계정이 밴되면 안 된다.
- 대신 있는 것:
  - `chat_send`: 사람이 친 것과 같은 채팅 패킷, 1초 1회.
  - `action`: 정품 키 처리와 같은 길로 가는 행동 하나.
  - `channel_send`: 서버가 직접 열어 준 채널만.
- 받기는 `packet_in` 으로 읽을 수 있다. 읽기 전용이라 취소·변조할 수 없다.

**2. 진짜 키 입력 없이 저절로 클릭·조준·이동**

- 왜 없나: 오토클릭, 에임봇, 자동 블록 설치, 자동 포션은 사람의 손을 대신해 이득을 준다. 서버가 CPS·시선 패턴으로 잡아 밴하는 대표적인 핵이다.
- 대신 있는 것:
  - `action` 은 **사람이 키를 한 번 누를 때 한 번만** 성공한다. 키 하나로 「검 슬롯 고르기」나 「진주 슬롯 → 던지기」 같은 단축키는 되지만, 반복·자동화는 안 된다.
  - 공격·이동·시선 회전 행동은 아예 없다.
  - `set_hold`(토글 스프린트·웅크리기)는 사람이 키를 누르고 있는 것과 같은 상태라서 Lunar·Badlion 같은 PvP 클라이언트에서도 허용되는 수준이다.
  - `freelook` 은 화면 카메라만 돌리고, 서버로 가는 시선은 바꾸지 않는다.

**3. 블록을 뚫고 그리기**

- 왜 없나: 벽 너머의 플레이어나 광석을 보이게 하는 ESP·엑스레이는 정보 핵이다.
- 대신 있는 것: `world_line`·`world_box`·`world_text` 는 **항상 깊이 검사**를 한다. 벽 뒤에 있으면 정품 블록처럼 가려진다. 끄는 옵션도 없다.

### 7.2 그 밖에 없는 것

- **리치·히트박스·속도 같은 물리·판정 값 바꾸기**: 판정이 바뀌면 PvP 가 깨진다. 이 프로젝트의 물리는 정품과 비트 단위로 같아야 한다.
- **FOV 넓히기**: `set_zoom` 은 1.0 이하(줌)만 받는다.
- **그리는 범위 밖의 엔티티**: `entities` 는 우리 클라가 원래 그리는 범위 안의 것만 준다. 화면에 원래 나올 엔티티 이상은 모른다.

### 7.3 API 로는 다 막지 못하는 것 (제작자에게 부탁)

읽기 API 는 **가려진 것도 읽는다.** 그리기는 깊이 검사로 가려지지만, 읽은 값을 HUD 글자로 띄우는 것까지 API 가 막지는 못한다.

- `block`·`blocks` 는 불러온 청크의 블록을 벽 뒤에 있어도 준다. 광석 좌표를 찾아 HUD 에 띄우면 엑스레이와 같다.
- `entities` 는 그리는 범위 안이면 벽 뒤의 플레이어도 준다. 「뒤쪽 10블록에 플레이어」를 HUD 로 알려 주면 레이더(ESP)와 같다.

이런 모드는 만들지 말자. 예제 `minimap` 이 다른 플레이어를 그리지 않는 것도 이 때문이다. 이 부분을 API 차원에서 더 막을지(예: 보이는 블록만 돌려주기)는 정하지 않았다: (shino 결정 대기)

### 7.4 허용 예

- FPS·CPS·좌표·키스트로크, 갑옷·물약 HUD, 미니맵(지형과 내 위치)
- 머리 위 체력 표시 (깊이 검사가 되는 `world_text`)
- 채팅 필터·채팅 시간, 자동 인사 (`chat_send` 1초 1회 안에서)
- 줌·토글 스프린트·프리룩, 키 한 번으로 슬롯 고르기
- 스코어보드·탭을 읽는 미니게임 HUD (베드워즈 팀 상태 등)
- 서버가 연 플러그인 채널로 서버와 주고받기

### 7.5 v3: 보이는 것만 바꾼다

v3 의 모델·애니메이션 API 는 **그리기 전용**이다.

- `pose_set`·`attach`·`skin_override`·`entity_model`·`camera_set`·`sound_loop` 는 히트박스·충돌·물리에 들어가지 않는다.
- 서버로 가는 위치·시선(C03~C06)도 그대로다. v3 호스트 import는 패킷 송신을 만들지 않는다. C03·C05 바이트의 정품 대조는 개발 PC 시험 항목이다.
- v3 호스트는 패킷을 보내지 않는다. 남에게 이모트·치장을 보여 주는 것은 서버 채널(§6.11) 몫이다.

왜:

- **판정이 그대로여야 공정하다.** 팔을 내리는 자세나 큰 날개 모델이 히트박스를 바꾸면, 맞는 자리와 보이는 자리가 어긋난다. 그러면 치장이 이득(또는 손해)이 된다.
- **안티치트에 안 걸린다.** 서버는 C03~C06 만 본다. 그 바이트가 정품과 같으면 서버 쪽에서는 치장 모드를 쓰는지 알 수 없고, 밴 사유도 없다.
- **카메라를 돌려도 조준은 안 바뀐다.** 렌더 카메라만 바꾸므로, 카메라 흔들림이나 따라가기 시점으로 조준을 보정할 수 없다.

### 7.6 v3: 콘텐츠는 서버가 판정한다

아이템·창·탈것은 **서버가 정의하고 판정한다.** 클라 모드는 그리기, 예측, 진짜 키 전달만 한다.

- 클라→서버 메시지는 **키 상태·이모트 요청·인사·치장 선택**뿐이다. 「아이템을 달라」「창을 열어라」 같은 메시지는 없다.
- 창의 칸 클릭은 정품 C0E 그대로다. 탈것의 기본 이동은 정품 C0C 그대로다.
- 예측 위치는 그리기용이고, 서버로 가는 위치에는 넣지 않는다.

왜:

- **믿을 수 있는 쪽이 판정해야 한다.** 클라가 「아이템 생겼다」「여기로 갔다」를 정하면, 모드를 고친 사람이 무엇이든 만들 수 있다. 서버가 정하면 클라를 고쳐도 소용없다.
- **일반 서버에서 밴되지 않는다.** 콘텐츠 채널은 서버가 REGISTER 해야 쓰인다. 일반 서버(자텍스 등)에서는 아무 패킷도 더 나가지 않는다. 그냥 안 될 뿐이다.
- **정품 패킷 모양이 그대로다.** 새 클릭·이동 패킷을 만들지 않으니, 우리 서버가 아닌 곳에서 이상한 패킷이 나갈 일이 없다.

### 7.7 저작권: 종류만 따라 하고, 자원은 직접 만든다

v3 로 「다른 게임·모드에 있던 것」을 만들고 싶을 수 있다. 규칙은 하나다.

- **종류(아이디어)는 따라 해도 된다.** 날개, 모자, 손 흔들기 이모트, 탈것, 기계 창, 크리에이티브 탭 페이지 같은 것.
- **모델·텍스처·소리·글은 직접 만든다.** 다른 모드·게임·클라이언트(옵티파인·Lunar·Badlion·Forge 모드 등)의 PNG, 모델 파일, 이름 있는 디자인을 복사해서 자원 묶음에 넣지 않는다. 변환하거나 색만 바꾼 것도 마찬가지다.
- 정품 마인크래프트 에셋도 묶음에 넣지 않는다. 정품 그림이 필요하면 아이템 아이콘처럼 **게임이 이미 가진 것을 이름이나 id 로 빌려 쓴다** (`icon_kind` 0, `sound_play` 의 정품 소리 이름).
- 남의 스킨 PNG 를 `skin_override` 로 쓰지 않는다. 자기 스킨만 바꾸는 API 이고, 그림도 자기 것을 쓴다.
- 예제 10개(§8.3)의 모델·그림도 모두 직접 만든 것이어야 한다.

### 7.8 v3 허용 예

- 망토·날개·모자·가방·후광 같은 치장 (그리기만)
- 손 흔들기·춤 같은 이모트, 부드러운 걷기 애니메이션
- 내 HD 스킨 (자기 플레이어만)
- 우리 서버의 탈것·기계 창·아이템·탭을 그리기
- 탈것 엔진음, 따라가기 카메라

## 8. 예제

`mods-examples/<이름>` 에 있고, 각각 별도 크레이트다. `bash tools/mkmod.sh <이름>` 으로 빌드·검사·설치한다.

### 8.1 v1 예제

| 이름 | 하는 일 | 쓰는 것 |
|---|---|---|
| `fps_cps` | 왼쪽 위에 FPS 와 초당 클릭 수(왼/오) | `client`, `hud_text` |
| `keystrokes` | WASD·마우스 키가 눌렸는지 표시 | `key` 이벤트(마우스 -100/-99), `hud_rect`, `hud_text` |
| `chat_time` | 받은 채팅 앞에 `[시:분]` 붙이기. 설정 `utc_offset_minutes` 로 시간대 | `chat_recv` 취소 + `chat_show`, `now_ms`, `config_get` |

### 8.2 v2 예제

모두 `abi = 2` 이고 B2 인계(`docs/ko/spec/mods-v2-sdk-handoff.md`) 기준이다. 기본 키는 정품 기본 바인딩과 겹치지 않게 고른 값이고, 조작 화면 「모드」 분류에서 바꿀 수 있다.

| 이름 | 하는 일 | 쓰는 것 |
|---|---|---|
| `combat_keys` | R/F/G = 검·낚싯대·진주 핫바 칸 고르기. 이미 들고 있으면 그 누름은 「사용」 한 번. 한 누름에 행동 한 번 (고르고 바로 던지기는 없음) | `key_register`, `key` 이벤트, `action`(0 슬롯 · 1 사용), `inventory` |
| `health_tags` | 플레이어 이름표 위에 하트 체력. 벽 뒤는 가려짐. 투명한 것·나·체력 모름은 건너뜀. 설정 `mobs=1` 이면 몹도 | `entities`, `world_text`, `mc_world`(bit9) |
| `armor_hud` | 갑옷 4칸 + 손 아이템 아이콘과 남은 내구도 | `inventory`, `hud_item` |
| `potion_hud` | 효과마다 색 동그라미 + 이름 + 단계 + 남은 시간 (이름·단계·시간 형식은 정품 InventoryEffectRenderer 와 같음) | `effects`, `image_load`, `hud_image` |
| `minimap` | 북쪽이 위인 64×64 지형 미니맵(정품 MapColor 색)과 내 위치. **다른 플레이어·엔티티는 그리지 않음** — `entities` 를 아예 부르지 않는다 (§7.3) | `height`, `block`, `player` |
| `bedwars_hud` | 사이드바의 `글자 팀: ✔/✗/숫자` 줄 + 탭에서 팀 색별 인원 (줄 모양은 가정) | `scoreboard`, `tab` |
| `zoom_sprint` | 줌(C, ×0.25, 설정 `zoom`), 토글 스프린트(V), 프리룩(왼 Alt) | `set_zoom`, `set_hold`, `freelook`, `key_register` |
| `settings_demo` | 「설정」 → 모드 화면. 슬라이더(글 위치)·버튼(색·표시·초기화), Esc 로 닫힐 때 저장 | `open_settings`, `screen_open`, `ui_button`, `ui_slider`, `config_*` |

11개 모두 지금 호스트에서 로드된다 (호스트 시험 `examples_load_tick_hud_world`, `MC189_MOD_EXAMPLES=<.wasm 폴더>` 를 줄 때만 돈다).

### 8.3 v3 예제

C3 SDK의 `mods-examples/` 에 있다. 11개 크레이트 모두 `abi = 3` 이다. 자원은 직접 만든 단색·줄무늬 PNG 와 큐브 몇 개짜리 JSON 이며, 5개 예제가 `mc189-res` 묶음을 사용한다.

| 예제 | 하는 일 | 키 | 쓰는 v3 import | .wasm | 검사 도구 |
|---|---|---|---|---|---|
| `cape_custom` | 내 망토 텍스처 교체 (64×32). 모양·휘날림은 정품 LayerCape | C(46) | `res_image`·`skin_override` | 6,016 | 통과 |
| `wings` | 몸 뼈에 날개 판 두 장. pose 이벤트마다 ±(37.5+17.5·sin) 도로 다시 붙인다 | 키 없음 | `res_image`·`model_load`·`model_free`·`attach`·`detach` | 14,426 | 통과 |
| `top_hat` | 머리 뼈에 실크해트 (큐브 2개, 배율 1.05) | H(35) | `res_image`·`res_model`·`model_free`·`attach`·`detach` | 9,747 | 통과 |
| `emote_wave` | `emote_play(0)` 뒤 오른팔·소매만 흔든다. 40틱·걸음·웅크림이면 끝 | G(34) | `emote_play`·`pose_set` | 10,324 | 통과 |
| `smooth_anim` | 정품 자세 ×1.3, 몸 흔들기·머리 까딱. 플레이어는 겉옷층 뼈도 같이 | 키 없음 | `pose_set` | 7,322 | 통과 |
| `hd_skin` | 256×256 스킨 (정품 64×64 배치 ×4) | K(37) | `res_image`·`skin_override` | 6,913 | 통과 |
| `vehicle_demo` | `VehicleKinds` 의 `demo:kart` 순번에 카트 모델. 내가 탄 동안 mode 0 카메라·엔진음·속도계 | 키 없음 | `res_image`·`res_model`·`entity_model`·`camera_set`·`sound_loop`·`model_free` | 26,535 | 통과 |
| `creative_tab_demo` | 받은 `TabDefs` 를 9×5 칸·탭 아이콘·◀ ▶ 화면으로 미리보기 | J(36) | `screen_open`·`ui_button`·`hud_item`·`channel_recv` | 24,525 | 통과 |
| `machine_gui` | 받은 `WindowKinds` 배치 미리보기. 정품 S2D·S31 을 읽어 막대·글을 채운다 | N(49) | `screen_open`·`ui_button`·`packet_in`·`channel_recv` | 31,587 | 통과 |
| `mod_api_demo/provider` | `session`·`echo` 를 내놓고 ModCall(17)에 `mod_reply` | 키 없음 | `export_fn`·`mod_reply` | 6,088 | 통과 |
| `mod_api_demo/consumer` | 1초마다 provider의 `session`을 티켓 호출하고 ModReply(18)를 HUD에 | 키 없음 | `call_mod` | 10,666 | 통과 |

- 크기·키·함수·검사 결과는 `target/mod-examples/wasm32-unknown-unknown/release` 산출물을 `tools/mods-check.sh`로 검사한 표다. 실제 호스트 시험 `examples_load_tick_hud_world`가 11개를 모두 `Loaded`로 올리고 주요 경로를 확인한다.
- 붙임 모델·커스텀 엔티티 모델은 `entity.rs`·`mod_model_gpu.rs` 그리기 경로에 연결돼 있다. 망토 override(kind 1)도 LayerCape 자세 식으로 그린다(화면 확인은 미확인). GPU 없는 환경의 화면 확인 항목은 `.scratch/SHOTS-TODO.md`에 둔다.
- 서버가 필요한 예제(`vehicle_demo`·`creative_tab_demo`·`machine_gui`)는 일반 서버에서 아무것도 안 하는 게 정상이다.

## 9. 성능 수칙

### 9.1 시간·메모리 한도

- 보통 호출(`mc_tick`·`mc_hud`·`mc_event`·`mc_alloc`·`mc_shutdown`)의 마감은 **5~6 ms** 다 (1 ms 틱 × 6).
- 인스턴스 만들기·`mc_abi`·`mc_init` 의 마감은 **100 ms** 다.
- 마감을 넘기면 그 모드만 이번 실행 동안 꺼지고, 채팅에 `[모드] <id> 가 너무 오래 걸려 껐습니다` 가 뜬다. 다른 오류(트랩)는 `… 가 오류(…)로 껐습니다` 다.
- 메모리는 모드당 **64 MiB** 다. 처음 선언이 넘으면 불러오기에 실패하고, `memory.grow` 로 넘기려 하면 -1 을 받는다 (트랩 아님).
- `mc_world`·화면 이벤트도 같은 5~6 ms 마감이다. v2 의 무거운 호출(`blocks` 최대 영역, `entities`)도 이 안에 들어야 한다.

### 9.2 프레임마다 부르는 곳

- `mc_hud`·`mc_world`·`screen_draw` 는 **프레임마다** 불린다. 여기서 Vec·String 을 새로 만들지 말고, 미리 만든 버퍼를 다시 쓴다.
- 그리기 명령은 호스트가 모아서 한 번에 옮긴다. 글자·상자를 많이 찍을수록 호출이 늘어나니 필요한 것만 그린다.

### 9.3 v2 읽기의 비용

**`entities`**

- 부른 모드만 비용을 낸다. 엔티티 하나에 52바이트를 복사한다.
- 같은 프레임에 여러 번 부르지 말고, 한 번 읽어서 재사용한다.
- 체력 표시처럼 프레임마다 필요하지 않으면 `mc_tick`(20Hz)에서 읽어 둔다.

**`blocks`**

- 최대 영역(64×256×64 = 1,048,576칸)은 **2 MiB 버퍼**다. 목표는 1회 2 ms 미만인데, **실측은 약 3.4 ms 로 목표 미달**이다 (A2 2차 측정). 5~6 ms 마감의 절반 넘게 쓰니, 최대 영역을 한 호출에서 두 번 부르면 모드가 꺼질 수 있다.
- 미니맵은 매 프레임 전부 읽지 마라. 플레이어가 청크를 넘었을 때나 몇 틱마다 바뀐 줄만 읽는다.
- 위에서 내려다보는 그림은 `height` 로 충분할 때가 많다.

**`block`**: 한 칸이라 싸지만 호출마다 경계를 넘는 비용이 있다. 넓은 영역은 `blocks` 한 번이 낫다.

**`scoreboard`·`tab`**: JSON 을 만들고 파싱하는 비용이 있다. 프레임마다가 아니라 틱마다나 바뀔 때만 읽는다.

**`inventory`·`effects`**: 작다 (360바이트 / 8바이트 × 효과 수). 그래도 틱마다 읽으면 충분하다.

### 9.4 `packet_in` 구독 비용

- 구독한 모드가 **하나도 없으면 비용 0** 이다. 패킷을 복사하지 않는다.
- 하나라도 있으면 **패킷마다 복사 1회 + 구독한 모드마다 `mc_event` 1회**가 생긴다. 청크 데이터(0x21·0x26)처럼 큰 패킷도 그대로 온다.
- 필요한 패킷 id 만 보고 나머지는 바로 돌아간다. 본문을 파싱하기 전에 첫 바이트(id)로 거른다.
- 패킷 id 로 골라 받는 기능은 없다. play 상태의 모든 서버→클라 패킷이 온다 (로그인 상태 패킷은 오지 않는다).
- 필요 없으면 구독하지 마라. 같은 정보가 읽기 API(`scoreboard`·`tab`·`entities`·`effects`)에 있으면 그쪽이 싸다.

### 9.5 측정된 숫자 (v1, 레인 A)

- 모드 3개(HUD)일 때 호스트 CPU 시간은 **프레임당 0.66~0.69 µs** 다.
- 모드 0개일 때 `Host::hud` 는 0.035 µs, 분기 하나는 0.48 ns 다.
- 캐시로 불러오기는 모드당 0.08~0.15 ms 다.
- v2 (A2 6차, 헤드리스 같은 자리 25초 ×2): 모드 0개 0.673 / 0.886 ms, 예제 11개 0.768 / 0.747 ms. 차이는 측정 흔들림 안이고, `hud` 구간은 11개 모드 몫으로 약 +0.02 ms 다.
- `entities`·`packet_in` 1회 시간은 따로 재지 않았다 (미확인).

### 9.6 컴파일 캐시

- 첫 실행은 wasm 을 기계어로 바꾸느라 시간이 걸린다. 그다음부터는 `$XDG_CACHE_HOME/mc189rs/mods/`(기본 `~/.cache/mc189rs/mods/`)의 캐시를 쓴다.
- 캐시 열쇠는 wasm 의 sha1 이다. 게임 쪽 Engine 설정이 바뀌면 캐시는 버려진다.

### 9.7 v3 의 비용과 한도

- `pose_override` 는 구독한 모드에만 온다. 프레임마다 **최대 64 엔티티 × 구독 모드 수** 만큼 `mc_event` 가 불린다. 이벤트 안에서는 계산만 하고 `pose_set` 을 12번 안으로 부른다.
- `camera_set`·`sound_loop` 는 **매 프레임** 불러야 유지된다. 여기서도 할당 없이 미리 만든 값을 쓴다.
- 붙임 모델 큐브는 모든 모드 합쳐 한 프레임 **16384개**다. 넘치면 그 프레임엔 붙임 모델이 통째로 안 그려진다. 모델 하나를 수백 큐브로 만들면 플레이어 몇 명만 있어도 넘친다.
- `model_load`·`image_load` 는 `init` 에서 한 번만 하고 핸들을 다시 쓴다.
- 자원 묶음은 8 MiB 까지다. PNG 는 필요한 크기로 줄여 넣는다.
- 이벤트 17(`ModReply`)은 구독 없이 부른 모드에만 간다. 모드끼리 호출은 처리 한 번에 2 ms·모드당 16호출로 묶인다 (§6.11).
- v3 측정 숫자: **개발 PC 측정 대기**. 이 빌드 서버는 GPU/Vulkan 어댑터가 없어 헤드리스 렌더 측정을 할 수 없다.

## 10. 문제 해결

- **로그 보기**: 모드의 `log` 는 stderr 에 `[mod:<id>]` 접두어로 나온다.
  ```
  mc189 play --server <주소> --name <이름> 2>&1 | grep '\[mod:'
  ```
- **모드가 안 뜬다**:
  - `bash tools/mods-check.sh <파일.wasm>` 으로 검사한다. 커스텀 섹션, id, 필수 export, ABI 버전, import 를 본다.
  - `mc_abi()` 가 1·2·3 중 하나인지 본다. 검사 도구는 `mc_abi` 가 상수 하나를 돌려주는 꼴(SDK release 빌드)이면 그 값을 읽는다. 아니면 「미확인」으로 적고 import 로 짐작한다.
  - 자기 판보다 높은 import 를 쓰지 않는지 본다: `v1 모드(mc_abi=1)가 v2 import 'mc.…' 를 쓴다` 가 나오면 `mc_abi` 를 2 로 바꾼다.
  - §5.9 에서 아직 미구현인 함수를 쓰지 않는지 본다. 검사 도구는 통과해도 게임이 링크에 실패한다.
  - `disabled.json` 에 그 id 가 있지 않은지 본다 (「모드」 화면에서 켠다).
  - `state.json` 이 `{"enabled": false}` 이면 로더 자체가 꺼진 것이다.
- **고친 모드가 옛날 동작을 한다**: 「모드」 화면의 「다시 불러오기」를 누른다. 그래도 같으면 캐시를 지운다.
  ```
  rm -rf ~/.cache/mc189rs/mods/
  ```
- **모드가 꺼졌다**: 마감(§9.1)이나 메모리를 넘었거나 트랩이 났다. 채팅과 `[mod:<id>]` 로그에 이유가 나온다.
- **`action` 이 -1 이다**: 진짜 키 누름 이벤트를 처리하는 중이 아니거나, 그 누름에서 이미 한 번 썼다 (§5.5).
- **`blocks` 가 -1 이다**: 영역이 한 변 64 또는 y 256 을 넘었다. 음수(-1 이 아닌 값)면 버퍼가 모자란 것이니 그 크기로 다시 부른다.
- 금지 항목(없는 import)을 쓰면 검사 도구가 `금지된 import` 로 실패시킨다. 이 판정은 바꾸지 않는다.
- **v3 모드가 안 뜬다**: integ 빌드가 v3 import를 포함하는지 확인하고 `tools/mods-check.sh` 결과와 로더 오류를 함께 본다.
  - `v2 모드(mc_abi=2)가 v3 import 'mc.…' 를 쓴다` 가 나오면 `mc_abi` 를 3 으로 바꾼다.
  - `v3 import 'mc.…' 의 시그니처가 … 인데 호스트는 … 다` 는 인자 개수·타입이 호스트와 다르다는 뜻이다. 게임이 링크에 실패한다. §6 의 표대로 고친다.
  - B3 이름과 시그니처는 `export_fn`·`call_mod`(6개 인자)·`mod_reply`다. 옛 `call_reply`나 8개 인자 `call_mod`는 거부된다 (§6.11).
  - 자원 묶음 문제(`mc189-res …`)는 §6.9 의 규칙을 본다. 같은 이름 두 번, `..` 가 든 이름도 실패다.
- **`pose_set` 이 -1 이다**: `pose_override` 이벤트 밖에서 불렀거나, 몹에 6~12번 뼈를 썼거나, 한 이벤트에서 12번을 넘었다.
- **붙인 모델이 가끔 안 보인다**: 한 프레임 붙임 큐브 16384개를 넘었다 (§9.7).
- **카메라·반복 소리가 한 번만 되고 사라진다**: 매 프레임 다시 불러야 한다 (§6.7·§6.8).

## 11. ABI v6 — 자유 UI 그리기 `mc_ui2` ---- mods v6 UI ----

ABI ≥ 4 모드가 `mc_ui2` 를 import 하면 링크된다 (허용 묶음 `ui`). HUD(`mc_hud`)와 모드 화면 그리기 **안에서만** 그릴 수 있고, 밖에서 부르면 0 을 돌려주고 아무것도 안 그린다. 좌표는 GUI 픽셀 f32, 색은 `0xAARRGGBB`(미리 곱하지 않은 알파)다.

- 도형: `rect`(모서리마다 반지름)·`stroke`·`circle`·`arc`·`line`·`shadow`·`blur`(뒤 배경 흐림 + 색 덮기) — 전부 GPU SDF 라 GUI 배율과 창 크기에 상관없이 가장자리가 부드럽다.
- 그림: `image`(uv·색 곱)·`image_nine`(9분할). `image_load`/`res_image` 그림은 `mc_ui2` 를 쓰는 모드에서 **64장**까지(예전 16).
- 그라데이션: `grad_linear`·`grad_radial`·`grad_none` — 다음 도형부터 적용된다.
- 변환·자르기: `save`/`restore`, `translate`·`scale`·`rotate`·`alpha`, `clip_push`/`clip_pop` (각 깊이 32).
- 글꼴: `font_load`(TTF/OTF/TTC, 모드마다 8개·한 개 16 MiB·합 32 MiB)·`font_fallback`·`font_metrics`·`text`·`text_box`(줄바꿈·정렬·자르기·넘치면 `…`)·`text_measure`. 크기 1..256 GUI px, weight 100..900. 순수 러스트 `ab_glyph`+`ttf-parser` 로 래스터하며 한글·한자·라틴은 문제없다. **GPOS 자간·셰이핑은 없다.**
- 프레임 시간: `frame_time`(단조 초)·`frame_dt`(같은 종류 이전 그리기와의 간격). 화면 그리기 이벤트(10) 데이터도 32B 로 늘어 뒤에 `dt f32 @20`, `time f64 @24` 가 붙었다 (앞 20B 는 그대로).
- 한도: 프레임당 모드마다 도형(글리프 포함) 16384, 글자 한 번 8192 바이트. 넘치면 그 도형만 버리고 0 을 돌려준다.

SDK 는 `mc189_mod_sdk::ui2` 에 있다: `rect(x,y,w,h, Radii::all(4.0), argb)`, `saved`, `clip`, `Font::load`, `linear_gradient`, `align`, `weight`, `mix`, `ease`(이징 함수·`approach`·`Anim`). 예제는 `mods-examples/ui_showcase` (흐림·그림자·잘린 스크롤 목록·애니메이션 토글·9분할·한글 TTF·HUD 카드, Noto Sans CJK KR 부분집합 OFL 동봉).

- 아무 모드도 `mc_ui2` 를 안 쓰면 HUD 그리기 명령 순서와 바인딩은 예전 그대로다 (픽셀 동일 확인: `docs/ko/spec/mods-v6-ui.md` §6).
- 비용·한도·미확인 목록은 `docs/ko/spec/mods-v6-ui.md` §5·§8 을 본다.
