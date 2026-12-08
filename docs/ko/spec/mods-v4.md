# mods v4 — 개요 (core · anim · caps 세 레인)

상태: 2026-10-25 v4-core 레인(claude/v4-core)이 공통 틀과 이펙트(`mc_fx`)를 올림. v4-anim·v4-caps 는 동시에 진행 중.
먼저 읽을 것: `docs/ko/spec/mods-roadmap.md`(v3.5 이펙트·v4 애니메이션·§2.5 권한 기능), `mods-v3-abi.md`(레이아웃 규칙 그대로).
레인별 상세: `mods-v4-core.md`(이 레인), `mods-v4-anim.md`, `mods-v4-caps.md`.

## 0. 원칙
- **add-only.** v1·v2·v3 모드는 그대로 돈다 (`mc_abi()` 1·2·3·4). 기존 `mc` import·이벤트 번호·레이아웃은 바뀌지 않는다.
- v4 는 `mc` 모듈에 이름을 더하지 않고 **기능마다 새 wasm import 모듈**을 둔다. 그래서 레인끼리 이름이 부딪히지 않고,
  모듈 단위로 링크를 막을 수 있다 (caps 의 문 1).
- `mc_fx`·`mc_anim` 은 보이는/들리는 것만. 플레이에 영향을 주는 것은 오직 `mc_caps` (roadmap §2.5 두 문: 月蝕 서명 + 서버 허가,
  서명 없으면 `--dev-mod` 로 넣은 모드를 자기 로컬 세계에서만).

## 1. 버전·로드 규칙 (v4-core 가 구현, `src/mods/host.rs` `instantiate` · `src/mods/v4.rs`)
| 규칙 | 내용 |
|---|---|
| `mc_abi` | 1·2·3·4 를 받는다 (`abi::ABI_V4 = 4`). 그 밖은 로드 실패 |
| v4 모듈 링크 | 모드가 `MODULES` 에 있는 모듈(`mc_fx` …)을 하나라도 import 하면 **v4 링커**(v1~v3 링커 + 모든 v4 모듈)로 인스턴스를 만든다. 안 쓰면 v1~v3 링커 그대로 (비용 0) |
| 판 검사 | v4 모듈을 import 한 모드의 `mc_abi < 4` 이면 로드 거부: `mc_abi = 3 모드가 v4 import 모듈 \`mc_fx\` 를 쓴다 — mc_abi 를 4 로` |
| 문지기 | 쓰는 v4 모듈마다 `gate(&LinkCtx)` 를 **인스턴스 전에** 부른다. Err 면 로드 거부 (`\`mc_caps\` 링크 거부: …`). `mc_fx` 는 `allow` |
| 모르는 이름 | 등록 모듈 안의 없는 함수, 등록 안 된 모듈(`mc_zzz`)은 wasmtime 인스턴스 실패 |
| v4 모드의 `mc` | v1~v3 의 `mc` import 를 모두 쓸 수 있다 |

`LinkCtx` = `{ info: &ModInfo, origin: &Origin, modules: &[&str] }`, `Origin` = `{ path, sha256(wasm 전체), dev }`.
`dev` 는 v4-core 에선 늘 false — `--dev-mod` 연결은 v4-caps.

## 2. 매니페스트 (`mc189-mod` 섹션 JSON, `src/mods/meta.rs`) — 더한 칸
| 칸 | 타입 | 뜻 | 없으면 |
|---|---|---|---|
| `caps` | 문자열 배열 | 요청하는 권한 기능 (`move`·`hitbox`·`combat`·`world`). 적지 않은 권한 import 는 링크 안 함 (v4-caps 검사) | `[]` |
| `sig` | 문자열 | 서명 파일 이름 (모드 폴더 기준, 비면 `<wasm 이름>.sig`). 검증은 v4-caps | `""` |
| `sdk` | 문자열 | 만든 mods-sdk 판 (SDK 매크로 `abi = 4` 가 적음, 지금 `0.4.0`) | `""` |

SDK: `mc189_mod!(T, abi = 4, id = …, name = …, version = …, description = …, authors = [...], caps = ["move"])` (`caps` 생략 가능).

## 3. v4 import 모듈 표
| 모듈 | 레인 | 파일 (호스트 / SDK) | 내용 | 문지기 |
|---|---|---|---|---|
| `mc_fx` | v4-core | `src/mods/fx.rs` / `mods-sdk/src/fx.rs` | 파티클·커스텀 소리(.ogg)·빔·화면 색·흔들림 (`mods-v4-core.md` §3) | 없음 (`allow`) |
| `mc_anim` | v4-anim | `src/mods/anim.rs` / `mods-sdk/src/anim.rs` | 다관절 뼈대·스키닝 메쉬·애니 클립 | 없음 (보이는 것만) |
| `mc_caps` | v4-caps | `src/mods/caps.rs` / `mods-sdk/src/caps.rs` | 권한 기능 (이동·히트박스·전투·월드 규칙) | 문 1 (서명·개발 모드), 실행 중 문 2 (서버 허가) |
| `mc_render` | v4-render | `src/mods/render.rs` / `mods-sdk/src/render.rs` | 후처리·그림자·물 반사·블록/엔티티 모델 교체·동적 조명 (`mods-v4-render.md`) | 없음 (`allow`, 보이는 것만) |

공통 SDK 타입: `mods-sdk/src/v4.rs` (`Vec3`·`Argb`·`ok()`·`MAX_TICKS`). 결과 규칙은 v2·v3 와 같다 (성공 0 또는 핸들 ≥ 0, 실패 -1, 메모리 밖은 트랩).

## 4. 다른 레인이 끼우는 법 (등록 지점)
1. 자기 파일에 모듈 하나:
   ```rust
   // src/mods/anim.rs
   pub const MODULE: super::v4::V4Module = super::v4::V4Module { name: "mc_anim", link, gate: super::v4::allow };
   fn link(l: &mut wasmtime::Linker<super::host::State>) { l.func_wrap("mc_anim", "…", …).unwrap(); }
   ```
2. `src/mods/mod.rs` 에 `pub mod anim;` 한 줄, `src/mods/v4.rs` `MODULES` 에 `super::anim::MODULE,` 한 줄 (주석으로 자리 있음).
3. 모드별 상태는 `State::ext::<AnimState>()` (Default + Send 타입 하나) — host.rs `State` 에 필드를 더하지 않는다.
   import 안에서는 `super::host::mem_of(&mut c)?` 로 (메모리, State) 를 얻고, `mem_str`·`mem_write` 도 `pub(super)`.
   `State::mod_id()`·`mod_abi()`·`res_bundle()`·`in_init()` 읽기 가능. 호스트 쪽 꺼내기는 `impl Host` 를 자기 파일에 두고
   `Live::state()`/`state_mut()`(죽은 모드는 None) 로 읽는다 (예: `fx.rs` 의 `fx_take`).
4. 게임 쪽 연결은 새 파일(`src/play/mods_<레인>.rs` + `src/mod_<레인>.rs`)에, `play.rs` 엔 호출 한 줄씩.
5. `tools/mods-check.sh` `V4_MODULES` 에 자기 모듈 시그니처 표를 더한다 (I=i32 J=i64 F=f32 D=f64).
6. caps 의 문지기는 `gate: caps::gate` — `ctx.info.caps`·`ctx.origin.sha256`·`ctx.origin.dev`·`ctx.info.sig` 로 판정.

## 5. ABI 판 표
| 판 | `mc_abi` | import | 내용 |
|---|---|---|---|
| v1 | 1 | `mc` (V1_IMPORTS 14개) | HUD·채팅·키·설정 |
| v2 | 2 | + `mc` v2 | 읽기·그리기·한 번 행동·모드 화면·채널 |
| v3 | 3 | + `mc` v3 (V3_IMPORTS) | 자세·모델·치장·카메라·반복 소리·콘텐츠·모드끼리 |
| v4 | 4 | + `mc_fx` (+ `mc_anim`·`mc_caps`) | 이펙트 · 애니메이션 · 권한 기능 |

## 6. 경계 (시험으로 고정)
- `mc_fx` 를 켜도 C03~C06 바이트가 같다: `src/mod_fx.rs` `fx_모드를_켜도_c03_c06_바이트가_같다` (60틱 걷기·회전·점프·달리기).
- 이펙트는 채팅·채널·행동·카메라 요청·줌·홀드를 만들지 않는다 (같은 시험, `v4_예제_fx_spell_fx_trail`).
- v1~v3 모드가 v4 모듈을 쓰면 로드 거부 (`v4_모드만_v4_import_모듈을_링크한다`).
