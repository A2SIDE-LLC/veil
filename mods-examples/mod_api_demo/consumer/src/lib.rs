//! [예제 · 판 3 · 보통] 모드끼리 API: 부르는 쪽 (HUD 에 결과).
//!
//! 모드끼리 API 데모 — 부르는 쪽. 1초마다 `mod_api_provider` 의 `session` 을 불러 HUD 에 "접속 12:34 · 채팅 5".
//! 답은 다음 이벤트 18(ModReply)로 온다 (B3 protocol §7). 상대 모드가 없거나 막히면 "provider 없음".
#![no_std]
extern crate alloc;

use alloc::format;
use alloc::string::String;
use mc189_mod_sdk::{hud, mc189_mod, modapi, sub, subscribe, Event, Mod};

pub const PROVIDER: &str = "mod_api_provider";

struct Consumer {
    n: u32,
    /// 기다리는 call_mod 티켓
    want: Option<u32>,
    line: String,
}

/// `session` 답 8바이트를 HUD 글로.
pub fn session_line(b: &[u8]) -> Option<String> {
    let b: &[u8; 8] = b.try_into().ok()?;
    let ticks = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
    let chats = u32::from_be_bytes([b[4], b[5], b[6], b[7]]);
    let s = ticks / 20;
    Some(format!("접속 {}:{:02} · 채팅 {}", s / 60, s % 60, chats))
}

fn none() -> String {
    String::from("provider 없음")
}

impl Mod for Consumer {
    fn init() -> Self {
        subscribe(sub::TICK | sub::HUD);
        Consumer { n: 0, want: None, line: none() }
    }

    fn tick(&mut self) {
        self.n += 1;
        if self.n % 20 == 1 {
            self.want = modapi::call(PROVIDER, "session", &[]);
            if self.want.is_none() {
                self.line = none();
            }
        }
    }

    fn event(&mut self, ev: Event<'_>) -> bool {
        if let Event::ModReply { ticket, code, data } = ev {
            if self.want == Some(ticket) {
                self.want = None;
                self.line = if code == modapi::OK { session_line(data).unwrap_or_else(none) } else { none() };
            }
        }
        false
    }

    fn hud(&mut self, _partial: f32, gw: u32, _gh: u32) {
        hud::text(gw as f32 - hud::text_width(&self.line) - 2.0, 2.0, 0xFFFFFFFF, true, &self.line);
    }
}

mc189_mod!(Consumer, abi = 3, id = "mod_api_consumer", name = "Mod API Consumer", version = "1.0.0",
           description = "모드끼리 API 데모 (부르는 쪽)", authors = ["shino"]);
