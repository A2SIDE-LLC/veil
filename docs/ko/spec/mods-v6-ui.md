# mods v6 레인 C — 자유 UI 그리기 `mc_ui2`

브랜치 `claude/v6c` (integ 39842eb 에서). 클라 전용·그리기 전용. 이득을 주는 정보는 하나도 더 읽지 않는다 — 이미 있던 읽기 API(mc_hud·화면 이벤트)로 얻은 것을 **예쁘게 그리기만** 한다.

## 1. 한눈에

- 새 import 모듈 `mc_ui2` (V4Module, 허용 묶음 `ui`). `mc_abi` ≥ 4 모드가 import 하면 링크된다.
- 그리기는 `mc_hud`(HUD) 와 모드 화면 그리기(이벤트 10) **안에서만** 받는다. 밖에서 부르면 아무것도 안 하고 0.
- 좌표 단위는 **GUI 픽셀 f32** (hud_rect 와 같은 ScaledResolution 뒤 좌표). 소수 그대로. 셰이더가 실제 창 픽셀에서 가장자리를 부드럽게 하므로 GUI 배율·창 크기와 상관없이 선명하다.
- 색은 `0xAARRGGBB` (미리 곱하지 않은 알파). 반환 `i32` 1 = 그렸음/됨, 0 = 버림(자르기 밖·한도·그리기 밖).
- **아무 모드도 mc_ui2 를 안 쓰면** Hud 그리기 명령 순서·바인딩은 예전 그대로다 (§6 픽셀 동일 확인).
- 코드: `src/ui2/` (paint·font·gpu·shot), `src/mods/ui2.rs` (import), SDK `mods-sdk/src/ui2.rs`, 예제 `mods-examples/ui_showcase`.

## 2. API 표 (`mc_ui2`)

wasm 형식: F=f32, I=i32/u32, D=f64. `tools/mods-check.sh` 의 표와 같다.

| 함수 | 인자 → 반환 | 하는 일 |
|---|---|---|
| `frame_time` | () → D | 단조 시각(초). 어디서나 |
| `frame_dt` | () → F | 같은 종류(HUD/화면) 이전 그리기와의 간격(초, 0..0.25) |
| `save` / `restore` | () → I | 변환·알파·자르기 깊이·그라데이션·글자모양 저장/복원 (깊이 32) |
| `translate` `scale` | (x, y) | 현재 변환에 곱함 |
| `rotate` | (rad) | 시계 방향(화면 y 아래) |
| `alpha` | (a) | 알파 곱 (0..1) |
| `clip_push` / `clip_pop` | (x,y,w,h) → I / () → I | 자르기 상자(현재 변환의 AABB) 겹침 쌓기 (깊이 32). 돌린 변환에선 AABB 로 자름 |
| `grad_linear` | (x0,y0,x1,y1, argb0, argb1) | 다음 도형부터 선형 그라데이션 (지역 좌표) |
| `grad_radial` | (cx,cy,r, argb0, argb1) | 원형 그라데이션 |
| `grad_none` | () | 그라데이션 끄기 |
| `image_filter` | (nearest) | 1 = 가장 가까운 점, 0 = 선형 (기본) |
| `text_style` | (line_mul, tracking) | 줄 간격 배수(0.5..4), 글자 사이(GUI px, -4..32) |
| `rect` | (x,y,w,h, r_tl,r_tr,r_br,r_bl, argb) → I | 모서리마다 반지름 다른 SDF 둥근 사각형 |
| `stroke` | (x,y,w,h, r×4, width, argb) → I | 테두리 (상자 안쪽으로 width) |
| `circle` | (cx,cy,r, width, argb) → I | width 0 = 채운 원, >0 = 고리 |
| `arc` | (cx,cy,r, width, a0, sweep, argb) → I | 호 (둥근 끝, 라디안, a0 0=오른쪽, 시계 방향) |
| `line` | (x0,y0,x1,y1, width, cap, argb) → I | cap 0=평평 1=둥근 |
| `shadow` | (x,y,w,h, radius, blur, argb) → I | 둥근 상자 그림자 (가우스, σ = blur/2) |
| `blur` | (x,y,w,h, r×4, strength, tint) → I | 뒤 배경 흐림 (0..1) + 색 덮기. 흐림을 못 하는 표면이면 tint 만 |
| `image` | (h, x,y,w,h, u0,v0,u1,v1, argb) → I | image_load/res_image 그림을 uv 로, argb 로 색 곱 |
| `image_nine` | (h, x,y,w,h, l,t,r,b, k, argb) → I | 9분할 (인셋은 그림 픽셀, k = 화면 배율) |
| `font_load` | (ptr, len, index) → I | TTF/OTF/TTC 를 올림. 모드 안 번호(0..) 또는 -1 |
| `font_fallback` | (f, fb) → I | f 에 없는 글자를 fb 에서 찾기 (사슬 최대 4) |
| `font_metrics` | (f, size, out) → I | out 16B: ascent, descent, line_gap, line_height (f32, GUI px) |
| `text` | (f, x, y, size, weight, argb, ptr, len) → F | 한 줄 (y = 줄 위). 반환 = 폭 |
| `text_box` | (f, x,y,w,h, size, weight, argb, align, ptr, len) → F | 상자 안 줄바꿈·정렬·자르기. 반환 = 쓴 높이 |
| `text_measure` | (f, size, weight, max_w, ptr, len, out) → I | out 12B: 폭, 높이(f32), 줄 수(u32). max_w ≤ 0 이면 줄바꿈 없음. 그리기 밖에서도 됨 |
| `hit` | (x,y,w,h) → I | 마지막 마우스 자리가 (현재 변환·자르기 기준) 상자 안인가 |

- align 비트: 가로 0=왼 1=가운데 2=오른 · 세로 0=위 4=가운데 8=아래 · 16=넘치면 `…`.
- weight: 100..900 (400 기본). 글꼴에 `wght` 가변 축이 있으면 그 값을, 없으면 600 이상일 때 가짜 굵게(팽창).
- size: em 크기 1..256 GUI px.

### 2.1 한도

| 항목 | 값 |
|---|---|
| 프레임당 도형(글리프 포함) | 모드마다 16384 (넘치면 버리고 0) |
| 글꼴 | 모드마다 8개, 한 개 16 MiB, 합 32 MiB |
| 글자 한 번 | 8192 바이트 (UTF-8) |
| 그림 (image_load·res_image) | mc_ui2 를 쓰는 모드는 **64장** (예전 16) |
| 변환/자르기 깊이 | 32 / 32 |

### 2.2 화면 이벤트·휠

- 화면 그리기 이벤트(10) 데이터가 32B 로 늘었다: 예전 20B 뒤에 `dt f32 @20`, `time f64 @24`. 앞 20B 는 그대로라 예전 모드는 영향 없음.
- 모드 화면에서 마우스 휠 = `EV_SCREEN_MOUSE` 버튼 8(위)·9(아래), down=1, 마지막 마우스 자리.

## 3. SDK (`mc189_mod_sdk::ui2`)

`rect(x,y,w,h, Radii::all(4.0), argb)`, `stroke`, `circle`, `ring`, `arc`, `line`, `shadow`, `blur`, `image`, `nine`, `saved(|| ..)`, `clip(x,y,w,h, || ..)`, `translate/scale/rotate/alpha`, `linear_gradient/radial_gradient/no_gradient`, `Font::load(bytes)`·`fallback`·`metrics`·`draw`·`draw_box`·`measure`·`width`, `align::*`, `weight::*`, `mix`·`fade`, `time()`·`dt()`.

`ease` 모듈: linear, in/out/in_out quad·cubic, out_quart, in_out_sine, out_back, out_elastic, smoothstep, `approach(cur, target, rate, dt)` (프레임 무관 지수 접근). `Anim::new(secs)` + `step(on, dt)` + `eased(f)` 로 토글 애니메이션.

## 4. 구현

### 4.1 그리기 (src/ui2/gpu.rs)

- 인스턴스 SDF 사각형 하나의 큰 파이프라인 (Inst 176B). 종류: 둥근 사각형·테두리·원/호·선·그림자·글리프·그림·흐림.
- 가장자리 AA 는 `fwidth` 로 실제 픽셀 폭. 자르기는 조각 셰이더에서 GUI 좌표로(배치를 끊지 않음).
- 그림자 = Evan Wallace 의 둥근 상자 가우스 근사 (±3σ 밖은 계산 생략). SDF 식은 Inigo Quilez (sdRoundBox, sdArc). 출처는 THIRD_PARTY.md.
- Hud 의 배치 줄에 `Blend::Ui2` 를 더해 `hud_*` 와의 앞뒤 순서를 지킨다. ui2 묶음 다음엔 Hud 바인딩을 다시 건다. ui2 가 없으면 그 코드는 돌지 않는다.
- 바인드 그룹은 (모드 그림 배열, 흐림 텍스처) 가 같으면 다시 만들지 않는다.

### 4.2 글꼴 (src/ui2/font.rs)

- **ab_glyph 0.2.32 (Apache-2.0) + ttf-parser 0.25 (MIT/Apache-2.0)** — 순수 러스트, 둘 다 이미 Cargo.lock 에 있었다(sctk-adwaita 경유). 새 C 의존성 없음.
- 글리프는 **실제 창 픽셀 크기**로 래스터해 R8 2048² 아틀라스에 선반 배치. 돌림 없는 변환이면 픽셀에 맞춰 놓아 선명. 돌리면 선형 표본.
- 아틀라스가 차면 비우고 그 프레임을 다시 채운다 (`atlas_resets` 셈).
- 줄바꿈: 공백, 한자·가나 사이. 한글은 어절 단위, 어절이 줄보다 길면 글자 단위.
- 자간: `kern` 표만. **GPOS·셰이핑(아랍어·인도 문자 합자) 없음** — 한글·한자·라틴은 문제없다.
- 예제 글꼴: Noto Sans CJK KR 의 부분집합(쓰는 글자만, pyftsubset, 40KB 남짓 ×2). **SIL OFL 1.1**, © Adobe, 예약 글꼴 이름 없음. `mods-examples/ui_showcase/assets/OFL.txt` 동봉.

### 4.3 배경 흐림

- 그 프레임 화면 텍스처(표면에 COPY_SRC 가 있을 때, 아니면 오프스크린 대상)를 복사 → 반 해상도 이중 kawase 내림 5단 → 그릴 때 `strength*4` lod 에서 8탭 올림 표본.
- 흐림 도형이 하나도 없으면 복사·내림을 하지 않는다.
- 표면에 COPY_SRC 가 없으면 tint 판만 그린다 (미확인 — 이 경로는 실기에서 안 봤다).

## 5. 비용 (빌드 서버 GTX 750, 1600×900, `mc189 ui2test --bench 6`)

`ui2test` 는 헤드리스로 배경(파노라마·색띠·글자) 위에 진짜 wasm 모드를 돌려 prof 구간(Sec::Mods, RHud)과 GPU 타임스탬프를 잰다.

| 상황 | 모드 호출 | Hud CPU | GPU | 도형 수 |
|---|---|---|---|---|
| 화면없음 | 0 | 0.0641 ms | 0.2422 ms | |
| 빈 모드화면 | 0.0032 ms | 0.0654 ms | 0.2450 ms | |
| 예제 화면 | 0.2322 ms | 0.2807 ms | 2.5138 ms | 210 |
| 예제 HUD | 0.0188 ms | 0.1850 ms | 0.5197 ms | 16 |

- 최적화 뒤 값이다 (그림자 ±3σ 밖 계산 생략 + 바인드 그룹 캐시). 프레임 수: 화면없음 6443, 빈 모드화면 6372, 예제 화면 1614, 예제 HUD 4458 (1600×900, 6초씩).
- 최적화 전 같은 명령 값: 화면없음 0.063/0.240, 빈 모드화면 0.0033/0.064/0.244, 예제 화면 0.259/0.376/2.72, 예제 HUD 0.024/0.233/0.529. 화면 GPU 가 2.72→2.51 ms, Hud CPU 가 0.376→0.281 ms 로 줄었다. 나머지는 측정 흔들림 안.
- "빈 모드화면" = 손으로 짠 아무것도 안 그리는 화면 모드 (mc_ui2 안 씀).
- 예제 화면 무게는 대부분 전체 화면 흐림 패널 + 큰 그림자. 빼고 재면: 흐림 끔 2.14ms, 그림자 끔 1.82ms, 둘 다 끔 1.24ms (최적화 전 값 — 최적화 뒤 재측정은 안 했다).

## 6. 픽셀 동일 확인

두 바이너리를 같은 조건으로 돌려 **픽셀 단위로** 비교했다.

- A = 손대지 않은 integ 39842eb 빌드 (`v6c-lane/mc189-base`), B = 이 브랜치 빌드.
- `hudtest` 변형 5가지: 기본, `--extended`, `--scale 2`, `--unicode`, `--extended --scale 3 --unicode`.
- 크기 3가지(1600×900·1280×720·854×480) × 변형 5가지 = 15쌍. 전부 `PIL.ImageChops.difference` 의 bbox 가 `None` — **픽셀 완전 동일**.
- PNG 파일 바이트는 같지 않다. HUD 우측의 `Mem:` 줄이 실행마다 다른 RSS 를 찍기 때문이고, 같은 바이너리끼리 비교해도 바이트가 달라진다. 픽셀 비교로 확인했다.
- 명령: 두 폴더에서 각각 `mc189 hudtest <변형>` → `.scratch/screens/hud-*.png` → `python3 pixdiff.py A B`.
- 한 번(최초 빌드 직후) 화면 사진 3장이 UI 없이 나온 적이 있다. 같은 바이너리로 그 뒤 20여 회 다시 돌리면 매번 정상이고 원인은 **미확인**. 위 픽셀 동일 확인은 정상으로 나온 회차의 사진으로 했다.

## 7. 예제 `ui_showcase`

- 오른쪽 Shift(54) 또는 「모드 설정」 → 설정 패널: 흐린 배경, 그림자, 왼쪽 분류 목록, 잘린 스크롤 목록(휠), 카드마다 애니메이션 토글(모서리 3), 9분할 배지, 한글 TTF(보통·굵게).
- HUD: 오른쪽 위 작은 카드 (FPS·핑·호 게이지).
- 알약 모양 버튼·이모지 없음, 모서리 3~6.

## 8. 미확인

- 실제 플레이 창(표면) 경로에서의 그리기·흐림 — 헤드리스 ui2test 는 오프스크린 대상만. 같은 Hud::encode 를 타지만 화면으로 본 적 없음.
- COPY_SRC 없는 표면의 흐림 대신 경로.
- 레인 A(권한 묶음)와의 연결: `mc_ui2` → 묶음 `ui` 이름만 정했다. 허용 판단 코드는 여기서 안 건드림.
- `res_font` (자원 묶음에서 글꼴 읽기) 없음 — 지금은 `include_bytes!` 로 wasm 안에 넣는다.
- GPOS 자간·셰이핑.
- gui 엔티티(인벤토리 사람 모양) 분할 그리기와 ui2 가 같이 있을 때의 순서 — 코드로는 처리했지만 화면 확인 없음.
- 플레이 중 tools/perf-pix.sh — **미확인** (월드·실기 창이 필요한데 이번엔 헤드리스 hudtest·ui2test 만 돌렸다).
