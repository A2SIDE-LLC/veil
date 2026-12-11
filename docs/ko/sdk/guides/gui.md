# GUI 창

모드가 띄우는 창은 세 갈래다. 어느 것이 필요한지부터 고른다.

| 하고 싶은 일 | 방법 | 모드 틀 |
|---|---|---|
| 사용자가 열어 보는 **내 화면** (설정·목록·패널) | 모드 화면 `ui::open` + `ScreenDraw` | `veil_mod!` 의 `main` |
| **블록을 우클릭하면 열리는 기계 창** (칸·진행 막대) | 블록 정의의 `inventory` + `gui` | `veil_mod!` 의 `content`·`container_hook` (판 5) |
| 서버가 정의한 창을 그려 보기 (우리 전용 서버 콘텐츠) | `gesshoku:content` 의 `WindowKinds` | `veil_mod!` 의 `main` (판 3 이상) |

## 1. 모드 화면

1. 화면을 열 때를 정한다. **사람 입력 처리 중에만** 열린다 (키 누름 이벤트, 「모드」 목록의 「설정」 단추 `OpenSettings`, 모드 화면 안의 입력). `tick` 에서 부르면 안 열린다.
2. `ui::open(번호)`. 번호는 모드가 정한다. 화면이 여러 개면 번호로 구분한다.
3. 열려 있는 동안 `ScreenDraw`(프레임마다)·`ScreenMouse`·`ScreenKey` 가 온다. Esc 는 호스트가 닫고 `ScreenClose` 가 온다. 모드가 스스로 닫으려면 `ui::close()`.
4. 그리기는 `ScreenDraw` 안에서 `hud::*` 나 `ui2::*` 로 한다. 정품 모양 버튼·슬라이더가 필요하면 `ui::button`·`ui::slider` ([settings.md](settings.md)).

아래 예는 J 키로 여는 패널이다. 그림자와 둥근 카드는 `ui2` 라서 판 4(`veil_mod!` 기본)에 `groups: ["base", "ui"]` 가 필요하다.

<!-- snip:screen_ui2 -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::ui2::{self, Radii};
use mc189_mod_sdk::ui;

const SCREEN: u32 = 1;

struct Panel {
    key: keys::KeyId,
    clicks: u32,
    hover: bool,
}

impl Mod for Panel {
    fn init() -> Self {
        subscribe(sub::KEY);
        Panel { key: keys::register("패널 열기", 36), clicks: 0, hover: false } // 36 = J
    }

    fn event(&mut self, ev: Event<'_>) -> bool {
        match ev {
            Event::Key { down: true, .. } if keys::is_down(self.key) => ui::open(SCREEN),
            Event::OpenSettings => ui::open(SCREEN),
            Event::ScreenDraw { gw, gh, .. } => {
                let (w, h) = (160.0, 80.0);
                let (x, y) = ((gw as f32 - w) / 2.0, (gh as f32 - h) / 2.0);
                ui2::shadow(x, y, w, h, 6.0, 8.0, 0x8000_0000);
                ui2::rect(x, y, w, h, Radii::all(6.0), 0xF020_2030);
                hud::text(x + 8.0, y + 8.0, 0xFFFF_FFFF, true, "패널");
                hud::text(x + 8.0, y + 22.0, 0xFFC0_C0C0, false, &format!("클릭 {}", self.clicks));
                // 버튼: 마우스가 올라와 있는지는 그릴 때 알 수 있다 (클릭은 ScreenMouse 에서)
                self.hover = ui2::hit(x + 8.0, y + 48.0, 60.0, 22.0);
                let col = if self.hover { 0xFF6C_8CFF } else { 0xFF40_60C0 };
                ui2::rect(x + 8.0, y + 48.0, 60.0, 22.0, Radii::all(4.0), col);
                hud::text(x + 20.0, y + 55.0, 0xFFFF_FFFF, false, "누르기");
            }
            Event::ScreenMouse { button: 0, down: true, .. } if self.hover => self.clicks += 1,
            _ => {}
        }
        false
    }
}

veil_mod! {
    id: "panel",
    name: "패널",
    version: "1.0.0",
    description: "J 키로 여는 작은 패널",
    authors: ["me"],
    main: Panel,
    groups: ["base", "ui"],
}
```

`ui2::hit` 은 모드 화면 안에서만 의미가 있다. 둥근 상자·그림자·흐림·잘린 스크롤 목록·움직이는 토글까지 보려면 예제 `ui_showcase` 를 연다 (키 오른쪽 Shift 로 열고, 휠로 목록을 굴린다).

## 2. 블록의 기계 창

칸이 있는 블록(화로·상자·기계)은 블록 정의에 `inventory` 를 더한다. 이때 `"tile": true` 가 필요하다. 호스트가 칸 규칙·쉬프트 클릭·호퍼·비교기·부술 때 떨굼을 정품처럼 처리하니, 모드 코드는 **기계가 하는 일**(굽기·전기)만 짠다.

핵심 칸만 적는다 (`docs/ko/spec/mods-v6-container.md` §2 에서 가져왔다).

| `inventory` 칸 | 뜻 |
|---|---|
| `slots` | 칸 수 1..54 |
| `title` | 창 제목 (32자) |
| `rules` | 칸마다 `{"accept": "any"/"none"/"fuel"/"smeltable"/[이름…], "extract": bool, "max": n}`. `none` 은 결과 칸 (넣기 안 됨) |
| `faces` | 면별로 어느 칸이 호퍼에 열리나. 키 `down up north south west east side` |
| `props` | 창 진행값 개수 (불·굽기 같은 막대) |
| `hooks` | `tick` · `changed` · `open` · `close` |
| `comparator` | 비교기 값 |
| `gui` | 우리 클라용 모양: `width`·`height`, `background`(PNG 이름), `slots` 좌표, `bars`(진행 막대), `texts`(진행값 글) |

`container_hook: 함수` (`fn(&container::Hook) -> i32`) 가 `hooks` 의 사건을 받는다. 훅에서는 `mc189_mod_sdk::container` 로 칸을 읽고 쓰고 (`get`·`set`), 진행값을 정하고 (`prop`), 화로 표·연료 시간을 묻는다 (`smelt`·`fuel`·`max_stack`). `groups` 에 `"container"` 가 있어야 하고, 세계 전체 상태를 저장하려면 `"store"` 도 ([storage.md](storage.md)).

<!-- src:mods-examples/moon_furnace/src/lib.rs -->
```rust
fn hook(h: &Hook) -> i32 {
    match h.ev {
        ev::TICK => tick(h),
        ev::CHANGED => changed(h),
        _ => {}
    }
    0
}

mc189_mod_v5!(
    id = "moon_furnace",
    name = "달빛 화로 (v6 예제)",
    version = "1.0.0",
    description = "v6 컨테이너: 정품 화로 규칙을 옮긴 기계 — 연료·입력·결과 칸, 진행 화살표, 호퍼, 저장",
    authors = ["shino"],
    // ---- mods v6 정책 ---- 쓰는 그룹 (mc = base, mc_reg·mc_block = content, mc_srv_block = server, mc_container, mc_store)
    groups = ["base", "content", "server", "container", "store"],
    common = common,
    client = client,
    container_hook = hook,
);
```

위 발췌는 예제 그대로라 옛 `mc189_mod_v5!` 꼴이다. `veil_mod!` 으로는 같은 것을 `content:`·`container_hook: hook,`·`groups: [..]` 칸으로 적는다.

창 배경 위에 글이나 도형을 더 그리고 싶으면 `container_draw: 함수` (`fn(&container::Draw)`) 를 꽂는다. 배경과 칸 다음, 아이템 앞에 불리고 `hud::*` 를 쓸 수 있다. 예제가 없어 이 줄은 코드로 확인하지 못했다 (미확인).

## 3. 서버가 정의한 창 그려 보기 (v3)

우리 전용 서버가 `gesshoku:content` 채널로 `WindowKinds` (칸 좌표·진행 막대·글 줄) 를 보내면, 클라 모드가 그것을 읽어 화면에 그릴 수 있다. 예제 `machine_gui` 가 모드 화면에 그 배치를 그려 본다. 이 예제는 일반 서버에서는 아무것도 안 하는 것이 정상이다. 읽기 도우미는 `mc189_mod_sdk::content` (`read_content`·`Content::WindowKinds`). 채널을 받는 쪽은 [network.md](network.md).

## 자주 막히는 것

- **`ui::open` 을 불렀는데 안 열린다**: 사람 입력 처리 밖(`tick`·`hud`)이다. 키 이벤트나 `OpenSettings` 안에서 부른다.
- **`ui2` 가 링크 거부된다**: 판 4 이상과 `groups: [..., "ui"]` 둘 다 필요하다 (`veil_mod!` 은 판 4 를 알아서 고르니 `groups` 만 본다).
- **블록 창이 정품 상자로 보인다**: `gui` 는 月蝕 클라용이다. 바닐라 클라는 정품 상자 창으로 본다.
- **창의 칸을 클릭했는데 모드가 모른다**: 칸 클릭은 호스트가 정품처럼 처리한다. 모드는 `CHANGED` 훅으로 결과를 본다.

참고 예제: `settings_demo`, `ui_showcase`, `moon_furnace`, `machine_gui`, `creative_tab_demo`.
