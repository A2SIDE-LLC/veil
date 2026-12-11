# 첫 모드 5분

`mc189 mod` 명령이 모드 크레이트를 만들고, 빌드·검사·설치를 하고, 저장할 때마다 다시 해 준다. 세 줄이다.

```
mc189 mod new my_hud
cd my_hud
mc189 mod dev
```

게임은 켜 둔 채로 둔다. `mc189` 는 게임 실행 파일이고, `mod` 명령은 창을 띄우지 않는다.

준비물: Rust(`rustup`)와 wasm 타깃, 그리고 이 저장소(SDK 소스) 한 벌.

```
rustup target add wasm32-unknown-unknown
```

**`mc189` 명령이 없으면**: `mod` 명령은 비공개 클라이언트(게임 실행 파일)에 들어 있다. 이 저장소만으로 작업할 때는 저장소 README 의 「빌드」처럼 `cargo` 와 `tools/*.sh` 를 쓴다. 런처가 받아 둔 게임 파일에 `mod` 명령이 들어 있는지는 확인하지 못했다 (미확인).

## 1. 새 모드 만들기

```
mc189 mod new my_hud                       # HUD 틀 (기본)
mc189 mod new my_block --template block    # 블록
mc189 mod new my_item  --template item     # 아이템
mc189 mod new my_srv   --template server   # 서버 명령·사건
```

이름이 곧 크레이트 이름이고 모드 id 다 (`[a-z0-9_]{1,32}`, 숫자로 시작하지 않는다). 옵션은 `--dir 부모폴더`, `--sdk SDK폴더`, `--author 이름`. SDK 는 `--sdk` > 환경변수 `MC189_MOD_SDK` > 지금 폴더나 실행 파일 폴더에서 위로 찾은 `mods-sdk/` 순서로 찾는다. 못 찾으면 `mc189-mod-sdk = "0.5.2"` 로 적고 경고하는데, 아직 crates.io 에 공개돼 있지 않으니 `--sdk` 로 저장소의 `mods-sdk` 를 가리킨다.

| 템플릿 | 만들어 주는 것 | Veil 판 |
|---|---|---|
| `hud` | 키로 켜고 끄는 FPS 카드, 타입 있는 설정 표, HUD 배치 조각 | 4 |
| `block` | 우클릭하면 소리가 나는 빛나는 블록 (그림 `assets/glow.png` 자리) | 5 |
| `item` | 부적 아이템 + 조합법 + 우클릭 훅 (그림 `assets/charm.png`) | 5 |
| `server` | `/hello` 명령 + 접속 인사 | 5 |

`mc189 mod templates` 로 목록이 나온다. 만들어지는 파일은 이렇다.

- `Cargo.toml` (cdylib, release 프로필, 빈 `[workspace]`)
- `.cargo/config.toml` (`build.target = wasm32-unknown-unknown` — 그냥 `cargo build` 만 쳐도 wasm 으로)
- `.gitignore`, `src/lib.rs`, 블록·아이템이면 `assets/*.png` (16×16 자리 그림, 바꿔 그린다)

`Cargo.toml`:

```toml
[package]
name = "my_hud"
version = "0.1.0"
edition = "2021"
publish = false

# 혼자 도는 크레이트 (다른 워크스페이스 안에 만들어도 섞이지 않게)
[workspace]

[lib]
crate-type = ["cdylib"]

[dependencies]
mc189-mod-sdk = { path = "<저장소>/mods-sdk", features = ["panic-message"] }

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
# 함수 이름(name 섹션)은 남긴다 — 모드가 죽으면 게임이 「어느 함수에서」를 보여 준다. 크기를 더 줄이려면 "symbols"
strip = "debuginfo"
```

`.cargo/config.toml`:

```toml
# `cargo build` 만 쳐도 wasm 으로 (mc189 mod build 도 같은 것을 부른다)
[build]
target = "wasm32-unknown-unknown"
```

`src/lib.rs` (hud 템플릿. `my_hud` 이름으로 만들었을 때 그대로다):

<!-- snip:tpl_hud -->
```rust
//! my hud — HUD 모드 틀 (`mc189 mod new --template hud`).
//! 고치고 `mc189 mod dev` 를 켜 두면 저장할 때마다 빌드·설치되고, 게임이 바로 다시 불러온다.
#![no_std]
use mc189_mod_sdk::prelude::*;

// ---- 허브 설정 (컴파일 때 검사되는 표 — 키를 상수로 읽으니 오타가 없다)
const SHOW: Check = Check::new("show", "표시", true);
const COLOR: Color = Color::new("color", "글자 색", 0xFFFFFF).tab(1);
const ALPHA: Slider = Slider::new("bg_alpha", "배경 진하기", 0.0, 100.0, 5.0, 55.0).unit("%").tab(1);
const SETTINGS: Table = Table::new(Category::Hud, Icon::Gauge).tabs(&["일반", "모양"]).items(&[SHOW.item(), COLOR.item(), ALPHA.item()]);

struct M {
    key: keys::KeyId,
    was: bool,
    on: bool,
}

impl Mod for M {
    fn init() -> Self {
        subscribe(sub::HUD | sub::TICK);
        M { key: keys::register("my hud 켜고 끄기", 0), was: false, on: true }
    }

    fn tick(&mut self) {
        let d = keys::is_down(self.key);
        if d && !self.was {
            self.on = !self.on;
        }
        self.was = d;
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if !self.on || !SHOW.get() {
            return;
        }
        hud::part(0);
        let c = client();
        let a = (ALPHA.get() * 2.55) as u32;
        ui2::rect(2.0, 2.0, 74.0, 14.0, ui2::Radii::all(4.0), a << 24 | 0x10_1018);
        hud::text(6.0, 5.0, COLOR.argb(0xFF), true, &format!("FPS {}", c.fps));
    }
}

// 판(abi)은 매크로가 고른다 (main 만 있으면 4). ui2 를 쓰므로 groups 에 "ui"
veil_mod! {
    id: "my_hud",
    name: "my hud",
    version: "0.1.0",
    description: "my hud",
    authors: ["me"],
    main: M,
    groups: ["base", "ui"],
    settings: SETTINGS,
    hud_parts: ["main" = "my hud"],
}
```

- `#![no_std]` + `use mc189_mod_sdk::prelude::*;`: 모드는 표준 라이브러리 없이 돈다. `prelude` 가 `format!`·`String`·`Vec`·`vec!` 과 자주 쓰는 SDK 이름(`Mod`·`hud`·`keys`·`ui2`·`Check` …)을 한 번에 준다 ([faq.md](faq.md)).
- `veil_mod! { … }` 가 모드 선언 전부다. `main: M` 이 클라 본체, `settings:` 가 허브 설정 표, `hud_parts:` 가 HUD 배치 편집기 조각. 칸 순서는 자유다.
- 판(`mc_abi`)은 적지 않았다. `main` 만 있으니 매크로가 4 를 고른다 ([abi.md](abi.md) 「판은 매크로가 고른다」).
- 설정 표는 컴파일 때 검사되고 같은 상수로 값을 읽는다 (`SHOW.get()`, [guides/settings.md](guides/settings.md)).
- 모드 정보 문자열에는 `"` 와 `\` 를 넣지 않는다. JSON 에 그대로 들어간다.

블록·아이템·서버 틀(`--template block|item|server`)도 같은 `veil_mod!` 이다. `content:`·`block_hook:`·`server_init:` 같은 칸을 적으면 판 5(클라+서버 한 wasm)가 된다.

## 2. 개발 루프: `mc189 mod dev`

```
cd my_hud
mc189 mod dev
```

저장할 때마다 빌드하고(`cargo build --target wasm32-unknown-unknown --release`), 검사하고, 모드 폴더에 `<id>.wasm` 으로 설치한다. 그리고 게임의 **핫리로드**를 켠다. 게임이 1초 안에 바뀐 모드를 다시 불러온다 ([tools.md](tools.md)). Ctrl+C 로 끝낸다. 모드 폴더를 바꾸려면 `--to 폴더`.

한 번만 하려면:

```
mc189 mod build              # 빌드 + 검사
mc189 mod install            # 빌드 + 검사 + 모드 폴더에 설치
mc189 mod check 파일.wasm     # 다 만든 wasm 을 검사만
```

`mod build` 가 「검사 통과」 라고 해도 **컴파일과 모양 검사까지만** 본 것이다. 블록 정의 JSON 의 칸 이름 오타, 시간·방향 계산 같은 건 게임에서 켜 봐야 안다.

모드 폴더는 처음 맞는 곳이다.

1. 환경변수 `MC189RS_MODS_DIR`
2. `MC189RS_OPTIONS` 가 가리키는 `options.txt` 옆의 `mods/`
3. 기본: Linux `~/.config/mc189rs/mods/`, Windows `%APPDATA%\mc189rs\mods\`

## 3. 게임에서 보기

1. 타이틀 화면이나 일시정지 메뉴의 「모드」 를 연다.
2. 목록에서 모드가 켜져 있는지 본다. 불러오기에 실패했으면 빨간 글씨로 이유가 나온다.
3. 핫리로드가 꺼져 있으면 「다시 불러오기」 를 누른다 (폴더 변화는 1초마다 보이고 노란 「바뀐 모드 있음」 이 뜬다). 다시 불러오면 모든 모드가 `shutdown` 뒤 `init` 부터 다시 시작한다.
4. 조작 설정의 「모드」 분류에서 모드가 등록한 키를 바꿀 수 있다.
5. **HUD 가 안 보이면 F3 부터 끈다.** 모드 HUD 도 HUD 배치의 「F3 열면 숨김」 이 기본으로 켜져 있어서, F3 디버그 화면이 열려 있는 동안은 그려지지 않는다 ([guides/hud.md](guides/hud.md)).

로그는 `log("…")` 로 남기고, 터미널에서 게임을 켰다면 `[mod:my_hud]` 접두어로 stderr 에 나온다. 모드가 죽으면 까닭이 알림에 나온다 ([faq.md](faq.md) 의 「패닉 알림 읽기」).

## 명령을 쓰지 않고 손으로 하기

`mc189 mod` 가 하는 일은 평범한 cargo 빌드다. 크레이트를 직접 만들었으면:

```
cargo build --target wasm32-unknown-unknown --release
bash <저장소>/tools/mods-check.sh target/wasm32-unknown-unknown/release/my_hud.wasm
bash <저장소>/tools/mkmod.sh ~/my_hud      # 빌드 + 검사 + 모드 폴더에 복사
```

`tools/mods-check.sh`·`tools/mkmod.sh` 는 예전 길로 그대로 남아 있다. 예제 이름으로도 부른다 (`bash tools/mkmod.sh fps_cps`).

## 다음에

- 하고 싶은 일이 정해졌으면 [guides/](guides/) 에서 그 일을 찾는다.
- 명령 전체와 핫리로드: [tools.md](tools.md).
- 쓸 수 있는 함수 목록은 [reference.md](reference.md). 막히면 [faq.md](faq.md).
