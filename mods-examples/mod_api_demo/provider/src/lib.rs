//! [예제 · 판 3 · 보통] 모드끼리 API: 함수를 내놓는 쪽.
//!
//! 모드끼리 API 데모 — 내보내는 쪽. `session` (접속한 지 틱·받은 채팅 수) 와 `echo` 를 내보낸다.
//! 읽기 전용 데이터만 주고받는다 (mods-v3.md §3). import·이벤트 17 ModCall 은 B3 protocol §7 확정표 그대로.
#![no_std]
extern crate alloc;

use mc189_mod_sdk::{mc189_mod, modapi, sub, subscribe, Event, Mod};

pub const F_SESSION: &str = "session";
pub const F_ECHO: &str = "echo";

struct Provider {
    ticks: u32,
    chats: u32,
}

/// `session` 답: u32 BE 틱 · u32 BE 채팅 수.
pub fn session_bytes(ticks: u32, chats: u32) -> [u8; 8] {
    let (a, b) = (ticks.to_be_bytes(), chats.to_be_bytes());
    [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]]
}

impl Mod for Provider {
    fn init() -> Self {
        subscribe(sub::TICK | sub::CHAT_RECV | sub::JOIN);
        modapi::export(F_SESSION);
        modapi::export(F_ECHO);
        Provider { ticks: 0, chats: 0 }
    }

    fn tick(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
    }

    fn event(&mut self, ev: Event<'_>) -> bool {
        match ev {
            Event::Join(_) => *self = Provider { ticks: 0, chats: 0 },
            Event::ChatRecv(_) => self.chats += 1,
            // 호스트는 export 한 이름만 보낸다. 답을 안 두면 빈 답.
            Event::ModCall { name: F_SESSION, .. } => {
                modapi::reply(&session_bytes(self.ticks, self.chats));
            }
            Event::ModCall { name: F_ECHO, data, .. } => {
                modapi::reply(data);
            }
            _ => {}
        }
        false
    }
}

mc189_mod!(Provider, abi = 3, id = "mod_api_provider", name = "Mod API Provider", version = "1.0.0",
           description = "모드끼리 API 데모 (내보내는 쪽)", authors = ["shino"]);
