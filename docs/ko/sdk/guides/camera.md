# 카메라

그리기 카메라만 바꾼다. 조준·시선·서버로 가는 위치(C05 등)는 정품 그대로이므로 카메라를 돌려도 조준은 안 바뀐다.

## 줌과 프리룩 (v2)

| 함수 | 뜻 |
|---|---|
| `ctl::set_zoom(mul)` | FOV 배율. 0.1..1.0 만 받는다 (줌만, 넓히기는 없다). 매 프레임 유지되니 끄려면 `1.0` |
| `ctl::freelook(on)` | 카메라만 따로 돌린다. 서버로 가는 시선은 그대로 |

줌 키와 프리룩 키를 쓰는 전체 모양은 [keys.md](keys.md) 의 `zoom_sprint` 발췌. 키를 눌렀을 때만 켜고, 놓으면 `1.0` 으로 되돌린다. 모드를 끌 때도 되돌려야 화면이 줌 상태로 남지 않는다.

## 오프셋과 흔들림 (v3)

`cam::camera_set(mode, [x, y, z], shake)` 는 **정품 3인칭 시점에 보정**을 더한다. 오프셋은 픽셀 단위, `shake` 는 0..1.

- 지금 호스트는 `mode::VANILLA`(0) 만 받는다 (소스 `src/mods/host.rs` 의 `camera_set` 확인). `FOLLOW`·`SEAT` 는 -1 을 돌려준다.
- **매 프레임 다시 불러야 유지된다.** 안 부른 프레임은 정품 카메라다. 그래서 `hud` 가 아니라 `world(partial)` (`sub::WORLD`) 에서 부른다. 호스트가 `mc_world` 직전에 카메라를 지운다.
- 오프셋은 렌더 행렬에 적용된다. `shake` 는 호스트가 값을 저장만 하고 아직 렌더에 쓰지 않는다 (`docs/mods.md` 의 6.7 기준, 이 문서에서 다시 확인하지 못했다). 화면 흔들림이 필요하면 `fx::camera_shake(strength, ticks)` 를 쓴다 ([effects.md](effects.md)).

<!-- snip:cam_min -->
```rust
#![no_std]
extern crate alloc;

use mc189_mod_sdk::cam::{self, mode};
use mc189_mod_sdk::{mc189_mod, sub, subscribe, Mod};

struct Lift;

impl Mod for Lift {
    fn init() -> Self {
        subscribe(sub::WORLD);
        Lift
    }

    // 매 프레임 불러야 유지된다
    fn world(&mut self, _partial: f32) {
        // 정품 시점에서 위로 8 픽셀
        cam::camera_set(mode::VANILLA, [0.0, 8.0, 0.0], 0.0);
    }
}

mc189_mod!(Lift, abi = 3, id = "cam_lift", name = "카메라 올리기", version = "1.0.0",
           description = "그리기 카메라를 살짝 올린다", authors = ["me"]);
```

## 반복 소리

엔티티를 따라가는 반복 소리는 `cam::sound_loop(이름, eid, 볼륨, 피치)` 이다 (정품 소리 이름, 볼륨 0..1, 피치 0.5..2). 이것도 **매 프레임** 불러야 이어지고 한 프레임 빠지면 멈춘다. 모드당 4개까지. 멈추려면 `sound_loop_stop(핸들)`.

탈것에 탔을 때 카메라와 엔진음을 거는 예가 `vehicle_demo` 의 `world` 다.

<!-- src:mods-examples/vehicle_demo/src/lib.rs -->
```rust
    fn world(&mut self, _partial: f32) {
        let Some((s, _)) = &self.ride else { return };
        let frac = (s.speed_bps() / self.max_speed_bps).clamp(0.0, 1.0);
        // 그리기 카메라만: 정품 시점(3인칭이면 정품 3인칭 자리)에서 1블록 위로, 빠를수록 살짝 흔들림(호스트가 아직 안 그림).
        // A3 호스트는 mode 0(VANILLA)만 받는다 — FOLLOW·SEAT 는 게임에 탈것 카메라가 생길 때까지 -1 (mods-v3-abi.md §8).
        cam::camera_set(mode::VANILLA, [0.0, 16.0, 0.0], frac * 0.3);
        cam::sound_loop(ENGINE, s.eid, 0.3 + 0.5 * frac, 0.6 + 1.2 * frac);
    }
```

abi 7 의 `sound::loop_on` 은 프레임마다 다시 부를 필요가 없다 ([effects.md](effects.md) 끝).

## 자주 막히는 것

- **카메라가 한 프레임만 움직이고 돌아온다**: 매 프레임 부르지 않았다. `world` 에서 부른다.
- **`camera_set` 이 -1**: `mode` 가 0 이 아니거나 값이 NaN 이다.
- **줌을 껐는데 줌 상태다**: `set_zoom(1.0)` 을 부르지 않았다. `shutdown` 에서도 부른다.
- **시점을 돌려 조준을 보정하려 한다**: 안 된다. 그렇게 만들 수 없도록 설계돼 있다 ([faq.md](../faq.md)).
