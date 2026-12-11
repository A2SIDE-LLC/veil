# 아이템

아이템도 블록처럼 **서버가 주인**이다. 정의(최대 개수·내구도·도구·음식)는 JSON 으로 적고, 동작은 훅으로 짠다. 틀은 블록과 같은 `veil_mod!` 의 `content:` 칸이다 ([blocks.md](blocks.md) 의 「모양」 참고).

## 최소 예: `decl::Content` 표

아이템과 조합법도 표 한 곳에 적는다. `mc189 mod new my_item --template item` 이 만드는 `src/lib.rs` 다 (부적 하나, 종이+발광석 가루 조합, 우클릭하면 입자. 그림 `assets/charm.png` 는 자리 그림이다).

<!-- snip:tpl_item -->
```rust
//! my item — 아이템 모드 틀 (`mc189 mod new --template item`). 같은 wasm 이 클라와 서버에서 돈다.
//! 아이템·조합법은 [`CONTENT`] 표에 한 번만 — 등록(양쪽)·그림(클라)·훅 번호가 같이 나온다.
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvitem::{ev, Hook};

/// 정의 칸·조합법 칸은 docs/ko/sdk/guides/items.md
const CONTENT: Content = Content::new()
    .items(&[Item::new("charm", r#"{"display":"부적","stack":16,"hooks":["use"],"lore":["우클릭하면 반짝인다"]}"#).texture("charm.png")])
    .recipes(&[r#"{"type":"shapeless","ingredients":["minecraft:paper","minecraft:glowstone_dust"],"result":{"item":"my_item:charm","count":2}}"#]);
const CHARM: u32 = CONTENT.item("charm");

/// 서버 훅 — 허공 우클릭: 둘레에 입자 (EnumParticleTypes 10 = magicCrit)
fn on_item(h: &Hook) -> i32 {
    if h.item == CHARM && h.ev == ev::USE {
        if let Some((_, x, y, z)) = srvblock::entity(h.eid) {
            srvblock::particle(10, x as f32, y as f32 + 1.0, z as f32, 0.4, 0.6, 0.4, 0.1, 16);
        }
    }
    0
}

veil_mod! {
    id: "my_item",
    name: "my item",
    version: "0.1.0",
    description: "my item",
    authors: ["me"],
    groups: ["base", "content", "server"],
    res: ["charm.png" => include_bytes!("../assets/charm.png")],
    content: CONTENT,
    item_hook: on_item,
}
```

- `.items(&[Item::new("이름", 정의JSON).texture("png")])`, `.recipes(&[조합법JSON, …])`. 정의 JSON 의 `name` 은 표의 이름이 들어가니 적지 않아도 된다.
- 조합법의 결과는 `"모드id:이름"` 으로 쓴다 (템플릿은 모드 이름을 id 로 채운다).
- `CONTENT.item("charm")` 은 **훅 번호**다. 블록도 같이 등록하면 번호는 `블록 수 + 아이템 순번` 이다 (블록·아이템·몹을 합친 등록 순번. [blocks.md](blocks.md) 의 경고).
- 등록 순서는 블록 → 아이템 → 몹 → 조합법 → 크리에이티브 탭이다. `.tabs(&[…])` 는 크리에이티브 탭 JSON 이다.

## 정의 JSON 칸

`reg::item_def(json)`, 16 KiB 까지.

| 칸 | 기본 | 뜻 |
|---|---|---|
| `name` | (필수) | `[a-z0-9_./]{1,64}`. 앞에 `모드id:` 가 붙는다 |
| `display` | 이름 그대로 | 보이는 이름 1..64 글자 (툴팁·인벤토리·크리에이티브 검색). 리소스 팩 lang 키 `item.<모드id>:<이름>.name` 이 있으면 그것이 먼저 — 언어별 이름은 [blocks.md](blocks.md) 「보이는 이름」 |
| `tool` | 없음 | `{kind, level, speed, damage}`. `kind` = `pickaxe`·`axe`·`shovel`·`sword`, `level` 0..3 (나무·돌·철·다이아), `speed` 기본 2.0, `damage` 기본 0 |
| `food` | 없음 | `{heal 0..20, saturation 기본 0.6, always}`. `always` 면 배불러도 먹는다 |
| `stack` | 도구 1, 그 밖 64 | 1..64 |
| `durability` | 0 | 0..32767. 0 이면 안 닳는다 |
| `fuel` | 0 | 화로 연료 틱 |
| `hooks` | `[]` | `use` · `hit_entity` · `use_on_block` · `craft` |
| `lore` | `[]` | 툴팁 회색 줄, 8줄 × 128 글자 |
| `subtypes` | false | (eng4) 손상값이 「종류」인 아이템 (예: 기뢰 0·1·2). 손상값 다르면 한 칸에 안 합치고, 안 닳는다 (정품 hasSubtypes) |

`tool` 과 `food` 는 같이 못 쓴다. 정의가 틀리면 그 모드 로드가 실패한다. 도구 동작(캐는 힘·공격력·닳기)과 먹기(32틱)는 정품 공식 그대로다.

`reg::item("이름")` 은 값이 없는 재료 하나를 이름만으로 등록하는 줄임이다 (최대 64개, 내구도 0).

## 조합법

`reg::recipe(json)`. 모드당 1024개.

| `type` | 칸 |
|---|---|
| `shaped` | `pattern`(1..3 줄, 모두 같은 길이), `key`(글자 → 재료), `result` |
| `shapeless` | `ingredients`(1..9), `result` |
| `smelting` | `input`, `result`, `xp` (화로) |

재료는 `"이름"` 또는 `{"item": 이름, "meta": n}`, 결과는 `"이름"` 또는 `{"item", "count" 1..64, "meta"}`. 이름에 `:` 가 없으면 `minecraft:` 이다. 정품·모드 아이템과 블록이 다 된다. 이름을 못 찾는 조합법은 그 줄만 버리고 로그를 남긴다.

템플릿의 조합법이 `"result":{"item":"my_item:charm"}` 인 건 아이템 이름 앞에 `모드id:` 가 붙기 때문이다.

## 훅

`hooks` 에 적은 것만 `item_hook` 으로 온다. 인수는 `Hook { ev, item, eid, x, y, z, c, damage }`.

| `ev` | 사건 | 인수 | 돌려준 값 |
|---|---|---|---|
| `USE` | 허공 우클릭 | `eid`, `damage` | 1 이면 정품 쓰기·먹기를 안 한다 |
| `HIT_ENTITY` | 때림 | `eid`, `c` = 맞은 eid | 안 본다 |
| `USE_ON_BLOCK` | 블록에 우클릭 | `eid`, `x y z`, `c` = 면 | 1 이면 처리한 것으로 본다 |
| `CRAFT` (eng3) | 이 아이템이 결과인 조합이 맞음 (결과 칸이 찰 때마다) | `eid`, `x` = 조합칸 너비, `y` = 결과 개수, `damage` = 조합법 결과 손상값. 재료는 `srvitem::craft_slot(i)`·`craft_nbt(i)` | `srvitem::craft_out(Some(d))` = 결과 손상값 d · `craft_out(None)` = 결과 없음 · 0 = 그대로 |

훅 안에서 `srvitem`(든 아이템 읽기·닳이기·개수 줄이기·주기)과 `srvblock`(세계 읽기·쓰기) 을 쓴다.

<!-- src:mods-examples/items_basic/src/lib.rs -->
```rust
        ev::USE_ON_BLOCK => {
            if srvblock::get(h.x, h.y, h.z).map(|s| s >> 4) != Some(COBBLESTONE) {
                return 0;
            }
            srvblock::set(h.x, h.y, h.z, STONEBRICK << 4);
            srvblock::sound(h.x as f32 + 0.5, h.y as f32 + 0.5, h.z as f32 + 0.5, "dig.stone", 1.0, 0.8);
            srvitem::damage_held(h.eid, 1);
            1
        }
```

위는 조약돌을 우클릭하면 석재 벽돌로 깎고 내구도를 1 줄이는 훅이다. 블록 상태는 `id << 4 | meta` 다.

## 그림

`item::model("이름", "텍스처.png")` 를 `client` 에서 부른다. 정품 아이템 모델 변환(손에 든 모양)을 빌린다. 도구는 같은 종류의 나무 도구 것, 그 밖은 사과 것이다. 텍스처는 `res:` 칸(옛 길 `mc189_res!`)으로 wasm 안에 넣는다.

크리에이티브 창에는 이 모드의 탭이 자동으로 생긴다. 탭을 나누고 싶으면 `reg::creative_tab(json)` (`id`, `title`, `icon`, `items`, `hide`) 을 `common` 안에서 부른다.

## 종류 (variants, SDK 0.5.2)

아이템 하나를 손상값으로 나눠 종류마다 이름·그림·탭 칸을 따로 낸다 (원본 포지 `getHasSubtypes`·`getSubItems`). 정의 JSON 의 `variants` 칸을 쓴다. 예제는 [`item_variants`](../../../../mods-examples/item_variants/src/lib.rs).
표(`decl`)로 쓸 때는 `Variant` 로 한 줄에 적을 수 있다 — 정의에 `"subtypes":true`·`"variants"` 를 붙여 등록하고, `.texture()` 를 준 종류는 `client` 에서 `item::model_meta` 를 불러 준다.

```rust
Item::new("signal_lamp", r#"{"display":"신호등"}"#)
    .texture("lamp.png")
    .variants(&[Variant::new(0, "신호등 (빨강)").texture("lamp_red.png"), Variant::new(3, "신호등 (꺼짐)")])
```

## 직접 부르기 (표 없이)

`reg::item_def`·`reg::recipe`·`item::model` 을 직접 부르는 길이다 (`decl` 이 이것을 대신 불러 주고, 섞어 써도 된다). 훅 번호 `h.item` 은 직접 부르면 **등록한 순서대로 스스로 센다** — 블록·몹과 합친 순번이다.

<!-- snip:item_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::srvitem::{ev, Hook};
use mc189_mod_sdk::item;

const CHARM: &str = r#"{"name":"moon_charm","display":"달 부적","stack":16,"hooks":["use"],"lore":["우클릭하면 딸랑"]}"#;
const RECIPE: &str = r#"{"type":"shaped","pattern":["GG","GS"],"key":{"G":"minecraft:glowstone_dust","S":"minecraft:stick"},"result":{"item":"moon_charm:moon_charm"}}"#;

fn common() {
    // 양쪽에서 같은 순서로 (조건 없이)
    reg::item_def(CHARM);
    reg::recipe(RECIPE);
}

fn client() {
    item::model("moon_charm", "charm.png");
}

fn item_hook(h: &Hook) -> i32 {
    // h.item 은 블록·아이템·몹 합친 등록 순번 (이 모드는 아이템만 하나라 0)
    if h.item == 0 && h.ev == ev::USE {
        if let Some((_, x, y, z)) = srvblock::entity(h.eid) {
            srvblock::sound(x as f32, y as f32, z as f32, "note.pling", 0.6, 1.6);
        }
    }
    0
}

veil_mod! {
    id: "moon_charm",
    name: "달 부적",
    version: "1.0.0",
    description: "우클릭하면 소리가 나는 아이템",
    authors: ["me"],
    groups: ["base", "content", "server"],
    common: common,
    client: client,
    item_hook: item_hook,
    res: ["charm.png" => include_bytes!("charm.png")],
}
```

`veil_mod!` 칸은 순서가 자유다 (옛 `mc189_mod_v5!` 는 `item_hook` 을 `block_hook` 뒤, `ent_hook` 앞에 꽂아야 했다).

## 자주 막히는 것

- **`h.item` 번호가 안 맞는다**: `h.item` 은 세계의 숫자 id 가 아니라 이 모드의 **블록·아이템·몹을 합친 등록 순번**(0부터)이다 ([blocks.md](blocks.md) 의 「훅 번호 함정」). 표를 쓰면 `CONTENT.item("이름")` 과 비교하고, 직접 등록했으면 `reg::item_def` 가 돌려준 값을 저장해 둔다. `srvitem::num("이름")` 은 **이 세계의 아이템 번호**(`give`·`held` 에 쓰는 것)라 `h.item` 과 비교하면 안 맞는다.
- **조합이 안 된다**: `key` 의 글자가 `pattern` 에 다 있는지, 재료 이름이 맞는지 서버 로그를 본다 (`v5 조합법을 못 씀`).
- **`item_hook` 이 안 불린다**: JSON `hooks` 에 이름을 적었는지, 매크로에 꽂았는지.
- **모드가 로드되지 않는다**: `food` 와 `tool` 을 한 아이템에 같이 썼거나 JSON 칸 이름이 틀렸다. 정의가 틀리면 모드 전체가 로드 실패다.

참고 예제: `items_basic`(도구·음식·조합·화로), `srv_showcase`(검 + 마법 부여), `creative_tab_demo`.
