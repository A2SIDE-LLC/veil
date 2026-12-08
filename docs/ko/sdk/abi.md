# ABI 판과 지금 쓸 판

모드는 `mc_abi()` 로 자기 판을 말한다. 게임은 **1·2·3·4·5·7** 을 받는다 (`tools/mods-check.sh` 의 `ABI_VERSIONS`, `mc189 mod abi`). 6 은 판 번호가 아니다. v6 에서 더한 기능들은 판 4 와 5 모드가 `groups` 로 쓴다.

규칙 둘이다.

1. **자기 판보다 높은 판의 함수를 쓰면 로드가 거부된다.** `mods-check.sh` 도 같은 이유로 실패시킨다. 예: `abi` 를 안 쓴 모드(v1)가 `ctl::set_zoom`(v2)을 쓰면 안 된다.
2. 높은 판은 낮은 판 함수를 **전부 그대로** 쓸 수 있다. 낮은 판 모드는 높은 판 게임에서도 그대로 돈다.

## 지금 쓸 판 고르기

필요한 기능 중 가장 높은 것에 맞춘다.

| 하려는 것 | 판 | 매크로 |
|---|---|---|
| HUD 글자·상자, 키, 채팅, 설정, 내 상태(`player`·`client`) | 1 (`abi` 생략) | `mc189_mod!(M, id = …)` |
| 인벤토리·엔티티·블록 읽기, 스코어보드, 정품 아이템 그림, 줌·프리룩, 모드 화면, 채널 | 2 | `mc189_mod!(M, abi = 2, …)` |
| 뼈 자세, 치장 모델, 스킨·망토, 카메라, 자원 묶음(`mc189_res!`), 콘텐츠 채널, 모드끼리 API | 3 | `abi = 3` |
| 파티클·소리·빔(`fx`), 후처리(`render`), 뼈대 애니메이션, `ui2`, `groups`, `depends`, `draw3`, 입력(`input`) | 4 | `abi = 4` (`groups` 로 묶음 선언) |
| 블록·아이템·몹·서버 코드·컨테이너·저장소·서버 사건·모드 패킷 | 5 | **`mc189_mod_v5!`** (`abi` 생략 = 5) |
| 서버 몸(`body`: 놓기·태우기·충돌)·모드 소리(`sound`)·서버 팩 읽기(`srvpack`) | 7 | `mc189_mod_v5!(abi = 7, …)` |

HUD 와 서버 코드를 한 모드에 같이 넣고 싶으면 v5 틀로 만들면 된다. v5 틀에는 `Mod` 트레이트가 없고 함수를 이름으로 꽂는다. 예제 `rtm` 이 그렇게 클라 코드(키·월드)와 서버 코드를 같이 쓴다. 단순히 HUD 하나만이면 `mc189_mod!` 가 더 간단하다.

## 판마다 늘어난 것

### v1

`log`·`subscribe`·`now_ms`·`player`·`client`, `hud::text/rect/text_width`, `chat::show/send`, `config::get/set`, `keys::register/is_down`. 이벤트: 채팅 받기·키·GUI 열림·접속·퇴장·타이틀 화면. 틱·HUD 는 `Mod::tick`·`hud`.

### v2

`inv`(인벤토리·효과·장비)·`ents`(엔티티)·`world`(블록 읽기·월드 공간 선·상자·글)·`board`(스코어보드·탭)·`ctl`(줌·프리룩·소리·채널 보내기)·`ui`(모드 화면·정품 버튼·슬라이더)·`hud::item/image`. 이벤트: 패킷 받기(읽기 전용)·모드 화면 그리기/마우스/키/닫힘·플러그인 채널 받기·설정 열기. `Mod::world`. 접속 버전 `ver::game()` 도 2 이상이다.

### v3

`pose`(뼈 자세·이모트)·`model`(모델·치장 붙이기·스킨·엔티티 모델)·`cam`(카메라·반복 소리)·`content`(서버 콘텐츠 채널 읽기)·`modapi`(모드끼리 API)·`res`(자원 묶음). 모두 **보이는 것만**.

### v4

`fx`·`render`·`anim`·`caps`(권한 기능 — 허가가 있어야 링크)·`ui2`·`ev`(ExtendVERSION 도우미)·`draw3`. 매니페스트에 `groups`·`depends`·`caps` 가 생겼다. `mc189_mod!` 에서 `abi = 4` 가 이들을 받는다.

### v5

`reg`·`block`·`item`·`ent`(등록과 모양)와 서버 쪽 `srv`·`srvblock`·`srvitem`·`srvent`. 틀이 `mc189_mod_v5!` 로 바뀐다. 같은 wasm 이 클라·서버에서 돈다. 등록 해시가 양쪽에서 같아야 접속된다.

### v6 (판 번호 없음, 5 와 4 에 붙는 기능)

- `ui2`: 자유 그리기. 판 4, `groups` 에 `ui`.
- `container`·`store`: 칸 있는 블록 창, 키-값 저장소. 판 5, `groups` 에 `container`·`store`.
- `srvdata`·`srvevent`·`net`: 서버 상태·사건 버스·모드 패킷. 판 5.
- `input`: 일반 입력 원시 기능 (`groups` 에 `gameplay`, 사람 심사).
- `groups` 선언: 쓰는 모듈의 권한 묶음을 매니페스트에 적는다. 적었다면 **쓰는 것 전부** 적는다. 빠지면 링크가 거부된다. 안 적으면 v1~v5 의 묶음(`base`·`fx`·`render`·`caps`·`content`·`server`)만 쓴 것으로 본다. `ui`·`container`·`store`·`gameplay`·`net` 은 적어야 한다.

### v7

`body`(서버에서 엔티티를 놓고·태우고·충돌 상자 겹침을 보고·긴 작업을 예산 안에서 나눠 하기)·`sound`(클라: 모드 .ogg 한 번·반복)·`srvpack`(서버 모드 팩 zip 읽기). `mc189_mod_v5!(abi = 7, …)` 만 가능하다. `mc189_mod!` 는 `abi = 7` 을 받지 않는다. `abi = 5` 모드가 v7 함수를 쓰면 로드가 거부된다 (`mc_abi 를 7 로`).

## 권한 묶음(`groups`)

| 묶음 | 들어 있는 것 |
|---|---|
| `base` | `mc` 모듈 전부(hud·keys·chat·config·inv·ents·world·board·ctl·ui·pose·model·cam·content·modapi·res·anim) |
| `fx` | `fx`, `sound` |
| `render` | `render`, `draw3` |
| `ui` | `ui2` |
| `content` | `reg`·`block`·`item`·`ent`·`p4` |
| `server` | `srv`·`srvblock`·`srvitem`·`srvent`·`body`·`srvpack` (그리고 `srvdata`·`srvevent`·`net` 서버 쪽) |
| `container` | `container` |
| `store` | `store` |
| `caps` | 권한 기능 (사람 심사·서명) |
| `gameplay` | `input` (사람 심사) |
| `net` | 예약 (아직 함수 없음) |

`srvdata`·`srvevent`·`net` 이 어느 묶음인지는 소스(`server/isrv/src/v6/mod.rs` 의 `MODULES`)에 항목이 없다. 예제 `srv_showcase` 는 `groups` 를 적지 않고 동작한다. `groups` 를 적을 때 이 셋을 위해 무엇을 더해야 하는지는 확인하지 못했다 (미확인). 안전하게는 `server` 를 같이 적는다.

## SDK 버전과 약속

SDK 크레이트(`mc189-mod-sdk`)의 버전은 `mods-sdk/Cargo.toml` 의 값이고, 지금은 **0.5.0** 이다. v4 이상 매크로는 매니페스트 `sdk` 칸에 이 버전을 적는다 (예전에는 v4 `0.4.0`·v5 `0.5.0-pre` 로 달랐지만 이제 같다). `mc189 mod abi` 가 같은 표를 보여 준다.

| mc_abi | 처음 낸 SDK | 매크로 | 내용 |
|---|---|---|---|
| 1 | 0.1.0 | `mc189_mod!(T, …)` | HUD·키·채팅·설정·틱 |
| 2 | 0.2.0 | `mc189_mod!(T, abi = 2, …)` | + 인벤토리·엔티티·월드 그리기·모드 화면·채널 |
| 3 | 0.3.0 | `mc189_mod!(T, abi = 3, …)` | + 자세·모델·카메라·콘텐츠 채널·모드끼리 부르기 |
| 4 | 0.4.0 | `mc189_mod!(T, abi = 4, …, groups = [..])` | + fx·render·anim·ui2·caps, groups·depends |
| 5 | 0.5.0 | `mc189_mod_v5!(…, common = f)` | 클라+서버 한 wasm: 블록·아이템·몹·조합법·서버 훅 |
| 7 | 0.5.0 | `mc189_mod_v5!(abi = 7, …)` | v5 + 몸(`mc_srv_body`)·모드 소리(`mc_sound`)·draw3 |

6 은 비어 있다. v6 은 ABI 판이 아니라 매니페스트 `groups` 칸으로 들어갔다.

**약속**

1. 게임은 받은 ABI 판을 지우지 않는다. 같은 판 안에서는 import·이벤트·구조체 칸을 **더하기만** 한다 (이름·인수·뜻·오프셋을 바꾸지 않는다).
2. SDK 버전은 semver 다. 0.x 동안 **minor** 가 오르면 새 ABI 판이 생겼거나 러스트 API 가 깨지는 바뀜이고, **patch** 는 고침·더하기다. 1.0 부터는 major 가 깨지는 바뀜이다.
3. v4 이상 매크로는 매니페스트 `sdk` 칸에 SDK 판을 적는다.
4. 모드의 `mc_abi` 가 게임에 없으면 켜지 않는다.
5. SDK 의 `compat::HOST_ABIS`, 게임의 받는 판 목록, `mods-sdk/Cargo.toml` 의 `[package.metadata.mc189] abis` 는 같아야 하고, 시험이 이를 확인한다.

**「이 게임보다 새 SDK 로 만든 모드예요. 게임을 업데이트하세요」** 는 모드의 `mc_abi` 가 이 게임이 아는 가장 높은 판보다 크다는 뜻이다. 모드를 고칠 일이 아니라 게임이 옛 판이다. 알림에 SDK 판도 같이 나온다.

## 모드가 안 뜰 때

`bash tools/mods-check.sh 파일.wasm` 이 `mc_abi` 를 읽고 쓰는 import 중 가장 높은 판과 맞는지 말해 준다. 대표 메시지:

- `v1 모드(mc_abi=1)가 v2 import 'mc.…' 를 쓴다` → `abi` 를 올린다.
- `mc_abi = 4 모드가 v7 import … 를 쓴다` → v5 틀 `abi = 7`.
- `v5 모드(...)인데 mc_abi() 가 4 다` → `mc189_mod_v5!` 를 썼는데 abi 가 5·7 이 아니다.
- `mc_abi 가 상수 하나를 돌려주는 꼴이 아니다` → 「미확인」으로 적고 import 로 짐작한다. 실제 판정은 게임이 한다.
