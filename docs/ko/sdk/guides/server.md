# 서버 모드 (isrv)

월蝕 서버 isrv 에서 도는 코드다. 명령 추가, 채팅·블록·피해 같은 **사건 가로채기**, 플레이어·월드 상태 읽고 쓰기, 폭발·소환·메시지가 여기 있다. 틀은 `mc189_mod_v5!` 이고 같은 `.wasm` 이 클라와 서버에서 같이 돈다 (클라에서는 서버 함수 호출이 트랩이니 서버 함수는 서버 훅 안에서만 부른다).

- 서버 모드는 isrv 에서만 돈다. Paper·바닐라 서버에서는 꺼진다.
- 싱글은 내장 서버가 클라의 mods 폴더를 연다. 전용 서버는 `serve <세계 폴더> … --mods <모드 폴더>` 로 폴더를 준다 (`server/isrv/examples/serve.rs`).
- 공개 서버에서 쓰려면 월蝕 사람 심사가 필요하다 ([faq.md](../faq.md)). 내 컴퓨터와 허락한 서버에서는 바로 돈다.

## 틀

<!-- snip:srv_cmd -->
```rust
#![no_std]

extern crate alloc;

use alloc::format;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::{mc189_mod_v5, srvdata as sd};

fn common() {}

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

mc189_mod_v5!(
    id = "hello_srv",
    name = "서버 인사",
    version = "1.0.0",
    description = "/hello 명령과 접속 인사",
    authors = ["me"],
    common = common,
    server_init = server_init,
    event = event,
);
```

### 템플릿: `mc189 mod new my_srv --template server`

명령 번호를 저장해 두고 인수를 읽는 꼴이다 (`register_command` 가 돌려준 번호로 내 명령인지 가른다). 접속 때마다 몇 번째인지도 센다.

<!-- snip:tpl_server -->
```rust
//! my srv — 서버 모드 틀 (`mc189 mod new --template server`): 명령 하나 + 사건 하나. isrv(싱글 내장 서버 포함)에서 돈다.
#![no_std]
extern crate alloc;

use alloc::format;
use core::sync::atomic::{AtomicU32, Ordering};
use mc189_mod_sdk::srvdata as sd;
use mc189_mod_sdk::srvevent::{self as se, kind, Event};
use mc189_mod_sdk::mc189_mod_v5;

static HELLO: AtomicU32 = AtomicU32::new(u32::MAX);
static JOINS: AtomicU32 = AtomicU32::new(0);

/// 등록할 블록·아이템이 없어도 common 은 있어야 한다 (양쪽에서 같은 순서로 — 없으면 빈 함수)
fn common() {}

fn server_init() {
    if let Some(n) = sd::register_command("hello", 0) {
        HELLO.store(n as u32, Ordering::Relaxed);
    }
    se::subscribe(kind::JOIN, se::POST, 0);
}

fn event(e: &Event) -> bool {
    match e.kind {
        kind::CMD_RUN if e.int(1) as u32 == HELLO.load(Ordering::Relaxed) => {
            let args = se::args(e);
            let who = args.first().map(|s| s.as_str()).unwrap_or("세계");
            let _ = sd::tell(e.int(0), &format!("안녕, {who}!"));
        }
        kind::JOIN => {
            let n = JOINS.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = sd::tell(e.int(0), &format!("어서 와요 — 이 서버 {n} 번째 들어옴 (/hello 를 쳐 보세요)"));
        }
        _ => {}
    }
    false
}

mc189_mod_v5!(id = "my_srv", name = "my srv", version = "0.1.0", description = "my srv", authors = ["me"],
    groups = ["base", "server"], common = common, server_init = server_init, event = event);
```

매크로 인수 순서: `common`, `client`, `server_tick`, `block_hook`, `client_te`, `item_hook`, `ent_hook`, `server_init`, `event`, `net_recv`, `container_hook`, `container_draw`. **이 순서 그대로**, 필요한 것만 쓴다. `common` 은 꼭 있어야 한다 (등록할 게 없으면 빈 함수).

## 사건 버스 `srvevent`

`se::subscribe(종류, 단계, 우선순위)`. 단계는 `se::PRE`(일어나기 전, 막을 수 있음)·`se::POST`(일어난 뒤). `PRE` 가 없는 종류는 POST 만 받는다.

- 사건 숫자 칸: `e.int(k)` / `e.num(k)`, 글은 `e.text()`. 칸 순서는 종류마다 정해져 있고 [reference.md](../reference.md) 의 `srvevent::kind::*` 설명 `[ ]` 안에 있다. 예를 들어 `CHAT` = `[eid]` + 글, `ENTITY_DAMAGE` = `[eid, 1 플레이어/2 몹, 원인, 때린 eid, 피해, …]`.
- **막기**: `event` 함수가 `true` 를 돌려주거나 `se::cancel(true)`. 막으면 정품이 거절한 것과 같은 모양이 된다 (블록 부수기는 블록 그대로, 이동은 되돌림 …). POST 는 막을 수 없다.
- **고치기**: 표에 ✎ 표시가 있는 칸만 `set_num`·`set_text`·`set_list` 로 고친다 (CHAT 글, 피해량, 폭발 칸 목록).
- 순서: 우선순위가 작은 것부터, 같으면 모드 id 순. 훅·사건 안에서 생긴 사건은 그 자리에서 부르지 않고 줄 세웠다가 바깥 호출이 끝난 뒤 준다.
- 예산: 모드당 틱 창 약 2 ms. MOVE 는 500 µs, 청크 로드·창 클릭·줍기·투사체는 1 ms 가 따로 상한이다. 이동 사건은 1/256 칸² 또는 10° 넘게 움직였을 때만 만든다.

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
| 점수·팀 | `score_set`·`score_add`·`score_get`·`team_join` |
| 플레이어 저장 | `player_data`·`set_player_data` (모드별 16 KiB, 저장 왕복) |
| 마법 부여 | `register_enchant`·`enchant`·`enchant_level` |
| 월드 | `world_time`·`set_world_time`·`set_weather`·`game_rule`·`set_game_rule`·`world_spawn`·`set_world_spawn`·`explosion`·`play_sound`·`particles` |
| 정품 명령 실행 | `run_command("tp @a 0 70 0")` → `Result<String, String>` |

아이템·엔티티·타일 자료는 이진 NBT 바이트다.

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

## 서버 틱과 긴 작업

`server_tick = 함수` 는 틱마다 isrv 가 부른다 (예산 2 ms). 한 틱에 끝낼 수 없는 일은 쪼갠다. `abi = 7` 에는 남은 예산을 보며 일을 나눠 하는 `body::Jobs` 가 있다. 엔티티를 직접 놓고 태우고 충돌을 다루는 `body` 모듈 (`set_pos`·`mount`·`overlap` …) 도 abi 7 의 서버 쪽이다 (예제 `rtm`). 이 부분의 코드는 확인하지 못했다 (미확인).

## 자주 막히는 것

- **서버 함수가 -1/None 만 준다**: 훅·`server_tick`·`event` 밖에서 불렀다. 등록류(`register_command`·`register_enchant`)만 `server_init` 에서 된다.
- **클라에서 모드가 꺼진다**: 서버 함수를 클라 경로(`client`, 클라 틱)에서 불렀다. 같은 wasm 이 양쪽에서 도니 서버 코드는 서버 전용 함수에만 둔다.
- **구독했는데 사건이 안 온다**: `server_init` 에서 구독했는지, `event = …` 를 매크로에 꽂았는지, 종류가 POST 전용인데 PRE 로 구독하지 않았는지 본다.
- **모드가 서버에서 내려갔다**: 예산 초과나 트랩이다. 서버 로그에 이유가 남는다.

참고 예제: `srv_showcase`(명령·지역 TNT·마법 부여·모드 패킷), `blocks_logic`, `mob_basic`.
