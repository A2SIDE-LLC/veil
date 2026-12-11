#!/bin/bash
# 모드(.wasm) 검사: 커스텀 섹션 mc189-mod, id, 필수 exports, ABI 버전(1·2·3·4·5·7), 허용된 imports(v4·v5·v6 는 모듈별),
# 기능 그룹 선언(mods v6 `groups` — 선언 밖 그룹 import 는 게임이 링크 거부),
# 자원 묶음 mc189-res (v3) 한도, 크기.
#   bash tools/mods-check.sh <파일.wasm>
# 통과하면 exit 0, 문제가 있으면 문제마다 한 줄씩 적고 exit 1.
#
# 검사 엔진: wasm 섹션 파싱은 python3 표준 라이브러리로 항상 한다 (wasm-tools·wasm-objdump 는
# 커스텀 섹션 내용을 JSON 으로 주지 않기 때문). 설치돼 있으면 먼저 wasm-tools validate 또는
# wasm-objdump -h 로 모듈 자체가 올바른지 한 번 더 본다.
#
# ABI 버전: wasm 을 실행하지 않고 `mc_abi` 함수 몸통이 `i32.const N; end` (지역 변수 0개) 꼴이면
# N 을 읽는다 (SDK 의 mc189_mod! 를 release 로 빌드하면 이 꼴이다). 그 꼴이 아니면 값을 모르니
# 「미확인」으로 적고, 쓰는 import 중 가장 높은 판(v2·v3)으로 보고 검사한다 (실제 판정은 게임이 로드할 때 한다).
# 시그니처는 v3 import 만 본다 (v1·v2 는 이름만).
# mc_abi 보다 높은 판의 import 를 쓰면 (v1 이 v2·v3, v2 가 v3) 게임이 로드를 거부하므로 여기서도 실패다.
#
# 자원 묶음 mc189-res (docs/lanes/mods-v3-abi.md §1): u32 개수, 항목마다 u8 이름길이·이름·u32 길이·바이트.
# 개수 ≤64, 섹션 ≤8 MiB, 이름 ASCII 1..=64 [a-z0-9_./-], .png(≤512×512) 또는 .json(ModelFileV1).
# u32 는 리틀 엔디언이다 (호스트 src/mods/res.rs u32::from_le_bytes, claude/mods-v3-model 73cd601).
# 이름에 `..` 이 있거나 `/`·`.` 로 시작·끝나면, 같은 이름이 두 번이면 게임이 그 모드를 올리지 않는다 (res.rs).
set -uo pipefail

usage() { echo "사용법: bash tools/mods-check.sh <파일.wasm>" >&2; exit 2; }
[ $# -eq 1 ] || usage
f="$1"
[ -f "$f" ] || { echo "파일이 없다: $f" >&2; exit 2; }
command -v python3 >/dev/null 2>&1 || { echo "python3 가 필요하다" >&2; exit 2; }

fail=0

# 1) 외부 도구로 모듈 유효성 (있을 때만)
if command -v wasm-tools >/dev/null 2>&1; then
  if ! wasm-tools validate "$f" >/dev/null 2>&1; then
    echo "wasm-tools validate 실패: 올바른 wasm 모듈이 아니다"; fail=1
  fi
elif command -v wasm-objdump >/dev/null 2>&1; then
  if ! wasm-objdump -h "$f" >/dev/null 2>&1; then
    echo "wasm-objdump 가 모듈을 읽지 못했다: 올바른 wasm 모듈이 아닐 수 있다"; fail=1
  fi
fi

# 2) 섹션 파싱 (python3 -I: 현재 폴더의 모듈이 끼어들지 않게)
python3 -I - "$f" <<'PY'
import json, re, sys

V1_IMPORTS = {
    "log", "subscribe", "hud_text", "hud_rect", "text_width", "player", "client",
    "key_register", "key_down", "chat_show", "chat_send", "config_get", "config_set",
    "now_ms",
}
# docs/lanes/mods-v2-abi.md §2~§5 (+ mods-v2.md §5 의 ui_button·ui_slider)
V2_IMPORTS = {
    # 읽기
    "inventory", "effects", "scoreboard", "tab", "block", "blocks", "height",
    "entities", "entity_name", "entity_equip",
    # 그리기·자원
    "hud_item", "image_load", "hud_image", "world_line", "world_box", "world_text",
    "sound_play",
    # 조작
    "set_zoom", "set_hold", "freelook", "action", "channel_send",
    # 모드 화면
    "screen_open", "ui_button", "ui_slider",
    # ---- modev ---- 지금 접속 버전 (읽기 전용, docs/lanes/extendversion.md §2)
    "game_version",
}
# v3: 합친 호스트(integ 3ded75f) src/mods/abi.rs V3_IMPORTS 17개 그대로 —
# A3 모델·애니메이션 11개 + 자원 묶음 2개 + B3 콘텐츠·모드끼리 4개.
# v3 는 이름과 함께 wasm 시그니처도 본다 (I = i32, F = f32). src/mods/host.rs func_wrap 과 대조했다.
V3_SIGS = {
    "pose_set": ("IFFFFFF", "I"),
    "model_load": ("III", "I"),
    "model_free": ("I", ""),
    "attach": ("IIIFFFFFFF", "I"),
    "detach": ("I", ""),
    "skin_override": ("II", "I"),
    "entity_model": ("II", "I"),
    "camera_set": ("IFFFF", "I"),
    "camera_roll": ("FI", "I"),
    "no_bob": ("I", "I"),
    "hide_crosshair": ("", "I"),
    "frame_view": ("II", "I"),
    "view_add": ("FFF", "I"),  # ---- engcli ----
    "stop_sprint": ("", "I"),  # ---- engcli ---- (INPUT_FLAGGED)
    "pos_set": ("DDDI", "I"),  # ---- eng3 ---- (INPUT_FLAGGED, 서버 pos_lease 안에서만)
    "entity_box": ("III", "I"),
    "entity_team": ("III", "I"),
    "pick": ("DDDDDDDII", "I"),
    "lens": ("FFFFFIFI", "I"),
    "lens2": ("FFFFFIFIFFF", "I"),
    "camera_abs": ("DDDFFFI", "I"),
    "hide_ent": ("I", "I"),
    "ent_hidden": ("I", "I"),
    "sound_loop": ("IIIFF", "I"),
    "sound_loop_stop": ("I", ""),
    "emote_play": ("I", "I"),
    # A3 73cd601: 자원 묶음 이름으로 열기 (A3 가 새로 정한 이름, 미확정)
    "res_image": ("II", "I"),
    "res_model": ("III", "I"),
    # B3
    "veh_key_bind": ("II", "I"),
    "self_id": ("", "I"),
    "export_fn": ("II", "I"),
    "call_mod": ("IIIIII", "I"),
    "mod_reply": ("II", ""),
}
V3_IMPORTS = set(V3_SIGS)
# 호스트에 없는 옛 이름 → 지금 이름. call_reply 는 B3 브랜치(eba6e58) 때 이름이고 합칠 때 mod_reply 로 정해졌다
V3_SDK_DRAFT = {"call_reply": "mod_reply"}
# v4 (docs/lanes/mods-v4.md): mc 모듈 밖의 import 모듈. mc_abi = 4 모드만 쓸 수 있다.
# 모듈별 (이름 → 시그니처). src/mods/fx.rs func_wrap 과 대조. v4-anim(mc_anim)·v4-caps(mc_caps) 는 자기 표를 여기에 더한다.
V4_MODULES = {
    # ---- animlib ---- 키프레임 클립 (src/mods/animlib.rs, docs/lanes/animlib.md). 보이는 것만 — 모든 mc_abi
    "mc_anim": {
        "load": ("IIII", "I"),
        "load_bytes": ("IIII", "I"),
        "length": ("II", "F"),
        "play": ("IIIIIIFFFFF", "F"),
        "stop": ("IIF", "I"),
        "time": ("II", "F"),
        "server": ("II", "F"),
        "set": ("IIFF", "I"),
        "set_mask": ("IIII", "I"),
        "event": ("II", "I"),
    },
    "mc_fx": {
        "particle": ("IIDDDFFFIF", "I"),
        "particle_ex": ("IIDDDFFFIFI", "I"),
        "sound": ("IIDDDFFI", "I"),
        "beam": ("DDDDDDIFI", "I"),
        "screen_tint": ("II", "I"),
        "shake": ("FI", "I"),
    },
    # v4-render (docs/lanes/mods-v4-render.md §3): 후처리·모델 교체·동적 조명. src/mods/render.rs func_wrap 과 대조.
    "mc_render": {
        "post_pass": ("III", "I"),
        "post_uniform": ("IIF", "I"),
        "post_enabled": ("", "I"),
        "thermal_filter": ("IIII", "I"),
        "block_model_override": ("IIIIII", "I"),
        "entity_model_override": ("IIII", "I"),
        "entity_anim_override": ("II", "I"),
        "dyn_light": ("DDDIFI", "I"),
    },
    # ---- mods v6 UI ---- 자유 그리기 (docs/lanes/mods-v6-ui.md §2, 권한 묶음 ui). src/mods/ui2.rs func_wrap 과 대조
    "mc_ui2": {
        "frame_time": ("", "D"), "frame_dt": ("", "F"),
        "save": ("", "I"), "restore": ("", "I"), "translate": ("FF", ""), "scale": ("FF", ""), "rotate": ("F", ""), "alpha": ("F", ""),
        "clip_push": ("FFFF", "I"), "clip_pop": ("", "I"),
        "grad_linear": ("FFFFII", ""), "grad_radial": ("FFFII", ""), "grad_none": ("", ""),
        "image_filter": ("I", ""), "text_style": ("FF", ""),
        "rect": ("FFFFFFFFI", "I"), "stroke": ("FFFFFFFFFI", "I"), "circle": ("FFFFI", "I"), "arc": ("FFFFFFI", "I"),
        "line": ("FFFFFII", "I"), "shadow": ("FFFFFFI", "I"), "blur": ("FFFFFFFFFI", "I"),
        "image": ("IFFFFFFFFI", "I"), "image_nine": ("IFFFFFFFFFI", "I"),
        "font_load": ("III", "I"), "font_fallback": ("II", "I"), "font_metrics": ("IFI", "I"),
        "text": ("IFFFIIII", "F"), "text_box": ("IFFFFFIIIII", "F"), "text_measure": ("IFIFIII", "I"),
        "hit": ("FFFF", "I"),
    },
    # ---- mods v7b ---- 3D 메시·고정 묶음·모델팩 (docs/lanes/mods-v7-render.md §3, 그룹 render). src/mods/draw3.rs func_wrap 과 대조
    "mc_draw3": {
        "mesh_new": ("IIII", "I"), "mesh_free": ("I", "I"), "mesh_info": ("II", "I"),
        "tex_new": ("III", "I"), "tex_pack": ("IIII", "I"), "tex_free": ("I", "I"),
        "draw": ("IIDDDIII", "I"), "draw_ent": ("IIIIII", "I"), "ent_name": ("III", "I"), "ent_hand": ("III", "I"),
        "arm": ("IDDDIIII", "I"), "skin_info": ("", "I"), "block": ("IIDDDIFI", "I"), "block_ent": ("IIIIFI", "I"),  # ---- sbwengine 10 ----
        "item": ("IIDDDII", "I"),  # ---- engcli ----
        "gui": ("IIFFFFIII", "I"),  # ---- sbwengine 11 ----
        "set_new": ("IIDDDIII", "I"), "set_free": ("I", "I"), "set_visible": ("II", "I"),
        "pack_list": ("II", "I"), "pack_open": ("II", "I"), "pack_close": ("I", "I"),
        "pack_find": ("IIIII", "I"), "pack_read": ("IIIII", "I"), "pack_thumb": ("IIIIIIIIII", "I"),
        "model_load": ("IIII", "I"), "model_parts": ("III", "I"), "model_materials": ("III", "I"),
        "model_mesh": ("IIII", "I"), "model_free": ("I", "I"),
        "script_run": ("IIIIIII", "I"), "model_load_async": ("IIII", "I"), "model_poll": ("I", "I"), "tex_load_async": ("IIII", "I"), "tex_poll": ("I", "I"),  # ---- rtmcompat ---- src/mods/rtmjs.rs
    },
}
# v5 (docs/lanes/mods-v5.md §1): 등록 mc_reg(양쪽)·서버 전용 mc_srv(isrv 만, 클라에서 부르면 트랩). src/mods/v5.rs · server/isrv/src/v5/run.rs 와 대조
V5_MODULES = {
    "mc_p4": {"p4_call": ("IIIII", "I"), "is_server": ("", "I")},
    "mc_reg": {
        "block": ("II", "I"),
        "item": ("II", "I"),
        "block_def": ("II", "I"),
        # ---- mods v5 4단계 ---- (§13)
        "item_def": ("II", "I"),
        "recipe": ("II", "I"),
        "entity_def": ("II", "I"),  # ---- mods v5 5단계 ----
        "creative_tab": ("II", "I"),  # ---- ctab ----
        "item_alias": ("II", "I"),  # ---- itemalias ---- SDK 0.5.2
    },
    # ---- mods v5 5단계 (§14) ---- 몹 모양 (클라 전용, mc_client_init 안) — src/mods/v5.rs 와 대조
    "mc_ent": {
        "model": ("II", "I"),
    },
    "mc_block": {
        "model": ("IIIIIII", "I"),
        "res_put": ("IIII", "I"),  # ---- rtmorig ---- src/mods/v5.rs
    },
    # ---- mods v5 4단계 ---- 클라 전용 아이템 그림 (§13, src/mods/v5.rs link_items)
    "mc_item": {
        "model": ("IIII", "I"),
        "model_meta": ("IIIII", "I"),  # ---- itemvar ---- SDK 0.5.2
        "model_bytes": ("IIIII", "I"),  # ---- rtmgaps ---- SDK 0.5.2
        "hand": ("III", "I"),
        "tooltip_hover": ("II", "I"),
        "tooltip_image": ("IIIIIIII", "I"),
    },
    # ---- mods v5 4단계 ---- 서버 전용 아이템 (isrv 만, 클라에서 부르면 트랩) — server/isrv/src/v5/srvitem.rs 와 대조
    "mc_srv_item": {
        "held": ("II", "I"),
        "damage_held": ("II", "I"),
        "consume_held": ("II", "I"),
        "give": ("IIII", "I"),
        "num": ("II", "I"),
        "craft_slot": ("II", "I"),  # ---- eng3 ---- craft 훅 안
        "craft_nbt": ("III", "I"),  # ---- eng3 ----
    },
    # ---- mods v6 컨테이너 ---- (docs/lanes/mods-v6-container.md §4) 서버 전용 컨테이너·공용 아이템 핸들러 — server/isrv/src/v5/container.rs 와 대조
    "mc_container": {
        "size": ("III", "I"),
        "get": ("IIIII", "I"),
        "set": ("IIIIIII", "I"),
        "prop": ("IIIII", "I"),
        "prop_get": ("IIII", "I"),
        "viewers": ("III", "I"),
        "insert": ("IIIIIIII", "I"),
        "extract": ("IIIIIII", "I"),
        "transfer": ("IIIIIIIII", "I"),
        "smelt": ("III", "I"),
        "fuel": ("II", "I"),
        "max_stack": ("I", "I"),
        # ---- sbwengine ---- 엔티티 상자 (v5/entinv.rs)
        "ent_make": ("II", "I"),
        "ent_open": ("IIIIII", "I"),
        "ent_size": ("I", "I"),
        "ent_get": ("III", "I"),
        "ent_set": ("IIIII", "I"),
        "ent_viewers": ("I", "I"),
        "ent_close": ("I", "I"),
        "ent_close_for": ("II", "I"),
        "ent_get_item": ("IIII", "I"),  # ---- rtmgaps ---- SDK 0.5.2
        "ent_set_item": ("IIII", "I"),  # ---- rtmgaps ---- SDK 0.5.2
        "ent_spill": ("IIII", "I"),
        "ent_free": ("I", "I"),
        "ent_open_def": ("IIIIIII", "I"),
    },
    # ---- mods v6 컨테이너 ---- (§5) 키-값 저장소 — 서버는 세계마다, 클라는 이 컴퓨터에서 (src/mods/v5.rs link_store)
    "mc_store": {
        "get": ("IIII", "I"),
        "set": ("IIII", "I"),
        "del": ("II", "I"),
        "keys": ("IIII", "I"),
        "used": ("", "I"),
        "quota": ("", "I"),
    },
    "mc_srv": {
        "log": ("II", "I"),
        "file_read": ("IIII", "I"),
        "file_write": ("IIII", "I"),
    },
    # 3단계 (§12): 서버 전용 블록 동작 (isrv 만, 클라에서 부르면 트랩) — server/isrv/src/v5/srvblock.rs 와 대조
    "mc_srv_block": {
        "get": ("III", "I"),
        "set": ("IIII", "I"),
        "set_quiet": ("IIII", "I"),
        "schedule": ("IIIII", "I"),
        "powered": ("III", "I"),
        "power_in": ("III", "I"),
        "side_power": ("IIII", "I"),
        "power_out": ("IIIIII", "I"),
        "comparator_out": ("IIII", "I"),
        "te_get": ("IIIII", "I"),
        "te_set": ("IIIII", "I"),
        "te_sync": ("IIIII", "I"),
        "sound": ("FFFIIFF", "I"),
        "particle": ("IFFFFFFFI", "I"),
        "drop_item": ("FFFIII", "I"),
        "break_block": ("IIII", "I"),
        "entity": ("II", "I"),
        "rand": ("I", "I"),
        "time": ("", "J"),
        "num": ("II", "I"),
    },
    # ---- mods v5 5단계 (§14) ---- 서버 전용 몹 동작 (isrv 만, 클라에서 부르면 트랩) — server/isrv/src/v5/srvent.rs 와 대조
    "mc_srv_ent": {
        "spawn": ("IIDDD", "I"),
        "remove": ("I", "I"),
        "info": ("II", "I"),
        "nav_to": ("IDDDD", "I"),
        "nav_to_entity": ("IID", "I"),
        "nav_stop": ("I", "I"),
        "nav_idle": ("I", "I"),
        "move_to": ("IDDDD", "I"),
        "look_at": ("IDDDFF", "I"),
        "jump": ("I", "I"),
        "can_see": ("II", "I"),
        "nearest_player": ("ID", "I"),
        "target": ("I", "I"),
        "set_target": ("II", "I"),
        "attack": ("II", "I"),
        "swing": ("I", "I"),
        "data_get": ("III", "I"),
        "data_set": ("III", "I"),
        "heal": ("IF", "I"),
        "random_pos": ("IIII", "I"),
    },
}
# ---- mods v6 서버 ---- 서버 상태·사건·모드 패킷 (isrv 만; mc_net.send 는 클라 쪽 진짜)
# server/isrv/src/v5/srvdata.rs · srvevent.rs · event.rs 와 대조. I=i32 F=f32 D=f64 J=i64
V6_MODULES = {
    # ---- animlib ---- 서버 키프레임 재생 (server/isrv/src/animlib/srv.rs). 클라에서는 트랩
    "mc_srv_anim": {
        "play": ("IIIIIIFFFFF", "F"),
        "stop": ("IIF", "I"),
        "length": ("II", "F"),
        "time": ("II", "F"),
        "set_mask": ("IIII", "I"),
    },
    "mc_srv_data": {
        "block": ("III", "I"),
        "set_block": ("IIIII", "I"),
        "tile_get": ("IIIII", "I"),
        "tile_merge": ("IIIII", "I"),
        "near": ("DDDDIII", "I"),
        "info": ("II", "I"),
        "type_name": ("III", "I"),
        "nbt_get": ("III", "I"),
        "nbt_merge": ("III", "I"),
        "spawn": ("IIDDDII", "I"),
        "remove": ("I", "I"),
        "teleport": ("IDDDFF", "I"),
        "motion": ("IDDD", "I"),
        "pos_lease": ("IDDDF", "I"),  # ---- eng3 ----
        "damage": ("IFII", "I"),
        "heal": ("IF", "I"),
        "effect": ("IIIII", "I"),
        "effect_ticks": ("IIIII", "I"),
        "effects": ("III", "I"),
        "set_name": ("III", "I"),
        "equip_get": ("IIII", "I"),
        "equip_set": ("IIII", "I"),
        "players": ("II", "I"),
        "name": ("III", "I"),
        "by_name": ("II", "I"),
        "player": ("II", "I"),
        "slot_get": ("IIII", "I"),
        "slot_set": ("IIII", "I"),
        "xp_add": ("III", "I"),
        "food": ("IIF", "I"),
        "gamemode": ("II", "I"),
        "chat": ("III", "I"),
        "actionbar": ("III", "I"),
        "title": ("IIII", "I"),
        "title_times": ("IIII", "I"),
        "score": ("IIIIII", "I"),
        "team": ("IIIII", "I"),
        "team_get": ("III", "I"),
        "team_same": ("II", "I"),
        "op_level": ("I", "I"),
        "op_set": ("II", "I"),
        "pdata_get": ("III", "I"),
        "pdata_set": ("III", "I"),
        "ench_register": ("III", "I"),
        "ench_add": ("IIIII", "I"),
        "ench_level": ("IIII", "I"),
        "time": ("", "J"),
        "time_set": ("J", "I"),
        "weather": ("II", "I"),
        "gamerule": ("IIII", "I"),
        "gamerule_set": ("IIII", "I"),
        "spawn_get": ("I", "I"),
        "spawn_set": ("III", "I"),
        "explode": ("DDDFI", "I"),
        "sound": ("IIIDDDFF", "I"),
        "particle": ("IIFFFFFFFII", "I"),
        "cmd_register": ("III", "I"),
        "exec": ("IIII", "I"),
    },
    "mc_srv_event": {
        "subscribe": ("III", "I"),
        "unsubscribe": ("I", "I"),
        "get": ("II", "I"),
        "cancel": ("I", "I"),
        "cancelled": ("", "I"),
        "set_num": ("ID", "I"),
        "set_data": ("II", "I"),
        "set_list": ("II", "I"),
        "suggest": ("II", "I"),
    },
    "mc_net": {
        "send_to": ("III", "I"),
        "send": ("II", "I"),
    },
    # ---- isplug ---- 서버 플러그인 전용 (server/isrv/src/plugin/host.rs, docs/lanes/isplug.md). 매니페스트에 `plugin` 칸이 있어야 한다
    "mc_plugin": {
        "command": ("II", "I"),
        "has_perm": ("III", "I"),
        "schedule": ("III", "I"),
        "cancel_task": ("I", "I"),
        "data_read": ("IIII", "I"),
        "data_write": ("IIII", "I"),
        "data_list": ("IIII", "I"),
        "data_delete": ("II", "I"),
        "kick": ("III", "I"),
        "reply": ("II", "I"),
        # ---- isplug2 ---- 서비스 (server/isrv/src/plugin/svc.rs)
        "svc_provide": ("III", "I"),
        "svc_withdraw": ("II", "I"),
        "svc_has": ("II", "I"),
        "svc_call": ("IIIIII", "I"),
        "svc_reply": ("II", "I"),
        "svc_request": ("III", "I"),
        "svc_return": ("II", "I"),
    },
}
ABI_VERSIONS = (1, 2, 3, 4, 5, 7)
# ---- mods v7 몸 ---- (docs/lanes/mods-v7.md §3·§5) mc_abi = 7 모드만. server/isrv/src/v7/body.rs · src/mods 의 mc_sound 링크와 대조
V7_MODULES = {
    "mc_srv_body": {
        "set_pos": ("IDDDFF", "I"),
        "set_physics": ("II", "I"),
        "mount": ("II", "I"),
        "dismount": ("I", "I"),
        "rider": ("I", "I"),
        # EK-01 (호스트 e1634677, server/isrv/src/v7/body.rs) — 목록에 빠져 「호스트에 없다」로 잘못 막던 것
        "vehicle": ("I", "I"),
        "seat": ("IFFFI", "I"),
        "input": ("II", "I"),
        "overlap": ("DDDDDDIII", "I"),
        "push": ("IDDD", "I"),
        "blocked": ("DDDDDD", "I"),
        "budget_left_us": ("", "I"),
        "sound": ("IIDDDFF", "I"),
    },
    "mc_sound": {
        "play": ("IIDDDFFI", "I"),
        "loop_start": ("IIIDDDFF", "I"),
        "loop_set": ("IDDDFF", "I"),
        "loop_stop": ("I", "I"),
        "register": ("IIII", "I"),
    },
    # ---- rtmpack ---- 서버 팩 읽기 (server/isrv/src/v7/pack.rs, 클라 mc_draw3 pack_* 와 같은 시그니처)
    "mc_srv_pack": {
        "list": ("II", "I"),
        "open": ("II", "I"),
        "close": ("I", "I"),
        "find": ("IIIII", "I"),
        "read": ("IIIII", "I"),
    },
}
# mods v6 (docs/lanes/mods-v6.md §1.1): import 모듈 → 기능 그룹. 모드는 매니페스트 `mc189-mod` 의 `groups` 에 적는다.
# 이 판에 구현된 v6 모듈 (src/mods/host.rs linker 와 대조)
# ---- brmod ---- mc_input (gameplay): 일반 입력 원시 기능 (src/mods/input.rs)
V6_IMPLEMENTED = {"mc_input": {
    "available": ("", "I"), "key": ("II", "I"), "mouse": ("II", "I"), "look": ("FF", "I"),
    "hotbar": ("I", "I"), "release_all": ("", ""), "state": ("II", "I"),
    # ---- pvpmod ---- 입력 자리의 둘레 엔티티 (src/mods/input_ents.rs)
    "ents": ("II", "I"),
}}
# 이름만 예약된 모듈 (이후 단계가 구현한다). 지금 호스트의 링커에는 없어서 로드가 거부된다 — mc_ui2·mc_container·mc_store 는 v6 b·c 에서 구현돼 위 표에 있다
V6_RESERVED = {"mc_collide": "gameplay", "mc_http": "net"}  # ---- mods v7b ---- mc_draw3 는 구현됨 (V4_MODULES)
GROUP_OF = {
    "mc_p4": "content",
    "mc": "base", "mc_fx": "fx", "mc_render": "render", "mc_draw3": "render", "mc_caps": "caps",
    "mc_reg": "content", "mc_block": "content", "mc_item": "content", "mc_ent": "content",
    "mc_srv": "server", "mc_srv_block": "server", "mc_srv_item": "server", "mc_srv_ent": "server",
    "mc_ui2": "ui", "mc_container": "container", "mc_store": "store",
    "mc_input": "gameplay", "mc_collide": "gameplay", "mc_http": "net",
    "mc_srv_body": "server", "mc_sound": "fx",
    "mc_srv_pack": "server",
    "mc_anim": "base", "mc_srv_anim": "server",  # ---- animlib ----
    # ---- modgroups ---- v6 서버 레인 (server/isrv/src/v6/mod.rs MODULES 와 같이)
    "mc_srv_data": "server", "mc_srv_event": "server", "mc_net": "server",
}
GROUP_NAMES = ("base", "fx", "render", "caps", "content", "server", "ui", "container", "store", "gameplay", "net")
# `groups` 를 안 적은 v1~v5 모드가 쓸 수 있는 그룹 (server/isrv/src/v6/mod.rs LEGACY)
LEGACY_GROUPS = {"base", "fx", "render", "caps", "content", "server"}
RES_MAX_COUNT = 512  # ---- RTM-A ---- src/mods/res.rs MAX_ENTRIES 와 같이
RES_MAX_BYTES = 8 * 1024 * 1024
RES_NAME_RE = re.compile(r"^[a-z0-9_./-]{1,64}$")
PNG_MAX = 512
MODEL_MAX_BYTES = 256 * 1024
MODEL_MAX_CUBES = 2048
MODEL_MAX_SIDE = 256
MODEL_MAX_TEX = 512
REQUIRED_EXPORTS = {"memory": 2, "mc_abi": 0, "mc_alloc": 0, "mc_init": 0}  # 이름: 종류(0 함수, 2 메모리)
ID_RE = re.compile(r"^[a-z0-9_]{1,32}$")
PATH = sys.argv[1]
problems = []

FIX = " — veil_mod! 이면 abi 칸을 지우면 매크로가 맞는 판을 고른다 (서버 몸·모드 소리는 abi: 7). 옛 매크로면 mc189_mod!(…, abi = N) / mc189_mod_v5!(abi = 7, …)"

def problem(msg):
    problems.append(msg)

class Eof(Exception):
    pass

class R:
    def __init__(self, data, pos=0, end=None):
        self.d = data
        self.p = pos
        self.end = len(data) if end is None else end

    def byte(self):
        if self.p >= self.end:
            raise Eof()
        b = self.d[self.p]
        self.p += 1
        return b

    def u32(self):
        result = shift = 0
        while True:
            b = self.byte()
            result |= (b & 0x7F) << shift
            if not b & 0x80:
                return result
            shift += 7
            if shift > 35:
                raise ValueError("LEB128 이 너무 길다")

    def bytes_(self, n):
        if self.p + n > self.end:
            raise Eof()
        out = self.d[self.p:self.p + n]
        self.p += n
        return out

    def name(self):
        return self.bytes_(self.u32()).decode("utf-8")

    def limits(self):
        flag = self.byte()
        self.u32()
        if flag & 1:
            self.u32()

try:
    with open(PATH, "rb") as fh:
        data = fh.read()
except OSError as e:
    print(f"파일을 읽지 못했다: {e}")
    sys.exit(1)

size = len(data)
print(f"파일 크기: {size} 바이트")

if data[:4] != b"\0asm" or data[4:8] != b"\x01\x00\x00\x00":
    print("wasm 헤더가 아니다 (매직 \\0asm, 버전 1 이 아님)")
    sys.exit(1)

custom = []          # (이름, 내용 bytes)
imports = []         # (모듈, 이름, 종류)
exports = {}         # 이름 -> (종류, 번호)
func_types = []      # 정의한 함수마다 타입 번호 (함수 섹션)
types = []           # 타입 섹션: (매개 문자열, 결과 문자열), I=i32 J=i64 F=f32 D=f64
import_sig = {}      # 함수 import 이름 -> 타입 번호
bodies = []          # 정의한 함수마다 몸통 bytes (코드 섹션)
try:
    r = R(data, 8)
    while r.p < len(data):
        sid = r.byte()
        slen = r.u32()
        start = r.p
        if start + slen > len(data):
            raise Eof()
        s = R(data, start, start + slen)
        if sid == 0:
            cname = s.name()
            custom.append((cname, data[s.p:start + slen]))
        elif sid == 2:
            for _ in range(s.u32()):
                mod = s.name()
                field = s.name()
                kind = s.byte()
                imports.append((mod, field, kind))
                if kind == 0:
                    import_sig[(mod, field)] = s.u32()
                elif kind == 1:
                    s.byte()
                    s.limits()
                elif kind == 2:
                    s.limits()
                elif kind == 3:
                    s.byte()
                    s.byte()
                else:
                    raise ValueError(f"알 수 없는 import 종류 {kind}")
        elif sid == 7:
            for _ in range(s.u32()):
                ename = s.name()
                kind = s.byte()
                exports[ename] = (kind, s.u32())
        elif sid == 1:
            VT = {0x7F: "I", 0x7E: "J", 0x7D: "F", 0x7C: "D"}
            for _ in range(s.u32()):
                if s.byte() != 0x60:
                    raise ValueError("함수 타입이 아니다")
                ps = "".join(VT.get(s.byte(), "?") for _ in range(s.u32()))
                rs = "".join(VT.get(s.byte(), "?") for _ in range(s.u32()))
                types.append((ps, rs))
        elif sid == 3:
            for _ in range(s.u32()):
                func_types.append(s.u32())
        elif sid == 10:
            for _ in range(s.u32()):
                blen = s.u32()
                bodies.append(s.bytes_(blen))
        r.p = start + slen
except (Eof, ValueError, UnicodeDecodeError, IndexError) as e:
    print(f"wasm 섹션을 읽다가 실패했다: {e}")
    sys.exit(1)

# 커스텀 섹션 mc189-mod
mods = [c for c in custom if c[0] == "mc189-mod"]
if not mods:
    problem("커스텀 섹션 'mc189-mod' 가 없다 (모드 정보 JSON 이 필요하다 — veil_mod! 이 만든다. 매크로를 썼는데도 없으면 Cargo.toml 의 crate-type = [\"cdylib\"] 와 release 빌드인지 본다)")
else:
    if len(mods) > 1:
        problem("커스텀 섹션 'mc189-mod' 가 여러 개다 (하나만 있어야 한다)")
    try:
        info = json.loads(mods[0][1].decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        info = None
        problem("'mc189-mod' 섹션의 내용이 올바른 UTF-8 JSON 이 아니다")
    if info is not None:
        if not isinstance(info, dict):
            problem("'mc189-mod' JSON 은 객체여야 한다")
        else:
            mid = info.get("id")
            if not isinstance(mid, str) or not ID_RE.match(mid):
                problem(f"모드 id 가 잘못됐다: {mid!r} (영소문자·숫자·밑줄 1~32자만 가능)")
            for key in ("name", "version"):
                if not isinstance(info.get(key), str) or not info.get(key):
                    problem(f"'mc189-mod' JSON 에 문자열 '{key}' 가 없다 (모드 목록에 쓴다)")

# 필수 exports (v5 모드는 mc_init 이 선택 — mc_common_init 이 대신)
if "mc_common_init" in exports:
    REQUIRED_EXPORTS = {k: v for k, v in REQUIRED_EXPORTS.items() if k != "mc_init"}
for ename, kind in REQUIRED_EXPORTS.items():
    if ename not in exports:
        problem(f"필수 export '{ename}' 이 없다 (모드 선언 매크로 veil_mod! — 옛 mc189_mod!·mc189_mod_v5! — 를 lib.rs 에 한 번 썼나? 클라 모드는 veil_mod! 에 main: 타입)")
    elif exports[ename][0] != kind:
        want = "메모리" if kind == 2 else "함수"
        problem(f"export '{ename}' 은 {want} 여야 한다")

def const_abi():
    """mc_abi 몸통이 `지역 0개; i32.const N; end` 이면 N, 아니면 None."""
    ent = exports.get("mc_abi")
    if ent is None or ent[0] != 0:
        return None
    n_func_imports = sum(1 for _, _, k in imports if k == 0)
    idx = ent[1] - n_func_imports
    if idx < 0 or idx >= len(bodies):
        return None
    b = R(bodies[idx])
    try:
        if b.u32() != 0 or b.byte() != 0x41:
            return None
        # SLEB128 i32
        val = shift = 0
        while True:
            x = b.byte()
            val |= (x & 0x7F) << shift
            shift += 7
            if not x & 0x80:
                break
            if shift > 35:
                return None
        if shift < 32 and x & 0x40:
            val -= 1 << shift
        if b.byte() != 0x0B or b.p != b.end:
            return None
        return val
    except Eof:
        return None

def import_ver(field):
    if field in V1_IMPORTS:
        return 1
    if field in V2_IMPORTS:
        return 2
    if field in V3_IMPORTS:
        return 3
    return None

abi = const_abi()
need = max([import_ver(f) or 1 for m, f, _ in imports if m == "mc"] or [1])
if abi is None:
    print(f"ABI 버전: 미확인 (mc_abi 가 상수 하나를 돌려주는 꼴이 아니다) — import 로 보아 v{need} 로 검사")
    abi_eff = need
elif abi not in ABI_VERSIONS:
    problem(f"mc_abi() 가 {abi} 를 돌려준다 (게임은 1·2·3·4·5·7 만 받는다){FIX}")
    abi_eff = 4
else:
    print(f"ABI 버전: {abi}")
    abi_eff = abi

# imports: 모듈은 mc, 이름은 허용 목록 (vN 모드는 v1..vN 목록만)
# ---- isplug ---- mc_plugin 은 서버 플러그인(매니페스트 `plugin` 칸, plugins/ 폴더)만
if any(m == "mc_plugin" for m, _, _ in imports):
    _pi = globals().get("info")
    if not isinstance(_pi, dict) or not isinstance(_pi.get("plugin"), dict):
        problem("import 'mc_plugin.*' 는 서버 플러그인만 쓴다 — 매니페스트에 \"plugin\" 칸(SDK mc189_plugin!)이 있어야 한다")
    else:
        print("서버 플러그인: plugins/ 에 넣는다 (클라에 안 감)")
is_v5 = "mc_common_init" in exports or any(m in V5_MODULES for m, _, _ in imports) or any(m in V6_MODULES for m, _, _ in imports)
is_v5 = is_v5 or any(m in V7_MODULES for m, _, _ in imports)
if is_v5 and abi is not None and abi not in (5, 7):
    problem(f"v5 모드(mc_common_init·mc_reg·mc_srv)인데 mc_abi() 가 {abi} 다 (게임이 로드를 거부한다. mc_abi 를 5 로){FIX}")
if is_v5:
    print("v5 모드: mc_common_init" + (" · mc_client_init" if "mc_client_init" in exports else "") + (" · mc_server_init" if "mc_server_init" in exports else "") + (" · mc_server_tick" if "mc_server_tick" in exports else "") + "".join(f" · {e}" for e in ("mc_block_hook", "mc_client_te", "mc_ent_hook", "mc_server_event", "mc_net_recv", "mc_container_hook", "mc_container_draw", "mc_plugin_disable", "mc_plugin_service") if e in exports))
for mod, field, kind in imports:
    if mod in V7_MODULES:
        if abi is not None and abi != 7:
            problem(f"mc_abi = {abi} 모드가 v7 import '{mod}.{field}' 를 쓴다 (게임이 로드를 거부한다. mc_abi 를 7 로){FIX}")
        want = V7_MODULES[mod].get(field)
        if want is None:
            problem(f"import '{mod}.{field}' 는 호스트에 없다 (docs/lanes/mods-v7.md)")
        elif kind == 0:
            ti = import_sig.get((mod, field))
            got = types[ti] if ti is not None and ti < len(types) else None
            if got != want:
                fmt = lambda t: f"({','.join(t[0])}) -> ({','.join(t[1])})" if t else "?"
                problem(f"v7 import '{mod}.{field}' 의 시그니처가 {fmt(got)} 인데 호스트는 {fmt(want)} 다 (I=i32 F=f32 D=f64)")
        continue
    if mod in V6_MODULES:
        want = V6_MODULES[mod].get(field)
        if want is None:
            problem(f"import '{mod}.{field}' 는 호스트에 없다 (docs/lanes/mods-v6-server.md)")
        elif kind == 0:
            ti = import_sig.get((mod, field))
            got = types[ti] if ti is not None and ti < len(types) else None
            if got != want:
                fmt = lambda t: f"({','.join(t[0])}) -> ({','.join(t[1])})" if t else "?"
                problem(f"v6 import '{mod}.{field}' 의 시그니처가 {fmt(got)} 인데 호스트는 {fmt(want)} 다 (I=i32 F=f32 D=f64 J=i64)")
        continue
    if mod in V5_MODULES:
        want = V5_MODULES[mod].get(field)
        if want is None:
            problem(f"import '{mod}.{field}' 는 호스트에 없다 (docs/lanes/mods-v5.md)")
        elif kind == 0:
            ti = import_sig.get((mod, field))
            got = types[ti] if ti is not None and ti < len(types) else None
            if got != want:
                fmt = lambda t: f"({','.join(t[0])}) -> ({','.join(t[1])})" if t else "?"
                problem(f"v5 import '{mod}.{field}' 의 시그니처가 {fmt(got)} 인데 호스트는 {fmt(want)} 다 (I=i32)")
        continue
    if mod in V4_MODULES:
        if abi_eff < 4 and mod != "mc_anim":
            problem(f"v{abi_eff} 모드(mc_abi={abi_eff})가 v4 import 모듈 '{mod}.{field}' 를 쓴다 (게임이 로드를 거부한다. mc_abi 를 4 로){FIX}")
        want = V4_MODULES[mod].get(field)
        if want is None:
            problem(f"import '{mod}.{field}' 는 호스트에 없다 (docs/lanes/mods-v4-core.md 표)")
        elif kind == 0:
            ti = import_sig.get((mod, field))
            got = types[ti] if ti is not None and ti < len(types) else None
            if got != want:
                fmt = lambda t: f"({','.join(t[0])}) -> ({','.join(t[1])})" if t else "?"
                problem(f"v4 import '{mod}.{field}' 의 시그니처가 {fmt(got)} 인데 호스트는 {fmt(want)} 다 (I=i32 F=f32 D=f64)")
        continue
    if mod in V6_IMPLEMENTED:
        want = V6_IMPLEMENTED[mod].get(field)
        if want is None:
            problem(f"import '{mod}.{field}' 는 호스트에 없다 (docs/lanes/mods-v6.md §1.1)")
        elif kind == 0:
            ti = import_sig.get((mod, field))
            got = types[ti] if ti is not None and ti < len(types) else None
            if got != want:
                fmt = lambda t: f"({','.join(t[0])}) -> ({','.join(t[1])})" if t else "?"
                problem(f"v6 import '{mod}.{field}' 의 시그니처가 {fmt(got)} 인데 호스트는 {fmt(want)} 다 (I=i32)")
        continue
    if mod in V6_RESERVED:
        problem(f"import '{mod}.{field}' 는 예약만 된 v6 모듈(그룹 '{V6_RESERVED[mod]}')이다 — 이 판의 호스트에는 아직 없다 (docs/lanes/mods-v6.md §1.1)")
        continue
    if mod != "mc":
        problem(f"import '{mod}.{field}' 의 모듈이 mc 가 아니다 (호스트 함수는 mc·{'·'.join(V4_MODULES)}·{'·'.join(V5_MODULES)}·{'·'.join(V6_MODULES)}·{'·'.join(V6_IMPLEMENTED)} 모듈에서만 받는다)")
        continue
    ver = import_ver(field)
    if ver is None:
        if field in V3_SDK_DRAFT:
            problem(f"import 'mc.{field}' 는 옛 이름이고 호스트에 없다 — 호스트는 'mc.{V3_SDK_DRAFT[field]}' "
                    f"(docs/mods.md §6.11)")
        else:
            problem(f"금지된 import 'mc.{field}' (문서 허용 목록에 없다: docs/mods.md §4.2·§5·§6)")
    elif ver > abi_eff:
        problem(f"v{abi_eff} 모드(mc_abi={abi_eff})가 v{ver} import 'mc.{field}' 를 쓴다 "
                f"(게임이 로드를 거부한다. mc_abi 를 {ver} 로){FIX}")
    if ver == 3 and kind == 0:
        ti = import_sig.get((mod, field))
        got = types[ti] if ti is not None and ti < len(types) else None
        want = V3_SIGS[field]
        if got != want:
            fmt = lambda t: f"({','.join(t[0])}) -> ({','.join(t[1])})" if t else "?"
            problem(f"v3 import 'mc.{field}' 의 시그니처가 {fmt(got)} 인데 호스트는 {fmt(want)} 다 (I=i32 F=f32)")

# ---- mods v6 정책 ---- 매니페스트 `groups` (docs/lanes/mods-v6.md §1.2)
# 선언한 모드: 선언 밖 그룹 import 는 링크 거부. 선언 안 한 모드: 1~5단계 그룹만 (v6 그룹은 꼭 적어야 한다)
groups = None
if isinstance(info, dict):
    gv = info.get("groups")
    if gv is not None:
        if not isinstance(gv, list) or not all(isinstance(x, str) for x in gv):
            problem("'mc189-mod' 의 'groups' 는 문자열 배열이어야 한다")
        else:
            bad = [x for x in gv if x not in GROUP_NAMES]
            if bad:
                problem(f"'groups' 에 모르는 그룹이 있다: {', '.join(bad)} (아는 것: {', '.join(GROUP_NAMES)})")
            else:
                groups = set(gv)
                print(f"그룹 선언: {', '.join(gv) if gv else '(빈 목록)'}")
for mod, field, kind in imports:
    grp = GROUP_OF.get(mod)
    if grp is None:
        continue
    if groups is None:
        if grp not in LEGACY_GROUPS:
            problem(f"import '{mod}.{field}' 는 v6 그룹 '{grp}' — 매니페스트 'groups' 에 적어야 링크한다 (지금은 안 적음. veil_mod! 에 groups: [\"base\", \"{grp}\", …] — 쓰는 묶음 전부)")
    elif grp not in groups:
        problem(f"import '{mod}.{field}' 는 그룹 '{grp}' 인데 'groups' 에 없다 (게임이 링크를 거부한다. groups 목록에 \"{grp}\" 를 더한다)")
if isinstance(info, dict) and groups is None and not any(m in GROUP_OF and GROUP_OF[m] not in LEGACY_GROUPS for m, _, _ in imports):
    print("그룹 선언: 없음 (v1~v5 방식 — 1~5단계 그룹을 적은 것으로 본다)")

# 자원 묶음 mc189-res (v3)
def png_size(b):
    """PNG 서명과 IHDR 에서 (가로, 세로). 아니면 None."""
    if len(b) < 24 or b[:8] != b"\x89PNG\r\n\x1a\n" or b[12:16] != b"IHDR":
        return None
    return int.from_bytes(b[16:20], "big"), int.from_bytes(b[20:24], "big")

def num_list(v, n):
    return (isinstance(v, list) and len(v) == n
            and all(isinstance(x, (int, float)) and not isinstance(x, bool) for x in v))

def check_model(name, b):
    """ModelFileV1 (docs/lanes/mods-v3-abi.md §1). 문제 문장 목록."""
    out = []
    if len(b) > MODEL_MAX_BYTES:
        out.append(f"모델 JSON 이 {len(b)} 바이트다 (최대 {MODEL_MAX_BYTES})")
    try:
        m = json.loads(b.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        return out + ["올바른 UTF-8 JSON 이 아니다"]
    if not isinstance(m, dict):
        return out + ["JSON 이 객체가 아니다"]
    if m.get("v") != 1:
        out.append(f"\"v\" 가 1 이 아니다 ({m.get('v')!r}; 블록벤치 JSON 은 받지 않는다)")
    tex = m.get("tex")
    if not (num_list(tex, 2) and all(isinstance(x, int) and 1 <= x <= MODEL_MAX_TEX for x in tex)):
        out.append(f"\"tex\" 는 [가로, 세로] 정수 1..={MODEL_MAX_TEX} 여야 한다 ({tex!r})")
    cubes = m.get("cubes")
    if not isinstance(cubes, list):
        return out + ["\"cubes\" 목록이 없다"]
    if len(cubes) > MODEL_MAX_CUBES:
        out.append(f"큐브가 {len(cubes)}개다 (최대 {MODEL_MAX_CUBES})")
    for i, c in enumerate(cubes):
        if not isinstance(c, dict):
            out.append(f"cubes[{i}] 가 객체가 아니다")
            continue
        for key in ("from", "size"):
            if not num_list(c.get(key), 3):
                out.append(f"cubes[{i}].{key} 는 숫자 3개여야 한다")
        if num_list(c.get("size"), 3) and not all(0 <= x <= MODEL_MAX_SIDE for x in c["size"]):
            out.append(f"cubes[{i}].size 각 변은 0..={MODEL_MAX_SIDE} 여야 한다 ({c['size']!r})")
        if not num_list(c.get("uv"), 2):
            out.append(f"cubes[{i}].uv 는 숫자 2개여야 한다")
        for key in ("pivot", "rot"):
            if key in c and not num_list(c[key], 3):
                out.append(f"cubes[{i}].{key} 는 숫자 3개여야 한다")
        if "mirror" in c and not isinstance(c["mirror"], bool):
            out.append(f"cubes[{i}].mirror 는 true/false 여야 한다")
        if len(out) > 20:
            out.append("(문제가 많아 나머지 큐브는 생략)")
            break
    return out

res = [c for c in custom if c[0] == "mc189-res"]
if len(res) > 1:
    print("경고: 커스텀 섹션 'mc189-res' 가 여러 개다 (게임은 첫 번째만 읽는다 — meta::custom_section)")
if res:
    body = res[0][1]
    if abi_eff < 3:
        print(f"경고: v{abi_eff} 모드에 자원 묶음 'mc189-res' 가 있다 (게임은 검사는 하지만 res_image·res_model 이 v3 전용이라 쓸 수 없다)")
    if len(body) > RES_MAX_BYTES:
        problem(f"자원 묶음 'mc189-res' 가 {len(body)} 바이트다 (모드 하나당 최대 {RES_MAX_BYTES} = 8 MiB)")
    try:
        p = 0
        def take(n):
            global p
            if p + n > len(body):
                raise Eof()
            out = body[p:p + n]
            p += n
            return out
        count = int.from_bytes(take(4), "little")
        if count > RES_MAX_COUNT:
            problem(f"자원 묶음 항목이 {count}개다 (최대 {RES_MAX_COUNT})")
            count = 0
        seen = set()
        for i in range(count):
            nlen = take(1)[0]
            raw = take(nlen)
            blen = int.from_bytes(take(4), "little")
            blob = take(blen)
            try:
                rname = raw.decode("ascii")
            except UnicodeDecodeError:
                rname = None
            if rname is None or not RES_NAME_RE.match(rname) or ".." in rname or rname[0] in "/." or rname[-1] in "/.":
                problem(f"자원 묶음 {i}번 이름 {raw!r} 이 잘못됐다 (ASCII 1..=64자, a-z 0-9 _ . / - 만, `..` 없음, `/`·`.` 로 시작·끝나지 않음)")
                continue
            if rname in seen:
                problem(f"자원 묶음 이름 '{rname}' 이 두 번 나온다 (게임이 모드를 올리지 않는다)")
            seen.add(rname)
            if rname.endswith(".png"):
                wh = png_size(blob)
                if wh is None:
                    problem(f"자원 '{rname}' 이 PNG 가 아니다 (서명·IHDR 없음)")
                elif wh[0] > PNG_MAX or wh[1] > PNG_MAX or 0 in wh:
                    problem(f"자원 '{rname}' 크기가 {wh[0]}x{wh[1]} 다 (한 장 {PNG_MAX}x{PNG_MAX} 이하)")
            # ---- mods v5 5단계 ---- v4 애니 자원 (src/mods/res.rs 와 같은 순서: .animation.json 은 JSON 인지만, .bbmodel·.glb 는 애니 모델)
            elif rname.endswith(".animation.json") or rname.endswith(".bbmodel"):
                try:
                    json.loads(blob)
                except Exception as e:
                    problem(f"자원 '{rname}' 이 JSON 이 아니다: {e}")
            elif rname.endswith(".glb"):
                if not blob.startswith(b"glTF"):
                    problem(f"자원 '{rname}' 이 glb 가 아니다 (glTF 머리 없음)")
            elif rname.endswith(".json"):
                for msg in check_model(rname, blob):
                    problem(f"자원 '{rname}' (ModelFileV1): {msg}")
            elif rname.endswith(".ogg"):
                # v4 mc_fx.sound (mods-v4-core.md §3): Ogg 머리만 본다 (src/mods/res.rs 와 같다)
                if not blob.startswith(b"OggS"):
                    problem(f"자원 '{rname}' 이 Ogg 가 아니다 (OggS 머리 없음)")
                elif abi_eff < 4:
                    print(f"경고: v{abi_eff} 모드의 소리 자원 '{rname}' 은 쓸 수 없다 (mc_fx.sound 는 v4 전용)")
            else:
                problem(f"자원 '{rname}' 의 종류를 받지 않는다 (.png · .json · .ogg(v4) · .bbmodel · .glb 만)")
        if p != len(body):
            problem(f"자원 묶음 끝에 남는 바이트가 {len(body) - p}개 있다 (개수·길이가 맞지 않는다)")
        else:
            print(f"자원 묶음: {count}개, {len(body)} 바이트")
    except Eof:
        problem("자원 묶음 'mc189-res' 가 중간에 끊겼다 (개수·길이가 실제 내용보다 크다)")

# 선택 export mc_world (v2): 있으면 함수여야 한다
if "mc_world" in exports and exports["mc_world"][0] != 0:
    problem("export 'mc_world' 는 함수여야 한다")

for msg in problems:
    print(msg)
sys.exit(1 if problems else 0)
PY
rc=$?
[ $rc -ne 0 ] && fail=1

if [ $fail -eq 0 ]; then
  echo "통과: $f"
  exit 0
fi
exit 1
