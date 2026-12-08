# mods v3 콘텐츠 채널 프로토콜 (B3)

이 표가 **기준**이다. 나중에 189rs 전용 서버는 이 문서를 그대로 구현하고, 클라(`src/content/`)도 이 문서를 그대로 구현한다. 표를 바꿀 땐 `PROTO_VERSION` 을 올린다.
일반 서버(자텍스 등)에서는 서버가 이 채널을 REGISTER 하지 않으므로 **아무 일도 일어나지 않는다** (정상).

## 0. 바탕

- 전송은 정품 플러그인 메시지: S3F(서버→클라) / C17(클라→서버) `CustomPayload`. 채널 이름은 아래 4개뿐.
- **서버가 REGISTER 로 먼저 알려야** 클라가 보낸다 (v2 `channel_send` 규칙 그대로: `MC|*` 금지, 한 번에 32767바이트 이하, 모드당 초당 20번).
  서버가 보내는 REGISTER 페이로드: `gesshoku:content\0gesshoku:veh\0gesshoku:cosm\0gesshoku:mod` (NUL 로 나눔, 필요한 것만).
- 정수는 모두 **빅엔디안**(정품 PacketBuffer 와 같다). `varint` = 정품 `writeVarIntToBuffer`(최대 5바이트). `str` = varint 길이(UTF-8 바이트 수, 최대 32767) + 바이트. `uuid` = 16바이트(상위 8, 하위 8). `slot` = 정품 슬롯 직렬화(short id, byte count, short damage, NBT) 그대로.
- 모든 메시지: `u8 type` + 본문. 모르는 type, 모자란 바이트, 한도 초과는 **메시지 하나를 통째로 버린다** (연결은 끊지 않는다. 경고 로그만).
- 모든 목록에는 한도가 있다: 아이템 정의 4096개, 탭 64개, 탭당 아이템 2048개, 창 종류 64개, 탈것 종류 64개, 칸 정의 창당 256칸, 문자열 한 개 32767.
- 서버가 판정한다. 클라가 보내는 것은 **키 상태·이모트 요청·인사**뿐이며, 아이템을 주거나 창을 연다는 메시지는 클라→서버에 **없다**.

## 1. `gesshoku:content` — 인사·아이템·탭·창 종류

### C→S
| type | 이름 | 본문 |
|---|---|---|
| 0x00 | `Hello` | `u8 proto`(=1) · `varint n` · n × `str mod_id` (v3 콘텐츠를 쓰는 켜진 모드). 서버는 이걸 받고 아래 S→C 정의를 보낸다. 클라는 REGISTER 를 받은 직후 한 번 보낸다 |

### S→C
| type | 이름 | 본문 |
|---|---|---|
| 0x00 | `HelloAck` | `u8 proto` · `str server_name` · `u32 content_rev` (정의가 바뀔 때마다 서버가 올리는 번호) |
| 0x01 | `ItemDefs` | `u8 mode`(0=추가·덮어쓰기, 1=전부 비우고 다시) · `varint n` · n × ItemDef |
| 0x02 | `TabDefs` | `u8 mode`(0=추가·덮어쓰기, 1=전부 비우고 다시) · `varint n` · n × TabDef |
| 0x03 | `WindowKinds` | `u8 mode` · `varint n` · n × WindowKind |
| 0x04 | `VehicleKinds` | `u8 mode`(0=추가·같은 kind 덮어쓰기, 1=기존 목록을 비우고 전부 교체) · `varint n` · n × VehicleKind (§2) |
| 0x05 | `Reset` | 본문 없음. 아이템·탭·창·탈것·치장 정의를 전부 비운다 (서버가 모드 콘텐츠를 껐을 때). 접속이 끊겨도 클라가 스스로 비운다 |

**ItemDef**
```
varint  id            4096 ~ 32000. 정품 아이템 id(0~2256)와 겹치면 그 정의는 버린다 (data/*.json 은 안 건드림)
str     name          "gesshoku:wrench" 처럼 네임스페이스:이름. 같은 이름이 둘이면 뒤 것이 이긴다
str     display       표시 이름 (§ 서식 코드 허용)
u8      icon_kind     0=정품 아이템 모양 빌려 쓰기 · 1=모드 묶음의 PNG(16x16 정사각) · 2=없음(보라 검정 칸)
str     icon          icon_kind 0 이면 "id" 또는 "id:damage" (예 "280:0"), 1 이면 모드 자원 묶음(mc189-res) 안 경로 "assets/wrench.png" (켜진 모드 적재 순서로 처음 맞는 것) 또는 "모드id:assets/wrench.png" (그 모드만). 이름은 a-z 0-9 _ . / - 만
u8      max_stack     1~64
u16     max_damage    0 이면 내구도 없음
u8      lines         설명 줄 수
lines × str           설명 줄 (툴팁에서 이름 아래, 회색)
u8      rarity        0 흰색 · 1 노랑 · 2 하늘 · 3 분홍 (정품 EnumRarity)
```
S→C 의 SetSlot/WindowItems/EntityEquipment 에 이 id 가 실려 오면 정품 경로 그대로 읽고, 그리기·툴팁만 이 표를 쓴다. 표에 없는 id 는 정품처럼 "알 수 없는 아이템" 취급.

**TabDef**
```
str     id            "gesshoku:machines"
str     title         탭 이름 (툴팁)
slot-less icon: varint item_id (정품 또는 ItemDef id), u16 damage
varint  n             아이템 수 (≤2048)
n × { varint id, u16 damage }
```
탭은 정품 크리에이티브 탭 뒤에 이어 붙는다. 한 화면에 탭 12개(위 6, 아래 6) 까지 — 넘치면 Forge 식 ◀ ▶ 페이지(정품 GuiContainerCreative의 위치·페이지 변수와 다르므로 **Forge 식**으로 문서화한다).

**WindowKind** (S2D OpenWindow 의 `windowType` 문자열이 `kind` 와 같으면 모드 창)
```
str     kind          "gesshoku:machine"
i16     width, height 배경 크기
u8      bg_kind       0=정품 인벤토리 칸 틀 자동(기본 회색) · 1=모드 PNG
str     bg            bg_kind 1 이면 PNG 경로
varint  nslots        ≤256
nslots × { i16 x, i16 y }       칸 번호 = 목록 순서 (정품 Container.inventorySlots 번호)
u8      nbars
nbars × { u8 id, i16 x, i16 y, i16 w, i16 h, u8 dir(0→ 1↑ 2← 3↓), u32 argb_fill, u32 argb_back }   진행 막대
u8      ntexts
ntexts × { u8 id, i16 x, i16 y, u32 argb, str default }   글 줄
```
막대·글 값은 정품 S31 `WindowProperty(window, property, value)` 로 온다: property 번호 = `bar.id` (0~127, 막대 채움 0~1000) 이거나 `128+text.id` (정수 값. 글에 `%d` 가 있으면 치환). 글 문자열을 통째로 바꾸고 싶으면 `gesshoku:mod` 채널 사용.
**칸 클릭은 정품 C0E 그대로** — 클라는 창 종류를 알아도 클릭 패킷을 만들 때 정품 `Container.slotClick` 경로를 쓴다. 새 클릭 메시지는 없다.

## 2. `gesshoku:veh` — 탈것

탈것 엔티티 자체는 서버가 **정품 엔티티**(예: 카트·보트·갑옷 거치대)로 스폰한다. 히트박스·충돌·서버로 가는 위치는 그 정품 엔티티 그대로. 이 채널은 **그리기·예측 정보**만 준다.

### S→C
| type | 이름 | 본문 |
|---|---|---|
| 0x01 | `Bind` | `varint eid` · `str kind` · `str model` (모드 묶음 모델 이름, 비면 기본) · `i16 seat_dx,seat_dy,seat_dz`(1/100 블록, 좌석 보정) |
| 0x02 | `Unbind` | `varint eid` |
| 0x03 | `State` | `varint eid` · `u32 seq_ack`(서버가 마지막으로 처리한 내 입력 번호, 내가 안 탔으면 0) · `u32 server_tick` · `f64 x,y,z` · `f32 yaw,pitch` · `f32 vx,vy,vz`(블록/틱) · `u8 flags`(bit0 땅에 있음) · `u8 nextra` · nextra × `f32` (회전수·연료 같은 서버 값, 모드가 해석) |

`State` 는 **내가 탄 탈것은 틱마다**, 남이 탄 건 5틱마다 서버가 보내면 된다. 정품 엔티티 이동 패킷(S14/S17/S18)과 같이 오며, 클라는 그리기용 보간에만 쓴다. `yaw,pitch` 는 서버 권위 시선이다.

**VehicleKind** (`VehicleKinds` 의 항목)
```
str     kind
f32     max_speed        블록/틱 (앞으로)
f32     accel            블록/틱²
f32     brake            블록/틱²
f32     drag             틱당 속도 곱 (예: 0.98)
f32     turn_rate        도/틱 (최대 조향 각속도)
f32     gravity          블록/틱² (양수가 아래로)
f32     step_height      블록
u8      nextra           State 의 extra 개수
u8      cam_mode         0=정품 3인칭 · 1=따라가기 · 2=운전석
```
클라 예측(§ 클라 예측)은 이 상수만 쓴다. 정품 엔티티 이동·충돌 상수는 그대로이며, 모드는 이 상수로 **그려지는 위치**만 앞서 보낸다. 예측은 위치만 적용하고 `yaw` 를 예측하거나 모델 방향을 바꾸지 않는다.

### C→S
| type | 이름 | 본문 |
|---|---|---|
| 0x01 | `Input` | `u32 seq`(1부터, 보낸 순서) · `i8 forward`(−1 0 1) · `i8 strafe` · `u8 flags`(bit0 점프 bit1 웅크림) · `u16 extra_keys`(비트 = 키, 아래) |

정품 C0C `Input`(앞뒤·좌우·점프·내리기)은 **항상 그대로** 정품 경로로 먼저 나간다. `veh` 의 `Input` 은 그와 별도로 **추가 키가 바뀐 틱 또는 1초에 한 번**만, 키가 눌려 있는 그대로 보낸다 (자동 입력 금지 — 진짜 키에서 온 값만). `extra_keys` 비트: bit0 가속 · bit1 감속 · bit2 위 · bit3 아래 · bit4 경적 · bit5~15 모드 정의(`action` 모드 키 번호 0~10 에 대응).

### 클라 예측 규칙
- 내가 탄 탈것(Bind 된 eid 가 내 `ridingEntity`)일 때만 한다. 키 입력 → 상수로 한 틱 계산 → 그리기 위치를 앞서 보낸다.
- 서버 `State` 가 오면 `seq_ack` 까지의 입력은 버리고, 서버 위치에서 그 뒤 입력을 다시 적용한다 (재생). 예측 위치와 서버 위치 차가 **8블록 이상이면 서버 값으로 순간 이동**, 그 밑이면 틱마다 차이의 1/2 씩 줄인다.
- 서버로 가는 위치·시선(C03~C06)에는 예측을 **넣지 않는다**. 예측은 그리기·카메라·HUD 용.
- `State.yaw,pitch` 는 저장하지만 예측 회전에는 쓰지 않는다. 렌더 엔티티의 정품 보간 yaw/pitch와 서버 권위 경계를 유지한다.

## 3. `gesshoku:cosm` — 치장·HD 스킨·이모트 (§4)

### S→C
| type | 이름 | 본문 |
|---|---|---|
| 0x01 | `Set` | `uuid player` · `u32 rev`(그 플레이어 치장 판) · `varint n` · n × Cosmetic |
| 0x02 | `Clear` | `uuid player` |
| 0x03 | `Emote` | `uuid player` · `str emote_id` · `u32 start_tick`(서버 틱) · `u8 loop` (0 한 번 · 1 반복) |
| 0x04 | `EmoteStop` | `uuid player` |
| 0x05 | `AssetChunk` | `str asset` · `u8 total`(1~64 조각) · `u8 index` · `varint len` · 바이트(≤16384). 모든 조각이 모이면 `Cosmetic.hash`(SHA-1 hex 40자)와 맞는지 확인하고, 틀리면 버린다 |
| 0x06 | `Policy` | `u8 flags`(bit0 HD 스킨 허용 · bit1 옵티파인 망토 허용 · bit2 이모트 허용) — 서버가 켠 것만 클라가 받는다 |

클라이언트 모드의 `emote_play(id)` 는 이 플레이어의 kind 3 이모트 항목을 서버가 보낸 순서로 세어 이름을 고른 뒤에만 아래 `EmotePlay` 를 보낸다. 목록이 없거나 `id` 가 범위를 벗어나면 전송하지 않고, 호스트는 이모트 자세표를 계산하지 않는다.

**Cosmetic**
```
u8      kind          0=부착 모델(attach) · 1=스킨(skin) · 2=망토(cape) · 3=이모트 목록(emotes)
str     id            "gesshoku:wings", "skin" ...
u8      src           0=모드 묶음 안 이름(id 로 찾음) · 1=AssetChunk 로 전송(asset 이름) · 2=URL
str     ref           src 0 이면 빈 문자열, 1 이면 asset 이름, 2 이면 https URL
str     hash          SHA-1 소문자 hex 40자 (src 1·2 필수. src 0 은 빈 문자열)
u8      bone          kind 0 일 때: 0 머리 1 몸 2 오른팔 3 왼팔 4 오른다리 5 왼다리 6 망토칸 (그 외 무시)
i16     ox,oy,oz      1/100 픽셀 오프셋 (kind 0)
```
- 스킨(kind 1): PNG, 가로세로가 **64 의 배수**(64~512), 가로:세로 = 1:1 또는 2:1, 파일 ≤ 2 MiB. 정품 UV 비율 유지.
- 망토(kind 2): PNG, 22x17 비율의 정수 배(22k × 17k, k=1~16).
- 위를 어긴 것, `hash` 가 틀린 것, 서버 `Policy` 가 막은 것은 버린다.
- `src=Bundle`인 attach는 `id`의 모든 `:`를 `/`로 바꾼 뒤, 켜진 모드 자원 묶음에서 같은 경로의 두 파일을 찾는다. 예를 들어 `gesshoku:wings`는 `gesshoku/wings.json`(ModelFileV1)과 `gesshoku/wings.png`이다. 각 파일은 모드 적재 순서대로 처음 맞는 것을 쓰며, 확장자는 각각 `.json`과 `.png`로 고정한다. `bone`은 0~6, `ox,oy,oz`는 1/100 픽셀로 나누어 뼈 행렬에 더한다.
- `src=Bundle`인 HD 스킨·망토 그림은 모드 묶음의 `<id의 ':'→'/' >.png`를 쓴다. AssetChunk·URL 그림은 내용의 SHA-1(`Cosmetic.hash`)을 캐시 키로 삼아 같은 그림을 공유한다. 망토는 정품 `LayerCape`와 같은 뼈·휘날림 계산을 사용하고, 그 텍스처를 `ctx.capes`에 대응하는 엔티티 아틀라스 레이어로 복사한다. 아틀라스의 256px 한도를 넘는 허용 망토 원본은 비율을 유지해 최근접 축소하고, 22×17 논리 영역 전체를 망토 면에 매핑한다.
- URL 은 `https://` 만, 파일 ≤ 2 MiB, 시간 제한 5초, 클라 옵션 「원격 치장 받기」가 꺼져 있으면 받지 않는다 (기본 꺼짐).
- 옵티파인 망토(`Policy.bit1` + 옵션 켜짐): `http://s.optifine.net/capes/<이름>.png` 를 같은 길로 받는다. **끌 수 있다**.

### C→S
| type | 이름 | 본문 |
|---|---|---|
| 0x00 | `Query` | `varint n` · n × `uuid` — 처음 보인 플레이어의 치장을 달라 (한 번에 ≤64) |
| 0x01 | `EmotePlay` | `str emote_id` — 내 이모트를 시작해 달라 (서버가 다른 사람에게 `Emote` 로 퍼뜨림). 모드가 `emote_play` 를 부를 때만 |
| 0x02 | `Equip` | `varint n` · n × `str cosmetic_id` — 내 치장 선택 (서버가 검증) |

## 4. `gesshoku:mod` — 모드 ↔ 서버 임의 메시지 (선택)

모드 간 호출(`call_mod`)은 **서버와 무관한 클라 안 일**이라 이 채널을 안 쓴다. 이 채널은 `channel_send` 처럼 모드가 직접 만든 바이트를 서버와 주고받을 때만 (`mod_id` 로 라우팅):

`u8 type=0x01` · `str mod_id` · `varint len` · 바이트. 클라→서버, 서버→클라 모두 같다. 받은 모드는 v2 `channel_recv`(이벤트 13)로 받는다.

## 5. 클라가 지키는 한도 (시험으로 고정)

| 항목 | 한도 |
|---|---|
| 한 메시지 | 32767 바이트 |
| 아이템·탭·창·탈것 정의 수 | §0 의 숫자 |
| 치장 에셋 | 조각 64개, 합계 2 MiB, 같은 시각에 모으는 에셋 8개 |
| 모드가 `call_mod` 로 넘기는 데이터 | 한 번에 16 KiB, 호출 깊이 4, 한 틱 호출 시간 합 2 ms |
| 서버 메시지 처리 | 접속 끊김 시 모든 정의·상태 비움 |

## 6. 미확인 (구현 전 메모)

- S2D `windowType` 이 정품 문자열이 아닐 때 정품 `bcy.handleOpenWindow` 가 어떻게 하는지 — 구현할 때 re/src 에서 확인해 `docs/ko/spec/mods-v3-content-handoff.md` 에 적는다.
- GuiContainerCreative 의 탭 12개·페이지 변수와 ◀▶ 위치는 정품 대조 전까지 미확인이다. 현재 구현의 위치는 **Forge 식**으로 취급한다.

## 7. B3 확정 wasm 표 (mc_abi >= 3 에서만 — abi.rs `V3_IMPORTS`, 이벤트 17)

C3 SDK와 맞춘 **B3 호스트 canonical** 이름·시그니처. v2 이하 모드가 쓰면 로드 거부. 호출은 티켓을 먼저 돌려주고, 결과는 이벤트 17 `ModReply`로 보낸다.

| import | 시그니처 | 뜻 |
|---|---|---|
| `veh_key_bind` | `(key u32, bit u32) -> u32` | `key_register` 키를 탈것 `Input.extra_keys` 비트(0~15)에 묶는다. 그 키가 **실제로 눌린 동안만** 비트가 켜진다. 성공 1, 실패 0 |
| `export_fn` | `(name_ptr, name_len) -> i32` | 모드끼리 API 로 내놓을 함수 이름 (≤32개, 1~64바이트, 공백 없음). **성공 0, 실패 -1** (SDK `export`) |
| `call_mod` | `(id_ptr, id_len, name_ptr, name_len, data_ptr, data_len) -> i32` | 다른 모드 함수 부르기. **비동기**: 티켓(≥1) 또는 -1(거부: 크기·이름·호출 수 한도). 답은 이벤트 17 |
| `call_reply` | `(ptr, len) -> i32` | `mc_call` 처리 중 답을 둔다(≤16 KiB). 성공 1, 크기 초과 0. 메모리 범위 밖은 ABI 일반 규칙대로 트랩 |

| export | 시그니처 | 뜻 |
|---|---|---|
| `mc_call` | `(name_ptr, name_len, data_ptr, data_len) -> u32` | `export_fn`으로 등록한 이름을 호스트가 호출한다. 답은 `call_reply`로 두고 성공 0, 실패 0 이외 |

- 이벤트 17 `ModReply`(구독 없음, 부른 모드에만): `u32 ticket(LE)` · `u8 code`(0 성공 · 1 없는 모드 · 2 없는 함수 · 3 순환 · 4 깊이 · 5 시간 예산 · 6 너무 큼 · 7 실패) · 데이터.
- 모든 모드 호출은 현재 콜백이 끝난 뒤 처리된다. `mc_call`은 대상 모드의 별도 export 호출이며, 대상은 caller 모드의 저장소를 빌리지 않는다.
- 사슬에 이미 있는 모드를 부르면 순환(3), 사슬 4개 초과는 깊이(4), 한 pump 전체 2ms, 모드당 16호출/pump이다.
- 호환을 위해 기존 SDK의 `mod_reply` import와 이벤트 17 `ModCall`/이벤트 18 `ModReply`도 읽는다. `mod_reply`를 import한 모드는 답을 이벤트 18로 받고, canonical 모드는 이벤트 17을 받는다. 새 모드는 표의 `call_reply` + `mc_call`을 사용한다.
- 이모트·치장 보내기(`EmotePlay`/`Equip`/`Query`)를 wasm 으로 여는 import 는 **없다** (패킷 금지 원칙). `Query` 인코더만 `content::cosm::query` 로 있다.
