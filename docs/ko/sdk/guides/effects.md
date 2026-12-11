# 이펙트와 소리

**보이는 것과 들리는 것만** 바꾼다. 파티클·소리·빔·화면 색·화면 흔들림·후처리가 여기 있다. 서버로 가는 패킷, 내 위치와 시선, 히트박스와 물리에는 닿지 않는다.

## 어떤 걸 쓰나

| 하고 싶은 일 | 함수 | abi |
|---|---|---|
| 정품 파티클 (불꽃·하트·마법…) | `fx::particles`, `fx::particle1`, `fx::particle_tinted` | 4 |
| 정품 소리 한 번 (내게만) | `ctl::sound("random.orb", 볼륨, 피치)` | 2 |
| 내 소리 파일(.ogg) | 자원 묶음(`res:` 칸)에 넣고 `fx::sound_at` · `fx::sound_ui` | 4 |
| 빔·칼 궤적 | `fx::beam_line`, `fx::Trail` | 4 |
| 화면 번쩍임·흔들림 | `fx::tint`, `fx::camera_shake` | 4 |
| 블룸·비네트·색보정·안개·동적 조명 | `render::set_pass`·`set_uniform`·`light` | 4 |
| 서버가 틀어 주는 소리·엔티티를 따라가는 반복음 | `body::sound`(서버), `sound::loop_on`(클라) | 7 |

`fx` 와 `render` 는 판 4 다 (`veil_mod!` 에 `main` 만 두면 4). `groups` 를 적지 않은 판 4 모드는 `fx`·`render` 를 암묵으로 쓴다. `groups` 를 적는 순간 쓰는 묶음을 **전부** 적어야 한다 (`fx`, `render`).

## 최소 예

키 한 번에 파티클 + 소리 + 화면 번쩍임.

<!-- snip:fx_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::v4::{Argb, Vec3};

struct Burst {
    key: keys::KeyId,
    was_down: bool,
}

impl Mod for Burst {
    fn init() -> Self {
        subscribe(sub::TICK);
        Burst { key: keys::register("펑", 19), was_down: false } // 19 = R
    }

    fn tick(&mut self) {
        let down = keys::is_down(self.key);
        if down && !self.was_down {
            let p = player();
            let at = Vec3::new(p.x, p.y + 1.0, p.z);
            // 이펙트 함수는 한도(초당 개수)를 넘으면 Err 를 돌려준다. 무시해도 된다.
            let _ = fx::particles("flame", at, [0.3, 0.5, 0.3], 24, 0.05);
            let _ = fx::particles("heart", at, [0.4, 0.4, 0.4], 4, 0.0);
            fx::tint(Argb(0x40FF_C0FF), 6);
            ctl::sound("random.orb", 1.0, 1.2);
        }
        self.was_down = down;
    }
}

veil_mod! {
    id: "burst",
    name: "펑",
    version: "1.0.0",
    description: "키 한 번에 파티클과 소리",
    authors: ["me"],
    main: Burst,
}
```

파티클 이름은 정품 S2A 이름표다 (`flame` `crit` `magicCrit` `reddust` `spell` `portal` `heart` …). `count == 1` 이면 `vel` 이 속도이고, 여러 개면 `vel` 이 퍼짐(가우스 반경), `speed` 가 속도 크기다. 정품처럼 16칸 밖이거나 「파티클: 최소」 설정이면 그려지지 않는다.

한도: 파티클 초당 2000개(한 번에 64개), 소리 초당 20, 빔 동시 256, 길이 200틱. 넘으면 그 호출만 `Err(())`.

## 내 소리 파일

`.ogg` 는 직접 만든 것만 쓴다 ([faq.md](../faq.md)). 모드 안에 자원 묶음으로 넣고(`veil_mod!` 의 `res: ["zap.ogg" => include_bytes!("zap.ogg")]`, 옛 길은 아래처럼 `mc189_res!`), 이름으로 부른다.

<!-- src:mods-examples/fx_spell/src/lib.rs -->
```rust
mc189_mod_sdk::mc189_res!("zap.ogg" => include_bytes!("zap.ogg"));
// …
        let _ = fx::sound_at("zap.ogg", at, 0.9, 1.0);
        fx::tint(Argb(0x60A040FF), 6);
        fx::camera_shake(0.6, 8);
        // 하늘에서 내리꽂는 번개 빔 (세 갈래)
        for (i, dx) in [-0.2f64, 0.0, 0.25].iter().enumerate() {
            let top = at.add(Vec3::new(*dx, 6.0, 0.15 * i as f64));
            let _ = fx::beam_line(top, at, Argb(0xFFD8C8FF), 3.0, 8);
        }
        let _ = fx::particles("flame", at, [0.15, 0.6, 0.15], 24, 0.02);
```

볼륨은 0..1, 피치는 0.5..2 로 잘린다. 묶음 한도는 8 MiB, 항목 512개, 이름 64자까지다 (자원 묶음은 모드당 한 번 — `res:` 칸이나 `mc189_res!` 중 하나만).

`no_std` 에서는 `f64::sin`·`cos` 가 없다. 고리·나선 모양은 `fx_spell` 예제처럼 직접 근사하거나 `pose::sin`·`pose::cos`(f32) 를 쓴다.

## 칼 궤적

`fx::Trail::new(색, 굵기, 남는 틱)` 에 `push(점)` 으로 점을 넣는다. 직전 점과 빔으로 이어 준다. 끊고 싶으면 `cut()`. 예제 `fx_trail`.

## 후처리

`render::set_pass(render::pass::BLOOM, true)` 로 효과를 켜고 `render::set_uniform(render::uniform::BLOOM_STRENGTH, 0.9)` 로 값을 조절한다. 효과는 `BLOOM` `VIGNETTE` `LUT` `FOG` `WATER` `DYN_LIGHT` `SHADOW`. **모드를 내릴 때 `shutdown` 에서 껐던 효과를 꺼 둔다.**

<!-- src:mods-examples/render_glow/src/lib.rs -->
```rust
    fn apply(&self) {
        let _ = render::set_pass(render::pass::BLOOM, self.on);
        let _ = render::set_pass(render::pass::VIGNETTE, self.on);
        let _ = render::set_pass(render::pass::LUT, self.on);
        if self.on {
            let _ = render::set_uniform(render::uniform::BLOOM_STRENGTH, 0.9);
            let _ = render::set_uniform(render::uniform::BLOOM_THRESHOLD, 0.62);
            let _ = render::set_uniform(render::uniform::VIGNETTE_STRENGTH, 0.5);
            let _ = render::set_uniform(render::uniform::LUT_MIX, 0.65);
            let _ = render::set_uniform(render::uniform::SATURATION, 1.15);
            let _ = render::set_uniform(render::uniform::CONTRAST, 1.05);
        }
    }
```

동적 조명 하나는 `render::light(at, 색, 반지름, 틱)`.

## abi 7 소리 (v5 틀)

`mc_sound`(클라)와 `body::sound`(서버)는 `mc_abi() == 7` 모드에서만 링크된다. 이 판은 `veil_mod!` 에 `abi: 7` 을 적어 만든다 (옛 길은 `mc189_mod_v5!(abi = 7, …)` 만 되고 `mc189_mod!` 는 abi 7 을 받지 않는다). 매크로는 함수 본문을 못 보니 7 은 저절로 고르지 않는다. 소리 이름은 모드 묶음의 `.ogg` 이름이고, 반복은 `sound::loop_on(이름, eid, 볼륨, 피치)` 로 시작해 `Loop::stop()` 으로 멈출 때까지 돈다. 프레임마다 다시 부를 필요가 없다. 예제는 `mods-examples/rtm`. 이 줄의 코드는 이 문서에서 컴파일 확인하지 못했다 (미확인).

## 자주 막히는 것

- **판 3 이하 모드에서 `fx` 를 쓰면 로드가 거부된다**: `veil_mod!` 이면 `abi:` 칸을 지운다 (4 를 고른다). 옛 길이면 `abi = 4`.
- **파티클이 안 보인다**: 16칸 밖이거나 파티클 설정이 「최소」다. 좌표가 내 위치(`player()`)와 같은 단위(블록)인지도 본다.
- **소리가 안 난다**: `ctl::sound` 는 정품 소리 이름(`random.orb` 등)이다. 내 .ogg 는 `fx::sound_at` 이다. 확장자까지 자원 묶음 이름과 같아야 한다.
- **Err 가 계속 나온다**: 초당 한도를 넘었다. 프레임마다 많이 터뜨리지 말고 틱 단위로 줄인다.

참고 예제: `fx_spell`, `fx_trail`, `render_glow`.
