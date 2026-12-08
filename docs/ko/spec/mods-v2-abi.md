# mods v2 — 확정 ABI 표 (A2 호스트 → B2 SDK·C2 문서)

상태: **확정본 (2026-10-18, claude/mods-v2-host 첫 커밋)**. `docs/ko/spec/mods-v2.md` 의 표를 레이아웃까지 고정한 것이다. 이 표와 mods-v2.md 가 다르면 **이 표가 우선**.

공통: 모든 값 **리틀엔디언**, 구조체는 `#[repr(C)]` 와 같은 순서·패딩 없음 (아래 오프셋 그대로). 모든 out 버퍼는 `(out_ptr: i32, out_len: i32) -> i32`, 쓴 바이트 수를 돌려준다. 모자라면 **필요한 바이트 수를 음수로**(예: -40 = 40바이트 필요). 0 이상이면 성공. 메모리 범위 밖이면 트랩(그 모드 꺼짐).

## 1. 구조체 레이아웃

### ItemV2 — 8바이트
| 오프셋 | 타입 | 뜻 |
|---|---|---|
| 0 | i16 | 아이템 id (빈 칸 = 0) |
| 2 | u8 | 개수 (빈 칸 = 0) |
| 3 | u8 | 인첸트 있음 (1/0) |
| 4 | i16 | 내구도(damage/meta) |
| 6 | i16 | 최대 내구도 (모르면 0) |

### EffectV2 — 8바이트
| 0 | u8 | 효과 id |
|---|---|---|
| 1 | u8 | 증폭 (amplifier) |
| 2 | i32 | 남은 틱 |
| 6 | u8 | ambient (1/0) |
| 7 | u8 | particles 표시 (1/0) |

### EntityV2 — 52바이트
| 0 | i32 | 엔티티 id |
|---|---|---|
| 4 | u16 | kind: 플레이어 = 0xFFFF, 몹 = 스폰 타입, 물체 = 0x8000 \| 타입 |
| 6 | u16 | flags (아래 비트) |
| 8 | f64 | x |
| 16 | f64 | y (발) |
| 24 | f64 | z |
| 32 | f32 | yaw (도) |
| 36 | f32 | pitch (도) |
| 40 | f32 | head_yaw (도) |
| 44 | f32 | health (모르면 -1) |
| 48 | f32 | max_health (모르면 -1) |

flags 비트: bit0 불붙음, bit1 웅크림, bit2 달리기, bit3 투명, bit4 땅 위(on_ground).

### 문자열·JSON
- `entity_name`: UTF-8 바이트 (§ 색 코드 포함 가능).
- `scoreboard`·`tab`: UTF-8 JSON. 모양은 mods-v2.md §1 그대로.

## 2. 읽기 API (import 모듈 `mc`)
| 함수 (wasm 시그니처) | 결과 |
|---|---|
| `inventory(out, len) -> i32` | 0..44 칸 × ItemV2 = 360바이트 (창 0 번호 순서) |
| `effects(out, len) -> i32` | EffectV2 배열. 개수 = 반환값 / 8 |
| `scoreboard(out, len) -> i32` | JSON |
| `tab(out, len) -> i32` | JSON |
| `block(x i32, y i32, z i32) -> i32` | `id<<4 \| meta`, 청크를 안 불러왔으면 -1 |
| `blocks(x0,y0,z0, x1,y1,z1 : i32 ×6, out, len) -> i32` | u16 배열. 칸 순서: y 바깥, z 가운데, x 안쪽(x 가 가장 빠름). 끝 좌표 포함. 한 변 최대 64, y 최대 256 — 넘으면 -1. 필요 바이트 = 칸 수 × 2 |
| `height(x i32, z i32) -> i32` | 그 기둥의 가장 높은 불투명 블록 y, 없으면 -1 |
| `entities(out, len) -> i32` | EntityV2 배열 (우리 클라가 그리는 범위 안). 개수 = 반환값 / 52 |
| `entity_name(id i32, out, len) -> i32` | 이름 바이트. 없으면 -1 |
| `entity_equip(id i32, out, len) -> i32` | ItemV2 5개 = 40바이트, 순서: **손, 신발, 바지, 갑옷, 투구**. 모르면 빈 칸(0) |

## 3. 그리기·자원 API
| 함수 | 결과 |
|---|---|
| `hud_item(x i32, y i32, id i32, damage i32, count i32, ench i32)` | 정품 아이템 그리기 (RenderItem.renderItemAndEffectIntoGUI + renderItemOverlays — 핫바와 같은 길, 개수·내구도 막대). `mc_hud`·화면 그리기 안에서만, 한 프레임 256개. `ench` 는 받지만 반짝임은 게임 전체에 아직 없어 안 그림 |
| `image_load(ptr i32, len i32) -> i32` | PNG → 텍스처 핸들(0 이상), 실패 -1. 모드당 최대 16장, 한 장 512×512 이하, PNG 2MB 이하. 모드를 내리거나 다시 불러오면 칸을 돌려줌 |
| `hud_image(h i32, x i32, y i32, w i32, h i32, u0 f32, v0 f32, u1 f32, v1 f32, argb u32)` | 그리기 (uv 0..1 은 그 그림 전체). `mc_hud`·화면 그리기 안에서만 |
| `world_line(x0..z1 f64 ×6, argb u32, width f32)` | 월드 선 — **깊이 검사 켜짐**, 굵기 1..10 px (화면 공간). `mc_world` 안에서만, 한 프레임 8192개 |
| `world_box(x0..z1 f64 ×6, argb u32)` | 월드 상자 테두리 12모서리 — **깊이 검사 켜짐**, 1px (F3+B renderDebugBoundingBox 굵기) |
| `world_text(x f64, y f64, z f64, argb u32, ptr i32, len i32)` | 월드 이름표 — **깊이 검사 켜짐**. renderLivingLabel 과 같은 빌보드·크기·검정 0.25 배경, § 색 코드. 한 프레임 512개, 256바이트 |
| `sound_play(ptr i32, len i32, vol f32, pitch f32)` | 내게만 들리는 정품 소리 (위치 없음). 이름 64바이트 영숫자·`._:-/`, 볼륨 0..1·피치 0.5..2 로 자름, 1초 20회 |

## 4. 조작 API
| 함수 | 규칙 |
|---|---|
| `set_zoom(mul f32)` | FOV 배율 0.1..1.0 (넓히기 금지), 매 프레임 유지 |
| `set_hold(kind i32, on i32)` | kind 0 토글 스프린트, 1 토글 웅크리기 — 정품 KeyBinding.pressed 와 같이 취급 |
| `freelook(on i32)` | 카메라만 돌림 — 서버로 가는 시선(C05)은 그대로 |
| `action(kind i32, arg i32) -> i32` | **진짜 key down 이벤트(kind 3, down=1) 처리 중에만, 그 누름 한 번에 1회.** 성공 1, 실패·그 밖의 때 -1. kind 0 핫바 선택(arg 0..8), 1 아이템 우클릭 한 번, 2 아이템 버리기(Q), 3 인벤토리 열기 |
| `channel_send(name_ptr, name_len, data_ptr, data_len)` | 서버가 REGISTER 로 알린 채널만, 초당 20회 — **미구현 (이 턴)**, 아래 상태 참고 |

## 5. 구독 비트와 이벤트 kind (v1 에 더함)
| 구독 비트 | 이벤트 kind | 데이터 |
|---|---|---|
| bit8 | 8 `packet_in` | `id u8` + 원본 본문 (읽기 전용, 취소 불가) |
| bit9 | 9 `world` | 없음 (mc_world 호출 시점) |
| bit10 | 13 `channel_recv` | 채널 이름 길이 u16 + 이름 + 데이터 |
| (구독 없음) | 10 `screen_draw` | `gw u32, gh u32, mx i32, my i32, partial f32` (20바이트) |
| (구독 없음) | 11 `screen_mouse` | `button i32, down u8, x i32, y i32` (**13바이트**: 0..4 button, 4 down, 5..9 x, 9..13 y) |
| (구독 없음) | 12 `screen_key` | `code i32, char u32` (8바이트, char 없으면 0) |
| (구독 없음) | 14 `screen_close` | 없음 (Esc 로 닫힘) |
| (구독 없음) | 15 `open_settings` | 없음 — 「모드」 목록의 「설정」 버튼 |

- **비트 10 겹침 정리**: 구독 비트 10 은 kind 13 `channel_recv` 하나뿐이다. 화면 이벤트 10·11·12·14·15 는 **구독 비트로 보내지 않는다** (호스트 `abi::sub_bit` 가 None) — 화면을 연 모드(10·11·12·14)·「설정」을 누른 모드(15)에게만 간다. 비트 10 을 구독한 모드가 화면 이벤트를 받는 일은 없다 (시험 `v2_screen_settings_draw_mouse_key_close`). SDK `sub::CHANNEL_RECV = 1<<10` 과 같다.
- 화면 이벤트 10·11·12 는 **모드 화면이 열려 있을 때만** 간다. Esc 는 호스트가 닫고 14 를 보낸다 (모드가 막을 수 없음).
- `screen_open(id u32)` (import): 호스트가 모드 화면을 연다 (`id` 는 모드가 쓰는 화면 번호, 호스트는 그대로 둔다). **사람 입력 처리 중에만** 받는다 — key down(kind 3, down=1)·`open_settings`(15)·모드 화면 안의 마우스/키. 그 밖(틱·HUD 등)에서 부르면 무시 (조작을 저절로 뺏지 못하게, 시험 `v2_screen_open_on_key_down_only`). 게임 중에 열면 껍데기 화면이 떠서 닫히면 게임으로, 「모드」 목록에서 열면 그 화면 안에 그린다.
- `ui_button(x i32, y i32, w i32, h i32, ptr i32, len i32) -> i32`: `screen_draw` 안에서만. 정품 GuiButton(avs.drawButton, widgets.png) 모양, 마우스가 위에 있으면 1 아니면 0. 클릭은 11 `screen_mouse` 로 받아 모드가 판정한다 (위에서 누르면 호스트가 정품 클릭음 gui.button.press). 높이는 20 으로 그림.
- `ui_slider(x i32, y i32, w i32, h i32, ptr i32, len i32, value f32) -> f32`: `screen_draw` 안에서만. 정품 GuiSlider(awj) 모양. 손잡이를 끌고 있으면 그 프레임 마우스로 구한 새 값 `(mx-(x+4))/(w-8)` (0..1), 아니면 받은 값을 0..1 로 잘라 그대로 돌려준다.

## 6. 경계 (§0, 테스트로 고정할 것)
1. 패킷 보내기 API **없음**.
2. `action` 은 key down 처리 중 1회만 성공 — 그 밖의 호출은 -1 (테스트 `action_outside_key_down_fails`).
3. 월드 그리기(`world_*`)는 항상 깊이 검사 — 선·상자는 src/mod_world.rs (역방향 Z GreaterEqual, 깊이 쓰기 끔, 시험 `mod_lines_depth_test_is_on`), 글은 엔티티 이름표의 깊이 검사 판(P_TAG)만 쓴다 (벽 너머 흐린 판 없음). devtools 디버그 선(깊이 검사 없음)과는 코드를 같이 쓰지 않는다.

## 7. 상태 (A2 가 실제로 구현한 것 — 2026-10-18 첫 구현 턴)
- **구현됨**: §2 `block`·`blocks`·`height` (빌린 월드 `mods::with_view` 안에서만 읽음, 밖은 -1/0xFFFF, 시험 `v2_read_sees_world_only_inside_view`), §1 구조체 레이아웃 3종 (`ItemV2`·`EffectV2`·`EntityV2`, `src/mods/abi.rs`, 시험 `v2_layouts_match_abi_table`), §4 `action` (호스트 key-down 창 + 누름 한 번 1회 + 인자 검사, 게임 쪽은 `play.rs` `mods_action` 이 kind 0 핫바·1 우클릭·2 Q 버리기·3 인벤토리를 처리), §6 경계 3가지 중 ①②(시험), §5 구독 비트 8·9·10 자리는 예약만.
- **미구현 (B2 는 호출하지 말 것 — 링크가 안 돼서 로드가 거부된다)**: §2 읽기 API 중 `inventory`·`effects`·`scoreboard`·`tab`·`entities`·`entity_name`·`entity_equip`), §3 그리기·자원 전부(`hud_item`·`image_load`·`hud_image`·`world_*`·`sound_play`), §4 `set_zoom`·`set_hold`·`freelook`·`channel_send`, §5 화면 API (`screen_open`, 이벤트 10~15), `packet_in`·`channel_recv`·`world` 이벤트 전달.
- 미구현 이유와 순서는 `docs/ko/spec/mods-v2-host-handoff.md` 참고.
- 시험으로 고정된 것: 패킷 송신·창 클릭·상호작용(`send_packet`·`window_click`·`use_entity`·`attack`·`set_look`·`move`) import 는 링크되지 않는다 (`v2_forbidden_imports_are_not_linked`).
- **2026-10-18 그리기 레인(claude/mods-v2-draw) 추가 구현**: §3 전부(`hud_item`·`image_load`·`hud_image`·`world_line`·`world_box`·`world_text`·`sound_play`), §5 화면 API(`screen_open`·`ui_button`·`ui_slider`, 이벤트 10·11·12·14·15, 「모드」 목록 「설정」 버튼). 위 「미구현」 목록에서 이것들은 빠진다. mc_abi 1·2 둘 다 받고, v1 모드가 v2 import 를 쓰면 로드 거부.
