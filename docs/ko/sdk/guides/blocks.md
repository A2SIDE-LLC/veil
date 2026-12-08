# 블록

새 블록을 만든다. 블록은 **서버(isrv)가 주인**이다. 정의(모양·단단함·드롭)는 데이터로 적고, 동작은 서버가 부르는 훅에서 짠다. 같은 `.wasm` 이 클라와 서버 양쪽에서 돈다. 싱글도 내장 서버(isrv)로 도니 똑같이 된다. Paper·바닐라 서버에서는 이 기능이 꺼진다.

## 모드 틀

모드 틀이 다르다. 클라 모드 `mc189_mod!` 가 아니라 **`mc189_mod_v5!`** 를 쓰고, 함수 몇 개를 이름으로 꽂는다.

| 인수 | 어디서 | 하는 일 |
|---|---|---|
| `common = 함수` | 클라·서버 양쪽 | **필수.** 등록 (`reg::block_def`). 양쪽이 같은 결과여야 접속된다 |
| `client = 함수` | 클라만 | 모양·텍스처 (`block::model`) |
| `block_hook = 함수` | 서버만 | 블록 훅. `fn(&srvblock::Hook) -> i32` |
| `groups = [...]` | | 쓰는 권한 묶음 (아래) |

인수는 **이 순서 그대로** 쓴다 (`id, name, version, description, authors, groups, common, client, …`). 순서가 틀리면 매크로가 이유 없이 안 맞는다고만 한다.

규칙 하나가 중요하다. **`common` 안의 등록은 조건 없이, 클라·서버에서 같은 순서로** 한다. 등록 결과의 해시를 접속 때 비교하는데 다르면 「모드 판이 서버와 다릅니다」 로 끊긴다. `if` 로 한쪽만 등록하지 않는다.

## 최소 예: `decl::Content` 표

블록은 **표에 한 번만** 적는다. 등록(양쪽)·모양(클라)·훅 번호가 같은 표에서 나온다. `mc189 mod new my_block --template block` 이 만드는 `src/lib.rs` 가 이것이다 (빛 15, 우클릭하면 소리. 그림 `assets/glow.png` 는 16×16 자리 그림이다).

<!-- snip:tpl_block -->
```rust
//! my block — 블록 모드 틀 (`mc189 mod new --template block`). 같은 wasm 이 클라와 서버(싱글 내장 서버 포함)에서 돈다.
//! 블록은 [`CONTENT`] 표에 **한 번만** 적는다 — 등록(양쪽)·모양(클라)·훅 번호가 같이 나온다.
#![no_std]
extern crate alloc;

use mc189_mod_sdk::decl::{Block, Content};
use mc189_mod_sdk::srvblock::{self, ev, Hook};
use mc189_mod_sdk::{mc189_content, mc189_mod_v5, mc189_res};

mc189_res!("glow.png" => include_bytes!("../assets/glow.png"));

/// 정의 칸은 docs/ko/spec/mods-v5.md §11·§12 (name 은 표의 이름이 들어간다)
const CONTENT: Content = Content::new().blocks(&[
    Block::new("glow_block", r#"{"light":15,"hardness":0.5,"sound":"glass","hooks":["use"]}"#).cube("glow.png"),
]);
mc189_content!(CONTENT);
const GLOW: u32 = CONTENT.block("glow_block");

fn common() {
    CONTENT.common();
}

fn client() {
    CONTENT.client();
}

/// 서버 훅 — 우클릭하면 소리
fn on_block(h: &Hook) -> i32 {
    if h.blk == GLOW && h.ev == ev::USE {
        srvblock::sound(h.x as f32 + 0.5, h.y as f32 + 0.5, h.z as f32 + 0.5, "note.pling", 1.0, 1.4);
        return 1;
    }
    0
}

mc189_mod_v5!(id = "my_block", name = "my block", version = "0.1.0", description = "my block", authors = ["me"],
    groups = ["base", "content", "server"], common = common, client = client, block_hook = on_block);
```

- `CONTENT.common()` 은 등록 (`reg::*`), `CONTENT.client()` 는 모양 (`block::model`) 을 부른다. 둘 다 표를 읽을 뿐이라 `common` 에 조건이 끼지 않는다.
- `mc189_content!(CONTENT)` 가 표를 컴파일 때 검사한다. 이름 규칙 `[a-z0-9_./]{1,64}`, 종류를 넘어 겹치는 이름, 정의가 `{` 로 시작하는지, `per_meta` 모델 1..16개, 등록 4096개·조합법 1024개 한도를 본다.
- `const GLOW: u32 = CONTENT.block("glow_block")` 는 **훅 번호**다. 표에 없는 이름이면 컴파일 오류가 난다.
- 정의 JSON 의 `"name"` 은 적지 않아도 된다 (표의 이름이 맨 앞에 들어간다). 적었으면 표 이름과 같아야 한다. 정의가 없이 이름만이면 `Block::basic("이름")` 또는 `Block::new("이름", "")`.
- 모양: `.cube("tex.png")` 는 한 장을 여섯 면에, `.model("모델", "tex.png")` 는 모델 하나, `.per_meta(&["m0","m1",…], "tex.png")` 는 상태마다 모델이다.
- 모드 id 와 실제 이름은 `모드id:이름` (`my_block:glow_block`) 이다.
- `groups` 는 쓰는 모듈의 묶음을 **전부** 적는다. `reg`·`block` 은 `content`, `srvblock` 은 `server`, 그리고 `base`. 빠지면 게임이 링크를 거부한다.

> **훅 번호 함정**: 훅이 받는 번호(`srvblock::Hook::blk`, `srvitem::Hook::item`, `srvent::Hook::ent`)는 종류별 순번이 아니라 **블록·아이템·몹을 합친 등록 순번**이다. 블록 둘 + 아이템 하나면 아이템 번호는 2 다. 손으로 `0`·`1` 을 박지 말고 `CONTENT.block("…")`·`CONTENT.item("…")`·`CONTENT.mob("…")` 로 받는다.

## 정의 JSON 칸

`reg::block_def(json)` 의 칸이다. 64 KiB 까지. 정규화된 바이트가 등록 해시에 들어가므로 양쪽이 같은 JSON 을 받아야 한다.

| 칸 | 기본 | 뜻 |
|---|---|---|
| `name` | (필수. `decl` 표에서는 생략 가능) | `[a-z0-9_./]{1,64}` |
| `states` | 1 | 1..16 (meta 의 수) |
| `collision` | 꽉 찬 칸 | 상자 목록 `[[x0,y0,z0,x1,y1,z1], …]`(모든 상태) 또는 `{"meta": 목록}`. 좌표 0..1, 16개까지. 빈 목록 = 통과 |
| `outline` | collision 을 감싼 상자 | 상자 하나 또는 `{"meta": 상자}` |
| `hardness`·`resistance` | 1.5 · hardness×5 | -1 = 못 부숨 |
| `tool`·`harvest_level` | pickaxe · -1 | `pickaxe`/`axe`/`shovel`/`sword`/`shears`/`none`, harvest_level -1..3 (-1 = 맨손도 드롭) |
| `light`·`opacity`·`translucent` | 0 · 꽉 찬 불투명이면 255 · false | |
| `sound` | stone | `stone` `wood` `gravel` `grass` `metal` `glass` `cloth` `sand` `snow` `ladder` `anvil` `slime` |
| `place` | fixed | `fixed` · `facing4` · `half` · `facing4_half` (놓을 때 방향·위아래로 meta 를 정한다) |
| `drops` | `[{"item":"self"}]` | `{item, count: N 또는 [최소,최대], meta, chance}` 8줄까지. `item` 은 `self`·`minecraft:이름`·`모드id:이름` |
| `fallback` | 없음 | 바닐라 클라용 자리 표시일 뿐이다. 月蝕 클라의 겉모습이 아니다 |
| `hooks` | `[]` | 받을 훅: `added` `removed` `use` `neighbor` `random_tick` `scheduled_tick` `entity_inside` `placed_by` `harvested` |
| `power_source` | false | 레드스톤 전력 원천 |
| `comparator` | false | 비교기 값을 `comparator_out` 으로 줌 |
| `tile` | false | 타일 엔티티 (`te_set`·`te_sync`) 를 쓴다 |
| `inventory` | 없음 | 칸이 있는 기계 (`tile: true` 와 같이). [gui.md](gui.md) |

모르는 값을 넣으면 등록이 실패한다. 이 표는 `docs/ko/spec/mods-v5.md` 에서 가져왔고, 소스가 다르면 소스가 맞다.

## 훅

`hooks` 에 적은 사건만 `block_hook` 으로 온다. `h.ev` 는 `srvblock::ev::*` 와 비교한다. 돌려주는 값은 **`USE` 만** 본다 (1 이면 놓기를 안 한다).

| `ev` | 사건 | `a` / `b` |
|---|---|---|
| `ADDED` | 블록이 놓임 | 옛 상태 |
| `REMOVED` | 블록이 사라짐 | 새 상태 |
| `USE` | 우클릭 | 플레이어 eid / 누른 면 |
| `NEIGHBOR` | 이웃이 바뀜 | |
| `RANDOM_TICK` | 무작위 틱 | |
| `SCHEDULED_TICK` | `srvblock::schedule` 로 예약한 틱 | |
| `ENTITY_INSIDE` | 플레이어가 겹침 (플레이어만) | eid |
| `PLACED_BY` | 놓은 사람 | eid / 면 |
| `HARVESTED` | 부수기 직전 | eid |

`h.x, h.y, h.z, h.meta` 가 자리고 `h.blk` 는 이 모드의 **블록·아이템·몹 합친 등록 순번**이다 (위의 함정 참고). 훅 안에서만 서버 상태를 볼 수 있다. 밖에서 `srvblock` 함수를 부르면 -1/None 이다. 세계를 읽고 쓰는 `get`·`set`·`schedule`, 레드스톤 `power_*`, 타일 바이트 `te_get`·`te_set`·`te_sync`, 소리·입자·드롭은 [reference.md](../reference.md) 의 `srvblock`.

시간 예산이 있다. 서버는 모드마다 틱당 약 2 ms 를 준다. 넘기면 그 틱의 남은 훅을 건너뛰고, 계속 넘기면 모드를 내린다. 훅 안에서 무거운 일을 하지 않는다.

## 직접 부르기 (표 없이)

`decl` 은 아래를 대신 불러 주는 얇은 층이다. 같은 import (`mc_reg`·`mc_block`)·같은 JSON 바이트를 쓰니 손으로 등록해도 결과가 같고, 한 모드에서 섞어 써도 된다. 직접 부르면 훅 번호 (`h.blk`) 를 **등록한 순서대로 스스로 센다**.

<!-- snip:block_min -->
```rust
#![no_std]

use mc189_mod_sdk::srvblock::{self, ev, Hook};
use mc189_mod_sdk::{block, mc189_mod_v5, mc189_res, reg};

mc189_res!("lamp.png" => include_bytes!("lamp.png"));

const LAMP: &str = r#"{"name":"moon_lamp","light":15,"hardness":0.3,"tool":"pickaxe","sound":"glass","hooks":["use"],"drops":[{"item":"self"}],"fallback":"minecraft:glowstone"}"#;

fn common() {
    // 양쪽에서 같은 순서로 (조건 없이)
    reg::block_def(LAMP);
}

fn client() {
    // 이름, meta(None = 모든 상태), 모델 파일(빈 글자 = 꽉 찬 칸), 텍스처
    block::model("moon_lamp", None, "", "lamp.png");
}

fn on_block(h: &Hook) -> i32 {
    if h.ev == ev::USE {
        srvblock::sound(h.x as f32 + 0.5, h.y as f32 + 0.5, h.z as f32 + 0.5, "note.pling", 1.0, 1.4);
    }
    0
}

mc189_mod_v5!(
    id = "moon_lamp",
    name = "달빛 등",
    version = "1.0.0",
    description = "우클릭하면 소리가 나는 빛나는 블록",
    authors = ["me"],
    groups = ["base", "content", "server"],
    common = common,
    client = client,
    block_hook = on_block,
);
```


- `reg::block_def(json)` 이 등록, `block::model(이름, meta, 모델, 텍스처)` 가 모양이다.
- 블록·아이템의 숫자 id 는 세계마다 서버가 붙이고 접속 때 클라에 알려 준다. 코드에서 숫자를 박지 말고 이름으로 찾는다 (`srvblock::num("moon_lamp")` 가 이 세계의 번호).

## 모양을 직접 정하기

`block::model(이름, meta, 모델 파일, 텍스처)`. 모델 파일이 빈 글자면 꽉 찬 칸에 텍스처 한 장을 여섯 면에 붙인다. 방향이 있는 블록은 상태마다 모델 JSON (`ModelFileV1`, 큐브 목록) 을 따로 지정한다. 충돌 상자(`collision`)와 모델 큐브를 같은 자리로 맞춰 두면 보이는 것과 부딪히는 것이 같다. 예제 `blocks_basic` 의 `ledge` 가 상태 8개짜리다.

<!-- src:mods-examples/blocks_basic/src/lib.rs -->
```rust
fn client() {
    for (m, name) in MODELS.iter().enumerate() {
        block::model("ledge", Some(m as u8), name, "ledge.png");
    }
    block::model("moon_lamp", None, "", "lamp.png");
}
```

## 자주 막히는 것

- **접속하면 끊긴다 「모드 판이 서버와 다릅니다」**: 클라와 서버의 wasm 이 다르거나(sha256), `common` 이 양쪽에서 다른 결과를 냈다. `common` 에 `if` 가 있는지 본다.
- **링크가 거부된다 (`... 은 그룹 ... 인데 매니페스트 groups 에 없다`)**: `groups` 에 `content`/`server` 를 더한다.
- **블록 그림이 제대로 안 나온다**: 클라에서 `block::model` 을 안 불렀거나 텍스처 이름이 `mc189_res!` 이름과 다르다. 이름은 `[a-z0-9_./-]` 만, 대문자·한글·`..` 은 안 된다.
- **텍스처를 어디서 구하나**: PNG 는 직접 그린 것만 쓴다 ([faq.md](../faq.md) 의 금지 항목). 16×16 이면 충분하다.
- **훅이 안 불린다 / 엉뚱한 블록에 불린다**: `hooks` 에 사건 이름을 적었는지, `block_hook = …` 를 매크로에 꽂았는지 본다. 블록과 아이템을 같이 등록하면 번호가 합쳐서 센다는 위의 함정도.
- **싱글에서 동작하지 않는다**: v5 모드는 isrv 에서만 돈다. 싱글이 내장 isrv 로 도는지는 이 문서에서 확인하지 못했다 (미확인).

참고 예제: `reg_empty`(이름만), `blocks_basic`(모양·충돌), `blocks_logic`(훅·타일·레드스톤), `moon_furnace`(칸 있는 기계), `p4_generator`.
