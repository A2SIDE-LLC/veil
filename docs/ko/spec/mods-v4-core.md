# mods v4-core — 공통 틀 + 이펙트 `mc_fx` (claude/v4-core)

전체 그림은 `mods-v4.md`. 이 문서는 v4-core 레인의 설계·ABI 함수 표·남은 일.

## 1. 한 일
- `ABI_V4 = 4` 수락, v4 import 모듈 등록표(`src/mods/v4.rs` `MODULES`), v4 모드에만 v4 링커, 인스턴스 전 문지기(`gate`), 적재 때 `Origin{path, sha256, dev}`.
- 매니페스트 add-only 칸 `caps`·`sig`·`sdk` (`src/mods/meta.rs`).
- `State::ext::<T>()` 레인별 상태 칸 + `pub(super)` 도우미 (`mem_of`·`mem_str`·`mem_write`, `State::mod_id/mod_abi/res_bundle/in_init`, `Live::state/state_mut`).
- roadmap 「v3.5 이펙트」를 `mc_fx` 로: 파티클(정품 종류 + 색·크기·수명), 묶음 `.ogg` 커스텀 소리, 빔(궤적), 화면 색, 화면 흔들림.
- SDK 0.4.0 (`abi = 4` 매크로·`caps`·`SDK_VERSION`·`fx`·`v4` 모듈·`fx::Trail`), 예제 `fx_spell`·`fx_trail`, hosttest·mods-check v4.

## 2. 상태 칸 (`State::ext`)
- `HashMap<TypeId, Box<dyn Any + Send>>`. `ext::<T: Default + Send>()` 은 없으면 만들고, `ext_ref::<T>()` 은 없으면 None (안 쓴 모드 비용 0).
- 모드를 내리거나 다시 불러오면 State 와 같이 사라진다.

## 3. `mc_fx` 함수 표 (호스트 `src/mods/fx.rs`, SDK `mods-sdk/src/fx.rs`)
언제 불러도 된다 (틱·HUD·월드·이벤트). 값이 틀리거나 한도를 넘으면 그 호출만 -1. 메모리 밖은 트랩.

| 함수 (wasm 시그니처) | 결과·뜻 |
|---|---|
| `particle(name_ptr i32, name_len i32, x f64, y f64, z f64, vx f32, vy f32, vz f32, count i32, speed f32) -> i32` | 정품 파티클. 이름은 S2A 이름표(EnumParticleTypes, `pkt::known_particle`). count 1 = `v` 가 속도 그대로 (S2A count 0), count 2..=64 = `v` 는 가우스 퍼짐·`speed` 는 가우스 속도 (S2A count n). 성공 = count, 실패 -1 |
| `particle_ex(name…, x, y, z, vx, vy, vz, argb u32, scale f32, life i32) -> i32` | 하나를 색(0 = 정품)·크기 배율(0 = 정품, 0.1..=8)·수명 틱(0 = 정품, ≤200) 까지. 성공 0 |
| `sound(name_ptr, name_len, x f64, y f64, z f64, vol f32, pitch f32, flags u32) -> i32` | 모드 묶음 `mc189-res` 의 `.ogg`. flags bit0 = 위치 없음(내게만). 볼륨 0..1·피치 0.5..2 로 자름. 분류 「플레이어」, 감쇠 16칸. 성공 0, 없는 자원·초당 한도 -1 |
| `beam(x0, y0, z0, x1, y1, z1 f64, argb u32, width f32, ticks i32) -> i32` | ticks(1..=200) 동안 남고 알파가 선형으로 0 이 되는 선. 모드 선(`r.mod_lines`) 길 그대로 = 깊이 검사 켬. 굵기 1..10 px. 성공 0 |
| `screen_tint(argb u32, ticks i32) -> i32` | 화면 전체 색, ticks 동안 알파가 줄어듦. ticks ≤ 0 이나 알파 0 이면 끔. 정품 HUD 위·모드 HUD 밑. 모드 여럿이면 가장 진한 것 |
| `shake(strength f32, ticks i32) -> i32` | **그리기 카메라만** 흔든다. 0..1, 1 = 각 방향 최대 4픽셀(1/4블록), 위상은 v3 camera_set shake 와 같은 `sin(2πt·1.7)`·`cos(2πt·2.3)`. 모드 여럿이면 가장 큰 것 |

한도 (모드마다): 파티클 초당 **2000**(개수 합), 한 번 **64**개, 소리 초당 **20**, 빔 동시 **256**, 길이 **200**틱(10초), 이름 64바이트.

### 게임 쪽 적용 (`src/mod_fx.rs` 순수 함수 + `src/play/mods_fx.rs`)
- 파티클은 `pkt::spawn_particle` 을 그대로 탄다 = 정품 RenderGlobal.spawnParticle(bfr.b) 의 **16칸 거리 컷·particles 옵션**(줄임이면 1/3 을 최소로, 최소면 안 냄). 기준 위치 = 보는 엔티티 발(`self.feet`). 그다음 `spawn_pkt_particle`(S2A 와 같은 길).
- 소리: `Sound::play_custom(key, bytes, at, vol, pitch)` → 소리 일꾼 `Req::Custom`. 키 `modfx:<모드>:<이름>:<해시>` 로 한 번 디코딩(lewton) 해 캐시. 다시 불러와 바이트가 바뀌면 키도 바뀐다.
- 빔은 `mods::world` 결과 선 목록 뒤에 더하고, 화면 색은 HUD, 흔들림은 `third_person_camera` 뒤(+ v3 camera_set 뒤)에 그리기 카메라에만.
- 묶음 `.ogg`: 호스트 `res.rs` 는 `OggS` 머리만 본다 (디코딩은 처음 낼 때). v1~v3 모드도 묶음에 넣을 수는 있지만 쓸 import 가 없다.

## 4. 경계 시험
| 시험 | 고정하는 것 |
|---|---|
| `mod_fx::tests::fx_모드를_켜도_c03_c06_바이트가_같다` | 60틱(걷기·회전·점프·달리기) 동안 이펙트 모드 유무로 onUpdateWalkingPlayer 선택 + `encode_cmd` 바이트가 같다. 채팅·채널·행동·카메라·줌·홀드·프리룩이 비어 있다 |
| `mod_fx::tests::파티클은_정품_s2a_길을_탄다` | count 1 속도 그대로·색·배율·수명, 16칸 밖 버림, 옵션 최소면 0개, count 10 은 10개 |
| `mods::tests::v4_모드만_v4_import_모듈을_링크한다` | v1·v2·v3·v4·v4(모듈 없음) 로드, v3+mc_fx 거부, 모르는 함수·모듈 실패 |
| `mods::tests::v4_fx_검사와_꺼내기` | -1 경우(모르는 이름·개수 65·없는 소리·NaN), 꺼내면 비움, 시간이 지나면 빔·색·흔들림 사라짐 |
| `mods::tests::v4_예제_fx_spell_fx_trail` | 실제 예제 wasm 을 v1·v3 예제와 같이 올려 키·틱마다 낸 것 확인 |
| `mods::tests::v4_매니페스트_필드는_더하기만` | 옛 JSON 은 빈 값, 새 칸 읽기 |

## 5. 예제
- `mods-examples/fx_spell` — R: 앞 2.5칸에 번개 빔 3·불꽃 24·zap.ogg·보랏빛 번쩍임·흔들림, 이어서 12틱 동안 퍼지는 reddust 고리.
- `mods-examples/fx_trail` — G 로 켜고 끄는, 내 주위를 도는 빛 구슬 + `fx::Trail` 꼬리 + 한 바퀴마다 chime.ogg.
- 소리는 ffmpeg `aevalsrc` 로 직접 합성한 것 (22050 Hz 모노 Vorbis). 화면 확인은 SHOTS-TODO 「v4 fx_spell」·「v4 fx_trail」.

## 6. 남은 일 · 미확인
- (미확인) 화면: 빔 알파 흐려짐·화면 색 위치·흔들림 크기·tinted reddust 색이 보이는 대로인지 (SHOTS-TODO).
- (미확인) 소리: 실제 장치에서 zap/chime 재생·위치 감쇠 (헤드리스 시험은 디코딩까지만).
- `particle_ex` 의 색은 생성 때 한 번 정한다. 정품이 나이에 따라 색을 바꾸는 종류(불꽃 등)는 정품 tick 규칙이 그 뒤를 정한다.
- 커스텀 텍스처 파티클(모드 PNG 스프라이트)은 안 함 — 파티클 셰이더의 아틀라스 확장이 필요 (렌더 레인과 같이).
- 화면 효과는 색 덮기만. 블러·색수차 같은 후처리는 v4 렌더(셰이더) 단계.
- 반복 커스텀 소리(엔진음 같은 .ogg 루프)는 없다 — v3 `sound_loop` 은 정품 이름만. 필요하면 `sound_loop_ex` 후보.
- `--dev-mod` 플래그·서명 검증·서버 허가는 v4-caps.

## 7. 공유 파일 수정 위치 (병합 때 충돌 볼 곳)
- `src/mods/abi.rs` — `ABI_V4` 한 줄 (다른 레인이 같은 줄을 넣었으면 하나만 남김).
- `src/mods/host.rs` — `State.ext` 필드·초기화, `State`/`Live` 도우미, `Host.linker_v4`, `prepare` 튜플에 `Origin`, `instantiate` 앞부분(v4 판정)·판 검사, `mem_*` `pub(super)`.
- `src/mods/mod.rs` — `pub mod fx;` `pub mod v4;`.
- `src/mods/meta.rs` — 칸 3개. `src/mods/res.rs` — `.ogg`. `src/mods/tests.rs` — abi 거부 시험 4→5, 끝에 v4 시험.
- `src/pkt.rs` `known_particle`, `src/particles.rs` `last_mut`, `src/sound.rs` `Req::Custom`·`play_custom`.
- `src/play.rs` — `mod mods_fx;`, 흔들림·빔·`mods_fx()`·화면 색 호출 한 줄씩. `src/main.rs` — `mod mod_fx;`.
- `mods-sdk/src/lib.rs` 매크로(abi = 4 팔 3개·`@body` 에 `[extra]`), `Cargo.toml` 0.4.0, 예제 Cargo.lock SDK 판.
- `tools/mods-check.sh` — `V4_MODULES`·`ABI_VERSIONS`·`.ogg`.

## 8. handoff
- 브랜치 `claude/v4-core` (기준 2624831). push 안 함 — 총괄이 병합.
- 시험: 본체 `cargo test --release -j3` 전체 + `mods-sdk` 18개 + `mods-sdk/hosttest` 37개. 본체 예제 시험 2개(`examples_load_tick_hud_world`·`v4_예제_fx_spell_fx_trail`)는
  `target/mod-examples/...` 에 예제를 미리 빌드해야 하고(각 예제 폴더에서 `CARGO_TARGET_DIR=<저장소>/target/mod-examples cargo build --target wasm32-unknown-unknown --release`),
  hosttest 는 각 예제 폴더의 `target/` 에 빌드해야 한다 (`mod_api_demo` 는 `provider`·`consumer` 폴더 각각).
- anim·caps 레인은 §4(mods-v4.md) 순서대로 `MODULES` 에 한 줄 + 자기 파일. `mods-check.sh` `V4_MODULES` 에 표 추가.
