# mods v4-render — 후처리·그림자·모델 교체·동적 조명 (claude/v4-render)

기준 integ `d3bb01a`. 전체 그림은 `mods-v4.md`, 로드맵 「v4 렌더」.
이 레인은 **렌더러 핵심**이라 기본 화면을 절대 바꾸지 않는 것을 첫 원칙으로 둔다.

## 0. 원칙 — 꺼져 있으면 픽셀 단위로 지금과 같다

- 후처리 효과가 하나도 안 켜져 있으면 `Renderer::post` 는 `None` 이다. 장면은 예전처럼 **서피스에 바로** 그린다.
  색 텍스처·합성 패스를 만들지도, 깊이를 읽지도 않는다.
- 그림자가 꺼져 있으면 그림자 텍스처·셰이더 변형·파이프라인을 만들지 않는다.
- 모드가 없으면 메셔는 `mod_render::block_variant` 의 원자 읽기 한 번(`ANY=false`)만 한다.
  엔티티도 `ENT_ANY` 원자 읽기 한 번.
- 켜는 길은 둘뿐: v4 모드의 `mc_render` import, 또는 사용자 셰이더 팩(`MC189RS_SHADER_PACK`).
- 전부 **시각 전용**이다. 히트박스·충돌·물리·서버로 가는 C03~C06 바이트는 그대로다 (시험으로 고정).
- 옵티파인/Iris **GLSL 은 지원하지 않는다** (미확인). 우리 WGSL 팩 형식만 받는다.

## 1. 후처리 파이프라인 (`src/render_post.rs`, `src/post.wgsl`)

```
장면(색+깊이) ──> [밝은 부분 추출(½해상도)] ──> [가로 흐림] ──> [세로 흐림]
      │                                                              │
      └────────────────────> [합성: 안개→물→동적 조명→블룸→색보정→비네트] ──> 화면
                                                                        (그다음 HUD 는 후처리 없이 화면에)
```

- 장면 색은 서피스와 같은 포맷(비 sRGB), 깊이는 기존 `Depth32Float`(역 Z, 가까움=1)에 `TEXTURE_BINDING` 을 더해 읽는다.
- 효과: `bloom`(문턱·강도·무른 정도), `vignette`(강도·무른 정도), `lut`(16³ 3D LUT + 채도·대비·밝기),
  `fog`(거리 기반 안개 색), `water`(화면 공간 물 반사 근사), `dyn_light`(깊이로 월드 좌표를 복원해 더하기만),
  `shadow`(아래 §2).
- HUD 는 합성 뒤 화면에 그린다 — 블룸·비네트가 HUD 글자를 흐리지 않는다.
- 화면 크기가 바뀌면 텍스처만 새로 만든다. 효과를 끄면 텍스처는 남겨 두고 다시 쓰지 않는다(메모리만).
- 물 반사는 수면을 평면 `y = water_level` 로 보고, 수면 아래로 보이는 픽셀에 반사 방향의 화면 색을 섞는다.
  정확한 물 표면 판정·가림·노멀은 없다 (미확인). 모드/팩이 `water_level` 을 정한다 (기본 62).
- 동적 조명은 가림(그림자)이 없다 — 벽 너머도 밝아질 수 있다 (미확인).

## 2. 그림자 맵 (`src/render_shadow.rs`)

- 해/달 방향 한 장, 2048² `Depth32Float`. 정품 `celestialAngle` 에서 방향을 근사한다
  (0 = 해돋이 동쪽, 0.25 = 정오; 정확한 정품 각도는 미확인).
- 보이는 지형의 불투명·컷아웃 섹션을 같은 간접 그리기 버퍼로 한 번 더 그린다.
  그림자 패스는 프래그먼트가 없다 → **컷아웃 잎은 알파를 안 보고 상자 전체로 그림자를 낸다** (미확인).
  엔티티·손·입자는 그림자를 안 낸다 (미확인).
- 본 패스의 지형 셰이더는 `shader.wgsl` 의 표식(`//@@SHADOW_*@@`)을 치환한 **변형 모듈**을 쓴다.
  변형에서만 월드 좌표 varying 과 group 1 바인딩이 생기고, 3×3 PCF 로 `shade()` 결과에 곱한다.
  꺼져 있으면 원래 셰이더 모듈·파이프라인을 그대로 쓴다.
- `shadow_strength` uniform (0..1, 기본 0.65).

## 3. `mc_render` ABI (`src/mods/render.rs`)

`mc_abi = 4` 모드만 링크된다. 문지기 없음(`allow`) — 보이는 것만 바꾼다.
결과 규칙은 v2/v3 와 같다: 성공 0, 실패 -1, 메모리 밖은 트랩.

| 함수 (wasm 시그니처) | 결과·뜻 |
|---|---|
| `post_pass(name_ptr i32, name_len i32, on i32) -> i32` | 내장 효과 켜기/끄기. 이름: `bloom`·`vignette`·`lut`·`fog`·`water`·`dyn_light`·`shadow`. 모르는 이름 -1 |
| `post_uniform(name_ptr i32, name_len i32, v f32) -> i32` | uniform 설정(범위 밖은 자름). 이름은 §4 표. 모르는 이름·NaN -1 |
| `post_enabled() -> i32` | 효과가 하나라도 켜져 있으면 1 |
| `block_model_override(id i32, meta i32, model_ptr i32, model_len i32, tex_ptr i32, tex_len i32) -> i32` | 블록 `id:meta` 의 **보이는 모델**을 ModelFileV1 JSON 으로 교체. `meta = -1` = 그 id 전체. `tex` = 아틀라스 텍스처 이름. 최대 64개/모드 |
| `entity_model_override(kind i32, model_ptr i32, model_len i32, tex i32) -> i32` | 엔티티 종류의 몸을 v3 ModelFileV1 + `image_load` 핸들로 교체. 최대 64개/모드 |
| `entity_anim_override(kind i32, anim i32) -> i32` | 엔티티 종류의 몸을 v4 anim 모델(`anim_load` 핸들)의 **쉬는 자세**로 교체 |
| `dyn_light(x f64, y f64, z f64, argb u32, radius f32, ticks i32) -> i32` | 동적 조명 하나를 ticks(1..=200) 동안. 반지름 0.1..=32, `Argb(0)` = 흰색. 모드당 32개 |

- 엔티티 종류 번호: `-1` 플레이어, `0..=255` Spawn Mob type, `1000+` Spawn Object type.
- 블록 모델 텍스처 이름은 `blocks/stone`, `minecraft:blocks/stone`, `textures/blocks/stone.png` 를 모두 받는다
  (아틀라스에 없는 이름이면 그 요청만 건너뛴다).
- 블록 모델은 지형 메셔가 그 블록만 다른 `Variant` 로 굽는다. 액체·타일 엔티티처럼 `render != 3` 인 블록은 대상이 아니다.
  모델이 바뀌면 불러온 청크를 전부 다시 짓는다 (요청이 바뀔 때만).
- 모델 공간 규약(ModelFileV1): 픽셀, Y 아래, 앞 +Z, 회전점 기준. 블록은 가운데가 원점이며
  `from [-8,-8,-8] size [16,16,16]` 이 정확히 1블록이다. 면 법선으로 면 밝기·방향을 정하고 컬링은 끈다.
- 교체는 **그리기만** 바꾼다. 히트박스·충돌·액체 판정·서버 판정은 그대로다.
- 텍스처는 ModelFileV1 `tex` 크기의 **시트**여야 한다 (예: 16³ 큐브 = 64×32). 아틀라스에 그런 시트가 없으면
  기존 16×16 블록 텍스처의 일부만 보인다. 자원 묶음 PNG 를 아틀라스 레이어로 넣는 것은 남은 일이다.
  큐브가 UV 펼침 때문에 전부 버려지면 그 요청은 무시하고 원래 블록을 그린다.

## 4. uniform 표

| 이름 | 기본 | 범위 | 뜻 |
|---|---:|---|---|
| `bloom_strength` | 0.8 | 0..4 | 블룸 더하기 세기 |
| `bloom_threshold` | 0.72 | 0..1 | 밝은 부분 문턱 |
| `bloom_knee` | 0.12 | 0.001..0.5 | 문턱의 무른 폭 |
| `vignette_strength` | 0.55 | 0..1 | 가장자리 어둡게 |
| `vignette_softness` | 0.55 | 0.05..1 | 비네트 폭 |
| `lut_mix` | 1.0 | 0..1 | LUT 섞기 |
| `saturation` | 1.0 | 0..2 | 채도 |
| `contrast` | 1.0 | 0.25..2 | 대비 |
| `brightness` | 0.0 | -0.5..0.5 | 밝기 |
| `fog_strength` | 0.5 | 0..1 | 후처리 안개 세기 |
| `fog_start` / `fog_end` | 48 / 128 | ≥0 | 안개 시작·끝 (블록) |
| `water_strength` | 0.45 | 0..1 | 물 반사 세기 |
| `water_level` | 62.0 | -64..512 | 수면 높이 |
| `water_ripple` | 0.02 | 0..0.2 | 물결 흔들림 |
| `light_strength` | 1.0 | 0..4 | 동적 조명 세기 |
| `shadow_strength` | 0.65 | 0..1 | 그림자 세기 |

## 5. 셰이더 팩 형식 (우리 것)

폴더 하나 + `pack.json` + `.wgsl` + 선택 `lut.rgba`. 환경 변수 `MC189RS_SHADER_PACK=<폴더>` 로 켠다.
`pack.json`:

```json
{
  "name": "예시 팩",
  "version": 1,
  "enable": ["bloom", "vignette", "lut"],
  "uniforms": { "bloom_strength": 0.9, "lut_mix": 0.6 },
  "passes": {
    "bright": "bright.wgsl",
    "composite": "composite.wgsl"
  },
  "lut": "lut.rgba"
}
```

- `enable`: 켤 효과 이름(§4 목록). `uniforms`: uniform 이름→값.
- `passes`: 선택. `bright`(밝은 부분 추출 + 가로/세로 흐림)와 `composite`(합성)를 덮어쓸 수 있다.
  파일은 **완전한 WGSL 모듈**이어야 하며 `vs_post` 와 해당 단계 entry point 를 모두 정의해야 한다.
  `bright` 를 덮어쓰면 `fs_bright`·`fs_blur_h`·`fs_blur_v`, `composite` 는 `fs_composite` 가 필요하다.
  바인딩은 `src/post.wgsl` 과 같다: group0 binding0 uniform, 1 장면 색, 2 깊이, 3 샘플러, 4 LUT 3D, 5 블룸, 6 깊이 샘플러.
- `lut`: 16×16×16 RGBA8 = 131072 바이트 날것(`.rgba`). 없으면 항등 LUT.
- 로드할 때 `naga` 로 먼저 검사한다. 틀린 파일은 팩 전체를 건너뛰고 한 줄 경고만 낸다.
- **옵티파인/Iris GLSL(shaders/ 폴더의 .fsh/.vsh)은 읽지 않는다** — 미확인·미지원.

## 6. 성능

- 끈 상태: 후처리 텍스처 0, 그림자 텍스처 0, 셰이더 변형 0. 프레임 경로는 예전과 같다.
  모드가 없으면 메셔·엔티티마다 원자 읽기 한 번.
- 켠 상태(측정: RTX 2080 Vulkan, 1280×720, **월드 없이 하늘만**, `cargo test --release -- --ignored bench_post_cost --nocapture`):
  끔 0.10ms, 전부 켬(블룸·비네트·LUT·안개·물·동적 조명 8개·그림자) 0.21ms/프레임.
  월드 지형이 있으면 그림자 패스가 보이는 섹션 수만큼 추가된다 (이 시험은 지형 0 — 실제 비용 미확인).
- 후처리 합성 bind group 은 지금 프레임마다 다시 만든다 (깊이 뷰가 바뀔 때만 캐시하면 더 줄일 수 있다 — 남은 일).

## 7. 시험

| 시험 | 고정하는 것 |
|---|---|
| `render::tests::post_off_is_pixel_stable_and_on_draws` | 후처리 끈 두 프레임 픽셀 동일(기본 화면 불변), 켜면 화면 변화, GPU 파이프라인 유효 |
| `render::tests::world_border_pass_validates` | 기존 렌더 경로 회귀 없음 |
| `shader_check::wgsl_shaders_validate` | `post.wgsl`·그림자 변형 WGSL naga 검증 |
| `render_post::tests::*` | 기본 전부 꺼짐, 이름·범위, LUT 항등 |
| `render_shadow::tests::*` | 표식 치환, 빛 방향 단위벡터 |
| `mod_render::tests::렌더_모드를_켜도_c03_c06_바이트가_같다` | 60틱 걷기·회전·점프·달리기 C03~C06 바이트 동일, 채팅·채널·행동·카메라·줌·홀드 없음 |
| `mod_render::tests::모델을_블록_공간_육면체로_굽는다` | ModelFileV1 → Variant 6면, 0..1 블록 공간, uv 0..16 |
| hosttest `render_glow_는_키로_블룸_비네트_LUT_를_켜고_끈다` | 예제가 키로 켜고 끄며 uniform 설정 |
| `tools/mods-check.sh` | `mc_render` 시그니처·ABI 4 검사 (예제 render_glow 통과) |

## 8. 미확인

- 화면: 블룸 세기·문턱, 비네트 폭, LUT 색, 안개 색이 보기 좋은지 (SHOTS-TODO 에서 개발 PC 확인).
- 그림자: 방향·바이어스·PCF 크기, 컷아웃 잎 그림자, 엔티티 그림자 없음, 그림자 경계 떨림(shimmer).
- 물 반사: 수면 판정이 평면 근사라 계단·가림 오류가 있을 수 있다.
- 동적 조명: 가림 없음, 손 횃불 위치 근사(카메라 앞 0.35칸), 불타는 엔티티 판정은 메타 0 bit0.
- 셰이더 팩: 실제 사용자 팩으로 검증 안 함. `bright` 덮어쓰기 인터페이스는 문서뿐.
- 성능: 월드 지형이 있는 실제 장면의 그림자 비용은 미측정.

## 9. 남은 일

- 후처리 bind group 캐시(깊이 뷰 포인터), 그림자 맵 텍셀 스냅(떨림), 컷아웃 그림자 프래그먼트.
- 물 반사에 노멀/가림(깊이 비교) 추가, 수면 자동 높이(바이옴·물 블록에서).
- 블록 모델 교체의 자원 묶음 PNG 텍스처(아틀라스 추가 레이어) — 지금은 기존 아틀라스 이름만.
- 모델 교체 해제 import(`block_model_clear`)·우선순위(모드 여럿).
- 후처리 효과 상태는 전역이다. 모드 여럿이 같은 효과를 켜면 마지막 호출이 이기고, 모드가 내려갈 때
  스스로 끄는 규약(`shutdown`)이다 — 모드별 소유권·자동 해제는 남은 일.
- 모드가 **새 WGSL 패스를 추가**하는 import 는 없다 — 지금은 내장 효과 켜기/끄기와 셰이더 팩의 `passes` 덮어쓰기뿐이다.
- 화면 확인(SHOTS-TODO)과 실제 팩 예제.

## 10. 공유 파일 수정 위치 (병합 때 충돌 볼 곳)

- `src/render.rs` — `Renderer` 필드(post/post_pack/shader_terrain/shadow/shadow_globals/shadow_world_bind), `Env.dyn_lights`,
  깊이 usage, `render()` 안 후처리 대상·그림자 패스·합성·post 복원, tests 2개+bench.
- `src/shader.wgsl` — 표식 주석 4개(`@@SHADOW_GLOBALS@@`·`@@VOUT_EXTRA@@`·`@@VS_EXTRA@@`·`@@SHADE_EXTRA@@`)만. 기본 모듈은 그대로.
- `src/mesh.rs` — `mesh_block` 의 `let var` 한 곳(cfg mods).
- `src/entity.rs` — `living_model` 의 `push_entity_kind` 호출 한 곳.
- `src/play.rs` — `env()` 의 `dyn_lights`, `dyn_lights()` 함수, `apply_render_mods()`·`mods_frame` 첫 줄, `apply_packs` 의 재적용.
- `src/mods/mod.rs` — `pub mod render;`·`render_reqs`·`render_lights`, `after_load`/`leave` 의 `dirty()`.
- `src/mods/v4.rs` — `MODULES` 한 줄. `src/mods/render.rs` 새 파일.
- `src/main.rs` — `mod render_post;`·`mod render_shadow;`·`mod mod_render;`.
- `src/prof.rs` — `Sec::RPost` 한 칸(N 24→25).
- `src/shader_check.rs` — post·그림자 검사 두 줄. `Cargo.toml` — `naga` 의존성(개발→일반).
- `tools/mods-check.sh` — `V4_MODULES` `mc_render` 표.
- `mods-sdk/src/lib.rs` — `pub mod render;` 한 줄. `mods-sdk/hosttest` — Host 필드·stub·시험.

## 11. handoff

- 브랜치 `claude/v4-render` (기준 `d3bb01a`), push 안 함 — 총괄이 병합.
- 빌드/시험: `CARGO_TARGET_DIR=<빌드 캐시 폴더> nice cargo build --release -j3`,
  `cargo test --release -j3`. 예제는 `mods-examples/render_glow` 에서
  `cargo build --target wasm32-unknown-unknown --release`, hosttest 는 그 예제의 폴더 `target/` 을 본다.
- 기본 화면 불변: `post_off_is_pixel_stable_and_on_draws` + 기존 `rend_golden`·`shader_check` 통과.
- 실제 화면 확인은 `SHOTS-TODO.md` 「v4 렌더」 항목.
