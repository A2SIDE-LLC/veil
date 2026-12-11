//! [예제 · 판 4 · 쉬움] 타입 있는 허브 설정 표 + 패닉 자리 보이기.
//!
//! ---- sdkdx ---- SDK 개발 편의 예제: 타입 있는 허브 설정 표(컴파일 때 검사) + 패닉 자리 보이기.
//! - 설정 넷(표시·글자 색·배경 진하기·자리)을 `settings::Table` 로 선언하고 같은 상수로 읽는다.
//! - 허브 설정 「일부러 멈추기」를 켜면 다음 HUD 그리기에서 패닉한다 → 게임 알림에
//!   「패닉(src/lib.rs:줄:칸: 일부러 멈춤)으로 — sdkdx_demo::boom (mc_hud 안)」 처럼 파일·줄·함수가 나온다 (클라 시험이 본다).
#![no_std]
extern crate alloc;

use alloc::format;
use mc189_mod_sdk::settings::{Category, Check, Choice, Color, Icon, Slider, Table};
use mc189_mod_sdk::{hud, mc189_mod, mc189_settings, sub, subscribe, Mod};

const SHOW: Check = Check::new("show", "표시", true);
const COLOR: Color = Color::new("color", "글자 색", 0xFFD0F0).tab(1);
const ALPHA: Slider = Slider::new("bg_alpha", "배경 진하기", 0.0, 100.0, 5.0, 40.0).unit("%").tab(1).tip("0 이면 배경 없음");
const CORNER: Choice = Choice::new("corner", "자리", &[("tl", "왼쪽 위"), ("tr", "오른쪽 위")], "tl");
const BOOM: Check = Check::new("boom", "일부러 멈추기", false).tip("켜면 패닉 알림을 보여 준다");
const SETTINGS: Table = Table::new(Category::Util, Icon::Bolt).tabs(&["일반", "모양"]).items(&[SHOW.item(), CORNER.item(), COLOR.item(), ALPHA.item(), BOOM.item()]);
mc189_settings!(SETTINGS);

struct Demo {
    ticks: u32,
}

#[inline(never)]
fn boom(why: Option<u32>) -> u32 {
    why.expect("일부러 멈춤")
}

impl Mod for Demo {
    fn init() -> Self {
        subscribe(sub::HUD | sub::TICK);
        Demo { ticks: 0 }
    }
    fn tick(&mut self) {
        self.ticks += 1;
    }
    fn hud(&mut self, _p: f32, gw: u32, _gh: u32) {
        if BOOM.get() {
            BOOM.set(false); // 다음 실행 때는 다시 안 멈추게
            self.ticks = boom(None);
        }
        if !SHOW.get() {
            return;
        }
        let s = format!("sdkdx {}", self.ticks);
        let w = hud::text_width(&s);
        let x = if CORNER.get() == "tr" { gw as f32 - w - 4.0 } else { 4.0 };
        let a = (ALPHA.get() * 2.55) as u32;
        if a > 0 {
            hud::rect(x - 2.0, 2.0, x + w + 2.0, 13.0, a << 24);
        }
        hud::text(x, 4.0, COLOR.argb(0xFF), true, &s);
    }
}

mc189_mod!(Demo, abi = 4, id = "sdkdx_demo", name = "SDK 편의 예제", version = "1.0.0", description = "타입 있는 설정 표와 패닉 자리 보이기", authors = ["shino"], groups = ["base"]);
