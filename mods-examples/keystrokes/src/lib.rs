//! [예제 · 판 1 · 쉬움] WASD·스페이스·마우스 키 칸, 누르면 밝아짐.
//!
//! WASD·스페이스·마우스 좌우 칸. 눌리면 밝아진다.
//! 키 이벤트만 쓰고, 마우스 칸은 정품 관례(-100/-99) 키 코드 + 클라 CPS 로 보조한다.
#![no_std]
extern crate alloc;

use mc189_mod_sdk::keys::code;
use mc189_mod_sdk::{client, config, hud, mc189_hud_parts, mc189_mod, mc189_settings, sub, subscribe, Event, Mod};

const ON: u32 = 0xB0FF_FFFF;
const TXT_OFF: u32 = 0xFFFF_FFFF;
const TXT_ON: u32 = 0xFF00_0000;

struct Keystrokes {
    w: bool,
    a: bool,
    s: bool,
    d: bool,
    space: bool,
    lmb: bool,
    rmb: bool,
}

fn num(k: &str, d: f32) -> f32 {
    config::get(k).and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(d)
}

fn flag(k: &str, d: bool) -> bool {
    config::get(k).map(|s| s.trim() == "1").unwrap_or(d)
}

fn cell(x: f32, y: f32, w: f32, h: f32, on: bool, label: &str, off: u32) {
    hud::rect(x, y, x + w, y + h, if on { ON } else { off });
    let tw = hud::text_width(label);
    hud::text(x + (w - tw) / 2.0, y + (h - 8.0) / 2.0, if on { TXT_ON } else { TXT_OFF }, false, label);
}

impl Mod for Keystrokes {
    fn init() -> Self {
        subscribe(sub::HUD | sub::KEY);
        Keystrokes { w: false, a: false, s: false, d: false, space: false, lmb: false, rmb: false }
    }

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

    fn hud(&mut self, _partial: f32, _gw: u32, gh: u32) {
        let c = client();
        // 마우스 키 이벤트가 안 오는 호스트에서도 클릭이 보이도록 CPS 를 보조로 쓴다.
        let l = self.lmb || c.cps_left > 0;
        let r = self.rmb || c.cps_right > 0;
        let (x, y) = (4.0, gh as f32 / 2.0 - 30.0);
        // 게임의 HUD 배치 편집기에서 「키 입력」 요소 하나로 옮긴다 (옛 게임에서는 보이지 않는 표지)
        hud::part(0);
        // 허브 설정 (매 프레임 읽어 바로 바뀐다)
        let k = num("size", 18.0).clamp(12.0, 28.0);
        let g = 2.0;
        let off = ((num("alpha", 38.0).clamp(0.0, 100.0) * 2.55) as u32) << 24;
        cell(x + k + g, y, k, k, self.w, "W", off);
        cell(x, y + k + g, k, k, self.a, "A", off);
        cell(x + k + g, y + k + g, k, k, self.s, "S", off);
        cell(x + 2.0 * (k + g), y + k + g, k, k, self.d, "D", off);
        let mut yy = y + 2.0 * (k + g);
        if flag("mouse", true) {
            let half = (3.0 * k + 2.0 * g - g) / 2.0;
            cell(x, yy, half, k, l, "LMB", off);
            cell(x + half + g, yy, half, k, r, "RMB", off);
            yy += k + g;
        }
        if flag("space", true) {
            cell(x, yy, 3.0 * k + 2.0 * g, 10.0, self.space, "", off);
        }
    }
}

mc189_hud_parts!("keys" = "키 입력");

mc189_settings!(r#"{"category":"hud","icon":"keyboard","items":[
{"key":"mouse","name":"마우스 칸","type":"check","default":"1"},
{"key":"space","name":"스페이스 칸","type":"check","default":"1"},
{"key":"size","name":"칸 크기","type":"choice","options":[["14","작게"],["18","보통"],["24","크게"]],"default":"18"},
{"key":"alpha","name":"배경 진하기","type":"slider","min":0,"max":100,"step":5,"unit":"%","default":"38"}
]}"#);

mc189_mod!(
    Keystrokes,
    id = "keystrokes",
    name = "Keystrokes",
    version = "1.0.0",
    description = "WASD, 스페이스, 마우스 좌우 칸을 보여 준다. 누르면 밝아진다.",
    authors = ["shino"]
);
