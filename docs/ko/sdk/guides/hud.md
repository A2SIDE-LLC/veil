# HUD 글자와 조각

화면 위에 글자·상자·그림을 그리는 일. 클라 모드(`mc189_mod!`)의 `hud` 에서 한다.

## 기본: 글자와 상자

`sub::HUD` 를 구독하면 `Mod::hud(partial, gw, gh)` 가 프레임마다 불린다. `gw`·`gh` 는 GUI 배율을 적용한 화면 크기다. 좌표는 전부 이 단위다.

- `hud::text(x, y, argb, shadow, "글")` 는 그린 글의 폭을 돌려준다. 색은 `0xAARRGGBB`.
- `hud::text_width("글")` 로 폭만 잰다. 오른쪽 정렬·가운데 정렬에 쓴다.
- `hud::rect(x0, y0, x1, y1, argb)` 는 채운 네모. 인수가 (x, y, 폭, 높이) 가 아니라 **두 모서리**다.
- 정품 아이템 그림은 `hud::item(x, y, &item)` (abi 2), PNG 는 `hud::image_load` 로 올린 뒤 `hud::image` (abi 2).

글자 하나 폭을 재서 가운데 맞추는 꼴은 예제 `keystrokes` 에 있다.

<!-- src:mods-examples/keystrokes/src/lib.rs -->
```rust
fn cell(x: f32, y: f32, w: f32, h: f32, on: bool, label: &str, off: u32) {
    hud::rect(x, y, x + w, y + h, if on { ON } else { off });
    let tw = hud::text_width(label);
    hud::text(x + (w - tw) / 2.0, y + (h - 8.0) / 2.0, if on { TXT_ON } else { TXT_OFF }, false, label);
}
```

글자 높이는 8 이다. 위 코드의 `(h - 8.0) / 2.0` 이 세로 가운데다.

## 둥근 상자·그림자·흐림: `ui2`

정품 모양에 묶이지 않고 그리려면 `mc189_mod_sdk::ui2` 를 쓴다. 둥근 모서리, 테두리, 원, 그라데이션, 그림자, 뒤 화면 흐림이 있다. 조건 두 가지.

- `abi = 4` 이어야 하고, `groups` 에 `"ui"` 가 있어야 링크된다. `groups` 에 `base` 도 같이 적는다.
- HUD 와 모드 화면을 그리는 함수 **안에서만** 그려진다. 밖에서 부르면 아무것도 안 그리고 0 을 돌려준다.

<!-- snip:hud_ui2 -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::ui2::{self, Radii};
use mc189_mod_sdk::{client, hud, mc189_mod, sub, subscribe, Mod};

struct Card;

impl Mod for Card {
    fn init() -> Self {
        subscribe(sub::HUD);
        Card
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        // 둥근 반투명 카드 + 글자
        ui2::rect(2.0, 2.0, 70.0, 14.0, Radii::all(4.0), 0x9010_1018);
        hud::text(6.0, 5.0, 0xFFFF_FFFF, true, &format!("FPS {}", client().fps));
    }
}

mc189_mod!(Card, abi = 4, id = "hud_card", name = "HUD 카드", version = "1.0.0",
           description = "둥근 카드에 FPS", authors = ["me"], groups = ["base", "ui"]);
```

`ui2::rect(x, y, w, h, 모서리, argb)` 는 여기서 (x, y, **폭, 높이**) 다. `hud::rect` 와 다르다. 그 밖의 도형(`stroke`·`circle`·`line`·`shadow`·`blur`·`nine`)과 변환 스택(`save`·`translate`·`clip`)은 [reference.md](../reference.md) 의 `ui2` 를 본다. 글꼴 파일을 올려 쓰는 `ui2::Font` 와 움직임 도우미(`Anim`·`ease`)를 쓴 큰 예는 `mods-examples/ui_showcase`.

글자는 `hud::text`(정품 글꼴)가 기본이다. `ui2::Font` 는 TTF/OTF 파일이 있어야 하고, GPOS 자간·셰이핑은 없다.

## HUD 조각: 배치 편집기에서 옮길 수 있게

게임의 HUD 배치 편집기에서 사용자가 위젯을 끌어 옮긴다. 모드가 그릴 덩어리를 **조각**으로 나눠 두면 조각마다 따로 옮길 수 있다.

1. `mc189_hud_parts!("fps" = "FPS", "cps" = "CPS");` 로 조각 id 와 편집기에 보일 이름을 적는다. 적은 순서가 조각 번호다. id 는 `[a-z0-9_]{1,32}`.
2. 그리기 전에 `hud::part(0)`, 다음 덩어리 앞에 `hud::part(1)` 처럼 번호를 부른다. 그 호출부터 다음 호출 전까지 그린 것이 그 조각이다.

<!-- src:mods-examples/fps_cps/src/lib.rs -->
```rust
        hud::part(0);
        if on("fps", true) {
            hud::text(2.0, 2.0, col, sh, &format!("FPS: {}", c.fps));
        }
        hud::part(1);
        if on("cps", true) {
            hud::text(2.0, 12.0, col, sh, &format!("CPS: {} | {}", c.cps_left, c.cps_right));
        }
// …
mc189_hud_parts!("fps" = "FPS", "cps" = "CPS");
```

조각 표지는 별도 섹션(`mc189-hud`)이라, 이걸 모르는 옛 게임에서도 모드는 그대로 돈다.

## 지금 상태 보기: `client()` 와 `flags`

`client()` 는 `ClientV1` 을 준다. `fps`·`cps_left`·`cps_right`·`ping_ms`·`gui_scale`·`server_addr_len` 과 상태 비트 `flags` 다. 비트는 상수 또는 메서드로 본다.

| 비트 | 상수 | 메서드 | 뜻 |
|---|---|---|---|
| bit0 (1) | `ClientV1::FLAG_IN_WORLD` | `in_world()` | 월드 안 |
| bit1 (2) | `FLAG_GUI_OPEN` | `gui_open()` | GUI 화면이 열려 있다 |
| bit2 (4) | `FLAG_MULTIPLAYER` | `multiplayer()` | 멀티플레이 |
| bit3 (8) | `FLAG_HUD_EDIT` | `hud_editing()` | HUD 배치 편집기가 열려 있다 |
| bit4 (16) | `FLAG_THIRD_PERSON` | `third_person()` | 3인칭 시점 |

평소 숨기는 HUD (예: 월드 밖이거나 조건이 안 맞아서) 도 `hud_editing()` 일 때는 그려야 배치 편집기에 요소로 보인다. `third_person()` 은 3인칭 시점인지 알려 준다.

## 자주 막히는 것

- **`hud` 가 안 불린다**: `init` 에서 `subscribe(sub::HUD)` 를 했는지 본다. `tick`·`event` 도 마찬가지로 구독한 것만 온다.
- **화면 크기를 몰라 위치가 틀어진다**: 오른쪽·아래에 붙이려면 `hud` 의 `gw`·`gh` 를 쓴다. 고정 숫자로 박으면 GUI 배율이 바뀔 때 어긋난다.
- **정품 HUD 옆에 붙이고 싶은데 버전마다 자리가 다르다**: 접속 버전이 1.9 이상이면 핫바 옆에 오프핸드 칸이 생기는 식이다. `ExtendVERSION` 모드에 자리를 물어보는 도우미가 `mc189_mod_sdk::ev` 에 있다. `depends = ["extendversion@>=1.0"]` 가 필요하고 abi 4 다. 예제 `ev_demo`.
- **프레임마다 `Vec`·`String` 을 새로 만든다**: `hud` 는 프레임마다 불린다. 시간 한도(5~6 ms)가 있고 넘기면 그 모드가 꺼진다. 값은 `tick`(20Hz)에서 계산해 두고 `hud` 에서는 그리기만 한다.
- **설정을 사용자가 바꾸게 하고 싶다**: [settings.md](settings.md).

참고 예제: `fps_cps`, `keystrokes`, `armor_hud`, `potion_hud`, `minimap`, `ui_showcase`.
