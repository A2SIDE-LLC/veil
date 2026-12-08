# 키 입력

두 가지다. 모드가 **자기 키를 등록**해서 사용자가 조작 설정에서 바꾸게 하는 것, 그리고 **눌린 키 이벤트**를 받는 것.

## 내 키 등록하기

`keys::register(이름, 기본 키 코드)` 는 조작 설정의 「모드」 분류에 줄을 하나 만든다. 사용자가 키를 바꾸면 그 값이 저장되고 다음 실행에도 쓰인다. 반드시 **`init` 안에서** 부른다. 밖에서 부르면 그 모드가 꺼진다.

기본 키 코드는 LWJGL 번호다 (H = 35, R = 19, C = 46 …). 자주 쓰는 W·A·S·D·스페이스·마우스 좌우는 `keys::code` 에 있다. 마우스 버튼은 `-100 + n` (왼쪽 -100, 오른쪽 -99).

눌렸는지는 `keys::is_down(id)` 로 묻는다. **「눌린 순간」** 은 지난 값과 비교해서 잡는다. 이 모양을 거의 모든 모드가 쓴다.

<!-- snip:keys_toggle -->
```rust
#![no_std]
extern crate alloc;

use mc189_mod_sdk::{hud, keys, mc189_mod, sub, subscribe, Mod};

struct Toggle {
    key: keys::KeyId,
    was_down: bool,
    on: bool,
}

impl Mod for Toggle {
    fn init() -> Self {
        subscribe(sub::TICK | sub::HUD);
        Toggle { key: keys::register("표시 켜고 끄기", 35), was_down: false, on: true }
    }

    fn tick(&mut self) {
        let down = keys::is_down(self.key); // 사용자가 바꾼 키도 따른다
        if down && !self.was_down {
            self.on = !self.on; // 눌린 순간 한 번
        }
        self.was_down = down;
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if self.on {
            hud::text(2.0, 2.0, 0xFFFF_FFFF, true, "켜짐");
        }
    }
}

mc189_mod!(Toggle, id = "key_toggle", name = "키 토글", version = "1.0.0",
           description = "키로 글자를 켜고 끈다", authors = ["me"]);
```

## 키 이벤트 받기

`sub::KEY` 를 구독하면 `event` 로 `Event::Key { code, down }` 이 온다. 키가 올라갈 때도 온다(`down == false`). 누르고 있는 동안 상태를 들고 있어야 하는 모드(키 표시기 같은)에 맞다. `Event` 에는 변형이 계속 늘어나니 `match` 에 `_ => {}` 를 꼭 둔다. `event` 가 `true` 를 돌려주면 이벤트를 취소한다 (키 이벤트는 취소 불가라 아무 일 없다).

<!-- src:mods-examples/keystrokes/src/lib.rs -->
```rust
    fn event(&mut self, ev: Event<'_>) -> bool {
        if let Event::Key { code: c, down } = ev {
            match c {
                code::W => self.w = down,
                code::A => self.a = down,
                code::S => self.s = down,
                code::D => self.d = down,
                code::SPACE => self.space = down,
                code::MOUSE_LEFT => self.lmb = down,
                code::MOUSE_RIGHT => self.rmb = down,
                _ => {}
            }
        }
        false
    }
```

## 키 하나로 하는 조작 (v2)

`mc189_mod_sdk::ctl` 에 키 하나에 행동 하나를 붙이는 도구가 있다. **사람이 키를 누르는 일을 대신하지는 못한다**는 게 설계다.

- `ctl::set_zoom(0.25)`: FOV 배율. 0.1~1.0 만 받는다(줌만, 넓히기는 없다). 매 프레임 유지되니 끄려면 1.0.
- `ctl::freelook(true)`: 카메라만 따로 돌린다. 서버로 가는 시선은 그대로다.
- `ctl::set_hold(Hold::Sprint, on)`: 토글 스프린트·웅크리기. 키를 누르고 있는 것과 같은 상태.
- `ctl::action(Action::Hotbar(n))` 등: **진짜 키 누름 이벤트를 처리하는 중에만, 그 누름에 한 번** 성공한다. 틱·HUD 에서 부르거나 한 누름에 두 번 부르면 `false`.

<!-- src:mods-examples/zoom_sprint/src/lib.rs -->
```rust
    fn sync(&mut self) {
        let z = keys::is_down(self.zoom_key);
        if z != self.zooming {
            self.zooming = z;
            ctl::set_zoom(if z { self.zoom_mul } else { 1.0 });
        }
        let s = keys::is_down(self.sprint_key);
        if s && !self.sprint_was_down {
            self.sprint_on = !self.sprint_on;
            ctl::set_hold(Hold::Sprint, self.sprint_on);
        }
        self.sprint_was_down = s;
        let l = keys::is_down(self.look_key);
        if l != self.looking {
            self.looking = l;
            ctl::freelook(l);
        }
    }
```

`set_hold`·`action`·`freelook` 은 입력에 닿는 함수라서 공개 서버에서 쓰려면 사람 심사가 필요하다([faq.md](../faq.md)). 모드를 끌 때 `shutdown` 에서 `set_zoom(1.0)`, `set_hold(.., false)`, `freelook(false)` 로 되돌려 놓는 게 예의다(위 예제가 한다). 예제 `combat_keys` 는 `action` 으로 검·낚싯대·진주 칸을 고른다.

## 자주 막히는 것

- **`keys::register` 를 `init` 밖에서 불러 모드가 꺼진다**: 구조체를 만들 때 한 번만 부른다.
- **눌린 순간이 여러 번 잡힌다**: `was_down` 처럼 지난 값을 들고 있어야 한다. `is_down` 은 상태이지 사건이 아니다.
- **GUI 가 열려 있을 때는 반응하지 않게 하고 싶다**: `client().gui_open()` 으로 거른다(`ClientV1::FLAG_GUI_OPEN`). 이벤트가 GUI 중에도 오는지는 확인하지 못했다 (미확인).
- **마우스 키가 안 온다**: 호스트에 따라 마우스 키 이벤트가 안 오는 경우가 있어, `keystrokes` 는 `client().cps_left`·`cps_right` 로 보조한다.

참고 예제: `keystrokes`, `zoom_sprint`, `combat_keys`, `emote_wave`.
