# 모델·치장·자세

플레이어에게 모자·날개·꼬리를 붙이고, 팔·다리 자세를 바꾸고, 스킨·망토를 바꾼다. 전부 **그리기 전용**이다. 히트박스·충돌·물리·서버로 가는 위치와 시선은 정품 그대로라서, 판정에 이득이나 손해를 주지 못한다. 남에게 보이는 치장은 서버 채널(`gesshoku:cosm`) 몫이다. 모드 혼자서는 **내 화면**에서만 바뀐다.

판 3 이상이다. `veil_mod!` 에 `main` 만 두면 매크로가 4 를 골라 이 장의 기능을 다 쓸 수 있다 (옛 길이면 `mc189_mod!(…, abi = 3, …)`).

## 한눈에

| 하고 싶은 일 | 쓰는 것 |
|---|---|
| 뼈에 모델을 붙이기 (모자·날개) | `model::Model`·`Cube` 로 만들고 `load` → `model::attach(entity, bone, model, Place{..})` |
| 팔·다리 각도를 바꾸기 | `sub::POSE` 구독 → `Event::Pose(p)` 안에서 `pose::set(bone, Bone{..})` |
| 이모트 시작 | `pose::emote_play(id)` + 위 자세 덮어쓰기 |
| 내 스킨·망토 교체 | `model::skin_override(skin::SKIN / skin::CAPE, Some(tex))` |
| 서버 탈것·펫 모델 | `model::entity_model(종류 번호, Some(model))` |
| 뼈대(Blockbench) 애니메이션 | `anim::Model`·`Actor` (abi 4) |

## 모델 붙이기

모델은 큐브 목록(`ModelFileV1`)이다. 코드로 만들거나 `.json` 파일을 자원 묶음(`veil_mod!` 의 `res:` 칸, 옛 길 `mc189_res!`)에 넣고 `res::model` 로 읽는다. 텍스처는 PNG 를 `mc189_res!` 에 넣고 `res::image("hat.png")` 로 핸들을 얻는다. 단위는 **픽셀**(1/16 블록).

아래는 머리 위에 모자를 얹는 모드다.

<!-- snip:model_hat -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::model::{self, attach, detach, Cube, Model, Place};
use mc189_mod_sdk::pose::bone;

struct Hat {
    model: Option<i32>,
    /// (내 엔티티, 붙임 핸들)
    att: Option<(i32, i32)>,
}

/// 챙 하나 + 통 하나
fn hat_model() -> Model {
    let mut m = Model::new(32, 32);
    m.cube(Cube::new([-5.0, -9.0, -5.0], [10.0, 1.0, 10.0], [0, 0]));
    m.cube(Cube::new([-3.5, -15.0, -3.5], [7.0, 6.0, 7.0], [0, 12]));
    m
}

impl Mod for Hat {
    fn init() -> Self {
        subscribe(sub::TICK);
        let model = res::image("hat.png").and_then(|tex| hat_model().load(tex));
        Hat { model, att: None }
    }

    fn tick(&mut self) {
        let me = ents::self_id();
        if self.att.map(|a| a.0) != me {
            if let Some((_, h)) = self.att.take() {
                detach(h);
            }
            if let (Some(me), Some(m)) = (me, self.model) {
                // 머리 뼈에 붙이면 고개와 웅크림을 그대로 따른다
                self.att = attach(me, bone::HEAD, m, Place::default()).map(|h| (me, h));
            }
        }
    }

    fn shutdown(&mut self) {
        if let Some((_, h)) = self.att.take() {
            detach(h);
        }
        if let Some(m) = self.model.take() {
            model::free(m);
        }
    }
}

veil_mod! {
    id: "hat",
    name: "모자",
    version: "1.0.0",
    description: "머리에 모자 (보이는 것만)",
    authors: ["me"],
    main: Hat,
    res: ["hat.png" => include_bytes!("hat.png")],
}
```

- `Place { offset, rot, scale }`: 위치는 픽셀, 회전은 **도**, `scale` 은 0.1..=4 로 잘린다. `Place::default()` 는 제자리·무회전·1배.
- `ents::self_id()` 는 내 엔티티 번호다. 접속 전·후에 바뀌니 틱에서 비교한다.
- 뼈 번호: `bone::HEAD BODY RIGHT_ARM LEFT_ARM RIGHT_LEG LEFT_LEG` (0..5), 겉옷층 `…_OVERLAY`(6..11), `CAPE`(12). 6~12 는 플레이어 전용이다.
- 모델을 해제(`model::free`)하면 붙인 것도 떨어진다. 모드를 끌 때 `shutdown` 에서 정리한다.
- 한도: 모델 큐브 2048개, JSON 256 KiB, 동시에 붙임 256개. 한 프레임에 그리는 붙임 큐브는 모든 모드 합쳐 16384개이고 **넘으면 그 프레임엔 붙임 모델이 통째로 안 그려진다**. 큐브를 수백 개씩 쓰지 않는다.

날개처럼 매 프레임 펄럭이는 것은 `Pose` 이벤트에서 다시 붙인다 (예제 `wings`). 같은 방식으로 `top_hat`(키로 쓰고 벗기)·`anim_tail` 이 있다.

## 자세 덮어쓰기와 이모트

`sub::POSE` 를 구독하면 정품이 팔·다리 각도를 다 계산한 뒤, **그리기 직전**에 엔티티마다 `Event::Pose(p)` 가 온다 (카메라에서 가까운 64명). 이 이벤트 **안에서만** `pose::set` 이 동작한다. 한 이벤트에서 최대 12번. 밖이면 -1.

- 회전은 **라디안**, 위치는 픽셀. (`attach` 의 회전은 도다. 헷갈리기 쉽다.)
- `p.entity` 가 내가 아닌 경우를 걸러서 내 자세만 바꾸는 게 보통이다.
- `p.age`(ageInTicks), `p.limb_swing_amount`(걷는 정도), `p.has(Pose::FLAG_SNEAK)` 등으로 움직임을 정한다.
- `pose::biped(&p)` 는 정품 걷기 자세를 다시 계산해 준다. 거기서 시작해 팔만 고치는 식으로 쓴다.

<!-- src:mods-examples/emote_wave/src/lib.rs -->
```rust
pub fn wave_arm(base: Bone, t: f32) -> Bone {
    let up = if t < 4.0 { t / 4.0 } else { 1.0 };
    Bone { rot: [base.rot[0] * (1.0 - up) - 2.8 * up, 0.0, 0.25 + 0.35 * sin(t * 0.8)], pos: base.pos }
}
// …
        let arm = wave_arm(biped(&p)[bone::RIGHT_ARM as usize], t);
        pose::set(bone::RIGHT_ARM, arm);
        pose::set(bone::RIGHT_ARM_OVERLAY, arm);
```

`no_std` 에는 `f32::sin` 이 없으니 `pose::sin`·`pose::cos` 를 쓴다. `pose::emote_play(id)` 는 내 이모트를 시작한다 (id 0..=15, 40틱 뒤나 움직이면 끝). 이모트 동작 자체는 위처럼 모드가 `Pose` 에서 그린다.

## 스킨·망토

`model::skin_override(skin::CAPE, Some(tex))` 가 **내** 망토를 바꾼다. `None` 이면 정품으로 되돌린다 (모드가 꺼질 때 꼭 되돌린다). 스킨은 `skin::SKIN`. 한 장 512×512 이하다.

<!-- src:mods-examples/cape_custom/src/lib.rs -->
```rust
impl CapeCustom {
    fn apply(&self) {
        skin_override(skin::CAPE, if self.on { self.tex } else { None });
    }
}
```

망토 그림이 22:17 비율이면 망토 칸만 담은 그림으로 보고 UV 를 늘리고, 그 밖은 정품 64×32 배치(의 배수)로 본다. 남의 스킨 PNG 를 쓰지 않는다. 옵션에서 망토 부분을 끄면 안 보인다.

## Blockbench 애니메이션

`anim` 모듈은 `.bbmodel`(또는 `.glb`)과 Bedrock `.animation.json` 클립으로 뼈대 애니메이션을 만든다. 모델을 올리고 `Actor` 를 만들어 플레이어 정품 뼈에 붙이면 몸을 따라 움직인다. `Actor::play(클립, 페이드 초, 재시작)` 으로 전환하고, `layer` 로 두 클립을 섞을 수 있다. 판 4 다 (`veil_mod!` 기본). 예제 `anim_tail`(몸에 꼬리, idle·wag·run).

<!-- src:mods-examples/anim_tail/src/lib.rs -->
```rust
        let model = hud::image_load(PNG).and_then(|t| Model::load(BB, t));
        let mut clips = [None; 3];
        let mut actor = None;
        if let Some(m) = model {
            m.add_clips(ANIM);
            clips = [m.clip("idle"), m.clip("wag"), m.clip("run")];
            actor = Actor::new(m);
        }
```

## 자주 막히는 것

- **`pose::set` 이 -1**: `Event::Pose` 처리 밖에서 불렀거나, 몹에 6..12번 뼈를 썼거나, 한 이벤트에서 12번을 넘었다.
- **붙인 모델이 가끔 안 보인다**: 한 프레임 붙임 큐브 16384개를 넘었다.
- **모델이 뒤집히거나 안 맞는다**: 회전 단위(attach 는 도, pose 는 라디안)와 모델 큐브 기준점을 본다. 정품 머리 상자는 (-4, -8, -4) 크기 8×8×8 이다.
- **`res::image` 가 None**: 이름이 `mc189_res!` 와 다르거나 PNG 가 아니다. `image_load` 그림은 모드당 16장까지다 (`ui2` 를 쓰는 모드는 64장이라고 `docs/ko/spec/mods-overview.md` 에 적혀 있으나 소스로 확인하지 못했다, 미확인).
- **스킨·망토 교체가 남에게 안 보인다**: 모드는 내 화면만 바꾼다. 남에게 보이려면 서버 치장 채널이 필요하다.

참고 예제: `top_hat`, `wings`, `emote_wave`, `cape_custom`, `hd_skin`, `smooth_anim`, `anim_tail`.
