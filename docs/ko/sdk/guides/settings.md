# 설정 화면

모드 설정을 사용자가 고치게 하는 방법이 세 가지다. 뭘 쓸지는 아래 순서로 고르면 된다.

1. **허브 설정 표** (`settings::Table` + `mc189_settings!`): 체크·슬라이더·색 고르기 정도면 이것이다. 항목을 상수로 적으면 게임의 「모드」 설정이 화면을 만들어 준다. 코드가 거의 없고 컴파일 때 검사된다. JSON 글로 적는 옛 방식도 그대로 된다.
2. **내가 그리는 설정 화면** (`ui::open` + `ScreenDraw`): 허브 표로 안 되는 모양일 때.
3. 둘 다 값은 `config::get`/`config::set` 으로 읽고 쓴다.

## 값 읽고 쓰기: `config`

`config::get("키")` 는 `Option<String>`, `config::set("키", "값")` 은 저장이다. 값은 전부 **문자열**이고, 한 값은 1024 바이트까지다. 파일은 모드 폴더의 `<id>.json` 이고, 종료·모드 끄기·다시 불러오기 때 저장된다. 숫자·불리언은 직접 파싱한다.

## 허브 설정 표: `settings::Table`

설정 항목을 **상수 한 줄씩** 적고 `Table` 에 모은다. 컴파일 때 검사되고, 값을 읽을 때도 같은 상수를 쓰니 키 오타가 없다. `mc189 mod new` 의 hud 틀이 이 꼴이다.

<!-- snip:settings_table -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::settings::{Category, Check, Choice, Color, Icon, Slider, Table};
use mc189_mod_sdk::{client, hud, mc189_mod, mc189_settings, sub, subscribe, Mod};

const SHOW: Check = Check::new("show", "FPS 표시", true);
const COLOR: Color = Color::new("color", "글자 색", 0xFFFFFF).tab(1);
const SHADOW: Check = Check::new("shadow", "글자 그림자", true).tab(1);
const SIZE: Slider = Slider::new("size", "글자 크기", 50.0, 200.0, 10.0, 100.0).unit("%").tab(1).tip("100 = 기본");
const CORNER: Choice = Choice::new("corner", "자리", &[("tl", "왼쪽 위"), ("tr", "오른쪽 위")], "tl").dropdown();

const SETTINGS: Table = Table::new(Category::Hud, Icon::Gauge)
    .tabs(&["일반", "모양"])
    .items(&[SHOW.item(), CORNER.item(), COLOR.item(), SHADOW.item(), SIZE.item()]);
mc189_settings!(SETTINGS);

struct Fps;

impl Mod for Fps {
    fn init() -> Self {
        subscribe(sub::HUD);
        Fps
    }

    // 설정은 hud 에서 읽는다. 사용자가 바꾸면 바로 반영된다.
    fn hud(&mut self, _partial: f32, gw: u32, _gh: u32) {
        if !SHOW.get() {
            return;
        }
        let text = format!("FPS: {}", client().fps);
        let x = if CORNER.get() == "tr" { gw as f32 - hud::text_width(&text) - 2.0 } else { 2.0 };
        hud::text(x, 2.0, COLOR.argb(0xFF), SHADOW.get(), &text);
        let _ = SIZE.get_i32(); // 슬라이더는 f32, 정수가 필요하면 get_i32
    }
}

mc189_mod!(Fps, abi = 4, id = "fps_tbl", name = "FPS 표 설정", version = "1.0.0",
           description = "settings::Table 예제", authors = ["me"], groups = ["base", "ui"]);
```

- 항목 상수는 `.tab(번호)` (안쪽 탭, `Table::tabs` 목록의 번호) 와 `.tip("도움말")` 을 달 수 있다. 상수가 `const` 라서 `SHOW.item()` 도 const 로 표에 들어간다.
- 값은 설정 파일의 문자열 그대로다 (`config`). `get` 은 안 바뀐 값이면 기본값을 돌려주므로 코드에 기본값을 또 적지 않는다.

항목 종류별 읽고 쓰기:

| 종류 | 만들기 | 읽기 | 쓰기 | 저장 글 |
|---|---|---|---|---|
| `Check` | `Check::new(키, 이름, 기본 bool)` | `get() -> bool` | `set(bool)` | `"1"`/`"0"` |
| `Choice` | `Choice::new(키, 이름, &[(값, 표시)], 기본 값)`, `.dropdown()` 이면 펼침 목록 | `get() -> &str`, `index() -> usize` | `set(&str) -> bool` (목록에 없으면 false) | 값 글 |
| `Slider` | `Slider::new(키, 이름, min, max, step, 기본)`, `.unit("%")` | `get() -> f32`, `get_i32()` | `set(f32)` | 숫자 글 |
| `Color` | `Color::new(키, 이름, 0xRRGGBB)` | `get() -> u32` (RGB), `argb(알파 u8) -> u32` | `set(0xRRGGBB)` | `"#rrggbb"` |
| `Key` | `Key::new(키, 이름, LWJGL 키 번호)` | `get() -> i32` | `set(i32)` | 번호 글 |

공통: `reset()` 이 기본값 글을 써서 되돌리고, `raw() -> Option<String>` 이 저장된 글을, `key()` 가 키를 준다.

**Category** (허브 탭): `Hud` `Combat` `Screen` `Util`.

**Icon**: `Gauge` `Keyboard` `Shirt` `Flask` `Pin` `Run` `Zoom` `Clock` `Crosshair` `Waves` `Chat` `Film` `Map` `Compass` `Signal` `Bolt` `Eye` `Cube`. 허브가 아는 이름만 열거형이라 오타는 컴파일 오류다.

컴파일 때 검사하는 것 (어기면 빌드가 멈춘다): 항목 64개·탭 8개 이하, 고를 것 1..12개, 키 1..64 글자 `[a-z0-9_.]`, 키 중복 없음, 탭 번호가 `tabs` 안, choice 기본값이 목록 안, slider `min < max`·`step > 0`·기본값이 범위 안. 게임이 설정을 읽을 때 보는 한도와 같다.

분류·아이콘을 안 정하려면 `Table::plain()` 으로 시작한다 (허브의 「전체」 탭에만 보인다).

## 옛 방식: JSON 글

`mc189_settings!` 에 JSON 글을 그대로 적을 수도 있다 (예전 모드는 전부 이 꼴이고 지금도 된다). 글자(literal)를 주면 JSON 으로, 상수 경로를 주면 위의 표로 받는다. 오타는 게임이 읽을 때에야 알 수 있다.

 값 칸이 `"#` 를 담으면(색 기본값) 문자열을 `r##"…"##` 로 감싼다. raw 문자열 안에서는 따옴표를 `\"` 로 쓰지 않는다. 그대로 JSON 이 들어간다.

<!-- snip:settings_cfg -->
```rust
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::{client, config, hud, mc189_mod, mc189_settings, sub, subscribe, Mod};

struct Fps;

/// "1" 또는 "true" 이면 켜짐. 값이 없으면 기본값 `d`.
fn on(k: &str, d: bool) -> bool {
    config::get(k).map(|s| s.trim() == "1" || s.trim() == "true").unwrap_or(d)
}

/// "#rrggbb" → 0xFFrrggbb
fn color(k: &str, d: u32) -> u32 {
    config::get(k)
        .and_then(|s| u32::from_str_radix(s.trim().trim_start_matches('#'), 16).ok())
        .map(|c| 0xFF00_0000 | (c & 0xFF_FFFF))
        .unwrap_or(d)
}

impl Mod for Fps {
    fn init() -> Self {
        subscribe(sub::HUD);
        Fps
    }

    // 설정은 hud 에서 읽는다. 사용자가 바꾸면 바로 반영된다 (init 에서 한 번만 읽으면 다음 실행부터 보인다).
    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if on("show", true) {
            hud::text(2.0, 2.0, color("color", 0xFFFF_FFFF), on("shadow", true), &format!("FPS: {}", client().fps));
        }
    }
}

mc189_settings!(r##"{"category":"hud","icon":"gauge","items":[
{"key":"show","name":"FPS 표시","type":"check","default":"1"},
{"key":"color","name":"글자 색","type":"color","default":"#ffffff"},
{"key":"shadow","name":"글자 그림자","type":"check","default":"1"}
]}"##);

mc189_mod!(Fps, id = "fps_cfg", name = "FPS 설정", version = "1.0.0",
           description = "허브 설정 표 예제", authors = ["me"]);
```

JSON 의 칸:

| 칸 | 뜻 |
|---|---|
| `category` | 허브 탭: `hud` · `combat` · `screen` · `util` |
| `icon` | `gauge` `keyboard` `shirt` `flask` `pin` `run` `zoom` `clock` `crosshair` `waves` `chat` `film` `map` `compass` `signal` `bolt` `eye` `cube` |
| `tabs` | (선택) 안쪽 탭 이름 목록. 항목의 `tab` 이 이 목록의 번호 |
| 항목 `key`·`name`·`type`·`default` | `type` 은 `check`("1"/"0") · `choice` · `slider` · `dropdown` · `color`("#rrggbb") · `key`(LWJGL 번호) |
| 항목 `options` | `choice`·`dropdown` 의 `[["값","표시"],…]` |
| 항목 `min`·`max`·`step`·`unit` | `slider` |
| 항목 `tab`·`tip` | 안쪽 탭 번호, 마우스를 올렸을 때 도움말 (없어도 된다) |

`choice` 와 `slider` 를 쓴 모양은 예제 `keystrokes`·`zoom_sprint` 에 있다 (`mc189_settings!` 호출).

이 섹션(`mc189-settings`)은 `mc189-mod` 와 따로라서 이걸 모르는 옛 게임에서도 모드는 그대로 돈다.

## 내가 그리는 설정 화면

「모드」 목록의 모드 줄에는 「설정」 단추가 있다. 누르면 모드에 `Event::OpenSettings` 가 온다(구독 없이 온다). 여기서 `ui::open(번호)` 를 부르면 모드 화면이 열리고, 열려 있는 동안 이벤트가 온다.

| 이벤트 | 때 |
|---|---|
| `ScreenDraw { gw, gh, mx, my, partial }` | 프레임마다. 여기서 그리고 `ui::button`·`ui::slider` 를 부른다 |
| `ScreenMouse { button, down, x, y }` | 클릭 (휠은 button 8/9) |
| `ScreenKey { code, ch }` | 키 |
| `ScreenClose` | Esc 로 닫힘. 여기서 저장한다 |

`ui::button(x, y, w, h, 글)` 은 클릭을 알려 주지 않는다. **마우스가 올라가 있으면 true** 를 돌려줄 뿐이라, 클릭은 `ScreenMouse` 에서 직전 `ScreenDraw` 의 값을 보고 정한다. `ui::slider` 는 끌고 있으면 새 값을 돌려준다.

<!-- src:mods-examples/settings_demo/src/lib.rs -->
```rust
    fn event(&mut self, ev: Event<'_>) -> bool {
        match ev {
            Event::OpenSettings => ui::open(SCREEN),
            Event::ScreenDraw { gw, gh, .. } => {
                let cx = gw as i32 / 2;
                let y0 = gh as i32 / 4;
                let title = "Settings Demo";
                hud::text(cx as f32 - hud::text_width(title) / 2.0, (y0 - 20) as f32, 0xFFFF_FFFF, true, title);
                self.pos = ui::slider(cx - 100, y0, 200, 20, &format!("글 위치: {}%", (self.pos * 100.0) as i32), self.pos).clamp(0.0, 1.0);
                self.hover.color = ui::button(cx - 100, y0 + 24, 200, 20, &format!("색: {}", COLORS[self.color].0));
                self.hover.show = ui::button(cx - 100, y0 + 48, 200, 20, if self.show { "표시: 켬" } else { "표시: 끔" });
                self.hover.reset = ui::button(cx - 100, y0 + 72, 200, 20, "초기화");
            }
            Event::ScreenMouse { button: 0, down: true, .. } => {
                if self.hover.color {
                    self.color = (self.color + 1) % COLORS.len();
                } else if self.hover.show {
                    self.show = !self.show;
                } else if self.hover.reset {
                    self.pos = 0.1;
                    self.color = 0;
                    self.show = true;
                }
            }
            Event::ScreenClose => self.save(),
            _ => {}
        }
        false
    }
```

이 모드는 `abi = 2` 다 (`ui`·`hud::text` 는 v2). 그림만 예쁘게 그리고 싶으면 `ScreenDraw` 안에서 `ui2` 를 쓴다 ([gui.md](gui.md), 예제 `ui_showcase`).

## 자주 막히는 것

- **허브에서 바꿨는데 안 바뀐다**: `init` 에서만 읽고 있지 않은가. 바로 반영하려면 `hud`·`tick` 에서 `config::get` 을 부른다. 비용이 걱정되면 `tick`(20Hz)에서 읽어 필드에 둔다.
- **`config::get` 이 `None`**: 사용자가 한 번도 안 바꿨으면 값이 없다. 표의 `default` 는 화면에만 쓰이니 코드에도 같은 기본값을 둔다.
- **JSON 이 깨져 설정이 안 뜬다**: 마지막 항목 뒤 쉼표, `"#` 가 든 문자열을 `r#"…"#` 로 감싼 경우(`r##"…"##` 여야 한다)가 흔하다.
- **더 큰 데이터를 저장하고 싶다**: `config` 는 1 KiB 짜리 글자 값용이다. 바이트 덩어리는 [storage.md](storage.md).

참고 예제: `fps_cps`, `keystrokes`, `zoom_sprint`, `settings_demo`.
