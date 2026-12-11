# 서버 모드 (Umbra)

月蝕 서버 Umbra(내부 이름 isrv)에서 도는 코드다. 명령 추가, 채팅·블록·피해 같은 **사건 가로채기**, 플레이어·월드 상태 읽고 쓰기, 폭발·소환·메시지가 여기 있다. 틀은 `veil_mod!` 의 서버 칸(`server_init`·`event`·`server_tick`)이고 같은 `.wasm` 이 클라와 서버에서 같이 돈다 (클라에서는 서버 함수 호출이 트랩이니 서버 함수는 서버 훅 안에서만 부른다).

- 서버 모드는 Umbra 에서만 돈다. Paper·바닐라 서버에서는 꺼진다.
- 싱글은 내장 서버가 클라의 mods 폴더를 연다. 전용 서버는 `serve <세계 폴더> … --mods <모드 폴더>` 로 폴더를 준다 (`server/isrv/examples/serve.rs`).
- 공개 서버에서 쓰려면 月蝕 사람 심사가 필요하다 ([faq.md](../faq.md)). 내 컴퓨터와 허락한 서버에서는 바로 돈다.

## 틀

<!-- snip:srv_cmd -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::srvdata as sd;

/// isrv 만, 한 번. 명령 등록과 사건 구독은 여기서 한다.
fn server_init() {
    // 이름은 [a-z0-9_]{1,32}, 정품 명령 이름은 못 가린다. perm 0 = 누구나
    let _ = sd::register_command("hello", 0);
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &Event) -> bool {
    match e.kind {
        // 명령은 구독 없이 온다: int(0) = 친 사람 eid, int(1) = 내 명령 번호, text() = 인수 줄
        kind::CMD_RUN => {
            let who = sd::player_name(e.int(0)).unwrap_or_default();
            let _ = sd::tell(e.int(0), &format!("안녕 {who}, 인수: {}", e.text()));
        }
        kind::JOIN => {
            let _ = sd::tell(e.int(0), "어서 와");
        }
        _ => {}
    }
    false // true 를 돌려주면 (PRE 사건에서) 막는다
}

veil_mod! {
    id: "hello_srv",
    name: "서버 인사",
    version: "1.0.0",
    description: "/hello 명령과 접속 인사",
    authors: ["me"],
    server_init: server_init,
    event: event,
}
```

### 템플릿: `mc189 mod new my_srv --template server`

명령 번호를 저장해 두고 인수를 읽는 꼴이다 (`register_command` 가 돌려준 번호로 내 명령인지 가른다). 접속 때마다 몇 번째인지도 센다.

<!-- snip:tpl_server -->
```rust
//! my srv — 서버 모드 틀 (`mc189 mod new --template server`): 명령 하나 + 사건 하나. Umbra(싱글 내장 서버 포함)에서 돈다.
#![no_std]
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{self as se, kind, Event as ServerEvent};

static HELLO: AtomicU32 = AtomicU32::new(u32::MAX);
static JOINS: AtomicU32 = AtomicU32::new(0);

fn server_init() {
    if let Some(n) = srvdata::register_command("hello", 0) {
        HELLO.store(n as u32, Ordering::Relaxed);
    }
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &ServerEvent) -> bool {
    match e.kind {
        kind::CMD_RUN if e.int(1) as u32 == HELLO.load(Ordering::Relaxed) => {
            let args = se::args(e);
            let who = args.first().map(|s| s.as_str()).unwrap_or("세계");
            let _ = srvdata::tell(e.int(0), &format!("안녕, {who}!"));
        }
        kind::JOIN => {
            let n = JOINS.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = srvdata::tell(e.int(0), &format!("어서 와요 — 이 서버 {n} 번째 들어옴 (/hello 를 쳐 보세요)"));
        }
        _ => {}
    }
    false
}

// 서버 칸이 있으면 판은 5. 등록할 블록·아이템이 없으면 common 은 안 적어도 된다
veil_mod! {
    id: "my_srv",
    name: "my srv",
    version: "0.1.0",
    description: "my srv",
    authors: ["me"],
    groups: ["base", "server"],
    server_init: server_init,
    event: event,
}
```

`veil_mod!` 칸은 순서가 자유이고 필요한 것만 적는다. 서버 칸이 하나라도 있으면 판 5 가 되고, 등록할 블록·아이템이 없으면 `common` 은 안 적어도 된다. (옛 `mc189_mod_v5!` 는 `common`, `client`, `server_tick`, `block_hook`, `client_te`, `item_hook`, `ent_hook`, `server_init`, `event`, `net_recv`, `container_hook`, `container_draw` 순서가 정해져 있고 `common` 이 꼭 있어야 했다.)

## 사건 버스 `srvevent`

`se::subscribe(종류, 단계, 우선순위)`. 단계는 `se::PRE`(일어나기 전, 막을 수 있음)·`se::POST`(일어난 뒤). `PRE` 가 없는 종류는 POST 만 받는다.

- 사건 숫자 칸: `e.int(k)` / `e.num(k)`, 글은 `e.text()`. 칸 순서는 종류마다 정해져 있고 [reference.md](../reference.md) 의 `srvevent::kind::*` 설명 `[ ]` 안에 있다. 예를 들어 `CHAT` = `[eid]` + 글, `ENTITY_DAMAGE` = `[eid, 1 플레이어/2 몹, 원인, 때린 eid, 피해, …]`.
- **막기**: `event` 함수가 `true` 를 돌려주거나 `se::cancel(true)`. 막으면 정품이 거절한 것과 같은 모양이 된다 (블록 부수기는 블록 그대로, 이동은 되돌림 …). POST 는 막을 수 없다.
- **고치기**: 표에 ✎ 표시가 있는 칸만 `set_num`·`set_text`·`set_list` 로 고친다 (CHAT 글, 피해량, 폭발 칸 목록).
- 순서: 우선순위가 작은 것부터, 같으면 모드 id 순. 훅·사건 안에서 생긴 사건은 그 자리에서 부르지 않고 줄 세웠다가 바깥 호출이 끝난 뒤 준다.
- 예산: 모드당 틱 창 약 2 ms. MOVE 는 500 µs, 청크 로드·창 클릭·줍기·투사체는 1 ms 가 따로 상한이다. 이동 사건은 1/256 칸² 또는 10° 넘게 움직였을 때만 만든다. 자세한 규칙은 아래 「틱 예산 규칙」.
- **창 클릭 `INV_CLICK`** 은 PRE 에서 막을 수 있다. 막으면 서버가 클릭을 거절하고 그 창 전체를 클라에 다시 보낸다 (정품 클릭 거절과 같은 모양, `server/isrv/src/container/mod.rs`).
- **세계 저장 `WORLD_SAVE`** (29, POST 만) — 자동 저장(900틱)·`/save-all`·서버 끄기 바로 **앞**에 온다. 숫자 칸 `[flush]`: 1 이면 디스크까지 다 쓰고 끝나는 저장(끄기·`/save-all flush`). 이 사건 안에서 `store` 에 쓴 값은 이번 저장에 같이 들어간다. 호스트 0.46.17 까지는 이 종류를 구독하면 -1 이다.

## 명령

`sd::register_command("이름", 권한)` 은 번호를 돌려주고 `CMD_RUN` 이 구독 없이 온다. 인수는 `se::args(e)` 로 빈칸 나눔. 탭 완성은 `CMD_COMPLETE` 에서 `se::suggest("후보")`. 권한은 op 단계 0..4.

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
        kind::CMD_COMPLETE => {
            // `/home s` → set
            let t = e.text();
            if (t.starts_with("home ") || t == "home") && "home set".starts_with(t) {
                se::suggest("set");
            }
        }
```

## 상태 읽고 쓰기 `srvdata`

정품 코드 길을 부른다 (정품 `/tp`·`/effect`·`/summon` 과 같은 효과). 주요 묶음:

| 하고 싶은 일 | 함수 |
|---|---|
| 블록 | `block_at`·`set_block_at`·`tile`·`tile_set` |
| 엔티티 찾기·읽기 | `near_entities`·`entity`·`entity_type`·`entity_nbt`·`player_list`·`player_name`·`player_by_name` |
| 엔티티 바꾸기 | `summon`·`kill_silent`·`teleport_to`·`set_motion`·`hurt`·`heal_entity`·`potion`·`custom_name`·`equipment`·`set_equipment` |
| 플레이어 | `player_info`·`slot`·`set_slot`·`add_xp`·`set_food`·`set_gamemode` |
| 말하기 | `tell`·`action_bar`·`show_title`·`set_title_times` (`text_json`·`tell_json` 은 JSON 채팅) |
| 점수·팀 | `score_set`·`score_add`·`score_get`·`team_join`·`team_of`·`same_team` (sbwengine 11 읽기) |
| 플레이어 저장 | `player_data`·`set_player_data` (모드별 16 KiB, 저장 왕복) |
| 마법 부여 | `register_enchant`·`enchant`·`enchant_level` |
| 월드 | `world_time`·`set_world_time`·`set_weather`·`game_rule`·`set_game_rule`·`world_spawn`·`set_world_spawn`·`explosion`·`play_sound`·`particles` |
| 정품 명령 실행 | `run_command("tp @a 0 70 0")` → `Result<String, String>` |

아이템·엔티티·타일 자료는 이진 NBT 바이트다.

### 하루 시각: `world_time()`

`srvdata::world_time()` 은 정품 `WorldInfo` 의 **하루 시각**(DayTime, 틱)이다. `/time set` 이 바꾸고, `doDaylightCycle false` 면 멈춘다. 하루가 지나도 0 으로 돌아가지 않고 계속 커지니 **`rem_euclid(24000)`** 으로 오늘 안의 시각을 얻는다. 20 틱 = 1 초, 하루 = 24000 틱 = 20 분.

| 하루 시각 | 정품에서 |
|---|---|
| 0 | 해 뜸 (`/time set day` 는 1000) |
| 6000 | 한낮 |
| 12000 | 해 짐 시작 |
| 13000 | 밤 (`/time set night`) |
| 18000 | 한밤 |
| 23000 | 날 밝음 시작 |

어디부터 「밤」 으로 칠지는 모드가 정한다 (정품에서 침대에 누울 수 있는 때는 대략 12541..23458). 쿨타임처럼 늘 1씩 느는 시계가 필요하면 `world_time` 말고 세계 나이 `srvblock::time()` 을 쓴다 (`world_time` 은 0 에 멈춘 세계가 흔하다).

<!-- snip:srv_moon -->
```rust
#![no_std]
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvevent::{kind, Event};

static MOON: AtomicU32 = AtomicU32::new(u32::MAX);

fn server_init() {
    if let Some(n) = srvdata::register_command("moon", 0) {
        MOON.store(n as u32, Ordering::Relaxed);
    }
}

fn event(e: &Event) -> bool {
    if e.kind == kind::CMD_RUN && e.int(1) as u32 == MOON.load(Ordering::Relaxed) {
        let t = srvdata::world_time().rem_euclid(24_000); // 하루 안의 시각
        let msg = if (13_000..23_000).contains(&t) {
            let s = (23_000 - t) / 20; // 20 틱 = 1 초
            format!("해 뜰 때까지 {}분 {}초", s / 60, s % 60)
        } else {
            let s = (13_000 - t).rem_euclid(24_000) / 20;
            format!("밤까지 {}분 {}초", s / 60, s % 60)
        };
        let _ = srvdata::tell(e.int(0), &msg);
    }
    false
}

veil_mod! {
    id: "srv_moon",
    name: "남은 밤",
    version: "1.0.0",
    groups: ["base", "server"],
    server_init: server_init,
    event: event,
}
```

게임에서 확인한 값: 새 세계(하루 시각 약 80)에서 「밤까지 10분 46초」, `/time set 18000` 뒤 「해 뜰 때까지 4분 10초」.

<!-- src:mods-examples/srv_showcase/src/lib.rs -->
```rust
fn home(eid: i32, args: &str) {
    if args.trim() == "set" {
        let Some(me) = sd::entity(eid) else { return };
        let mut b = [0u8; HOME_LEN];
        b[0..8].copy_from_slice(&me.x.to_le_bytes());
        b[8..16].copy_from_slice(&me.y.to_le_bytes());
        b[16..24].copy_from_slice(&me.z.to_le_bytes());
        if sd::set_player_data(eid, &b) {
            let _ = sd::tell(eid, &format!("집 저장: {:.1} {:.1} {:.1}", me.x, me.y, me.z));
        }
        return;
    }
```

## 틱 예산 규칙

Umbra 는 모드마다 시간을 잰다. 시간은 **서버 스레드 CPU 시간**이다 (부하로 밀린 벽시계 시간은 안 센다). 소스: `server/isrv/src/v5/run.rs`·`v7/mod.rs`.

| 무엇 | 값 | 넘기면 |
|---|---|---|
| 틱 창 예산 (모드 하나의 한 틱 동안 훅·사건·`server_tick` 합) | 기본 **2 ms** | 그 틱의 남은 훅·사건은 그 모드에 안 간다 (훅은 0 을 받은 것처럼) |
| 저금 | 덜 쓴 몫을 모아 둔다, 상한 = 예산 × 10 | 넘긴 틱은 저금으로 갚는다. 저금이 바닥난 틱이 「넘긴 틱」 |
| 넘긴 틱 연속 | **20 틱** (`STRIKES_MAX`) | 모드를 내린다. 한 번이라도 예산 안이면 0 으로 돌아간다 |
| 호출 하나 마감 (epoch) | 6 ms 와 예산×3 중 큰 것 | 그 호출만 끊긴다(실패). 10 초에 3 번 또는 10 분에 10 번이면 내린다 |
| 사건 종류 상한 (모드당 한 틱) | MOVE 500 µs · CHUNK_LOAD·CHUNK_POPULATE·INV_CLICK·ITEM_PICKUP·PROJECTILE_HIT 1 ms | 그 틱 남은 동안 그 종류만 그 모드에 안 간다 |
| 트랩 (`unreachable`·잘못된 메모리·클라 전용 함수) | — | 바로 내린다. 서버 틱은 계속 돈다 |

판 7 모드는 `body::budget_left_us()` 로 이번 창에 남은 µs(저금 포함)를 보고 일을 나눌 수 있다 (`body::Jobs`).

**서버 주인이 바꾸는 법** (`server.properties`):

```
v5.tick_budget_ms=2              # 모든 모드 기본 (ms)
v6.tick_budget_ms.<모드id>=8     # 이 모드만 (0.05..50 ms 로 잘림). 마감도 max(6, 올림(ms)×3) ms 로 같이 바뀐다
```

모드 쪽에서 예산을 늘려 달라고 할 수는 없다. 무거운 모드는 설명서에 「`v6.tick_budget_ms.<id>` 를 몇 ms 로」를 적어 서버 주인이 정하게 한다. 「계측하는 동안만 유예」 같은 규칙은 없다 (EK-06, 새 기능 후보).

## 서버에서 `config::get`·`set`

클라 함수 대부분은 서버에서 부르면 트랩이다. `config::get`·`config::set` 은 예외로 서버에도 있다 (EK-10, 호스트 0.46.17 까지는 트랩). 서버 값은 클라 설정과 **다른 파일**이다: `<세계>/gesshoku/<모드id>/config.json` (JSON 객체 하나, 서버 주인이 손으로 쓴다).

- `get(키)`: 값이 글이면 그대로, 수·참거짓 같은 다른 JSON 이면 JSON 글로 준다. 파일이나 키가 없으면 `None`. 파일은 처음 부를 때 한 번 읽는다 (서버를 다시 켜면 다시 읽는다).
- `set(키, 값)`: 키 256 바이트·값 1024 바이트까지. 파일에 바로 쓴다 (임시 파일 + 이름 바꾸기). 값은 글로 들어간다.
- 같은 wasm 이 클라에서는 클라 설정을, 서버(아이템 `use_on_block` 훅 같은 곳)에서는 이 파일을 읽는다. 둘을 맞추고 싶으면 서버 주인이 같은 값을 적는다.

## 서버 틱과 긴 작업

`server_tick: 함수` 는 틱마다 Umbra 가 부른다 (예산 2 ms). 한 틱에 끝낼 수 없는 일은 쪼갠다. 판 7(`abi: 7`)에는 남은 예산을 보며 일을 나눠 하는 `body::Jobs` 가 있다. 엔티티를 직접 놓고 태우고 충돌을 다루는 `body` 모듈 (`set_pos`·`mount`·`overlap` …) 도 abi 7 의 서버 쪽이다 (예제 `rtm`). 이 부분의 코드는 확인하지 못했다 (미확인).

탄 관계 읽기: `body::rider(탈것)` 은 탄 사람, `body::vehicle(eid)` 는 그 엔티티가 탄 탈것을 준다 (플레이어·몹·정품 엔티티 모두, 없으면 `None`). `vehicle` 은 EK-01 로 더한 것이라 호스트 0.46.17 까지는 없다 — 부르는 모드는 옛 서버에서 링크되지 않는다.

## 자주 막히는 것

- **서버 함수가 -1/None 만 준다**: 훅·`server_tick`·`event` 밖에서 불렀다. 등록류(`register_command`·`register_enchant`)만 `server_init` 에서 된다.
- **클라에서 모드가 꺼진다**: 서버 함수를 클라 경로(`client`, 클라 틱)에서 불렀다. 같은 wasm 이 양쪽에서 도니 서버 코드는 서버 전용 함수에만 둔다.
- **구독했는데 사건이 안 온다**: `server_init` 에서 구독했는지, `event: …` 칸을 `veil_mod!` 에 적었는지, 종류가 POST 전용인데 PRE 로 구독하지 않았는지 본다.
- **모드가 서버에서 내려갔다**: 예산 초과나 트랩이다. 서버 로그에 이유가 남는다.
- **`groups` 에 무엇을 적나 / `mod check` 의 「사람 심사 필요 — 그룹 `server`」**: `srvdata`·`srvevent`·`net` 은 `server` 묶음이다 ([abi.md](../abi.md) 「권한 묶음」). `groups` 에는 템플릿처럼 `["base", "server"]` 를 적는다 (빠지면 링크 거부). 서버 함수를 쓰는 모드는 공개 서버용으로 올릴 때 사람이 심사한다 ([faq.md](../faq.md)) — 자동 승인이 아닌 게 정상이다.
- **명령이 안 먹는다 (「알 수 없는 명령」)**: `register_command` 는 `server_init` 안에서만 된다. 돌려준 번호를 저장해 두고 `CMD_RUN` 의 `e.int(1)` 과 비교한다 (명령이 둘 이상이면 이 번호로 가른다).

참고 예제: `srv_showcase`(명령·지역 TNT·마법 부여·모드 패킷), `blocks_logic`, `mob_basic`.
