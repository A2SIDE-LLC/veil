# mods v4 — 애니메이션 (다관절 뼈대·스키닝 메시·클립 섞기·1인칭 몸)

레인: v4-anim (브랜치 `claude/v4-anim`, 기준 2624831). 로드맵 `docs/ko/spec/mods-roadmap.md` 「v4 애니메이션」.
v1~v3 는 그대로 돈다 — v4 애니 import 는 **`mc_abi() == 4` 모드만** 쓸 수 있고, 1·2·3 모드가 쓰면 로드를 거부한다.
**보이는 것만** 바꾼다: 히트박스·충돌·이동·서버로 가는 위치/시선(C03~C06)에는 들어가지 않는다 (§5 시험).

## 1. 구조

| 파일 | 내용 |
|---|---|
| `src/mods/anim/mod.rs` | 핵심(순수 코드): `Skeleton`·`Bone`(부모는 늘 앞, 바인드 포즈 `Xf`), `Mesh`(정점당 관절칸 4개·가중치 합 1, 관절칸 = (뼈, 역바인드)), `Track`·`Clip`·`Layer`, `blend`, `apply_offsets`, CPU `skin`, `load`·`load_clips` |
| `src/mods/anim/gltf.rs` | glTF 2.0 바이너리(.glb) 파서 (명세만 보고 직접 씀) |
| `src/mods/anim/bb.rs` | Blockbench .bbmodel · Bedrock .animation.json 파서 (공개 파일 모양만 보고 직접 씀) |
| `src/mods/anim/host.rs` | import 17개, 모드별 `ModAnim`(모델·배우 칸), `Actor`(층 4·크로스페이드), 게임 창구 `begin_frame`·`on`·`for_entity` |
| `src/mod_anim_draw.rs` | 배우 → 월드 정점 → `mod_model_gpu::push_m3d` (3D 스킨과 같은 대기열·셰이더·라이트맵) |
| `mods-sdk/src/anim.rs` | SDK 래퍼 `Model`·`Clip`·`Actor`, `body::{HIDE_VANILLA, FIRST_PERSON}` |
| `mods-examples/anim_tail` | 예제: 꼬리 3마디 (직접 만든 bbmodel·animation.json·png) |

스키닝은 **CPU** 로 한다. 이유: 기존 모드 모델·3D 스킨(m3d) 경로가 이미 「월드 좌표 정점을 프레임마다 대기열에 쌓는」 방식이라
셰이더·파이프라인을 새로 만들 필요가 없고, 한도(모델당 정점 32768·삼각형 32768, 프레임 사각형 `MAX_QUADS`)도 그대로 먹는다.
GPU 스키닝(뼈 행렬 uniform)은 사람 많은 서버에서 느려지면 그때 (§6).

### 좌표
- **배우 공간** = 블록 단위, +Y 위, 발 원점, 앞 **+Z** (glTF 규약). `AnimModel::root` 가 파일 공간 → 배우 공간.
  - glb: root = 단위 (1 = 1 블록).
  - bbmodel: 앞이 북쪽(−Z), 픽셀 → root = Ry(180°)·S(1/16).
- 몸 자리: 몸 행렬 `T(rel)·Ry(180 − 몸 yaw)` (정품 RendererLivingEntity 와 같은 앞 −Z 틀) · Ry(180°) · root.
- 정품 뼈 자리: `Biped::bone_mat`(정품 모델 공간, y 아래·앞 −Z) · T(off/16) · Rz·Ry·Rx(도) · S(scale) · **Rx(180°)** · root.
  (S(−1,−1,1)·Ry(180°) = Rx(180°). 시험 `actor_space_maps_front_up_into_game_frames`)

### 보간·섞기 규칙
- 구간 보간 = 그 구간 **앞 키**의 보간. Blockbench 처럼 앞이 linear 이고 뒤가 catmullrom 이면 catmullrom.
- linear: 위치·배율·오일러 선형, **쿼터니언 회전은 slerp**(가까운 쪽). step: 앞 키 값. glTF CUBICSPLINE: 에르미트(값 [in, v, out], 접선 × 구간 길이), 회전은 정규화. catmullrom: 균일 CR, 끝은 끝 키 반복.
- Loop 는 `t mod 길이` (끝 시간 = 처음), Once·Hold 는 끝에서 멈춤. Once 를 `actor_play` 로 틀면 끝난 뒤 그 페이드 시간으로 저절로 내린다.
- 섞기 (`blend`): 가중치 0..1 층마다 그 클립 자세(트랙 없는 뼈·성분은 쉬는 자세)를 구한 뒤
  누적 Σw 로 차례 섞음 — 회전 `q ← slerp(q, qᵢ, wᵢ/Σw)`, 위치·배율 선형. **층 둘이면 정확한 slerp.** 셋 이상은 순서에 따라 조금 다르다.
  Σw < 1 이면 그 결과를 쉬는 자세와 Σw 비율로 섞는다 (페이드 인이 쉬는 자세에서 시작). 틀린 클립·0·NaN 층은 건너뛴다.
- 크로스페이드 (`actor_play(fade)`): 기존 층 전부 target 0, 새 층 0 → 1, 둘 다 초당 1/fade. 다 꺼진 층은 빠진다. 4칸이 다 차면 가장 가벼운 칸을 쓴다.
- 시간은 게임이 엔티티 그리기 첫머리(`begin_frame`)에 실제 지난 초로 흘린다. 한 번에 **0.25초** 까지 (`MAX_DT`).

### Blockbench 키 부호 (미확인 포함)
- 뼈 쉬는 자세: 그룹 origin(절대 픽셀)·rotation(도, Rz·Ry·Rx). 지역 위치 = origin − 부모 origin, 역바인드 = T(−origin) (큐브 정점은 돌기 전 절대 픽셀). 큐브 자체 rotation 은 읽을 때 정점에 굽는다.
- 키(bbmodel `animators` · Bedrock `bones`)는 **Bedrock 부호로 보고**: 회전 = 쉬는 오일러 + (−x, −y, z), 위치 = 쉬는 위치 + (−x, y, z) 픽셀, 배율 = 곱.
  Blockbench 가 키를 Bedrock 부호로 저장한다는 기억에 기댄 것이라 **Blockbench 화면과의 대조는 미확인** (SHOTS-TODO `v4-anim-tail`). 틀리면 `bb.rs` 의 `key_rot`·`key_pos` 두 줄만 고친다.
- glb 뼈대에 Bedrock 클립을 붙이면 회전 = 쉬는 쿼터니언 · 오일러(키), 위치 = 쉬는 위치 + 키/16.
- 키 값은 숫자 또는 숫자 문자열만. bbmodel 의 Molang 식 성분은 0(배율 1)으로 두고 개수를 로그로, Bedrock 파일의 Molang 식은 거부.
- bezier 는 선형으로 본다 (손잡이 무시). 면 `rotation` 0/90/180/270 은 UV 를 돌린다. box UV 는 faces 가 없는 옛 파일만 (Blockbench 펼침 순서 east·north·west·south / up·down — 미확인).

## 2. 받는 파일과 한도

| 항목 | 한도 |
|---|---|
| 파일 하나 (glb·bbmodel·animation.json) | 4 MiB |
| 뼈 | 128 (bbmodel 은 `__root` 포함) |
| 정점 / 삼각형 | 32768 / 32768 |
| 관절칸 (스킨 합) | 256 |
| 모델당 클립 / 클립당 키 합 | 64 / 65536 |
| 모드당 애니 모델 / 배우 | 16 / 64 |
| 배우당 층 | 4 |

- glb: BIN 덩어리 하나(바깥 `uri` 버퍼 거부), sparse 접근자 거부, 모프(weights 채널) 건너뜀, 내장 그림 무시(그림은 `image_load` 핸들), 삼각형 아닌 primitive 건너뜀. 스킨 없는 메시는 자기 노드에 붙는다. NORMAL 이 없으면 면 법선 평균. JOINTS_0/WEIGHTS_0 은 합 1 로 맞춘다.
- bbmodel: `type` 이 없거나 cube 인 요소만 (mesh·locator 건너뜀). `visibility:false`·`export:false` 는 뺀다. `texture: null` 면은 없다. 새 판(outliner 엔 uuid 만, 본체는 `groups`) 도 읽는다.
- 자원 묶음 `mc189-res` 에 `.glb`·`.bbmodel`·`.animation.json` 을 넣을 수 있다 (호스트 `res.rs` 검사 추가). **SDK `mc189_res!` 이름 규칙은 아직 .png·.json 만** — 예제는 `include_bytes!` 로 메모리에서 올린다 (§6).

## 3. ABI (모듈 `mc`, `mc_abi() == 4` 만)

| import (wasm 시그니처) | 결과 |
|---|---|
| `anim_load(ptr i32, len i32, tex i32) -> i32` | 머리 `glTF` 면 glb, 아니면 bbmodel. `tex` = `image_load` 핸들. 모델 핸들 ≥0, 실패 -1 |
| `res_anim(name_ptr, name_len, tex) -> i32` | 자원 묶음의 `.glb`·`.bbmodel` |
| `anim_free(h)` | 모델 해제 + 그 모델 배우 삭제. 모르는 핸들 무시 |
| `anim_clips_add(h, ptr, len) -> i32` | 다른 파일(animation.json·bbmodel·glb)의 클립을 **뼈 이름**으로 붙임. 붙인 수, 실패 -1 |
| `anim_clip_find(h, name_ptr, name_len) -> i32` | 클립 번호 (이름 ≤64 바이트), 없으면 -1 |
| `anim_clip_len(h, clip) -> f32` | 길이 (초), 틀리면 -1 |
| `anim_bone_find(h, name_ptr, name_len) -> i32` | 뼈 번호, 없으면 -1 |
| `actor_new(h) -> i32` / `actor_free(a)` | 배우 만들기·지우기 |
| `actor_layer(a, slot, clip, time f32, weight f32, speed f32) -> i32` | 층 직접 쓰기 (slot 0..3, clip -1 = 비움, 가중치 0..1, 배속 −8..8 — 0 이면 시간 고정). 0 / -1 |
| `actor_play(a, clip, fade f32, flags) -> i32` | 크로스페이드 (fade 0..10 초). flags bit0 = 같은 클립도 처음부터. 쓴 칸 / -1 |
| `actor_time(a, slot) -> f32` | 층 시간 (빈 칸 -1) |
| `actor_bone(a, bone, rx, ry, rz, px, py, pz) -> i32` | 뼈 덧붙임: 섞은 뒤 회전(라디안, Z·Y·X)을 뒤에 곱하고 위치(픽셀)를 더함. 모두 0 = 지움 |
| `actor_attach(a, entity, bone, ox, oy, oz, rx, ry, rz, scale) -> i32` | 플레이어 정품 뼈 0..=11 (v3 뼈 번호)에 붙임. 위치 픽셀·회전 도·배율 0.1..4 |
| `actor_body(a, entity, flags) -> i32` | 엔티티 몸 자리 (플레이어·몹). flags bit0 정품 몸 숨김, bit1 1인칭에서도 (내 플레이어). 다른 비트 -1 |
| `actor_fp_hide(a, bone, on) -> i32` | 1인칭에서 이 뼈와 그 아래를 숨김 (가장 무거운 뼈 기준, 삼각형 단위) |
| `actor_detach(a)` | 놓은 자리 해제 |

- 메모리 밖 포인터는 트랩(그 모드 꺼짐), 값 범위 밖은 -1 (v3 규칙 그대로).
- 배우 하나는 자리 하나 (attach 와 body 중 마지막 것).
- `actor_body` + bit0 은 정품 몸·겹층·갑옷·망토·손 아이템까지 안 그린다 (`draw_living` 이 바로 끝난다).
- 1인칭 몸(bit1): 정품이 내 몸을 안 그리는 1인칭에서 배우만 같은 몸 행렬로 그린다 (월드 패스, 깊이 검사). 정품 1인칭 팔(손 패스)은 그대로 그려지므로 둘이 겹칠 수 있다 — 모드가 팔 뼈를 `actor_fp_hide` 로 숨기거나 그대로 둔다. 머리는 카메라가 안에 들어가니 숨겨라.
- 그리기는 호스트가 놓인 배우가 하나도 없으면 엔티티마다 묻지 않는다 (`on()` 원자 값 하나).

SDK: `mc189_mod!(T, abi = 4, …)`, `mc189_mod_sdk::anim::{Model, Clip, Actor, body}`.

## 4. 게임 연결 (공유 파일 수정 — 병합 충돌 예상 위치)

| 파일 | 수정 |
|---|---|
| `src/mods/abi.rs` | `pub const ABI_V4: u32 = 4;` 한 줄 (v4-core 와 같은 줄) |
| `src/mods/host.rs` | `instantiate` 의 판 수락에 `ABI_V4` + 「v4 import 는 4 에서만」 거부, `State.anim` 필드·초기값, `mem_of` 를 `pub(super)`, `linker` 에 `anim::host::link`, 맨 끝 창구 `impl State`(image_count·image·mod_id·bundle_get)·`impl Host`(each_state·each_state_mut) |
| `src/mods/mod.rs` | `pub mod anim;` |
| `src/mods/res.rs` | 묶음 확장자 `.animation.json`·`.glb`·`.bbmodel` |
| `src/mods/tests.rs` | `abi_and_exports_rejected` 의 거부할 판 4 → 5 |
| `src/main.rs` | `mod mod_anim_draw;` |
| `src/entity.rs` | `begin_frame` 호출(m3d begin_frame 뒤), 1인칭 몸(내 몸 건너뛰기 직전), `draw_living` 의 몸 자리(m3d 뒤), 플레이어 뼈 자리(v3 push_attached 뒤), 함수 `anim_first_person` |
| `mods-sdk/src/lib.rs` | `pub mod anim;`, `ABI_VERSION_V4`, 매크로 `abi = 4` 줄 (v4-core 와 겹침) |

## 5. 시험 (`cargo test --release`)
- 파서: `glb_reads_skeleton_mesh_and_clips`, `glb_unskinned_mesh_follows_its_node_and_normals_fill`, `glb_rejects_bad_files`(판·버퍼 밖 접근자·uri·고리·뼈 수·JOINTS 밖·크기), `bbmodel_reads_groups_cubes_and_animations`(면 감김·UV 정규화·locator 건너뜀), `bbmodel_new_format_groups_and_errors`, `bedrock_animation_json_binds_by_bone_name`(glb 클립을 bbmodel 에 붙이기 포함). 시험 파일은 전부 코드로 만든다 (`tests.rs` 의 `Glb` 쓰개, `BB` 상수).
- 수치: `linear_rotation_is_slerp_and_skins`(0.5초 = 정확히 45°, 정점 (−√½, 1+√½, 0)), `step_and_cubic_interpolation`(에르미트 접선 0 → 1.15625), `blend_two_to_four_layers`(반반 45°, 1:3 67.5°, 세 층 60°, 합 0.5 → 45°), `bbmodel_keys_add_to_rest_with_bedrock_signs`, catmullrom 22.5°, `crossfade_moves_weight_and_drops_old_layer`(0.25초에 0.5/0.5, Once 자동 내림, 가장 가벼운 칸), `bone_offsets_and_first_person_hide`.
- 스키닝(헤드리스): `skinning_rest_is_bind_pose`, 위 수치 시험의 정점 위치, `example_anim_tail_loads`(36 삼각형, 꼬리 끝이 배우 −Z).
- 호스트: `v4_anim_imports_load_play_and_place`(wat 모드: 핸들·잘못된 그림 -1·클립 붙이기·찾기·길이·배우 둘·몸/뼈 자리·배율 자름·숨김 표), `v4_anim_imports_need_abi_4`.
- **보이는 것만**: `visual_only_packets` — 같은 입력 120틱 물리 궤적을 모드 없이 / 애니 모드를 켜고 매 틱 배우를 흘리고·섞고·스키닝하며 돌려 C03~C06 `encode_cmd` 바이트가 같음, 모드 출력(채팅·채널·행동·소리) 없음.
- 그리기 좌표: `mod_anim_draw::tests::actor_space_maps_front_up_into_game_frames`.

## 6. 남은 일
- 화면 확인 전부 (SHOTS-TODO `v4-anim-tail`): 꼬리 위치·방향, Blockbench 키 부호, 1인칭 몸, 몹 몸 자리.
- SDK `mc189_res!` 이름 규칙에 `.glb`·`.bbmodel` (지금은 호스트만 받음).
- 몹(좀비 등 biped)의 정품 뼈 자리 — 지금은 플레이어만 (v3 attach 와 같은 범위). 몸 자리는 몹도 된다.
- 맞음 빨강·투명화·발광 뼈 없음 (모드 배우는 늘 알파 1, 블록 라이트맵).
- GPU 스키닝 (많은 배우에서 CPU 비용을 재 보고 결정). 지금은 배우마다 프레임마다 자세 섞기 + 정점 변환.
- glb: sparse·여러 버퍼·내장 그림·모프 타깃·KHR 확장. bbmodel: mesh 요소, bezier 손잡이, 키 pre/post 둘 다 (지금 data_points[0]).
- 서버로 남에게 같은 애니를 보이기 (v3 §4 치장 채널처럼) — 이번 레인 밖.

## 7. handoff
- 커밋: `1f37916`(핵심·파서·import·그리기·시험), `89844a1`(SDK·abi=4 매크로·예제), 이 문서·SHOTS-TODO 커밋.
- 병합 때 v4-core 와 겹칠 곳: `abi.rs` ABI_V4, `host.rs` instantiate 판 수락 줄, SDK `lib.rs` ABI_VERSION_V4·매크로 줄, `tests.rs` 의 거부 판 숫자. v4-core 의 공통 판정이 들어오면 anim 쪽 「v4 import 는 4 에서만」 검사를 그 틀로 옮기고 `anim::host::IMPORTS` 를 v4 import 목록에 합치면 된다.
- 예제 wasm 빌드: `cd mods-examples/anim_tail && CARGO_TARGET_DIR=<저장소>/target/mod-examples cargo build --release --target wasm32-unknown-unknown` (tools/mkmod.sh 는 ~/.config/mc189rs/mods 로 복사하니 시험 때는 쓰지 말 것).
- `mods::tests::examples_load_tick_hud_world` 는 target/mod-examples 에 예제 11개가 빌드돼 있어야 통과한다 (이 레인에서 빌드해 확인함). `v3_call_mod_roundtrip_and_errors` 는 부하가 클 때 2ms 시간 예산(R5)으로 가끔 실패한다 — 혼자 돌리면 통과 (이 레인 변경과 무관, 기존 시간 의존 시험).
