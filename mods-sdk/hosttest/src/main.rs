fn main() {
    println!("cargo test 로 돌린다 (먼저 mods-examples/* 를 wasm 으로 빌드해야 함)");
}

#[cfg(test)]
mod tests {
    use wasmtime::{format_err as anyhow, Result};
    use std::collections::{HashMap, HashSet};
    use wasmtime::{Caller, Engine, Instance, Linker, Memory, Module, Store};

    #[derive(Default)]
    struct Host {
        sub: u32,
        texts: Vec<(f32, f32, u32, u32, String)>,
        rects: Vec<(f32, f32, f32, f32, u32)>,
        chat: Vec<String>,
        logs: Vec<String>,
        cfg: HashMap<String, String>,
        client: [u8; 32],
        player: Vec<u8>,
        now: u64,
        // ---- v2 (가짜 값과 기록)
        key_codes: Vec<i32>,
        pressed: HashSet<i32>,
        /// 진짜 key down 이벤트 처리 중인가 / 그 누름에 action 을 이미 썼나 (호스트 경계 흉내)
        in_key_down: bool,
        action_used: bool,
        /// (kind, arg, 그때 key down 처리 중이었나, 돌려준 값)
        actions: Vec<(i32, i32, bool, i32)>,
        inventory: Vec<u8>,
        effects: Vec<u8>,
        scoreboard: String,
        tab: String,
        entities: Vec<u8>,
        names: HashMap<i32, String>,
        equip: HashMap<i32, Vec<u8>>,
        height: Option<fn(i32, i32) -> i32>,
        block: Option<fn(i32, i32, i32) -> i32>,
        /// 읽기 import 별 호출 수
        reads: HashMap<&'static str, u32>,
        items: Vec<(i32, i32, i32, i32, i32, i32)>,
        image_loads: Vec<Vec<u8>>,
        /// 자원 묶음 mc189-res (load 가 wasm 에서 읽어 넣는다)
        res: Vec<(String, Vec<u8>)>,
        /// res_image·res_model 로 연 이름
        res_opens: Vec<String>,
        images: Vec<(i32, i32, i32, i32, i32, [f32; 4], u32)>,
        world_texts: Vec<(f64, f64, f64, u32, String)>,
        world_shapes: u32,
        zoom: Vec<f32>,
        holds: Vec<(i32, i32)>,
        freelook: Vec<i32>,
        screen_opens: Vec<u32>,
        /// screen_open 을 받을 수 있는 실제 호스트 이벤트 처리 중인가
        may_open: bool,
        buttons: Vec<String>,
        sliders: Vec<(String, f32)>,
        hover_label: Option<String>,
        slider_ret: Option<f32>,
        sounds: Vec<String>,
        // ---- v3 (가짜 값과 기록)
        /// pose 이벤트 처리 중인가 — 밖에서 pose_set 은 -1 (abi §2)
        in_pose: bool,
        /// 이번 자세 이벤트가 플레이어인가 (A3: 몹은 뼈 6.. 이 -1)
        pose_player: bool,
        /// 이번 자세 이벤트의 pose_set 호출 수 (A3 POSE_CALLS_MAX 12, 실패도 셈)
        pose_calls: u32,
        /// A3 검사에 걸려 -1 을 받은 v3 호출 (이름)
        rejected: Vec<&'static str>,
        pose_sets: Vec<(i32, [f32; 6])>,
        pose_set_outside: u32,
        models: Vec<String>,
        model_frees: Vec<i32>,
        /// (entity, bone, model, ox, oy, oz, rx, ry, rz, scale)
        attaches: Vec<(i32, i32, i32, [f32; 7])>,
        detaches: Vec<i32>,
        skins: Vec<(i32, i32)>,
        entity_models: Vec<(i32, i32)>,
        cams: Vec<(i32, [f32; 4])>,
        loops: Vec<(String, i32, f32, f32)>,
        loop_stops: Vec<i32>,
        emotes: Vec<i32>,
        exports: Vec<String>,
        replies: Vec<Vec<u8>>,
        /// call_mod 가 준 마지막 티켓 (B3 처럼 1부터)
        ticket: u32,
        calls: Vec<(String, String, Vec<u8>)>,
        // ---- v4 mc_fx (가짜 값과 기록)
        /// (이름, 위치, 개수, 색, 수명) — particle·particle_ex
        fx_particles: Vec<(String, [f64; 3], i32, u32, i32)>,
        // ---- v4 렌더 (mc_render)
        render_passes: Vec<(String, bool)>,
        render_uniforms: Vec<(String, f32)>,
        render_blocks: Vec<(i32, i32, String)>,
        render_ents: Vec<(i32, i32)>,
        render_anims: Vec<(i32, i32)>,
        render_lights: Vec<([f64; 3], u32, f32, i32)>,
        /// (자원 이름, 위치 있음?, 볼륨, 피치)
        fx_sounds: Vec<(String, bool, f32, f32)>,
        /// (a, b, argb, ticks)
        fx_beams: Vec<([f64; 3], [f64; 3], u32, i32)>,
        fx_tints: Vec<(u32, i32)>,
        fx_shakes: Vec<(f32, i32)>,
    }

    fn mem(c: &mut Caller<'_, Host>) -> Memory {
        c.get_export("memory").unwrap().into_memory().unwrap()
    }
    fn rd(c: &mut Caller<'_, Host>, p: u32, l: u32) -> Vec<u8> {
        let m = mem(c);
        m.data(&*c)[p as usize..(p + l) as usize].to_vec()
    }
    fn rs(c: &mut Caller<'_, Host>, p: u32, l: u32) -> String {
        String::from_utf8(rd(c, p, l)).unwrap()
    }

    fn linker(e: &Engine) -> Linker<Host> {
        let mut l = Linker::new(e);
        l.func_wrap("mc", "log", |mut c: Caller<'_, Host>, p: u32, n: u32| {
            let s = rs(&mut c, p, n);
            c.data_mut().logs.push(s);
        })
        .unwrap();
        l.func_wrap("mc", "subscribe", |mut c: Caller<'_, Host>, m: u32| c.data_mut().sub |= m).unwrap();
        l.func_wrap(
            "mc",
            "hud_text",
            |mut c: Caller<'_, Host>, x: f32, y: f32, argb: u32, sh: u32, p: u32, n: u32| -> f32 {
                let s = rs(&mut c, p, n);
                let w = s.chars().count() as f32 * 6.0;
                c.data_mut().texts.push((x, y, argb, sh, s));
                w
            },
        )
        .unwrap();
        l.func_wrap("mc", "hud_rect", |mut c: Caller<'_, Host>, a: f32, b: f32, d: f32, e: f32, argb: u32| {
            c.data_mut().rects.push((a, b, d, e, argb));
        })
        .unwrap();
        l.func_wrap("mc", "text_width", |mut c: Caller<'_, Host>, p: u32, n: u32| -> f32 {
            rs(&mut c, p, n).chars().count() as f32 * 6.0
        })
        .unwrap();
        l.func_wrap("mc", "player", |mut c: Caller<'_, Host>, p: u32, n: u32| -> u32 {
            let mut d = c.data().player.clone(); d.resize(64, 0);
            let k = (n as usize).min(64);
            let m = mem(&mut c);
            m.write(&mut c, p as usize, &d[..k]).unwrap();
            k as u32
        })
        .unwrap();
        l.func_wrap("mc", "client", |mut c: Caller<'_, Host>, p: u32, n: u32| -> u32 {
            let d = c.data().client;
            let k = (n as usize).min(32);
            let m = mem(&mut c);
            m.write(&mut c, p as usize, &d[..k]).unwrap();
            k as u32
        })
        .unwrap();
        l.func_wrap("mc", "key_register", |mut c: Caller<'_, Host>, _: u32, _: u32, code: i32| -> u32 {
            c.data_mut().key_codes.push(code);
            c.data().key_codes.len() as u32
        })
        .unwrap();
        l.func_wrap("mc", "key_down", |c: Caller<'_, Host>, id: u32| -> u32 {
            let h = c.data();
            h.key_codes.get(id as usize - 1).is_some_and(|k| h.pressed.contains(k)) as u32
        })
        .unwrap();
        l.func_wrap("mc", "chat_show", |mut c: Caller<'_, Host>, p: u32, n: u32| {
            let s = rs(&mut c, p, n);
            c.data_mut().chat.push(s);
        })
        .unwrap();
        l.func_wrap("mc", "chat_send", |_: Caller<'_, Host>, _: u32, _: u32| {}).unwrap();
        l.func_wrap(
            "mc",
            "config_get",
            |mut c: Caller<'_, Host>, kp: u32, kn: u32, op: u32, on: u32| -> i32 {
                let k = rs(&mut c, kp, kn);
                let Some(v) = c.data().cfg.get(&k).cloned() else { return -1 };
                let b = v.as_bytes();
                let n = b.len().min(on as usize);
                let m = mem(&mut c);
                m.write(&mut c, op as usize, &b[..n]).unwrap();
                n as i32
            },
        )
        .unwrap();
        l.func_wrap("mc", "config_set", |mut c: Caller<'_, Host>, kp: u32, kn: u32, vp: u32, vn: u32| {
            let (k, v) = (rs(&mut c, kp, kn), rs(&mut c, vp, vn));
            c.data_mut().cfg.insert(k, v);
        })
        .unwrap();
        l.func_wrap("mc", "now_ms", |c: Caller<'_, Host>| -> u64 { c.data().now }).unwrap();
        v2(&mut l);
        v3(&mut l);
        v4(&mut l);
        l
    }

    /// v2 out 버퍼 규약: 모자라면 필요한 바이트 수의 음수.
    fn out(c: &mut Caller<'_, Host>, p: u32, n: u32, b: &[u8]) -> i32 {
        if b.len() > n as usize {
            return -(b.len() as i32);
        }
        let m = mem(c);
        m.write(&mut *c, p as usize, b).unwrap();
        b.len() as i32
    }
    fn count(c: &mut Caller<'_, Host>, name: &'static str) {
        *c.data_mut().reads.entry(name).or_default() += 1;
    }

    fn v2(l: &mut Linker<Host>) {
        l.func_wrap("mc", "inventory", |mut c: Caller<'_, Host>, p: u32, n: u32| -> i32 {
            count(&mut c, "inventory");
            let mut b = c.data().inventory.clone();
            b.resize(45 * 8, 0);
            out(&mut c, p, n, &b)
        })
        .unwrap();
        l.func_wrap("mc", "effects", |mut c: Caller<'_, Host>, p: u32, n: u32| -> i32 {
            count(&mut c, "effects");
            let b = c.data().effects.clone();
            out(&mut c, p, n, &b)
        })
        .unwrap();
        l.func_wrap("mc", "scoreboard", |mut c: Caller<'_, Host>, p: u32, n: u32| -> i32 {
            count(&mut c, "scoreboard");
            let b = c.data().scoreboard.clone();
            out(&mut c, p, n, b.as_bytes())
        })
        .unwrap();
        l.func_wrap("mc", "tab", |mut c: Caller<'_, Host>, p: u32, n: u32| -> i32 {
            count(&mut c, "tab");
            let b = c.data().tab.clone();
            out(&mut c, p, n, b.as_bytes())
        })
        .unwrap();
        l.func_wrap("mc", "block", |mut c: Caller<'_, Host>, x: i32, y: i32, z: i32| -> i32 {
            count(&mut c, "block");
            c.data().block.map_or(-1, |f| f(x, y, z))
        })
        .unwrap();
        l.func_wrap(
            "mc",
            "blocks",
            |mut c: Caller<'_, Host>, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, p: u32, n: u32| -> i32 {
                count(&mut c, "blocks");
                let f = c.data().block;
                let mut b = Vec::new();
                for y in y0..=y1 {
                    for z in z0..=z1 {
                        for x in x0..=x1 {
                            b.extend_from_slice(&(f.map_or(0, |f| f(x, y, z).max(0)) as u16).to_le_bytes());
                        }
                    }
                }
                out(&mut c, p, n, &b)
            },
        )
        .unwrap();
        l.func_wrap("mc", "height", |mut c: Caller<'_, Host>, x: i32, z: i32| -> i32 {
            count(&mut c, "height");
            c.data().height.map_or(-1, |f| f(x, z))
        })
        .unwrap();
        l.func_wrap("mc", "entities", |mut c: Caller<'_, Host>, p: u32, n: u32| -> i32 {
            count(&mut c, "entities");
            let b = c.data().entities.clone();
            out(&mut c, p, n, &b)
        })
        .unwrap();
        l.func_wrap("mc", "self_id", |mut c: Caller<'_, Host>| -> i32 {
            count(&mut c, "self_id");
            // 시험 창구: 엔티티 목록 첫 칸을 「나」로 본다 (with_me 가 ME 를 맨 앞에 넣는다)
            let e = &c.data().entities;
            if e.len() < 4 { -1 } else { i32::from_le_bytes([e[0], e[1], e[2], e[3]]) }
        })
        .unwrap();
        l.func_wrap("mc", "entity_name", |mut c: Caller<'_, Host>, id: i32, p: u32, n: u32| -> i32 {
            count(&mut c, "entity_name");
            let Some(s) = c.data().names.get(&id).cloned() else { return -1 };
            out(&mut c, p, n, s.as_bytes())
        })
        .unwrap();
        l.func_wrap("mc", "entity_equip", |mut c: Caller<'_, Host>, id: i32, p: u32, n: u32| -> i32 {
            count(&mut c, "entity_equip");
            let mut b = c.data().equip.get(&id).cloned().unwrap_or_default();
            b.resize(40, 0);
            out(&mut c, p, n, &b)
        })
        .unwrap();
        l.func_wrap(
            "mc",
            "hud_item",
            |mut c: Caller<'_, Host>, x: i32, y: i32, id: i32, d: i32, n: i32, e: i32| c.data_mut().items.push((x, y, id, d, n, e)),
        )
        .unwrap();
        l.func_wrap("mc", "image_load", |mut c: Caller<'_, Host>, p: u32, n: u32| -> i32 {
            let b = rd(&mut c, p, n);
            if c.data().image_loads.len() >= 16 || !b.starts_with(b"\x89PNG\r\n\x1a\n") {
                return -1;
            }
            c.data_mut().image_loads.push(b);
            c.data().image_loads.len() as i32 - 1
        })
        .unwrap();
        l.func_wrap(
            "mc",
            "hud_image",
            |mut c: Caller<'_, Host>, h: i32, x: i32, y: i32, w: i32, hh: i32, u0: f32, v0: f32, u1: f32, v1: f32, argb: u32| {
                c.data_mut().images.push((h, x, y, w, hh, [u0, v0, u1, v1], argb))
            },
        )
        .unwrap();
        l.func_wrap(
            "mc",
            "world_line",
            |mut c: Caller<'_, Host>, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: u32, _: f32| c.data_mut().world_shapes += 1,
        )
        .unwrap();
        l.func_wrap(
            "mc",
            "world_box",
            |mut c: Caller<'_, Host>, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: u32| c.data_mut().world_shapes += 1,
        )
        .unwrap();
        l.func_wrap("mc", "world_text", |mut c: Caller<'_, Host>, x: f64, y: f64, z: f64, argb: u32, p: u32, n: u32| {
            let s = rs(&mut c, p, n);
            c.data_mut().world_texts.push((x, y, z, argb, s));
        })
        .unwrap();
        l.func_wrap("mc", "sound_play", |mut c: Caller<'_, Host>, p: u32, n: u32, _: f32, _: f32| {
            let s = rs(&mut c, p, n);
            c.data_mut().sounds.push(s);
        })
        .unwrap();
        l.func_wrap("mc", "set_zoom", |mut c: Caller<'_, Host>, m: f32| c.data_mut().zoom.push(m)).unwrap();
        l.func_wrap("mc", "set_hold", |mut c: Caller<'_, Host>, k: i32, on: i32| c.data_mut().holds.push((k, on))).unwrap();
        l.func_wrap("mc", "freelook", |mut c: Caller<'_, Host>, on: i32| c.data_mut().freelook.push(on)).unwrap();
        l.func_wrap("mc", "action", |mut c: Caller<'_, Host>, k: i32, a: i32| -> i32 {
            let h = c.data_mut();
            let ok = h.in_key_down && !h.action_used && (0..=3).contains(&k) && (k != 0 || (0..=8).contains(&a));
            if ok {
                h.action_used = true;
            }
            let r = if ok { 1 } else { -1 };
            h.actions.push((k, a, h.in_key_down, r));
            r
        })
        .unwrap();
        l.func_wrap("mc", "channel_send", |_: Caller<'_, Host>, _: u32, _: u32, _: u32, _: u32| {}).unwrap();
        l.func_wrap("mc", "screen_open", |mut c: Caller<'_, Host>, id: u32| {
            if c.data().may_open {
                c.data_mut().screen_opens.push(id);
            }
        }).unwrap();
        l.func_wrap("mc", "ui_button", |mut c: Caller<'_, Host>, _: i32, _: i32, _: i32, _: i32, p: u32, n: u32| -> i32 {
            let s = rs(&mut c, p, n);
            let hov = c.data().hover_label.as_deref() == Some(s.as_str());
            c.data_mut().buttons.push(s);
            hov as i32
        })
        .unwrap();
        l.func_wrap(
            "mc",
            "ui_slider",
            |mut c: Caller<'_, Host>, _: i32, _: i32, _: i32, _: i32, p: u32, n: u32, v: f32| -> f32 {
                let s = rs(&mut c, p, n);
                c.data_mut().sliders.push((s, v));
                c.data().slider_ret.unwrap_or(v)
            },
        )
        .unwrap();
    }

    /// v3 가짜 import — docs/lanes/mods-v3-abi.md §2 의 11개 + 모드끼리(잠정) 3개. 전부 기록만 한다.
    fn v3(l: &mut Linker<Host>) {
        l.func_wrap("mc", "pose_set", |mut c: Caller<'_, Host>, b: i32, rx: f32, ry: f32, rz: f32, px: f32, py: f32, pz: f32| -> i32 {
            // claude/mods-v3-model src/mods/host.rs pose_set 과 같은 순서
            if !c.data().in_pose {
                c.data_mut().pose_set_outside += 1;
                return -1;
            }
            c.data_mut().pose_calls += 1;
            let v = [rx, ry, rz, px, py, pz];
            if c.data().pose_calls > 12 || !(0..=12).contains(&b) || (!c.data().pose_player && b > 5) || v.iter().any(|x| !x.is_finite()) {
                c.data_mut().rejected.push("pose_set");
                return -1;
            }
            c.data_mut().pose_sets.push((b, v));
            0
        })
        .unwrap();
        l.func_wrap("mc", "model_load", |mut c: Caller<'_, Host>, p: u32, n: u32, _tex: i32| -> i32 {
            let j = rs(&mut c, p, n);
            // ModelFileV1 최소 확인: v=1, tex, cubes, 큐브 수·크기 한도
            let cubes = j.matches("\"from\"").count();
            if n as usize > 256 * 1024 || !j.contains("\"v\":1") || !j.contains("\"tex\"") || cubes == 0 || cubes > 2048 {
                return -1;
            }
            c.data_mut().models.push(j);
            c.data().models.len() as i32 - 1
        })
        .unwrap();
        l.func_wrap("mc", "res_image", |mut c: Caller<'_, Host>, p: u32, n: u32| -> i32 {
            let name = rs(&mut c, p, n);
            c.data_mut().res_opens.push(name.clone());
            let Some(b) = c.data().res.iter().find(|x| x.0 == name && name.ends_with(".png")).map(|x| x.1.clone()) else { return -1 };
            if c.data().image_loads.len() >= 16 {
                return -1;
            }
            c.data_mut().image_loads.push(b);
            c.data().image_loads.len() as i32 - 1
        })
        .unwrap();
        l.func_wrap("mc", "res_model", |mut c: Caller<'_, Host>, p: u32, n: u32, tex: i32| -> i32 {
            let name = rs(&mut c, p, n);
            c.data_mut().res_opens.push(name.clone());
            let Some(b) = c.data().res.iter().find(|x| x.0 == name && name.ends_with(".json")).map(|x| x.1.clone()) else { return -1 };
            if tex < 0 || tex as usize >= c.data().image_loads.len() {
                return -1;
            }
            let j = String::from_utf8(b).unwrap();
            if !j.contains("\"v\":1") || !j.contains("\"tex\"") {
                return -1;
            }
            c.data_mut().models.push(j);
            c.data().models.len() as i32 - 1
        })
        .unwrap();
        l.func_wrap("mc", "model_free", |mut c: Caller<'_, Host>, h: i32| c.data_mut().model_frees.push(h)).unwrap();
        l.func_wrap(
            "mc",
            "attach",
            |mut c: Caller<'_, Host>, e: i32, b: i32, m: i32, ox: f32, oy: f32, oz: f32, rx: f32, ry: f32, rz: f32, sc: f32| -> i32 {
                // A3: 뼈 0..=12, 살아 있는 모델, 유한한 값, 동시 256 (배율은 호스트가 0.1..=4 로 자름)
                let live = c.data().attaches.len() - c.data().detaches.len();
                let all = [ox, oy, oz, rx, ry, rz, sc];
                if !(0..=12).contains(&b) || m < 0 || m as usize >= c.data().models.len() || all.iter().any(|x| !x.is_finite()) || live >= 256 {
                    c.data_mut().rejected.push("attach");
                    return -1;
                }
                c.data_mut().attaches.push((e, b, m, all));
                c.data().attaches.len() as i32 - 1
            },
        )
        .unwrap();
        l.func_wrap("mc", "detach", |mut c: Caller<'_, Host>, h: i32| c.data_mut().detaches.push(h)).unwrap();
        l.func_wrap("mc", "skin_override", |mut c: Caller<'_, Host>, k: i32, t: i32| -> i32 {
            c.data_mut().skins.push((k, t));
            if !(0..2).contains(&k) || t < -1 {
                c.data_mut().rejected.push("skin_override");
                return -1;
            }
            0
        })
        .unwrap();
        l.func_wrap("mc", "entity_model", |mut c: Caller<'_, Host>, k: i32, m: i32| -> i32 {
            c.data_mut().entity_models.push((k, m));
            if k < 0 || (m != -1 && (m < 0 || m as usize >= c.data().models.len())) {
                c.data_mut().rejected.push("entity_model");
                return -1;
            }
            0
        })
        .unwrap();
        l.func_wrap("mc", "camera_set", |mut c: Caller<'_, Host>, m: i32, ox: f32, oy: f32, oz: f32, sh: f32| -> i32 {
            c.data_mut().cams.push((m, [ox, oy, oz, sh]));
            // A3 §8: mode 0 만 받는다 (1 따라가기·2 운전석은 게임에 없어서 -1)
            if m != 0 || [ox, oy, oz, sh].iter().any(|x| !x.is_finite()) {
                c.data_mut().rejected.push("camera_set");
                return -1;
            }
            0
        })
        .unwrap();
        l.func_wrap("mc", "sound_loop", |mut c: Caller<'_, Host>, p: u32, n: u32, e: i32, v: f32, pi: f32| -> i32 {
            let s = rs(&mut c, p, n);
            // A3: 이름 규칙 (v2 sound_play 와 같음)
            let ok = !s.trim().is_empty() && s.trim().chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | ':' | '-' | '/'));
            c.data_mut().loops.push((s, e, v, pi));
            if !ok {
                c.data_mut().rejected.push("sound_loop");
                return -1;
            }
            0
        })
        .unwrap();
        l.func_wrap("mc", "sound_loop_stop", |mut c: Caller<'_, Host>, h: i32| c.data_mut().loop_stops.push(h)).unwrap();
        l.func_wrap("mc", "emote_play", |mut c: Caller<'_, Host>, id: i32| -> i32 {
            c.data_mut().emotes.push(id);
            if (0..16).contains(&id) { 0 } else { -1 }
        })
        .unwrap();
        // 모드끼리 — B3 protocol §7 (claude/mods-v3-content src/mods/host.rs 의 검사 그대로)
        let name_ok = |s: &str| !s.is_empty() && s.len() <= 64 && s.chars().all(|c| !c.is_control() && !c.is_whitespace());
        l.func_wrap("mc", "export_fn", move |mut c: Caller<'_, Host>, p: u32, n: u32| -> i32 {
            let s = rs(&mut c, p, n);
            if !name_ok(&s) || c.data().exports.len() >= 32 {
                return -1;
            }
            if !c.data().exports.contains(&s) {
                c.data_mut().exports.push(s);
            }
            0
        })
        .unwrap();
        l.func_wrap("mc", "mod_reply", |mut c: Caller<'_, Host>, p: u32, n: u32| {
            let b = rd(&mut c, p, n);
            if b.len() <= 16 * 1024 {
                c.data_mut().replies.push(b);
            }
        })
        .unwrap();
        l.func_wrap(
            "mc",
            "call_mod",
            move |mut c: Caller<'_, Host>, mp: u32, ml: u32, fp: u32, fl: u32, dp: u32, dl: u32| -> i32 {
                let (id, name, data) = (rs(&mut c, mp, ml), rs(&mut c, fp, fl), rd(&mut c, dp, dl));
                if data.len() > 16 * 1024 || !name_ok(&name) || c.data().calls.len() >= 16 {
                    return -1;
                }
                c.data_mut().calls.push((id, name, data));
                c.data_mut().ticket += 1;
                c.data().ticket as i32
            },
        )
        .unwrap();
        l.func_wrap("mc", "veh_key_bind", |c: Caller<'_, Host>, key: u32, bit: u32| -> u32 {
            (bit <= 15 && key as usize <= c.data().key_codes.len()) as u32
        })
        .unwrap();
    }

    /// v4-core `mc_fx` — 호스트 src/mods/fx.rs 의 검사(이름은 S2A 이름표 일부·개수 1..=64·좌표 유한·묶음 .ogg)를 흉내
    fn v4(l: &mut Linker<Host>) {
        const NAMES: [&str; 12] = ["flame", "crit", "magicCrit", "reddust", "spell", "portal", "heart", "smoke", "cloud", "note", "fireworksSpark", "enchantmenttable"];
        let fin = |v: [f64; 3]| v.iter().all(|x| x.is_finite());
        l.func_wrap("mc_fx", "particle", move |mut c: Caller<'_, Host>, np: u32, nl: u32, x: f64, y: f64, z: f64, _vx: f32, _vy: f32, _vz: f32, n: i32, _sp: f32| -> i32 {
            let name = rs(&mut c, np, nl);
            if !NAMES.contains(&name.as_str()) || !(1..=64).contains(&n) || !fin([x, y, z]) {
                return -1;
            }
            c.data_mut().fx_particles.push((name, [x, y, z], n, 0, 0));
            n
        })
        .unwrap();
        l.func_wrap("mc_fx", "particle_ex", move |mut c: Caller<'_, Host>, np: u32, nl: u32, x: f64, y: f64, z: f64, _vx: f32, _vy: f32, _vz: f32, argb: u32, _sc: f32, life: i32| -> i32 {
            let name = rs(&mut c, np, nl);
            if !NAMES.contains(&name.as_str()) || !fin([x, y, z]) {
                return -1;
            }
            c.data_mut().fx_particles.push((name, [x, y, z], 1, argb, life));
            0
        })
        .unwrap();
        l.func_wrap("mc_fx", "sound", move |mut c: Caller<'_, Host>, np: u32, nl: u32, x: f64, y: f64, z: f64, vol: f32, pitch: f32, flags: u32| -> i32 {
            let name = rs(&mut c, np, nl);
            let have = c.data().res.iter().any(|(n, b)| *n == name && b.starts_with(b"OggS"));
            if !name.ends_with(".ogg") || !have || (flags & 1 == 0 && !fin([x, y, z])) {
                return -1;
            }
            c.data_mut().fx_sounds.push((name, flags & 1 == 0, vol, pitch));
            0
        })
        .unwrap();
        l.func_wrap("mc_fx", "beam", move |mut c: Caller<'_, Host>, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, argb: u32, _w: f32, ticks: i32| -> i32 {
            if !fin([x0, y0, z0]) || !fin([x1, y1, z1]) || ticks <= 0 {
                return -1;
            }
            c.data_mut().fx_beams.push(([x0, y0, z0], [x1, y1, z1], argb, ticks));
            0
        })
        .unwrap();
        l.func_wrap("mc_fx", "screen_tint", |mut c: Caller<'_, Host>, argb: u32, ticks: i32| -> i32 {
            c.data_mut().fx_tints.push((argb, ticks));
            0
        })
        .unwrap();
        l.func_wrap("mc_fx", "shake", |mut c: Caller<'_, Host>, s: f32, ticks: i32| -> i32 {
            c.data_mut().fx_shakes.push((s, ticks));
            0
        })
        .unwrap();
        // ---- v4 렌더 (mc_render)
        const PASSES: [&str; 7] = ["bloom", "vignette", "lut", "fog", "water", "dyn_light", "shadow"];
        const UNIFORMS: [&str; 17] = [
            "bloom_strength", "bloom_threshold", "bloom_knee", "vignette_strength", "vignette_softness", "lut_mix", "saturation",
            "contrast", "brightness", "fog_strength", "fog_start", "fog_end", "water_strength", "water_level", "water_ripple",
            "light_strength", "shadow_strength",
        ];
        l.func_wrap("mc_render", "post_pass", |mut c: Caller<'_, Host>, p: u32, n: u32, on: i32| -> i32 {
            let name = rs(&mut c, p, n);
            if !PASSES.contains(&name.as_str()) {
                return -1;
            }
            c.data_mut().render_passes.push((name, on != 0));
            0
        })
        .unwrap();
        l.func_wrap("mc_render", "post_uniform", |mut c: Caller<'_, Host>, p: u32, n: u32, v: f32| -> i32 {
            let name = rs(&mut c, p, n);
            if !UNIFORMS.contains(&name.as_str()) || !v.is_finite() {
                return -1;
            }
            c.data_mut().render_uniforms.push((name, v));
            0
        })
        .unwrap();
        l.func_wrap("mc_render", "post_enabled", |c: Caller<'_, Host>| -> i32 {
            c.data().render_passes.iter().any(|x| x.1) as i32
        })
        .unwrap();
        l.func_wrap("mc_render", "block_model_override", |mut c: Caller<'_, Host>, id: i32, meta: i32, _mp: u32, ml: u32, tp: u32, tl: u32| -> i32 {
            if !(0..=255).contains(&id) || !(-1..=15).contains(&meta) || ml == 0 {
                return -1;
            }
            let tex = rs(&mut c, tp, tl);
            c.data_mut().render_blocks.push((id, meta, tex));
            0
        })
        .unwrap();
        l.func_wrap("mc_render", "entity_model_override", |mut c: Caller<'_, Host>, kind: i32, _mp: u32, ml: u32, tex: i32| -> i32 {
            if !(kind == -1 || (0..=255).contains(&kind) || (1000..=1255).contains(&kind)) || ml == 0 || tex < 0 {
                return -1;
            }
            c.data_mut().render_ents.push((kind, tex));
            0
        })
        .unwrap();
        l.func_wrap("mc_render", "entity_anim_override", |mut c: Caller<'_, Host>, kind: i32, anim: i32| -> i32 {
            if !(kind == -1 || (0..=255).contains(&kind) || (1000..=1255).contains(&kind)) || anim < 0 {
                return -1;
            }
            c.data_mut().render_anims.push((kind, anim));
            0
        })
        .unwrap();
        l.func_wrap("mc_render", "dyn_light", move |mut c: Caller<'_, Host>, x: f64, y: f64, z: f64, argb: u32, radius: f32, ticks: i32| -> i32 {
            if !fin([x, y, z]) || !(0.1..=32.0).contains(&radius) || !(1..=200).contains(&ticks) {
                return -1;
            }
            c.data_mut().render_lights.push(([x, y, z], argb, radius, ticks));
            0
        })
        .unwrap();
    }

    fn path(n: &str) -> String {
        // mod_api_demo 는 한 폴더에 크레이트 둘
        let dir = match n {
            "mod_api_provider" => "mod_api_demo/provider",
            "mod_api_consumer" => "mod_api_demo/consumer",
            _ => n,
        };
        format!("{}/../../mods-examples/{dir}/target/wasm32-unknown-unknown/release/{n}.wasm", env!("CARGO_MANIFEST_DIR"))
    }

    fn load(n: &str, host: Host) -> Result<(Store<Host>, Instance, Vec<u8>)> {
        let bytes = std::fs::read(path(n)).map_err(|e| anyhow!("{} 먼저 빌드하세요: {e}", path(n)))?;
        assert!(bytes.len() < 150 * 1024, "{n}: {} bytes", bytes.len());
        let e = Engine::default();
        let m = Module::new(&e, &bytes)?;
        let mut host = host;
        host.res = custom_section(&bytes, "mc189-res").map(|b| res_parse(&b)).unwrap_or_default();
        let mut s = Store::new(&e, host);
        let inst = linker(&e).instantiate(&mut s, &m)?;
        Ok((s, inst, bytes))
    }

    /// 커스텀 섹션 `name` 내용.
    /// claude/mods-v3-model src/mods/res.rs parse_body 와 같은 검사 (이름 규칙·PNG 한 변 512·중복·남는 바이트)
    fn res_parse(b: &[u8]) -> Vec<(String, Vec<u8>)> {
        let u32_at = |p: usize| u32::from_le_bytes(b[p..p + 4].try_into().unwrap()) as usize;
        let n = u32_at(0);
        assert!(n <= 64 && b.len() <= 8 << 20);
        let mut p = 4;
        let mut out: Vec<(String, Vec<u8>)> = Vec::new();
        for _ in 0..n {
            let nl = b[p] as usize;
            let name = std::str::from_utf8(&b[p + 1..p + 1 + nl]).unwrap().to_string();
            p += 1 + nl;
            let len = u32_at(p);
            p += 4;
            let data = b[p..p + len].to_vec();
            p += len;
            assert!(mc189_mod_sdk::res::valid_name(&name), "{name}");
            assert!(!out.iter().any(|x| x.0 == name), "{name} 두 번");
            if name.ends_with(".ogg") {
                assert!(data.starts_with(b"OggS"), "{name}: Ogg 머리");
            }
            if name.ends_with(".png") {
                assert!(data.starts_with(b"\x89PNG\r\n\x1a\n") && &data[12..16] == b"IHDR", "{name}");
                let be = |o: usize| u32::from_be_bytes(data[o..o + 4].try_into().unwrap());
                assert!((1..=512).contains(&be(16)) && (1..=512).contains(&be(20)), "{name}");
            }
            out.push((name, data));
        }
        assert_eq!(p, b.len(), "묶음 끝에 남는 바이트");
        out
    }

    fn custom_section(w: &[u8], name: &str) -> Option<Vec<u8>> {
        fn leb(w: &[u8], i: &mut usize) -> usize {
            let (mut r, mut sh) = (0usize, 0);
            loop {
                let b = w[*i];
                *i += 1;
                r |= ((b & 0x7f) as usize) << sh;
                sh += 7;
                if b & 0x80 == 0 {
                    return r;
                }
            }
        }
        let mut i = 8;
        while i < w.len() {
            let id = w[i];
            i += 1;
            let sz = leb(w, &mut i);
            let end = i + sz;
            if id == 0 {
                let mut j = i;
                let nl = leb(w, &mut j);
                if &w[j..j + nl] == name.as_bytes() {
                    return Some(w[j + nl..end].to_vec());
                }
            }
            i = end;
        }
        None
    }

    fn send_event(s: &mut Store<Host>, i: &Instance, kind: u32, data: &[u8]) -> u32 {
        let alloc = i.get_typed_func::<u32, u32>(&mut *s, "mc_alloc").unwrap();
        let p = alloc.call(&mut *s, data.len() as u32).unwrap();
        i.get_memory(&mut *s, "memory").unwrap().write(&mut *s, p as usize, data).unwrap();
        i.get_typed_func::<(u32, u32, u32), u32>(&mut *s, "mc_event").unwrap().call(&mut *s, (kind, p, data.len() as u32)).unwrap()
    }

    fn json_field(j: &str, k: &str) -> String {
        let pat = format!("\"{k}\":\"");
        let a = j.find(&pat).unwrap() + pat.len();
        j[a..a + j[a..].find('"').unwrap()].to_string()
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn 공통_abi와_커스텀섹션() {
        for (n, name) in [("fps_cps", "FPS/CPS"), ("keystrokes", "Keystrokes"), ("chat_time", "Chat Time")] {
            let (mut s, i, bytes) = load(n, Host::default()).unwrap();
            let abi = i.get_typed_func::<(), u32>(&mut s, "mc_abi").unwrap().call(&mut s, ()).unwrap();
            assert_eq!(abi, 1);
            for f in ["mc_init", "mc_tick", "mc_shutdown"] {
                i.get_typed_func::<(), ()>(&mut s, f).unwrap();
            }
            i.get_typed_func::<(f32, u32, u32), ()>(&mut s, "mc_hud").unwrap();
            let j = String::from_utf8(custom_section(&bytes, "mc189-mod").expect("mc189-mod 섹션")).unwrap();
            assert_eq!(json_field(&j, "id"), n);
            assert_eq!(json_field(&j, "name"), name);
            assert_eq!(json_field(&j, "version"), "1.0.0");
            assert!(j.contains("\"authors\":[\"shino\"]"), "{j}");
            println!("{n}: {} bytes, {j}", bytes.len());
        }
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn fps_cps_가_hud_글을_그린다() {
        let mut h = Host::default();
        h.client[0..4].copy_from_slice(&144u32.to_le_bytes());
        h.client[4..8].copy_from_slice(&7u32.to_le_bytes());
        h.client[8..12].copy_from_slice(&3u32.to_le_bytes());
        let (mut s, i, bytes) = load("fps_cps", h).unwrap();
        // HUD 배치 편집 조각 이름표 (커스텀 섹션 mc189-hud)
        let hj = String::from_utf8(custom_section(&bytes, "mc189-hud").expect("mc189-hud 섹션")).unwrap();
        assert_eq!(hj, r#"{"parts":[{"id":"fps","name":"FPS"},{"id":"cps","name":"CPS"}]}"#);
        i.get_typed_func::<(), ()>(&mut s, "mc_init").unwrap().call(&mut s, ()).unwrap();
        assert_eq!(s.data().sub, 1 << 1);
        i.get_typed_func::<(f32, u32, u32), ()>(&mut s, "mc_hud").unwrap().call(&mut s, (0.5, 320, 240)).unwrap();
        let t = &s.data().texts;
        assert_eq!(t.len(), 2);
        assert_eq!(t[0], (2.0, 2.0, 0xFFFF_FFFF, 1, "FPS: 144".to_string()));
        assert_eq!(t[1].4, "CPS: 7 | 3");
        // 조각 표지 두 개 (FPS·CPS) — 투명·넓이 0 사각형
        let marks: Vec<u32> = s.data().rects.iter().filter(|r| r.0 == -32768.0 && r.2 == -32768.0).map(|r| r.4).collect();
        assert_eq!(marks, vec![0x006D_7000, 0x006D_7001]);
    }

    #[test]
    fn keystrokes_는_눌린_칸만_밝다() {
        let (mut s, i, _) = load("keystrokes", Host::default()).unwrap();
        i.get_typed_func::<(), ()>(&mut s, "mc_init").unwrap().call(&mut s, ()).unwrap();
        assert_eq!(s.data().sub, (1 << 1) | (1 << 3));
        let mut ev = 17i32.to_le_bytes().to_vec();
        ev.push(1);
        assert_eq!(send_event(&mut s, &i, 3, &ev), 0);
        i.get_typed_func::<(f32, u32, u32), ()>(&mut s, "mc_hud").unwrap().call(&mut s, (0.0, 320, 240)).unwrap();
        // HUD 조각 표지(투명·넓이 0, hud::part)는 칸이 아니다
        let r: Vec<_> = s.data().rects.iter().copied().filter(|x| x.4 & 0xFFFF_FF00 != 0x006D_7000).collect();
        assert_eq!(s.data().rects.len() - r.len(), 1, "조각 표지 하나 (키 입력)");
        assert_eq!(r.len(), 7); // W A S D LMB RMB 스페이스
        let lit: Vec<usize> = r.iter().enumerate().filter(|(_, x)| x.4 == 0xB0FF_FFFF).map(|(k, _)| k).collect();
        assert_eq!(lit, vec![0], "W 칸만 밝아야 함: {r:?}");
        // W 를 뗀다 → 모두 어두움
        let mut ev = 17i32.to_le_bytes().to_vec();
        ev.push(0);
        send_event(&mut s, &i, 3, &ev);
        s.data_mut().rects.clear();
        i.get_typed_func::<(f32, u32, u32), ()>(&mut s, "mc_hud").unwrap().call(&mut s, (0.0, 320, 240)).unwrap();
        assert!(s.data().rects.iter().filter(|x| x.4 & 0xFFFF_FF00 != 0x006D_7000).all(|x| x.4 == 0x6000_0000));
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn chat_time_은_취소하고_시각을_붙여_다시_보여준다() {
        let mut h = Host::default();
        h.now = 1_700_000_000_000; // 2023-11-14 22:13:20 UTC
        let (mut s, i, _) = load("chat_time", h).unwrap();
        i.get_typed_func::<(), ()>(&mut s, "mc_init").unwrap().call(&mut s, ()).unwrap();
        assert_eq!(s.data().sub, 1 << 2);
        let r = send_event(&mut s, &i, 2, "안녕 hello".as_bytes());
        assert_eq!(r & 1, 1, "취소 비트");
        assert_eq!(s.data().chat, vec!["§7[22:13] §r안녕 hello".to_string()]);
        // 모르는 이벤트 종류는 무시
        assert_eq!(send_event(&mut s, &i, 99, b"x"), 0);
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn chat_time_은_utc_오프셋_설정을_따른다() {
        let mut h = Host::default();
        h.now = 1_700_000_000_000;
        h.cfg.insert("utc_offset_minutes".into(), "540".into());
        let (mut s, i, _) = load("chat_time", h).unwrap();
        i.get_typed_func::<(), ()>(&mut s, "mc_init").unwrap().call(&mut s, ()).unwrap();
        send_event(&mut s, &i, 2, b"hi");
        assert_eq!(s.data().chat, vec!["§7[07:13] §rhi".to_string()]);
    }

    // ======================== v2 ========================

    const V1: [&str; 3] = ["fps_cps", "keystrokes", "chat_time"];
    const V2: [&str; 8] =
        ["combat_keys", "health_tags", "armor_hud", "potion_hud", "minimap", "bedwars_hud", "zoom_sprint", "settings_demo"];
    const V1_IMPORTS: [&str; 14] = [
        "log", "subscribe", "hud_text", "hud_rect", "text_width", "player", "client", "key_register", "key_down",
        "chat_show", "chat_send", "config_get", "config_set", "now_ms",
    ];

    fn init(s: &mut Store<Host>, i: &Instance) {
        i.get_typed_func::<(), ()>(&mut *s, "mc_init").unwrap().call(&mut *s, ()).unwrap();
    }
    fn tick(s: &mut Store<Host>, i: &Instance) {
        s.data_mut().may_open = false;
        i.get_typed_func::<(), ()>(&mut *s, "mc_tick").unwrap().call(&mut *s, ()).unwrap();
    }
    fn hud(s: &mut Store<Host>, i: &Instance, gw: u32, gh: u32) {
        i.get_typed_func::<(f32, u32, u32), ()>(&mut *s, "mc_hud").unwrap().call(&mut *s, (0.0, gw, gh)).unwrap();
    }
    fn world(s: &mut Store<Host>, i: &Instance) {
        i.get_typed_func::<f32, ()>(&mut *s, "mc_world").unwrap().call(&mut *s, 0.5).unwrap();
    }
    /// 진짜 키 이벤트 (kind 3). 누름 처리 동안만 호스트가 action 을 1회 허락한다.
    fn key(s: &mut Store<Host>, i: &Instance, code: i32, down: bool) {
        if down {
            s.data_mut().pressed.insert(code);
        } else {
            s.data_mut().pressed.remove(&code);
        }
        s.data_mut().in_key_down = down;
        s.data_mut().may_open = down;
        s.data_mut().action_used = false;
        let mut ev = code.to_le_bytes().to_vec();
        ev.push(down as u8);
        send_event(s, i, 3, &ev);
        s.data_mut().in_key_down = false;
        s.data_mut().may_open = false;
    }
    fn item(id: i16, count: u8, ench: u8, damage: i16, max: i16) -> [u8; 8] {
        let mut b = [0u8; 8];
        b[0..2].copy_from_slice(&id.to_le_bytes());
        b[2] = count;
        b[3] = ench;
        b[4..6].copy_from_slice(&damage.to_le_bytes());
        b[6..8].copy_from_slice(&max.to_le_bytes());
        b
    }
    fn inv_with(slots: &[(usize, [u8; 8])]) -> Vec<u8> {
        let mut v = vec![0u8; 45 * 8];
        for (k, b) in slots {
            v[k * 8..k * 8 + 8].copy_from_slice(b);
        }
        v
    }
    fn player_at(x: f64, y: f64, z: f64, held: i16) -> Vec<u8> {
        let mut p = vec![0u8; 64];
        p[0..8].copy_from_slice(&x.to_le_bytes());
        p[8..16].copy_from_slice(&y.to_le_bytes());
        p[16..24].copy_from_slice(&z.to_le_bytes());
        p[56..58].copy_from_slice(&held.to_le_bytes());
        p
    }
    #[allow(clippy::too_many_arguments)]
    fn entity(id: i32, kind: u16, flags: u16, x: f64, y: f64, z: f64, health: f32, max: f32) -> Vec<u8> {
        let mut b = vec![0u8; 52];
        b[0..4].copy_from_slice(&id.to_le_bytes());
        b[4..6].copy_from_slice(&kind.to_le_bytes());
        b[6..8].copy_from_slice(&flags.to_le_bytes());
        b[8..16].copy_from_slice(&x.to_le_bytes());
        b[16..24].copy_from_slice(&y.to_le_bytes());
        b[24..32].copy_from_slice(&z.to_le_bytes());
        b[44..48].copy_from_slice(&health.to_le_bytes());
        b[48..52].copy_from_slice(&max.to_le_bytes());
        b
    }
    fn effect(id: u8, amp: u8, dur: i32) -> Vec<u8> {
        let mut b = vec![id, amp];
        b.extend_from_slice(&dur.to_le_bytes());
        b.extend_from_slice(&[0, 1]);
        b
    }
    fn imports(n: &str) -> Vec<String> {
        let bytes = std::fs::read(path(n)).unwrap();
        let m = Module::new(&Engine::default(), &bytes).unwrap();
        m.imports().map(|im| {
            assert_eq!(im.module(), "mc", "{n}");
            im.name().to_string()
        }).collect()
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v1_예제는_그대로_v1() {
        for n in V1 {
            let (mut s, i, _) = load(n, Host::default()).unwrap();
            assert_eq!(i.get_typed_func::<(), u32>(&mut s, "mc_abi").unwrap().call(&mut s, ()).unwrap(), 1);
            assert!(i.get_func(&mut s, "mc_world").is_none(), "{n}: v1 에 mc_world 가 생김");
            for im in imports(n) {
                assert!(V1_IMPORTS.contains(&im.as_str()), "{n}: v1 모드가 v2 import {im} 를 씀");
            }
        }
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v2_예제_공통_abi와_크기와_섹션() {
        for n in V2 {
            let (mut s, i, bytes) = load(n, Host::default()).unwrap();
            assert_eq!(i.get_typed_func::<(), u32>(&mut s, "mc_abi").unwrap().call(&mut s, ()).unwrap(), 2, "{n}");
            i.get_typed_func::<f32, ()>(&mut s, "mc_world").unwrap();
            let j = String::from_utf8(custom_section(&bytes, "mc189-mod").expect("mc189-mod 섹션")).unwrap();
            assert_eq!(json_field(&j, "id"), n);
            let im = imports(n);
            assert!(!im.iter().any(|x| x.contains("packet") || x.contains("send_packet")), "{n}: 패킷 보내기 import");
            println!("{n}: {} bytes, imports {:?}", bytes.len(), im);
        }
    }

    /// 경계: 모든 v2 예제가 틱·HUD·월드 그리기 중에는 action 을 부르지 않는다.
    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn action_은_키_이벤트_밖에서_안_불린다() {
        for n in V2 {
            let mut h = Host::default();
            h.inventory = inv_with(&[(36, item(276, 1, 0, 0, 1561)), (40, item(346, 1, 0, 0, 64)), (44, item(368, 16, 0, 0, 0))]);
            h.player = player_at(0.0, 64.0, 0.0, 276);
            h.height = Some(|_, _| 64);
            h.block = Some(|_, _, _| 2 << 4);
            let (mut s, i, _) = load(n, h).unwrap();
            init(&mut s, &i);
            for _ in 0..3 {
                tick(&mut s, &i);
                hud(&mut s, &i, 320, 240);
                world(&mut s, &i);
            }
            assert!(s.data().actions.is_empty(), "{n}: {:?}", s.data().actions);
        }
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn combat_keys_는_키_한번에_행동_한번() {
        let mut h = Host::default();
        // 핫바: 0 나무 검, 3 다이아 검, 5 낚싯대, 7 진주
        h.inventory = inv_with(&[(36, item(268, 1, 0, 0, 59)), (39, item(276, 1, 0, 0, 1561)), (41, item(346, 1, 0, 0, 64)), (43, item(368, 16, 0, 0, 0))]);
        h.player = player_at(0.0, 64.0, 0.0, -1);
        let (mut s, i, _) = load("combat_keys", h).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().sub, 1 << 3);
        assert_eq!(s.data().key_codes, vec![19, 33, 34]);
        key(&mut s, &i, 19, true); // R: 다이아 검이 나무 검보다 우선
        assert_eq!(s.data().actions, vec![(0, 3, true, 1)]);
        key(&mut s, &i, 19, false);
        key(&mut s, &i, 17, true); // 다른 키 (W) — 아무것도 안 함
        key(&mut s, &i, 17, false);
        key(&mut s, &i, 33, true); // F: 낚싯대 칸
        key(&mut s, &i, 33, false);
        s.data_mut().player = player_at(0.0, 64.0, 0.0, 346);
        key(&mut s, &i, 33, true); // F 다시: 이미 들고 있으니 사용
        key(&mut s, &i, 33, false);
        key(&mut s, &i, 34, true); // G: 진주 칸
        // G 를 누른 채 다른 키 누름 — 새 누름이 아니므로 행동 없음
        key(&mut s, &i, 17, true);
        key(&mut s, &i, 34, false);
        assert_eq!(s.data().actions, vec![(0, 3, true, 1), (0, 5, true, 1), (1, 0, true, 1), (0, 7, true, 1)]);
        // 모든 action 이 key down 처리 중이었고 모두 성공
        assert!(s.data().actions.iter().all(|a| a.2 && a.3 == 1));
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn health_tags_는_보이는_플레이어_머리_위에만() {
        let mut h = Host::default();
        h.player = player_at(0.0, 64.0, 0.0, -1);
        let mut e = Vec::new();
        e.extend(entity(5, 0xFFFF, 0, 10.0, 64.0, 10.0, 15.0, 20.0));
        e.extend(entity(6, 0xFFFF, 0, 0.0, 64.0, 0.0, 20.0, 20.0)); // 나
        e.extend(entity(7, 0xFFFF, 1 << 3, 5.0, 64.0, 5.0, 20.0, 20.0)); // 투명
        e.extend(entity(8, 54, 0, 3.0, 64.0, 3.0, 20.0, 20.0)); // 좀비 (기본은 몹 안 함)
        e.extend(entity(9, 0xFFFF, 0, 4.0, 64.0, 4.0, -1.0, -1.0)); // 체력 모름
        e.extend(entity(10, 0x8000 | 2, 0, 4.0, 64.0, 4.0, -1.0, -1.0)); // 물체
        e.extend(entity(11, 0xFFFF, 0, -2.0, 70.0, 1.0, 3.0, 20.0));
        h.entities = e;
        let (mut s, i, _) = load("health_tags", h).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().sub, 1 << 9);
        world(&mut s, &i);
        let t = &s.data().world_texts;
        assert_eq!(t.len(), 2, "{t:?}");
        assert_eq!((t[0].0, t[0].2, t[0].3, t[0].4.as_str()), (10.0, 10.0, 0xFF55FF55, "7.5 \u{2764}"));
        assert!((t[0].1 - 66.6).abs() < 1e-9);
        assert_eq!((t[1].3, t[1].4.as_str()), (0xFFFF5555, "1.5 \u{2764}"));
        assert_eq!(s.data().world_shapes, 0);
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn health_tags_mobs_설정이면_몹도() {
        let mut h = Host::default();
        h.player = player_at(100.0, 64.0, 0.0, -1);
        h.entities = entity(8, 54, 0, 3.0, 64.0, 3.0, 10.0, 20.0);
        h.cfg.insert("mobs".into(), "1".into());
        let (mut s, i, _) = load("health_tags", h).unwrap();
        init(&mut s, &i);
        world(&mut s, &i);
        assert_eq!(s.data().world_texts.len(), 1);
        assert_eq!(s.data().world_texts[0].3, 0xFFFFFF55);
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn armor_hud_는_갑옷과_손_아이템() {
        let mut h = Host::default();
        h.inventory = inv_with(&[
            (5, item(310, 1, 1, 13, 363)), // 다이아 투구 (인첸트)
            (8, item(313, 1, 0, 0, 429)),  // 다이아 신발
            (36, item(1, 64, 0, 0, 0)),    // 돌
            (37, item(276, 1, 0, 61, 1561)),
        ]);
        h.player = player_at(0.0, 64.0, 0.0, 276);
        let (mut s, i, _) = load("armor_hud", h).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().sub, 1 << 1);
        hud(&mut s, &i, 320, 240);
        let it = &s.data().items;
        assert_eq!(it, &vec![(270, 184, 310, 13, 1, 1), (270, 202, 313, 0, 1, 0), (270, 220, 276, 61, 1, 0)]);
        let tx: Vec<&str> = s.data().texts.iter().map(|t| t.4.as_str()).collect();
        assert_eq!(tx, vec!["350", "429", "1500"]);
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn potion_hud_는_정품_이름과_시간() {
        let mut h = Host::default();
        let mut e = effect(1, 1, 1234); // Speed II, 61.7초
        e.extend(effect(5, 0, 200)); // Strength, 10초
        e.extend(effect(10, 3, 20 * 600)); // Regeneration IV, 10:00
        e.extend(effect(99, 0, 5)); // 모르는 id
        h.effects = e;
        let (mut s, i, _) = load("potion_hud", h).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().image_loads.len(), 1, "init 에서 PNG 한 장");
        hud(&mut s, &i, 320, 240);
        let tx: Vec<(&str, u32)> = s.data().texts.iter().map(|t| (t.4.as_str(), t.2)).collect();
        assert_eq!(
            tx,
            vec![
                ("Speed II", 0xFFFFFFFF),
                ("1:01", 0xFF7F7F7F),
                ("Strength", 0xFFFFFFFF),
                ("0:10", 0xFF7F7F7F),
                ("Regeneration IV", 0xFFFFFFFF),
                ("10:00", 0xFF7F7F7F),
                ("?", 0xFFFFFFFF),
                ("0:00", 0xFF7F7F7F),
            ]
        );
        let im = &s.data().images;
        assert_eq!(im.len(), 4);
        assert_eq!(im[0].6, 0xFF00_0000 | 8171462);
        assert_eq!(im[1].6, 0xFF00_0000 | 9643043);
        assert!(im.iter().all(|x| x.0 == 0 && x.3 == 16 && x.4 == 16));
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn minimap_은_지형만_그리고_엔티티는_안_읽는다() {
        let mut h = Host::default();
        h.player = player_at(0.5, 64.0, 0.5, -1);
        h.height = Some(|x, _| if x < 0 { 62 } else { 64 });
        h.block = Some(|x, y, _| if x < 0 && y == 62 { 9 << 4 } else { 2 << 4 });
        h.entities = entity(5, 0xFFFF, 0, 3.0, 64.0, 3.0, 20.0, 20.0);
        let (mut s, i, _) = load("minimap", h).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().sub, (1 << 1) | (1 << 0));
        tick(&mut s, &i);
        hud(&mut s, &i, 320, 240);
        assert_eq!(s.data().reads.get("entities"), None, "다른 플레이어를 읽으면 안 됨");
        assert_eq!(s.data().reads.get("height"), Some(&(64 * 64)));
        let r = &s.data().rects;
        // 테두리 1 + 줄마다 물·잔디 두 칸 64×2 + 나 2
        assert_eq!(r.len(), 1 + 128 + 2, "같은 색 가로줄은 하나로");
        let water = r.iter().filter(|x| x.4 == 0xFF4040FF).count();
        let grass = r.iter().filter(|x| x.4 == 0xFF7FB238).count();
        assert_eq!((water, grass), (64, 64));
        // 물: x -32..-1 → 화면 왼쪽 32칸
        let w = r.iter().find(|x| x.4 == 0xFF4040FF).unwrap();
        assert_eq!(w.2 - w.0, 32.0);
        // 한 틱 뒤 같은 자리면 다시 안 읽는다 (20틱마다)
        tick(&mut s, &i);
        assert_eq!(s.data().reads.get("height"), Some(&(64 * 64)));
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn bedwars_hud_는_사이드바와_탭을_읽는다() {
        let mut h = Host::default();
        h.scoreboard = r#"{"title":"§e§lBED WARS","lines":[{"text":"§7 10/18/26","score":9},{"text":"§cR §fRed: §a✔","score":8},{"text":"§9B §fBlue: §a2","score":7},{"text":"§aG §fGreen: §c✗","score":6},{"text":"§eY §fYellow: §a✔ §7YOU","score":5},{"text":"§ewww.hypixel.net","score":1}]}"#.into();
        h.tab = r#"{"header":"","footer":"","players":[{"name":"a","display":"§cR a","ping":20,"gamemode":0},{"name":"b","display":"§cR b","ping":20,"gamemode":0},{"name":"c","display":"§9B c","ping":20,"gamemode":0},{"name":"me","display":"§eY me","ping":20,"gamemode":0}]}"#.into();
        let (mut s, i, _) = load("bedwars_hud", h).unwrap();
        init(&mut s, &i);
        hud(&mut s, &i, 320, 240);
        assert!(s.data().texts.is_empty(), "틱 전에는 안 그림");
        tick(&mut s, &i);
        hud(&mut s, &i, 320, 240);
        let tx: Vec<(&str, u32)> = s.data().texts.iter().map(|t| (t.4.as_str(), t.2)).collect();
        assert_eq!(
            tx,
            vec![
                ("Red", 0xFFFF5555),
                ("§a침대 §72", 0xFFFFFFFF),
                ("Blue", 0xFF5555FF),
                ("§e2명", 0xFFFFFFFF),
                ("Green", 0xFF55FF55),
                ("§8탈락", 0xFFFFFFFF),
                ("Yellow", 0xFFFFFF55),
                ("§a침대 §71", 0xFFFFFFFF),
                ("<", 0xFFFFFFFF),
            ]
        );
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn bedwars_hud_는_모르는_사이드바면_안_그린다() {
        let mut h = Host::default();
        h.scoreboard = r#"{"title":"SkyWars","lines":[{"text":"Kills: 3","score":2},{"text":"Map: Foo","score":1}]}"#.into();
        let (mut s, i, _) = load("bedwars_hud", h).unwrap();
        init(&mut s, &i);
        tick(&mut s, &i);
        hud(&mut s, &i, 320, 240);
        assert!(s.data().texts.is_empty() && s.data().rects.is_empty());
        assert_eq!(s.data().reads.get("tab"), None);
    }

    #[test]
    fn zoom_sprint_는_줌_토글_프리룩() {
        let (mut s, i, _) = load("zoom_sprint", Host::default()).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().key_codes, vec![46, 47, 56]);
        key(&mut s, &i, 46, true);
        key(&mut s, &i, 46, false);
        assert_eq!(s.data().zoom, vec![0.25, 1.0]);
        key(&mut s, &i, 47, true);
        tick(&mut s, &i); // 틱에서 다시 읽어도 두 번 토글되지 않음
        key(&mut s, &i, 47, false);
        hud(&mut s, &i, 320, 240);
        assert_eq!(s.data().texts.last().unwrap().4, "[Sprinting (Toggled)]");
        key(&mut s, &i, 47, true);
        key(&mut s, &i, 47, false);
        assert_eq!(s.data().holds, vec![(0, 1), (0, 0)]);
        key(&mut s, &i, 56, true);
        tick(&mut s, &i);
        key(&mut s, &i, 56, false);
        assert_eq!(s.data().freelook, vec![1, 0]);
        assert!(s.data().actions.is_empty());
        i.get_typed_func::<(), ()>(&mut s, "mc_shutdown").unwrap().call(&mut s, ()).unwrap();
        assert_eq!(*s.data().zoom.last().unwrap(), 1.0);
    }

    #[test]
    fn zoom_sprint_줌_배율_설정() {
        let mut h = Host::default();
        h.cfg.insert("zoom".into(), "0.05".into()); // 0.1 아래는 0.1 로
        let (mut s, i, _) = load("zoom_sprint", h).unwrap();
        init(&mut s, &i);
        key(&mut s, &i, 46, true);
        assert_eq!(s.data().zoom, vec![0.1]);
    }

    #[test]
    fn settings_demo_설정_화면() {
        let (mut s, i, _) = load("settings_demo", Host::default()).unwrap();
        init(&mut s, &i);
        s.data_mut().may_open = true;
        assert_eq!(send_event(&mut s, &i, 15, &[]), 0);
        s.data_mut().may_open = false;
        assert_eq!(s.data().screen_opens, vec![1]);
        let draw = |s: &mut Store<Host>| {
            let mut d = Vec::new();
            for v in [320u32, 240] {
                d.extend_from_slice(&v.to_le_bytes());
            }
            for v in [160i32, 70] {
                d.extend_from_slice(&v.to_le_bytes());
            }
            d.extend_from_slice(&0.0f32.to_le_bytes());
            send_event(s, &i, 10, &d);
        };
        let click = |s: &mut Store<Host>| {
            let mut m = 0i32.to_le_bytes().to_vec();
            m.push(1);
            m.extend_from_slice(&160i32.to_le_bytes());
            m.extend_from_slice(&70i32.to_le_bytes());
            send_event(s, &i, 11, &m);
        };
        s.data_mut().hover_label = Some("색: 흰색".into());
        s.data_mut().slider_ret = Some(0.5);
        draw(&mut s);
        assert_eq!(s.data().buttons, vec!["색: 흰색", "표시: 켬", "초기화"]);
        assert_eq!(s.data().sliders, vec![("글 위치: 10%".to_string(), 0.1)]);
        click(&mut s);
        s.data_mut().buttons.clear();
        s.data_mut().hover_label = Some("표시: 켬".into());
        draw(&mut s);
        assert_eq!(s.data().buttons[0], "색: 빨강");
        assert_eq!(s.data().sliders[1].0, "글 위치: 50%");
        click(&mut s); // 표시 끔
        click(&mut s); // 다시 켬
        send_event(&mut s, &i, 14, &[]);
        assert_eq!(s.data().cfg.get("pos").map(String::as_str), Some("500"));
        assert_eq!(s.data().cfg.get("color").map(String::as_str), Some("1"));
        assert_eq!(s.data().cfg.get("show").map(String::as_str), Some("1"));
        hud(&mut s, &i, 320, 240);
        let t = s.data().texts.last().unwrap().clone();
        assert_eq!((t.0, t.1, t.2, t.4.as_str()), (2.0, 115.0, 0xFFFF5555, "Settings Demo"));
        // 저장한 설정으로 다시 켜면 그대로
        let mut h = Host::default();
        h.cfg = s.data().cfg.clone();
        let (mut s2, i2, _) = load("settings_demo", h).unwrap();
        init(&mut s2, &i2);
        hud(&mut s2, &i2, 320, 240);
        assert_eq!(s2.data().texts[0].2, 0xFFFF5555);
        assert_eq!(s2.data().texts[0].1, 115.0);
    }

    // ======================== v3 ========================

    use mc189_mod_sdk::content::Out;

    const V3: [&str; 11] = [
        "cape_custom", "wings", "top_hat", "emote_wave", "smooth_anim", "hd_skin", "vehicle_demo", "creative_tab_demo",
        "machine_gui", "mod_api_provider", "mod_api_consumer",
    ];
    /// claude/mods-v3-model src/mods/abi.rs V3_IMPORTS 13개 (res_image·res_model 은 73cd601).
    const V3_IMPORTS: [&str; 14] = [
        "pose_set", "model_load", "model_free", "attach", "detach", "skin_override", "entity_model", "camera_set",
        "sound_loop", "sound_loop_stop", "emote_play", "res_image", "res_model", "self_id",
    ];
    /// B3 protocol §7 확정표 (cf59fae — content 브랜치 abi.rs V3_IMPORTS 에 있고, A3 브랜치에는 아직 없음).
    const V3_PENDING: [&str; 4] = ["export_fn", "call_mod", "mod_reply", "veh_key_bind"];
    /// "보이는 것만" 경계: v3 예제는 서버로 뭘 보내거나 조작·행동하는 import 를 쓰지 않는다.
    /// docs/lanes/mods-v2-abi.md 표 (sys.rs v2 블록).
    const V2_IMPORTS: [&str; 25] = [
        "inventory", "effects", "scoreboard", "tab", "block", "blocks", "height", "entities", "entity_name", "entity_equip",
        "hud_item", "image_load", "hud_image", "world_line", "world_box", "world_text", "sound_play", "set_zoom", "set_hold",
        "freelook", "action", "channel_send", "screen_open", "ui_button", "ui_slider",
    ];
    const NOT_IN_V3_EXAMPLES: [&str; 7] = ["chat_send", "channel_send", "action", "set_hold", "freelook", "set_zoom", "veh_key_bind"];

    const ME: i32 = 7;

    fn with_me() -> Host {
        let mut h = Host::default();
        h.player = player_at(10.0, 64.0, 10.0, -1);
        h.entities = entity(ME, 0xFFFF, 0, 10.0, 64.0, 10.0, 20.0, 20.0);
        h.entities.extend(entity(8, 0xFFFF, 0, 20.0, 64.0, 10.0, 20.0, 20.0));
        h
    }
    /// PoseV3 32바이트 (abi §2).
    fn pose_bytes(id: i32, kind: u16, flags: u16, ls: f32, lsa: f32, age: f32) -> Vec<u8> {
        let mut b = id.to_le_bytes().to_vec();
        b.extend_from_slice(&kind.to_le_bytes());
        b.extend_from_slice(&flags.to_le_bytes());
        for v in [ls, lsa, age, 0.0, 0.0, 0.0] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b
    }
    /// pose_override 이벤트 (kind 16). 호스트처럼 처리 동안만 pose_set 을 받는다.
    fn pose(s: &mut Store<Host>, i: &Instance, b: &[u8]) {
        s.data_mut().in_pose = true;
        s.data_mut().pose_calls = 0;
        s.data_mut().pose_player = u16::from_le_bytes([b[4], b[5]]) == 0xFFFF;
        assert_eq!(send_event(s, i, 16, b), 0, "자세 이벤트는 취소 불가");
        s.data_mut().in_pose = false;
    }
    fn chan(s: &mut Store<Host>, i: &Instance, name: &str, data: &[u8]) {
        let mut d = (name.len() as u16).to_le_bytes().to_vec();
        d.extend_from_slice(name.as_bytes());
        d.extend_from_slice(data);
        send_event(s, i, 13, &d);
    }
    fn draw(s: &mut Store<Host>, i: &Instance) {
        s.data_mut().may_open = true;
        let mut d = Vec::new();
        for v in [320u32, 240, 0, 0] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d.extend_from_slice(&0.0f32.to_le_bytes());
        send_event(s, i, 10, &d);
        s.data_mut().may_open = false;
    }
    fn click(s: &mut Store<Host>, i: &Instance) {
        s.data_mut().may_open = true;
        let mut m = 0i32.to_le_bytes().to_vec();
        m.push(1);
        m.extend_from_slice(&[0; 8]);
        send_event(s, i, 11, &m);
        s.data_mut().may_open = false;
    }
    fn press(s: &mut Store<Host>, i: &Instance, code: i32) {
        s.data_mut().pressed.insert(code);
        tick(s, i);
        s.data_mut().pressed.remove(&code);
        tick(s, i);
    }
    /// 화면 예제처럼 실제 key down/up 이벤트를 보내는 헬퍼.
    fn key_press(s: &mut Store<Host>, i: &Instance, code: i32) {
        key(s, i, code, true);
        key(s, i, code, false);
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v3_예제_공통_abi와_크기와_섹션과_import() {
        for n in V3 {
            let (mut s, i, bytes) = load(n, Host::default()).unwrap();
            assert_eq!(i.get_typed_func::<(), u32>(&mut s, "mc_abi").unwrap().call(&mut s, ()).unwrap(), 3, "{n}");
            i.get_typed_func::<f32, ()>(&mut s, "mc_world").unwrap();
            assert!(i.get_export(&mut s, "mc_call").is_none(), "{n}: B3 확정표에 mc_call 없음 — ModCall 은 mc_event 17");
            let j = String::from_utf8(custom_section(&bytes, "mc189-mod").expect("mc189-mod 섹션")).unwrap();
            assert_eq!(json_field(&j, "id"), n);
            assert!(j.contains("\"authors\":[\"shino\"]"), "{j}");
            assert_eq!(bytes.windows(j.len()).filter(|w| *w == j.as_bytes()).count(), 1, "{n}: 정보 JSON 이 데이터 구역에도 있음");
            let im = imports(n);
            for x in &im {
                assert!(!NOT_IN_V3_EXAMPLES.contains(&x.as_str()), "{n}: 보이는 것만 경계 밖 import {x}");
                let known = [&V1_IMPORTS[..], &V2_IMPORTS, &V3_IMPORTS, &V3_PENDING].iter().any(|t| t.contains(&x.as_str()));
                assert!(known, "{n}: 표에 없는 import {x}");
            }
            let pending = im.iter().any(|x| V3_PENDING.contains(&x.as_str()));
            assert_eq!(pending, n.starts_with("mod_api_"), "{n}: 모드끼리 import 는 mod_api_demo 만");
            println!("{n}: {} bytes, imports {:?}", bytes.len(), im);
        }
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v1_v2_예제는_v3_import_를_안_쓴다() {
        for n in V1.iter().chain(V2.iter()) {
            for x in imports(n) {
                assert!(!V3_IMPORTS.contains(&x.as_str()) && !V3_PENDING.contains(&x.as_str()), "{n}: {x}");
            }
        }
    }

    /// 경계: pose_set 은 pose 이벤트 밖에서 안 불린다 (틱·HUD·월드·키).
    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v3_pose_set_은_자세_이벤트_밖에서_안_불린다() {
        for n in V3 {
            let (mut s, i, _) = load(n, with_me()).unwrap();
            init(&mut s, &i);
            for code in [34, 35, 36, 37, 46, 49] {
                press(&mut s, &i, code);
            }
            hud(&mut s, &i, 320, 240);
            world(&mut s, &i);
            assert_eq!((s.data().pose_set_outside, s.data().pose_sets.len()), (0, 0), "{n}");
        }
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn cape_custom_과_hd_skin_은_내_것만_바꾸고_키로_되돌린다() {
        for (n, kind, key) in [("cape_custom", 1, 46), ("hd_skin", 0, 37)] {
            let (mut s, i, _) = load(n, Host::default()).unwrap();
            init(&mut s, &i);
            assert_eq!(s.data().image_loads.len(), 1, "{n}");
            if n == "hd_skin" {
                // 버그 #15: 켜기만 하면 내 스킨 그대로 (예시 HD 스킨은 키로)
                assert_eq!(s.data().skins, vec![(kind, -1)], "{n}: 처음엔 정품 스킨");
                press(&mut s, &i, key);
            }
            assert_eq!(s.data().skins.last(), Some(&(kind, 0)), "{n}");
            press(&mut s, &i, key);
            assert_eq!(s.data().skins.last(), Some(&(kind, -1)), "{n}: 정품 복구");
            press(&mut s, &i, key);
            assert_eq!(s.data().skins.last(), Some(&(kind, 0)), "{n}");
            i.get_typed_func::<(), ()>(&mut s, "mc_shutdown").unwrap().call(&mut s, ()).unwrap();
            assert_eq!(s.data().skins.last(), Some(&(kind, -1)), "{n}: 끌 때 복구");
        }
    }

    #[test]
    fn top_hat_은_내_머리에_붙고_키로_뗀다() {
        let (mut s, i, _) = load("top_hat", with_me()).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().models.len(), 1);
        assert_eq!(s.data().models[0].matches("\"from\"").count(), 2, "챙·몸통");
        tick(&mut s, &i);
        let a = s.data().attaches.clone();
        assert_eq!(a.len(), 1);
        assert_eq!((a[0].0, a[0].1, a[0].2, a[0].3[6]), (ME, 0, 0, 1.05));
        tick(&mut s, &i);
        assert_eq!(s.data().attaches.len(), 1, "매 틱 다시 붙이지 않는다");
        press(&mut s, &i, 35);
        assert_eq!(s.data().detaches, vec![0]);
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn wings_는_내_자세마다_날개_둘을_몸에() {
        let (mut s, i, _) = load("wings", with_me()).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().sub & (1 << 11), 1 << 11, "SUB_POSE");
        assert_eq!(s.data().models.len(), 2);
        assert!(s.data().models[1].contains("\"mirror\":true"));
        tick(&mut s, &i);
        pose(&mut s, &i, &pose_bytes(8, 0xFFFF, 0, 0.0, 0.0, 10.0));
        assert!(s.data().attaches.is_empty(), "남의 자세에는 안 붙인다");
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 0.0, 0.0));
        let a = s.data().attaches.clone();
        assert_eq!(a.len(), 2);
        assert!(a.iter().all(|x| x.0 == ME && x.1 == 1));
        // age 0: sin 0 = 0 → 37.5도, 좌우 반대
        assert_eq!((a[0].3[4], a[1].3[4]), (37.5, -37.5));
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 0.0, 5.0));
        assert_eq!(s.data().detaches, vec![0, 1], "다시 붙이기 전에 뗀다");
        assert_eq!(s.data().pose_sets.len(), 0, "wings 는 뼈를 안 바꾼다");
        // A3 §8: attach_set 거절 → detach→attach 그대로. 핸들이 쌓이지 않는지 (붙은 것은 늘 둘)
        for k in 0..1000 {
            pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 0.0, k as f32));
        }
        assert_eq!(s.data().attaches.len() - s.data().detaches.len(), 2);
        i.get_typed_func::<(), ()>(&mut s, "mc_shutdown").unwrap().call(&mut s, ()).unwrap();
        assert_eq!(s.data().model_frees, vec![0, 1], "끄면 모델 둘 다 해제 (A3 model_free 가 붙임도 뗌)");
    }

    /// 텍스처·모델 파일은 include_bytes! 대신 자원 묶음 mc189-res 에 (A3 73cd601). 그림 바이트는 묶음에만 있다.
    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v3_예제_자원은_묶음으로() {
        for (n, files) in [
            ("cape_custom", &["cape.png"][..]),
            ("wings", &["wing.png"]),
            ("top_hat", &["hat.png", "hat.json"]),
            ("hd_skin", &["skin256.png"]),
            ("vehicle_demo", &["kart.png", "kart.json"]),
        ] {
            let (mut s, i, bytes) = load(n, with_me()).unwrap();
            let names: Vec<&str> = s.data().res.iter().map(|x| x.0.as_str()).collect();
            assert_eq!(names, files, "{n}");
            let pngs = files.iter().filter(|f| f.ends_with(".png")).count();
            assert_eq!(bytes.windows(8).filter(|w| *w == b"\x89PNG\r\n\x1a\n").count(), pngs, "{n}: PNG 가 데이터 구역에도 들어감");
            assert!(!imports(n).contains(&"image_load".to_string()), "{n}: 묶음이 있으니 image_load 안 씀");
            init(&mut s, &i);
            assert_eq!(s.data().res_opens, files, "{n}: init 에서 묶음 이름으로 연다");
            assert_eq!(s.data().image_loads.len(), pngs, "{n}");
        }
        let (s, _, _) = load("emote_wave", Host::default()).unwrap();
        assert!(s.data().res.is_empty(), "묶음 없는 모드");
    }

    /// A3 호스트(claude/mods-v3-model)의 값 검사에 한 번도 걸리지 않는다: 플레이어·몹 자세, 키, HUD, 월드.
    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v3_예제는_a3_검사에_안_걸린다() {
        for n in V3 {
            let (mut s, i, _) = load(n, with_me()).unwrap();
            init(&mut s, &i);
            for code in [34, 35, 36, 37, 46, 49] {
                press(&mut s, &i, code);
            }
            for k in 0..40 {
                tick(&mut s, &i);
                pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, k as f32, 0.5, k as f32));
                pose(&mut s, &i, &pose_bytes(9, 54, 0, k as f32, 0.5, k as f32)); // 좀비: 뼈 0..=5 만
                world(&mut s, &i);
                hud(&mut s, &i, 320, 240);
            }
            assert!(s.data().rejected.is_empty(), "{n}: {:?}", s.data().rejected);
        }
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn emote_wave_는_키로_시작해_40틱에_끝난다() {
        let (mut s, i, _) = load("emote_wave", with_me()).unwrap();
        init(&mut s, &i);
        tick(&mut s, &i);
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 0.0, 100.0));
        assert!(s.data().pose_sets.is_empty(), "키 전엔 안 흔든다");
        press(&mut s, &i, 34);
        assert_eq!(s.data().emotes, vec![0]);
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 0.0, 100.0));
        let bones: Vec<i32> = s.data().pose_sets.iter().map(|x| x.0).collect();
        assert_eq!(bones, vec![2, 8], "오른팔·소매");
        pose(&mut s, &i, &pose_bytes(8, 0xFFFF, 1 << 2, 0.0, 0.0, 110.0));
        assert_eq!(s.data().pose_sets.len(), 2, "남은 안 흔든다");
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 0.0, 120.0));
        assert_eq!(s.data().pose_sets.len(), 4);
        // 다 들린 팔: X ≈ -2.8
        assert!((s.data().pose_sets[2].1[0] + 2.8).abs() < 1e-5, "{:?}", s.data().pose_sets[2]);
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 0.0, 140.0));
        assert_eq!(s.data().pose_sets.len(), 4, "40틱 지나면 끝");
        // 다시 시작하고 걸으면 끝
        press(&mut s, &i, 34);
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 0.0, 200.0));
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 3.0, 0.5, 201.0));
        assert_eq!(s.data().pose_sets.len(), 6);
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn smooth_anim_은_정품_자세를_과장한다() {
        let (mut s, i, _) = load("smooth_anim", Host::default()).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().sub, 1 << 11);
        // 옛 엔진 (꼬리 없음): pose::biped 어림. 플레이어: 6뼈 + 겉옷 6. ls 0 이면 윗몸 기울임(sin 0) 없음
        pose(&mut s, &i, &pose_bytes(ME, 0xFFFF, 1 << 2, 0.0, 1.0, 0.0));
        let p = s.data().pose_sets.clone();
        assert_eq!(p.iter().map(|x| x.0).collect::<Vec<_>>(), (0..12).collect::<Vec<_>>());
        // 정품 bbj: rightArm.rotX = cos(ls·0.6662 + π)·2·lsa·0.5 → 걷기 몫만 ×1.3
        let want = (0.0f32 * 0.6662 + std::f32::consts::PI).cos() * 2.0 * 1.0 * 0.5 * 1.3;
        assert!((p[2].1[0] - want).abs() < 1e-4, "{} vs {want}", p[2].1[0]);
        assert_eq!(p[8].1, p[2].1, "소매 = 팔");
        // pos 는 정품 회전점에 더할 오프셋 — 기울임·비틀기 없으면 0 (옛 wasm 은 절대 회전점 (-5,2,0) 을 넣어 팔이 몸에서 떨어졌다)
        assert_eq!(&p[2].1[3..], &[0.0, 0.0, 0.0]);
        assert_eq!(&p[4].1[3..], &[0.0, 0.0, 0.0]);
        // 좀비 (플레이어 아님): 6뼈만
        s.data_mut().pose_sets.clear();
        pose(&mut s, &i, &pose_bytes(9, 54, 0, 0.0, 0.0, 0.0));
        assert_eq!(s.data().pose_sets.len(), 6);
    }

    /// 엔진 꼬리(sanim): 칼 든 팔(정품 rotX·0.5 − π/10)·막기(rotY −π/6) 는 그대로, 걷기 몫만 1.3배, 걸으면 윗몸이 엉덩이 둘레로 같이 돈다
    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn smooth_anim_은_엔진_꼬리_위에_얹는다() {
        let (mut s, i, _) = load("smooth_anim", Host::default()).unwrap();
        init(&mut s, &i);
        let mut rot = [[0.0f32; 3]; 6];
        let mut walk = [[0.0f32; 3]; 6];
        rot[2] = [-0.8, -0.5235988, 0.1];
        walk[2] = [0.2, 0.0, 0.0];
        rot[4] = [0.6, 0.0, 0.0];
        walk[4] = [0.6, 0.0, 0.0];
        let pv = [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [-5.0, 2.0, 0.0], [5.0, 2.0, 0.0], [-1.9, 12.0, 0.1], [1.9, 12.0, 0.1]];
        let mut b = pose_bytes(ME, 0xFFFF, 1 << 2 | 1 << 4, 0.0, 0.5, 0.0);
        b.extend_from_slice(&1u32.to_le_bytes());
        for t in [&rot, &pv, &walk] {
            for v in t.iter() {
                for f in v {
                    b.extend_from_slice(&f.to_le_bytes());
                }
            }
        }
        pose(&mut s, &i, &b);
        let p = s.data().pose_sets.clone();
        assert!((p[2].1[0] - (-0.8 + 0.2 * 0.3)).abs() < 1e-5, "든 팔 = 정품 + 걷기 몫 0.3배: {:?}", p[2].1);
        assert!((p[2].1[1] + 0.5235988).abs() < 1e-6, "막기 rotY 그대로");
        assert!((p[4].1[0] - 0.6 * 1.3).abs() < 1e-5, "다리 = 걷기 몫 1.3배");
        assert_eq!(&p[2].1[3..], &[0.0; 3], "ls 0: 기울임 없음 → 회전점 그대로");
        // ls 를 바꿔 기울이면 윗몸 넷이 같은 각도(Z)로, 다리는 그대로
        s.data_mut().pose_sets.clear();
        b[8..12].copy_from_slice(&2.0f32.to_le_bytes());
        pose(&mut s, &i, &b);
        let q = s.data().pose_sets.clone();
        let z = q[1].1[2];
        assert!(z.abs() > 0.01, "몸이 기운다");
        for k in [0usize, 2, 3] {
            assert!((q[k].1[2] - (rot[k][2] + z)).abs() < 1e-5, "뼈 {k} 도 같이 기운다");
        }
        assert_eq!(q[4].1[2], 0.0, "다리는 안 기운다");
        // 몸 회전점(0,0,0)은 엉덩이(0,12,0) 둘레로 옮겨진다: x = 12·sin(z)
        assert!((q[1].1[3] - 12.0 * z.sin()).abs() < 1e-3, "{:?}", q[1].1);
    }

    fn vehicle_kinds(names: &[&str]) -> Vec<u8> {
        let mut o = Out::default();
        o.u8(0x04).u8(1).varint(names.len() as i32);
        for n in names {
            o.str(n).f32(0.5).f32(0.02).f32(0.05).f32(0.98).f32(4.0).f32(0.08).f32(0.5).u8(0).u8(1);
        }
        o.0
    }
    fn veh_state(eid: i32, seq_ack: u32, vx: f32) -> Vec<u8> {
        let mut o = Out::default();
        o.u8(0x03).varint(eid).u32(seq_ack).u32(100).f64(0.0).f64(64.0).f64(0.0).f32(0.0).f32(0.0);
        o.f32(vx).f32(0.0).f32(0.0).u8(1).u8(0);
        o.0
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn vehicle_demo_는_탄_동안만_카메라와_엔진음() {
        let (mut s, i, _) = load("vehicle_demo", Host::default()).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().models.len(), 1);
        chan(&mut s, &i, "gesshoku:content", &vehicle_kinds(&["demo:boat", "demo:kart"]));
        assert_eq!(s.data().entity_models, vec![(1, 0)], "demo:kart 순번 1");
        // 남의 탈것 상태 (seq_ack 0) → 아무것도 안 함
        chan(&mut s, &i, "gesshoku:veh", &veh_state(40, 0, 0.25));
        world(&mut s, &i);
        hud(&mut s, &i, 320, 240);
        assert!(s.data().cams.is_empty() && s.data().loops.is_empty());
        // 내가 탄 탈것: 0.25 블록/틱 = 5 m/s, 최고 0.5 → 절반
        chan(&mut s, &i, "gesshoku:veh", &veh_state(41, 3, 0.25));
        hud(&mut s, &i, 320, 240);
        assert!(s.data().cams.is_empty() && s.data().loops.is_empty(), "카메라·반복 소리는 mc_world 에서만 (A3 host world())");
        world(&mut s, &i);
        assert_eq!(s.data().cams, vec![(0, [0.0, 16.0, 0.0, 0.15])]);
        assert_eq!(s.data().loops, vec![("minecart.base".to_string(), 41, 0.55, 1.2)]);
        assert!(s.data().texts.iter().any(|t| t.4 == "5.0 m/s"), "{:?}", s.data().texts);
        // 10틱 넘게 상태가 없으면 내린 것
        for _ in 0..11 {
            tick(&mut s, &i);
        }
        world(&mut s, &i);
        assert_eq!(s.data().cams.len(), 1);
        // Reset → 모델 해제
        chan(&mut s, &i, "gesshoku:content", &[0x05]);
        assert_eq!(s.data().entity_models.last(), Some(&(1, -1)));
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn creative_tab_demo_는_받은_탭을_쪽으로_보여준다() {
        let (mut s, i, _) = load("creative_tab_demo", Host::default()).unwrap();
        init(&mut s, &i);
        let mut o = Out::default();
        o.u8(0x02).u8(1).varint(2);
        o.str("demo:a").str("기계").varint(4001).u16(0).varint(50);
        for k in 0..50 {
            o.varint(4001 + k).u16(0);
        }
        o.str("demo:b").str("장식").varint(1).u16(0).varint(1).varint(1).u16(0);
        chan(&mut s, &i, "gesshoku:content", &o.0);
        key_press(&mut s, &i, 36);
        assert_eq!(s.data().screen_opens, vec![1]);
        draw(&mut s, &i);
        // 탭 아이콘 2 + 첫 쪽 45칸
        assert_eq!(s.data().items.len(), 2 + 45);
        assert!(s.data().texts.iter().any(|t| t.4 == "1/2"));
        assert!(s.data().texts.iter().any(|t| t.4 == "기계"));
        s.data_mut().hover_label = Some(">".into());
        draw(&mut s, &i); // 호버는 마지막 그리기에서 정해진다
        click(&mut s, &i);
        s.data_mut().hover_label = None;
        s.data_mut().items.clear();
        draw(&mut s, &i);
        assert_eq!(s.data().items.len(), 2 + 5);
        assert_eq!(s.data().items[2].2, 4046);
        assert!(s.data().texts.iter().any(|t| t.4 == "2/2"));
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn machine_gui_는_정품_s2d_s31_을_읽어_막대와_글을_채운다() {
        let (mut s, i, _) = load("machine_gui", Host::default()).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().sub & (1 << 8), 1 << 8, "PACKET_IN");
        let mut o = Out::default();
        o.u8(0x03).u8(1).varint(1).str("demo:furnace").i16(176).i16(166).u8(0).str("").varint(1).i16(56).i16(35);
        o.u8(1).u8(0).i16(79).i16(34).i16(24).i16(16).u8(0).u32(0xFF00FF00).u32(0xFF333333);
        o.u8(1).u8(0).i16(8).i16(6).u32(0xFF404040).str("연료 %d");
        chan(&mut s, &i, "gesshoku:content", &o.0);
        // 정품 S2D(gc): u8 id · str type · chat title · u8 slots
        let mut p = vec![0x2D];
        let mut b = Out::default();
        b.u8(3).str("demo:furnace").str("{\"text\":\"x\"}").u8(1);
        p.extend_from_slice(&b.0);
        send_event(&mut s, &i, 8, &p);
        // S31(ge): u8 id · short property · short value — 막대 0 = 500, 글 0 = 42, 다른 창은 무시
        for (w, prop, v) in [(3u8, 0i16, 500i16), (3, 128, 42), (4, 0, 1000)] {
            let mut b = Out::default();
            b.u8(w).i16(prop).i16(v);
            let mut p = vec![0x31];
            p.extend_from_slice(&b.0);
            send_event(&mut s, &i, 8, &p);
        }
        key_press(&mut s, &i, 49);
        assert_eq!(s.data().screen_opens, vec![1]);
        draw(&mut s, &i);
        let (x0, y0) = ((320 - 176) / 2, (240 - 166) / 2);
        let fill = s.data().rects.iter().find(|r| r.4 == 0xFF00FF00).copied().expect("막대");
        assert_eq!(fill, ((x0 + 79) as f32, (y0 + 34) as f32, (x0 + 79 + 12) as f32, (y0 + 50) as f32, 0xFF00FF00));
        assert!(s.data().texts.iter().any(|t| t.4 == "연료 42"), "{:?}", s.data().texts);
        assert!(s.data().texts.iter().any(|t| t.4 == "demo:furnace (1/1)"));
    }

    /// B3 host.rs pump_calls 의 이벤트 17 ModCall: u16 caller 길이 (LE) · caller · u16 name 길이 (LE) · name · 데이터.
    fn mod_call(s: &mut Store<Host>, i: &Instance, caller: &str, name: &str, data: &[u8]) {
        let mut ev = (caller.len() as u16).to_le_bytes().to_vec();
        ev.extend_from_slice(caller.as_bytes());
        ev.extend_from_slice(&(name.len() as u16).to_le_bytes());
        ev.extend_from_slice(name.as_bytes());
        ev.extend_from_slice(data);
        send_event(s, i, 17, &ev);
    }

    /// B3 call::reply_event: u32 ticket LE · u8 code · 데이터
    fn reply(ticket: u32, code: u8, data: &[u8]) -> Vec<u8> {
        let mut v = ticket.to_le_bytes().to_vec();
        v.push(code);
        v.extend_from_slice(data);
        v
    }

    #[test]
    fn mod_api_demo_는_내보내고_부른다() {
        let (mut s, i, _) = load("mod_api_provider", Host::default()).unwrap();
        init(&mut s, &i);
        assert_eq!(s.data().exports, vec!["session", "echo"]);
        mod_call(&mut s, &i, "mod_api_consumer", "echo", b"hi");
        for _ in 0..100 {
            tick(&mut s, &i);
        }
        send_event(&mut s, &i, 2, b"a");
        send_event(&mut s, &i, 2, b"b");
        mod_call(&mut s, &i, "mod_api_consumer", "session", &[]);
        mod_call(&mut s, &i, "mod_api_consumer", "nope", &[]); // 호스트는 export 한 이름만 보내지만, 와도 답 없음
        assert_eq!(s.data().replies, vec![b"hi".to_vec(), vec![0, 0, 0, 100, 0, 0, 0, 2]]);
        let long = vec![b'z'; 300];
        mod_call(&mut s, &i, "mod_api_consumer", "echo", &long);
        assert_eq!(s.data().replies.last().unwrap(), &long);

        let (mut s, i, _) = load("mod_api_consumer", Host::default()).unwrap();
        init(&mut s, &i);
        tick(&mut s, &i);
        assert_eq!(s.data().calls, vec![("mod_api_provider".to_string(), "session".to_string(), vec![])]);
        let t = s.data().ticket;
        send_event(&mut s, &i, 18, &reply(t + 5, 0, &[0, 0, 0, 1, 0, 0, 0, 9])); // 다른 티켓은 무시
        hud(&mut s, &i, 320, 240);
        assert_eq!(s.data().texts.last().unwrap().4, "provider 없음");
        send_event(&mut s, &i, 18, &reply(t, 0, &[0, 0, 0x2E, 0xE0, 0, 0, 0, 2])); // 12000틱 = 10분
        hud(&mut s, &i, 320, 240);
        assert_eq!(s.data().texts.last().unwrap().4, "접속 10:00 · 채팅 2");
        for _ in 0..20 {
            tick(&mut s, &i);
        }
        assert_eq!(s.data().calls.len(), 2, "1초에 한 번");
        let t = s.data().ticket;
        send_event(&mut s, &i, 18, &reply(t, 1, &[])); // E_NO_MOD
        hud(&mut s, &i, 320, 240);
        assert_eq!(s.data().texts.last().unwrap().4, "provider 없음");
    }

    // ───────────── v4-core (mc_fx) 예제
    const V4: [&str; 2] = ["fx_spell", "fx_trail"];

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v4_예제_공통_abi와_섹션() {
        for n in V4 {
            let (mut s, i, bytes) = load(n, Host::default()).unwrap();
            assert_eq!(i.get_typed_func::<(), u32>(&mut s, "mc_abi").unwrap().call(&mut s, ()).unwrap(), 4, "{n}");
            i.get_typed_func::<f32, ()>(&mut s, "mc_world").unwrap();
            let j = String::from_utf8(custom_section(&bytes, "mc189-mod").expect("mc189-mod 섹션")).unwrap();
            assert_eq!(json_field(&j, "id"), n);
            assert!(j.contains("\"sdk\":\"0.5.2\"") && j.contains("\"caps\":[]"), "{j}");
            assert!(s.data().res.iter().any(|(r, _)| r.ends_with(".ogg")), "{n}: 소리 자원");
        }
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn fx_spell_은_키_한번에_소리_화면_빔_불꽃_그다음_고리() {
        let mut h = Host::default();
        h.player = player_at(0.5, 64.0, 0.5, -1);
        let (mut s, i, _) = load("fx_spell", h).unwrap();
        init(&mut s, &i);
        tick(&mut s, &i);
        assert!(s.data().fx_sounds.is_empty() && s.data().fx_particles.is_empty(), "키 전에는 아무것도 없다");
        let code = s.data().key_codes[0];
        assert_eq!(code, 19, "기본 R");
        key(&mut s, &i, code, true);
        tick(&mut s, &i);
        let d = s.data();
        assert_eq!(d.fx_sounds, vec![("zap.ogg".to_string(), true, 0.9, 1.0)]);
        assert_eq!(d.fx_beams.len(), 3);
        assert_eq!(d.fx_tints.len(), 1);
        assert_eq!(d.fx_shakes.len(), 1);
        assert!(d.fx_particles.iter().any(|p| p.0 == "flame" && p.2 == 24));
        assert_eq!(d.fx_particles.iter().filter(|p| p.0 == "reddust").count(), 16);
        // 누르고 있어도 다시 터지지 않는다
        tick(&mut s, &i);
        assert_eq!(s.data().fx_sounds.len(), 1);
        for _ in 0..20 {
            tick(&mut s, &i);
        }
        let rings = s.data().fx_particles.iter().filter(|p| p.0 == "reddust").count();
        assert_eq!(rings, 16 * 12, "고리는 12틱");
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn fx_trail_은_꼬리_빔과_한바퀴마다_소리_키로_끈다() {
        let mut h = Host::default();
        h.player = player_at(0.5, 64.0, 0.5, -1);
        let (mut s, i, _) = load("fx_trail", h).unwrap();
        init(&mut s, &i);
        for _ in 0..41 {
            tick(&mut s, &i);
        }
        let d = s.data();
        assert_eq!(d.fx_sounds.iter().filter(|x| x.0 == "chime.ogg").count(), 2, "0틱·40틱");
        assert_eq!(d.fx_beams.len(), 40, "첫 점 뒤로 틱마다 한 토막");
        assert!(d.fx_beams.iter().all(|b| b.3 == 10 && b.2 == 0xFF7FE8FF));
        let n = d.fx_beams.len();
        let code = d.key_codes[0];
        key(&mut s, &i, code, true);
        tick(&mut s, &i);
        key(&mut s, &i, code, false);
        for _ in 0..5 {
            tick(&mut s, &i);
        }
        assert_eq!(s.data().fx_beams.len(), n, "끄면 더 안 낸다");
    }

    // ───────────── v4 렌더 (mc_render) 예제
    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn render_glow_는_키로_블룸_비네트_LUT_를_켜고_끈다() {
        let (mut s, i, _) = load("render_glow", Host::default()).unwrap();
        init(&mut s, &i);
        tick(&mut s, &i);
        assert!(s.data().render_passes.is_empty(), "처음엔 꺼짐");
        let code = s.data().key_codes[0];
        assert_eq!(code, 34, "기본 G");
        key(&mut s, &i, code, true);
        tick(&mut s, &i);
        key(&mut s, &i, code, false);
        tick(&mut s, &i);
        let d = s.data();
        assert!(d.render_passes.iter().any(|x| x.0 == "bloom" && x.1));
        assert!(d.render_passes.iter().any(|x| x.0 == "vignette" && x.1));
        assert!(d.render_passes.iter().any(|x| x.0 == "lut" && x.1));
        assert!(d.render_uniforms.iter().any(|x| x.0 == "bloom_strength" && x.1 > 0.0));
        assert!(d.render_uniforms.iter().any(|x| x.0 == "lut_mix"));
        // 한 번 더 누르면 끈다
        key(&mut s, &i, code, true);
        tick(&mut s, &i);
        let last: Vec<_> = s.data().render_passes.iter().rev().take(3).cloned().collect();
        assert!(last.iter().all(|x| !x.1), "{last:?}");
    }
}

#[cfg(test)]
mod v4_tests {
    //! v4-core 예제 (fx_spell·fx_trail) — mc_fx 만 더 쓰고, 보이는 것만 경계 밖 import 는 없다
    use wasmtime::{Engine, Module};

    fn wasm(n: &str) -> Vec<u8> {
        let p = format!("{}/../../mods-examples/{n}/target/wasm32-unknown-unknown/release/{n}.wasm", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&p).unwrap_or_else(|e| panic!("{p} 먼저 빌드하세요: {e}"))
    }

    #[test]
    #[ignore = "이 저장소에 없는 예제 모드(wasm)가 필요하다"]
    fn v4_예제는_mc_와_v4_모듈만_쓰고_경계_밖_import_가_없다() {
        for n in ["fx_spell", "fx_trail"] {
            let m = Module::new(&Engine::default(), wasm(n)).unwrap();
            for im in m.imports() {
                assert!(matches!(im.module(), "mc" | "mc_fx"), "{n}: {}", im.module());
                assert!(!["chat_send", "channel_send", "action", "set_hold", "freelook", "set_zoom", "veh_key_bind", "camera_set"].contains(&im.name()), "{n}: {}", im.name());
            }
            assert!(m.imports().any(|i| i.module() == "mc_fx"), "{n}: mc_fx 를 써야 v4 예제");
        }
        let m = Module::new(&Engine::default(), wasm("render_glow")).unwrap();
        for im in m.imports() {
            assert!(matches!(im.module(), "mc" | "mc_render"), "render_glow: {}", im.module());
            assert!(!["chat_send", "channel_send", "action", "set_hold", "freelook", "set_zoom", "veh_key_bind", "camera_set"].contains(&im.name()), "render_glow: {}", im.name());
        }
        assert!(m.imports().any(|i| i.module() == "mc_render"), "render_glow: mc_render 를 써야 v4 렌더 예제");
    }
}
