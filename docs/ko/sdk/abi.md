# Veil 판과 지금 쓸 판

Veil(모드 규격)의 판 번호는 모드가 `mc_abi()` 로 자기 판을 말한다. 새 길 `veil_mod!` 을 쓰면 **판을 몰라도 된다** — 아래 「판은 매크로가 고른다」. 게임은 **1·2·3·4·5·7** 을 받는다 (`tools/mods-check.sh` 의 `ABI_VERSIONS`, `mc189 mod abi`). 6 은 판 번호가 아니다. v6 에서 더한 기능들은 판 4 와 5 모드가 `groups` 로 쓴다.

규칙 둘이다.

1. **자기 판보다 높은 판의 함수를 쓰면 로드가 거부된다.** `mods-check.sh` 도 같은 이유로 실패시킨다. 예: 옛 `mc189_mod!` 에 `abi` 를 안 쓴 모드(v1)가 `ctl::set_zoom`(v2)을 쓰면 안 된다.
2. 높은 판은 낮은 판 함수를 **전부 그대로** 쓸 수 있다. 낮은 판 모드는 높은 판 게임에서도 그대로 돈다.

## 판은 매크로가 고른다

새 길 `veil_mod!` 은 판을 적지 않아도 된다. 적은 칸을 보고 매크로가 정한다.

| 적은 칸 | 매크로가 고르는 판 | 왜 |
|---|---|---|
| `main` 만 (클라 본체) | **4** | 클라 기능(HUD·키·인벤토리·엔티티·자세·모델·카메라·fx·render·anim·ui2·modapi)을 전부 쓸 수 있는 가장 낮은 판 |
| `content`·`common`·`client`·`server_init`·`server_tick`·`event`·`net_recv`·`*_hook`·`container_*` 중 하나라도 | **5** | 블록·아이템·몹·서버 코드는 클라+서버 한 wasm(v5 틀)이어야 한다. `main` 도 같이 쓸 수 있다 |
| 위 + 서버 몸(`body`)·모드 소리(`sound`)·서버 팩(`srvpack`) | `abi: 7` 을 적는다 | 매크로는 함수 본문 안을 못 본다. 안 적으면 `mods-check`·게임이 「mc_abi 를 7 로」라고 알려 준다 |

판을 직접 정하려면 `abi: N` 칸을 적는다 (1·2·3·4·5·7). 예전처럼 HUD 모드를 판 1 로 내고 싶으면 `abi: 1`. 높은 판은 낮은 판 함수를 전부 쓸 수 있고, 게임은 받은 판을 지우지 않으니 4·5 로 두어도 손해가 없다. 판보다 높은 함수를 쓰면 `mc189 mod build`·`tools/mods-check.sh` 가 어느 함수가 몇 판인지와 고칠 칸을 말해 준다.

<!-- snip:veil_hello -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
struct M;
impl Mod for M {
    fn init() -> Self {
        subscribe(sub::HUD);
        M
    }
    fn hud(&mut self, _p: f32, _gw: u32, _gh: u32) {
        hud::text(4.0, 4.0, 0xFFFF_FFFF, true, "안녕");
    }
}

veil_mod! {
    id: "hello",
    name: "Hello",
    version: "0.1.0",
    main: M,        // 판 4 (abi 칸 없음)
}
```

### `veil_mod!` 칸

칸 순서는 자유다. 이름이 틀리거나 두 번 쓰면 컴파일 오류가 그 칸 이름을 말한다.

| 칸 | 뜻 |
|---|---|
| `id`·`name`·`version` | **꼭**. id 는 `[a-z0-9_]{1,32}` |
| `description`·`authors` | 없으면 빈 값 |
| `main: 타입` | `Mod` 트레이트를 구현한 클라 본체 (`init`·`tick`·`hud`·`event`·`world`·`input`·`shutdown`) |
| `abi: N` | 판 직접 |
| `groups: [..]` | 권한 묶음 (아래 표). `ui`·`container`·`store`·`gameplay` 를 쓰면 꼭 적는다 |
| `caps: [..]`·`depends: [..]`·`side: ".."`·`category: ".."` | 매니페스트 칸 그대로 |
| `settings: 표` | 허브 설정 표 (`settings::Table` 상수, 또는 JSON 글) — `mc189_settings!` 와 같다 |
| `hud_parts: ["id" = "이름", …]` | HUD 배치 편집기 조각 — `mc189_hud_parts!` 와 같다 |
| `res: ["a.png" => include_bytes!(..), …]` | 자원 묶음 — `mc189_res!` 와 같다 |
| `content: 표` | `decl::Content` 상수. 등록·모양·컴파일 검사를 매크로가 한다 (`mc189_content!`·`CONTENT.common()`·`client()` 를 따로 안 적는다) |
| `common: f`·`client: f` | 등록 함수(양쪽)·모양 함수(클라만)를 더 꽂을 때 |
| `server_init`·`server_tick`·`event`·`net_recv` | 서버 시작·서버 틱·서버 사건 버스·모드 패킷 받기 |
| `block_hook`·`item_hook`·`ent_hook`·`client_te`·`container_hook`·`container_draw` | 블록·아이템·몹·타일 바이트·컨테이너 훅 |

`veil_mod!` 이 만드는 wasm 은 옛 매크로가 만드는 것과 **같은 모양**이다 (같은 export 이름·시그니처, 같은 `mc189-mod` JSON 칸). 게임 쪽은 아무것도 바뀌지 않았다.

## 옛 방식: `mc189_mod!` 와 `mc189_mod_v5!`

예전 모드와 예제 대부분은 아래 두 매크로로 쓰여 있다. **그대로 동작하고 앞으로도 지우지 않는다.** 새로 만들 때만 `veil_mod!` 을 쓴다.

| 하려는 것 | 판 | 옛 매크로 |
|---|---|---|
| HUD 글자·상자, 키, 채팅, 설정, 내 상태(`player`·`client`) | 1 (`abi` 생략) | `mc189_mod!(M, id = …)` |
| 인벤토리·엔티티·블록 읽기, 스코어보드, 정품 아이템 그림, 줌·프리룩, 모드 화면, 채널 | 2 | `mc189_mod!(M, abi = 2, …)` |
| 뼈 자세, 치장 모델, 스킨·망토, 카메라, 자원 묶음(`mc189_res!`), 콘텐츠 채널, 모드끼리 API | 3 | `abi = 3` |
| 파티클·소리·빔(`fx`), 후처리(`render`), 뼈대 애니메이션, `ui2`, `groups`, `depends`, `draw3`, 입력(`input`) | 4 | `abi = 4` (`groups` 로 묶음 선언) |
| 블록·아이템·몹·서버 코드·컨테이너·저장소·서버 사건·모드 패킷 | 5 | **`mc189_mod_v5!`** (`abi` 생략 = 5) |
| 서버 몸(`body`: 놓기·태우기·충돌)·모드 소리(`sound`)·서버 팩 읽기(`srvpack`) | 7 | `mc189_mod_v5!(abi = 7, …)` |

옛 길과 새 길의 차이:

- 옛 길은 두 갈래다. `mc189_mod!` 는 `Mod` 트레이트, `mc189_mod_v5!` 는 `Mod` 트레이트 없이 함수 이름을 꽂는다. 그래서 HUD 와 블록을 한 모드에 넣으려면 v5 틀에서 `mc_tick`·`mc_hud` 를 손으로 내보내야 했다. `veil_mod!` 은 `main` 과 `content` 를 같이 받는다.
- 옛 매크로는 칸 순서가 정해져 있다 (`groups` 는 `authors` 다음, `depends` 는 맨 끝, v5 는 `common` 이 꼭 있어야 하는 등). `veil_mod!` 은 순서가 자유이고 `common` 이 없어도 된다.
- 옛 길은 `#![no_std]` 뒤에 `extern crate alloc;` 과 `use alloc::format;`·`use alloc::string::String;` … 을 적는다. 새 길은 `use mc189_mod_sdk::prelude::*;` 한 줄이다. 옛 매크로도 `prelude` 와 같이 쓸 수 있다.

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
- `srvdata`·`srvevent`·`net`: 서버 상태·사건 버스·모드 패킷. 판 5, `groups` 에 `server` (사람 심사).
- `input`: 일반 입력 원시 기능 (`groups` 에 `gameplay`, 사람 심사).
- `groups` 선언: 쓰는 모듈의 권한 묶음을 매니페스트에 적는다. 적었다면 **쓰는 것 전부** 적는다. 빠지면 링크가 거부된다. 안 적으면 v1~v5 의 묶음(`base`·`fx`·`render`·`caps`·`content`·`server`)만 쓴 것으로 본다. `ui`·`container`·`store`·`gameplay`·`net` 은 적어야 한다.

### v7

`body`(서버에서 엔티티를 놓고·태우고·충돌 상자 겹침을 보고·긴 작업을 예산 안에서 나눠 하기)·`sound`(클라: 모드 .ogg 한 번·반복)·`srvpack`(서버 모드 팩 zip 읽기). `mc189_mod_v5!(abi = 7, …)` 만 가능하다. `mc189_mod!` 는 `abi = 7` 을 받지 않는다. `abi = 5` 모드가 v7 함수를 쓰면 로드가 거부된다 (`mc_abi 를 7 로`).

## import 모듈 × 판 표

모드가 쓰는 import 모듈마다 가장 낮은 판과 어디서 도는지. 이 표보다 낮은 `mc_abi` 로 쓰면 로드가 거부된다. 「클라」 모듈을 서버(Umbra)에서 부르면 트랩, 「서버」 모듈을 클라에서 부르면 트랩이다 (링크는 양쪽 다 된다 — 같은 wasm 이 양쪽에서 돈다).

| import 모듈 | SDK 모듈 | 가장 낮은 판 | 도는 곳 | 묶음 |
|---|---|---|---|---|
| `mc` (v1 함수) | `hud`·`keys`·`chat`·`config`·`player`·`client` | 1 | 클라 (`mc.log` 와 `config_get`·`config_set` 은 서버에도) | base |
| `mc` (v2 함수) | `inv`·`ents`·`world`·`board`·`ctl`·`ui`·`ver` | 2 | 클라 | base |
| `mc` (v3 함수) | `pose`·`model`·`cam`·`content`·`modapi`·`res` | 3 | 클라 | base |
| `mc_anim` | `animlib` | 1 (모든 판) | 클라 | base |
| `mc_fx`·`mc_render`·`mc_ui2`·`mc_draw3` | `fx`·`render`·`ui2`·`draw3` | **4** | 클라 | fx·render·ui·render |
| `mc_caps` | `caps` | 4 | 클라 (허가·서명이 있어야 링크) | caps |
| `mc_reg`·`mc_block`·`mc_item`·`mc_ent` | `reg`·`block`·`item`·`ent` | 5 | 양쪽 (등록은 `common` 안에서만) | content |
| `mc_srv`·`mc_srv_block`·`mc_srv_item`·`mc_srv_ent`·`mc_srv_data`·`mc_srv_event` | `srv`·`srvblock`·`srvitem`·`srvent`·`srvdata`·`srvevent` | 5 | 서버 | server |
| `mc_net` | `net` | 5 | 양쪽 (`send` 는 클라, `send_to` 는 서버) | server |
| `mc_container` | `container` | 5 | 서버 (클라에서는 트랩 — 창 그리기는 `container_draw` 칸) | container |
| `mc_store` | `store` | 5 | 양쪽 (서버는 세계마다, 클라는 클라 것) | store |
| `mc_srv_body`·`mc_srv_pack` | `body`·`srvpack` | **7** | 서버 | server |
| `mc_sound` | `sound` | **7** | 클라 | fx |

- 표에 없는 `mc_input`(gameplay, 사람 심사)·`mc_p4`·`mc_srv_anim`·`mc_plugin`(서버 플러그인) 의 판·도는 곳은 이 표를 쓸 때 확인하지 않았다 (미확인).
- `draw3` 는 **판 4** 다 (클라 `src/mods/v4.rs` 의 v4 모듈 — `mc_abi >= 4` 면 링크된다). SDK 문서의 `(v7)` 표시는 그 기능이 들어온 **때**(v7 작업)를 말한 것이고, 써야 하는 판이 아니다.
- 판 5·7 모드도 클라 모듈(`hud`·`draw3` …)을 쓸 수 있다. `veil_mod!` 에 `main` 과 `content`(또는 서버 칸)를 같이 적으면 HUD 와 블록이 한 wasm 에 들어간다 — 「v5 틀에는 HUD 가 없다」는 옛 `mc189_mod_v5!` 이야기다.
- 모드끼리 부르기(`modapi`)가 `E_PERM`(8) 으로 거절되면, 부르는 쪽에 없는 묶음의 함수를 대상이 쓰고 있다는 뜻이다 ([guides/modapi.md](guides/modapi.md) 「권한 거부」).

## 권한 묶음(`groups`)

| 묶음 | 들어 있는 것 |
|---|---|
| `base` | `mc` 모듈 전부(hud·keys·chat·config·inv·ents·world·board·ctl·ui·pose·model·cam·content·modapi·res·anim) |
| `fx` | `fx`, `sound` |
| `render` | `render`, `draw3` |
| `ui` | `ui2` |
| `content` | `reg`·`block`·`item`·`ent`·`p4` |
| `server` | `srv`·`srvblock`·`srvitem`·`srvent`·`srvdata`·`srvevent`·`net`(클라 `send` 도)·`body`·`srvpack` (사람 심사) |
| `container` | `container` |
| `store` | `store` |
| `caps` | 권한 기능 (사람 심사·서명) |
| `gameplay` | `input` (사람 심사) |
| `net` | 예약 (아직 함수 없음) |

`srvdata`·`srvevent`·`net` 은 `server` 묶음이다 (소스: `server/isrv/src/v6/mod.rs` 의 `MODULES`). `groups` 를 적었다면 `server` 를 꼭 같이 적는다 — 빠지면 링크가 거부된다. 클라 쪽 `net::send` 만 쓰는 모드도 마찬가지다. `groups` 를 안 적은 옛 모드(예제 `srv_showcase`)는 `server` 가 v1~v5 묶음 안이라 그대로 돈다. 묶음 `net` 은 바깥 네트워크(`mc_http`) 자리이고 모듈 `net`(`mc_net`)과 다르다.

## SDK 버전과 약속

SDK 크레이트(`mc189-mod-sdk`)의 버전은 `mods-sdk/Cargo.toml` 의 값이고, 지금은 **0.5.2** 이다. v4 이상 매크로는 매니페스트 `sdk` 칸에 이 버전을 적는다 (예전에는 v4 `0.4.0`·v5 `0.5.0-pre` 로 달랐지만 이제 같다). `mc189 mod abi` 가 같은 표를 보여 준다.

| mc_abi | 처음 낸 SDK | 매크로 | 내용 |
|---|---|---|---|
| 1 | 0.1.0 | `mc189_mod!(T, …)` | HUD·키·채팅·설정·틱 |
| 2 | 0.2.0 | `mc189_mod!(T, abi = 2, …)` | + 인벤토리·엔티티·월드 그리기·모드 화면·채널 |
| 3 | 0.3.0 | `mc189_mod!(T, abi = 3, …)` | + 자세·모델·카메라·콘텐츠 채널·모드끼리 부르기 |
| 4 | 0.4.0 | `mc189_mod!(T, abi = 4, …, groups = [..])` | + fx·render·anim·ui2·draw3·caps, groups·depends |
| 5 | 0.5.0 | `mc189_mod_v5!(…, common = f)` | 클라+서버 한 wasm: 블록·아이템·몹·조합법·서버 훅 |
| 7 | 0.5.0 | `mc189_mod_v5!(abi = 7, …)` | v5 + 몸(`mc_srv_body`)·모드 소리(`mc_sound`)·서버 팩(`mc_srv_pack`) |

6 은 비어 있다. v6 은 Veil 판이 아니라 매니페스트 `groups` 칸으로 들어갔다.

같은 판 안에서 **더한 import** (판 번호는 그대로, 옛 게임은 그 import 가 없어 모드 로드가 「인스턴스 실패: unknown import」로 실패한다):

| SDK | import | 쓰는 SDK 함수 |
|---|---|---|
| 0.5.2 | `mc_item.model_meta` (i32×5 → i32, 클라 전용 — 서버 isrv 는 트랩으로 링크) | `item::model_meta` — 이 함수를 안 부르는 모드는 0.5.2 로 빌드해도 옛 게임에서 그대로 돈다 |
| 0.5.2 | `mc_reg.item_alias` (i32×2 → i32, 양쪽 — 클라는 검사만, 서버가 세계를 읽을 때 바꾼다) | `reg::item_alias` — 옛 게임은 「import `mc_reg.item_alias` 는 호스트에 없다」, 옛 isrv 도 같은 문구로 그 모드를 안 올린다 |
| 0.5.2 | (import 아님) `mc.player` 64 바이트의 예전 패딩 @58 `held_slot` · @59 `ext` · @60 `held_damage` | `PlayerV1::held()` — 옛 게임은 이 바이트가 0 이라 `ext` 깃발 0 → None. 모드 로드는 옛 게임에서도 그대로 |
| 0.5.2 | `mc_container.ent_get_item` · `ent_set_item` (i32×4 → i32, 서버 전용 — 클라는 트랩으로 링크) | `container::ent::get_item`·`set_item` — 옛 게임·옛 isrv 는 「import `mc_container.ent_get_item` 는 호스트에 없다」로 그 모드를 안 올린다 |
| 0.5.2 | (import 아님) 엔티티 상자 정의(`ent_open_def`)의 `rules` | 옛 isrv 는 그 정의를 거절해 창이 안 열린다(-1). 옛 우리 클라는 정의 화면을 못 읽어 정품 상자 창으로 그린다 |
| 0.5.2 | `mc_item.model_bytes` (i32×5 → i32, 클라 전용 — 서버 isrv 는 트랩으로 링크) | `item::model_bytes` — 옛 게임은 「인스턴스 실패: unknown import」(+ 업데이트 안내) |

**약속**

1. 게임은 받은 Veil 판을 지우지 않는다. 같은 판 안에서는 import·이벤트·구조체 칸을 **더하기만** 한다 (이름·인수·뜻·오프셋을 바꾸지 않는다).
2. SDK 버전은 semver 다. 0.x 동안 **minor** 가 오르면 새 Veil 판이 생겼거나 러스트 API 가 깨지는 바뀜이고, **patch** 는 고침·더하기다. 1.0 부터는 major 가 깨지는 바뀜이다.
3. v4 이상 매크로는 매니페스트 `sdk` 칸에 SDK 판을 적는다.
4. 모드의 `mc_abi` 가 게임에 없으면 켜지 않는다.
5. SDK 의 `compat::HOST_ABIS`, 게임의 받는 판 목록, `mods-sdk/Cargo.toml` 의 `[package.metadata.mc189] abis` 는 같아야 하고, 시험이 이를 확인한다.

**「이 게임보다 새 SDK 로 만든 모드예요. 게임을 업데이트하세요」** 는 모드의 `mc_abi` 가 이 게임이 아는 가장 높은 판보다 크다는 뜻이다. 모드를 고칠 일이 아니라 게임이 옛 판이다. 알림에 SDK 판도 같이 나온다.

## 모드가 안 뜰 때

`bash tools/mods-check.sh 파일.wasm` 이 `mc_abi` 를 읽고 쓰는 import 중 가장 높은 판과 맞는지 말해 준다. 대표 메시지:

- `v1 모드(mc_abi=1)가 v2 import 'mc.…' 를 쓴다` → `veil_mod!` 이면 `abi:` 칸을 지운다 (매크로가 4 로), 옛 `mc189_mod!` 이면 `abi = 2` 이상.
- `mc_abi = 5 모드가 v7 import … 를 쓴다` → `veil_mod!` 에 `abi: 7`, 옛 길이면 `mc189_mod_v5!(abi = 7, …)`.
- `v5 모드(...)인데 mc_abi() 가 4 다` → v5 틀(블록·서버 칸)인데 판이 5·7 이 아니다. `veil_mod!` 은 이런 모드를 컴파일 때 막는다.
- `mc_abi 가 상수 하나를 돌려주는 꼴이 아니다` → 「미확인」으로 적고 import 로 짐작한다. 실제 판정은 게임이 한다.
