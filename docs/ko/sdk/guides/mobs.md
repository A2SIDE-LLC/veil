# 엔티티와 몹

몹도 서버가 주인이다. 체력·크기·떨굼은 JSON 으로 정의하고, 걷기·쫓기·공격 같은 **AI 는 서버 훅(`ent_hook`)에서 모드가 직접 짠다.** 정품 몹 AI 클래스가 아니라, 길찾기·시선·공격 함수를 조합하는 방식이다. 틀은 블록과 같은 `veil_mod!` ([blocks.md](blocks.md)).

## 최소 예

어슬렁거리는 몹 하나. 모양(모델)은 이 예에서 뺐다. 모델은 아래 「모양」.

<!-- snip:mob_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvblock as sb;
use mc189_mod_sdk::srvent::{self as se, ev, Hook};

const WISP: &str = r#"{"name":"wisp","width":0.6,"height":0.9,"health":8,"speed":0.25,"xp":3,"hooks":["tick"],"drops":[{"item":"minecraft:string","chance":0.5}]}"#;

fn common() {
    reg::entity_def(WISP);
}

fn hook(h: &Hook) -> i32 {
    // 길이 없을 때 1/120 확률로 근처 아무 자리로 걷는다
    if h.ev == ev::TICK && se::nav_idle(h.eid) && sb::rand(120) == 0 {
        if let Some((x, y, z)) = se::random_pos(h.eid, 10, 7) {
            se::nav_to(h.eid, x, y, z, 1.0);
        }
    }
    0
}

veil_mod! {
    id: "wisp",
    name: "도깨비불",
    version: "1.0.0",
    description: "어슬렁거리는 몹",
    authors: ["me"],
    groups: ["base", "content", "server"],
    common: common,
    ent_hook: hook,
}
```

`ent_hook` 은 `item_hook` 뒤에 꽂는다. 서버 훅 안에서 `se::spawn("wisp", x, y, z)` (모드 id 없이 이름만) 로 소환할 수 있고, 크리에이티브 창의 모드 탭에는 **소환 알**이 자동으로 생긴다 (끄려면 정의에 `"egg": false`).

## 표로 적기: `decl::Content`

몹도 블록·아이템처럼 표에 한 번 적으면 등록(`common`)·모양(`client`)·훅 번호가 같이 나온다. 위 최소 예를 표로 바꾼 것이다.

<!-- snip:mob_decl -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvblock as sb;
use mc189_mod_sdk::srvent::{self as se, ev, Hook};

const WISP_DEF: &str = r#"{"width":0.6,"height":0.9,"health":8,"speed":0.25,"xp":3,"hooks":["tick"],"drops":[{"item":"minecraft:string","chance":0.5}]}"#;
const CONTENT: Content = Content::new().mobs(&[Mob::new("wisp", WISP_DEF)]);

const WISP: u32 = CONTENT.mob("wisp");

fn hook(h: &Hook) -> i32 {
    if h.ent == WISP && h.ev == ev::TICK && se::nav_idle(h.eid) && sb::rand(120) == 0 {
        if let Some((x, y, z)) = se::random_pos(h.eid, 10, 7) {
            se::nav_to(h.eid, x, y, z, 1.0);
        }
    }
    0
}

veil_mod! {
    id: "wisp_decl",
    name: "도깨비불",
    version: "1.0.0",
    description: "표로 적은 몹",
    authors: ["me"],
    groups: ["base", "content", "server"],
    ent_hook: hook,
    content: CONTENT,
}
```

- 모양이 있으면 표에 이어 붙인다: `Mob::new("puff", DEF).model("puff.bbmodel", "puff.png").clips("puff.animation.json", "idle", "walk")`. 크기는 `.scale(1.5)`. `content:` 칸이 등록과 모양을 둘 다 불러 주니 따로 적을 것은 없다.
- `CONTENT.mob("wisp")` 가 훅 번호 `h.ent` 다. **블록·아이템·몹을 합친 등록 순번**이라 블록이나 아이템이 같이 있으면 0 이 아니다 ([blocks.md](blocks.md) 의 경고).
- 정의 JSON 의 `name` 은 표의 이름이 들어가니 적지 않는다.

## 정의 JSON 칸

`reg::entity_def(json)`, 16 KiB 까지. 히트박스가 0.1 만 달라도 접속 때 끊기니 양쪽에 같은 JSON 을 넘긴다.

| 칸 | 기본 | 뜻 |
|---|---|---|
| `name` | (필수) | `[a-z0-9_./]{1,64}`. 실제 이름은 `모드id:name` |
| `width`·`height` | 0.6 · 1.8 | 히트박스. 서버 판정과 클라 겨누기에 같이 쓴다 |
| `eye` | 높이 × 0.85 | 눈높이 |
| `health` | 20 | 1..1024 |
| `speed` | 0.7 | 이동 속도. `nav_to` 의 speed 는 이 값에 곱하는 배수 |
| `follow` | 16 | 길찾기 거리 |
| `kb_resist` | 0 | 넉백 저항 0..1 |
| `attack` | 2 | `se::attack` 이 쓰는 피해 |
| `xp` | 0 | 죽을 때 경험치 |
| `living_sound`·`hurt_sound`·`death_sound` | "" · `game.neutral.hurt` · `game.neutral.die` | 정품 소리 이름. "" = 없음 |
| `talk_interval` | 80 | living 소리 간격 |
| `fire_immune`·`despawn` | false | |
| `hanging` | false | (eng3) 걸이 전용 — 정품 그림·아이템 액자처럼 산 것이 아님. 주먹·화살·폭발 한 번에 부서진다. `hurt` 훅이 없으면 엔진이 지우고 `drops` 를 떨군다, 있으면 HURT 만 오고 모드가 `se::remove` 로 부수거나 무시한다 (SBW 지뢰·EDD). 불·낙하·포션은 안 받고 화살이 안 꽂힌다 |
| `drops` | `[]` | `{item, count: n 또는 [최소,최대], meta, chance}` 8줄까지 |
| `hooks` | `[]` | `tick` · `hurt` · `death` · `spawn` |
| `egg`·`display` | | 소환 알 색(`[바탕, 점]`)/끄기, 보이는 이름 |

## 훅과 AI 함수

훅 `Hook { ev, ent, eid, src, by, amount }` 의 `ev` 는 `srvent::ev::TICK`(틱마다) `HURT` `DEATH` `SPAWN`. `ent` 는 이 모드의 블록·아이템·몹 합친 등록 순번 (`decl` 표면 `CONTENT.mob("이름")`), `eid` 가 몹이다.

AI 에 쓰는 함수는 전부 `mc189_mod_sdk::srvent` 에 있다.

- 길: `nav_to`·`nav_to_entity`·`nav_stop`·`nav_idle`, 즉시 걷기 `move_to`, `jump`, `random_pos`
- 보기·대상: `look_at`·`can_see`·`nearest_player`·`target`·`set_target`
- 싸움: `attack`·`swing`·`heal`
- 상태: `info(eid)` (자리·체력·땅에 있나 …), `spawn`·`remove`
- **몹마다 모드 바이트**: `data_get(eid, &mut buf)`·`data_set(eid, &bytes)`. 몹과 같이 저장된다. 쿨다운·상태 기계를 여기 둔다. 예제 `mob_basic` 은 6바이트에 공격 쿨다운·길 재탐색 틱·맞은 횟수를 넣는다.

시간은 훅 안에서만, 틱당 약 2 ms 가 모드 예산이다. 몹이 많으면 무거운 계산(대상 고르기)은 몇 틱에 한 번만 한다.

<!-- src:mods-examples/mob_basic/src/lib.rs -->
```rust
fn load(eid: i32) -> [u8; DATA_LEN] {
    let mut d = [0u8; DATA_LEN];
    let _ = se::data_get(eid, &mut d);
    d
}

fn bump(d: &mut [u8; DATA_LEN], at: usize) {
    let v = u16::from_le_bytes([d[at], d[at + 1]]).saturating_add(1);
    d[at..at + 2].copy_from_slice(&v.to_le_bytes());
}
```

## 모양

모양은 클라에서 `ent::model_json`(또는 `ent::model`)으로 정한다. Blockbench `.bbmodel`·텍스처 PNG·Bedrock 애니메이션 JSON 을 자원 묶음(`res:` 칸 또는 `mc189_res!`)으로 넣고 이름으로 부른다.

<!-- src:mods-examples/mob_basic/src/lib.rs -->
```rust
mc189_res!(
    "puff.bbmodel" => include_bytes!("puff.bbmodel"),
    "puff.png" => include_bytes!("puff.png"),
    "puff.animation.json" => include_bytes!("puff.animation.json"),
);
// …
fn client() {
    ent::model_json("{\"entity\":\"puff\",\"model\":\"puff.bbmodel\",\"texture\":\"puff.png\",\"clips\":\"puff.animation.json\",\"idle\":\"idle\",\"walk\":\"walk\"}");
}
```

모델·그림은 직접 만든 것만 쓴다 ([faq.md](../faq.md)).

## 자주 막히는 것

- **몹이 안 움직인다**: `hooks` 에 `"tick"` 이 있어야 `TICK` 이 온다. 훅 함수가 매크로에 `ent_hook = …` 로 꽂혔는지도 본다.
- **`nav_to` 가 false**: 길을 못 찾는 자리다. 도착하면 `nav_idle` 이 true.
- **`h.ent` 가 뭔지 모르겠다**: 숫자 id 가 아니라 이 모드의 **블록·아이템·몹 합친 등록 순번**이다. 몹만 등록하고 하나면 0 이고, `decl` 표라면 `CONTENT.mob("이름")` 으로 받는다.
- **클라에서만 이상하게 보인다**: 서버가 위치를 정한다. 클라 그림은 모델·애니메이션이 하는 일이다.

참고 예제: `mob_basic` (대상 찾기·쫓기·공격·배회·저장).
