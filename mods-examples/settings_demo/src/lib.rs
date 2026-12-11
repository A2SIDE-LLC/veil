//! [예제 · 판 2 · 보통] 모드 설정 화면(슬라이더·버튼) 직접 그리기.
//!
//! 모드 설정 화면 예제. 「모드」 목록의 「설정」 → 화면 열기 → 슬라이더(글 위치)·버튼(색 바꾸기·표시 켜고 끄기·초기화).
//! 닫힐 때(Esc) 설정을 저장하고, HUD 에 고른 색·위치로 글 한 줄을 그린다.
#![no_std]
extern crate alloc;

use alloc::format;
use alloc::string::ToString;
use mc189_mod_sdk::{config, hud, mc189_mod, sub, subscribe, ui, Event, Mod};

const COLORS: [(&str, u32); 4] = [("흰색", 0xFFFF_FFFF), ("빨강", 0xFFFF_5555), ("초록", 0xFF55_FF55), ("파랑", 0xFF55_55FF)];
const SCREEN: u32 = 1;

#[derive(Default)]
struct Hover {
    color: bool,
    show: bool,
    reset: bool,
}

struct SettingsDemo {
    /// 글 세로 위치 0..1 (화면 위→아래)
    pos: f32,
    color: usize,
    show: bool,
    hover: Hover,
}

impl SettingsDemo {
    fn save(&self) {
        config::set("pos", &format!("{}", (self.pos * 1000.0) as i32));
        config::set("color", &self.color.to_string());
        config::set("show", if self.show { "1" } else { "0" });
    }
}

fn get_i32(k: &str) -> Option<i32> {
    config::get(k).and_then(|s| s.trim().parse().ok())
}

impl Mod for SettingsDemo {
    fn init() -> Self {
        subscribe(sub::HUD);
        SettingsDemo {
            pos: get_i32("pos").map(|v| v as f32 / 1000.0).unwrap_or(0.1).clamp(0.0, 1.0),
            color: get_i32("color").map(|v| v as usize % COLORS.len()).unwrap_or(0),
            show: get_i32("show") != Some(0),
            hover: Hover::default(),
        }
    }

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

    fn hud(&mut self, _partial: f32, _gw: u32, gh: u32) {
        if self.show {
            hud::text(2.0, self.pos * (gh as f32 - 10.0), COLORS[self.color].1, true, "Settings Demo");
        }
    }
}

mc189_mod!(
    SettingsDemo,
    abi = 2,
    id = "settings_demo",
    name = "Settings Demo",
    version = "1.0.0",
    description = "모드 설정 화면 예제. 슬라이더와 버튼으로 HUD 글의 위치와 색을 바꾼다.",
    authors = ["shino"]
);
