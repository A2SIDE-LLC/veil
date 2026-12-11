//! [예제 · 판 2 · 쉬움] 줌·토글 스프린트·프리룩.
//!
//! 줌 키(누르는 동안 FOV ×0.25) · 토글 스프린트 · 프리룩(누르는 동안 카메라만 돌림).
//! 키 상태는 키 이벤트와 틱 둘 다에서 읽어 바뀐 것만 호스트에 알린다.
#![no_std]
extern crate alloc;

use mc189_mod_sdk::ctl::{self, Hold};
use mc189_mod_sdk::keys::{self, KeyId};
use mc189_mod_sdk::{config, hud, mc189_mod, mc189_settings, sub, subscribe, Event, Mod};

struct ZoomSprint {
    zoom_key: KeyId,
    sprint_key: KeyId,
    look_key: KeyId,
    zoom_mul: f32,
    zooming: bool,
    sprint_on: bool,
    sprint_was_down: bool,
    looking: bool,
}

impl ZoomSprint {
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
}

impl Mod for ZoomSprint {
    fn init() -> Self {
        subscribe(sub::KEY | sub::TICK | sub::HUD);
        let zoom_mul = config::get("zoom").and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(0.25).clamp(0.1, 1.0);
        ZoomSprint {
            zoom_key: keys::register("줌", 46),             // C
            sprint_key: keys::register("토글 스프린트", 47), // V
            look_key: keys::register("프리룩", 56),          // 왼쪽 Alt
            zoom_mul,
            zooming: false,
            sprint_on: false,
            sprint_was_down: false,
            looking: false,
        }
    }

    fn tick(&mut self) {
        // 허브 설정 「줌 배율」 (틱마다 읽어 바로 바뀐다)
        self.zoom_mul = config::get("zoom").and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(0.25).clamp(0.1, 1.0);
        self.sync();
    }

    fn event(&mut self, ev: Event<'_>) -> bool {
        if let Event::Key { .. } = ev {
            self.sync();
        }
        false
    }

    fn hud(&mut self, _partial: f32, _gw: u32, gh: u32) {
        if self.sprint_on && config::get("label").as_deref() != Some("0") {
            hud::text(2.0, gh as f32 - 12.0, 0xFFFF_FFFF, true, "[Sprinting (Toggled)]");
        }
    }

    fn shutdown(&mut self) {
        ctl::set_zoom(1.0);
        ctl::set_hold(Hold::Sprint, false);
        ctl::freelook(false);
    }
}

mc189_settings!(r#"{"category":"util","icon":"zoom","items":[
{"key":"zoom","name":"줌 배율","type":"slider","min":0.1,"max":1,"step":0.05,"default":"0.25","tip":"작을수록 더 크게 확대"},
{"key":"label","name":"달리기 글자 표시","type":"check","default":"1"}
]}"#);

mc189_mod!(
    ZoomSprint,
    abi = 2,
    id = "zoom_sprint",
    name = "Zoom & Toggle Sprint",
    version = "1.0.0",
    description = "줌 키, 토글 스프린트, 프리룩.",
    authors = ["shino"]
);
