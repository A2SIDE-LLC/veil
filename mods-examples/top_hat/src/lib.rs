//! [예제 · 판 3 · 쉬움] 머리 뼈에 실크해트 모델 붙이기.
//!
//! 내 머리에 실크해트 (직접 만든 큐브 2개 모델 `hat.json` + 검정·빨간 띠 64×32 텍스처).
//! 머리(head) 뼈에 붙어 고개·웅크림을 그대로 따른다. 키(기본 H)로 쓰고 벗는다.
//! 모델 파일은 ModelFileV1 (abi §1) — 자원 묶음 `mc189-res` 에 넣고 `res_image`·`res_model` 로 연다.
#![no_std]
extern crate alloc;

use mc189_mod_sdk::model::{self, attach, detach, Place};
use mc189_mod_sdk::pose::bone;
use mc189_mod_sdk::{ents, keys, mc189_mod, res, sub, subscribe, Mod};

mc189_mod_sdk::mc189_res!("hat.png" => include_bytes!("hat.png"), "hat.json" => include_bytes!("hat.json"));

struct TopHat {
    model: Option<i32>,
    key: keys::KeyId,
    was: bool,
    on: bool,
    /// (내 엔티티, 붙임 핸들)
    att: Option<(i32, i32)>,
}

impl Mod for TopHat {
    fn init() -> Self {
        subscribe(sub::TICK);
        let model = res::image("hat.png").and_then(|t| res::model("hat.json", t));
        TopHat { model, key: keys::register("모자 쓰기", 35), was: false, on: true, att: None }
    }

    fn tick(&mut self) {
        let d = keys::is_down(self.key);
        if d && !self.was {
            self.on = !self.on;
        }
        self.was = d;

        let want = if self.on { ents::self_id() } else { None };
        if self.att.map(|a| a.0) != want {
            if let Some((_, h)) = self.att.take() {
                detach(h);
            }
            if let (Some(me), Some(m)) = (want, self.model) {
                // 정품 머리 상자(-4,-8,-4 8x8x8) 위에 얹고 조금 크게
                self.att = attach(me, bone::HEAD, m, Place { scale: 1.05, ..Place::default() }).map(|h| (me, h));
            }
        }
    }

    fn shutdown(&mut self) {
        if let Some((_, h)) = self.att.take() {
            detach(h);
        }
        if let Some(m) = self.model.take() {
            model::free(m);
        }
    }
}

mc189_mod!(TopHat, abi = 3, id = "top_hat", name = "Top Hat", version = "1.0.0",
           description = "머리에 실크해트 (보이는 것만)", authors = ["shino"]);
