# mods v3 — 확정 ABI 표 (A3 모델·애니메이션 → C3 SDK·B3 콘텐츠·D3 문서)

상태: **확정본 (2026-10-18, claude/mods-v3-model 첫 커밋)**. `docs/ko/spec/mods-v3.md` §2 의 이름을 시그니처·오프셋·한도까지 고정한 것이다. 이 표와 mods-v3.md 가 다르면 **이 표가 우선**. v2 표(`mods-v2-abi.md`)와 레이아웃 규칙은 그대로 따른다 (리틀엔디언, `#[repr(C)]` 와 같은 순서·패딩 없음, out 버퍼는 필요 바이트를 음수로).

**확인하지 못한 화면·정품 대조는 「미확인」으로 표시한다.** 연결된 import 는 호스트·SDK·렌더 호출까지 이 표와 맞아야 한다.

## 0. 버전·로드 규칙
- 모드 `mc_abi()` 는 **3** 을 돌려준다 (v3 모듈). 1·2 는 그대로 받는다.
- v1 모드는 v2·v3 import 를 못 쓴다. v2 모드는 v3 import 를 못 쓴다 (기존 `instantiate` 거부 규칙을 그대로 넓힘).
- v3 기능을 하나도 쓰지 않는 모드는 v3 호스트 비용 0 (분기 1개).
- 메모리 범위 밖은 트랩 (그 모드 꺼짐). 값 범위 밖(잘못된 뼈 번호 등)은 -1 로 돌려준다.

## 1. 구조체 레이아웃

### PoseV3 — 32바이트 (이벤트 kind 16 의 데이터)
| 오프셋 | 타입 | 뜻 |
|---|---|---|
| 0 | i32 | 엔티티 id |
| 4 | u16 | kind (EntityV2 와 같음: 플레이어 0xFFFF, 몹 = 스폰 타입) |
| 6 | u16 | flags (아래 비트) |
| 8 | f32 | limbSwing (정품 인자 그대로) |
| 12 | f32 | limbSwingAmount |
| 16 | f32 | ageInTicks |
| 20 | f32 | headYaw (도, 정품 netHeadYaw) |
| 24 | f32 | headPitch (도) |
| 28 | f32 | swingProgress (0..1, 손 휘두르기 진행) |

flags 비트: bit0 웅크림, bit1 달리기, bit2 땅 위, bit3 휘두르는 중, bit4 물건 쓰는 중 (활 당김·먹기·막기), bit5 망토 보임 (옵션 「망토」 + 그 플레이어 스킨 부위 bit 0). 나머지 0.

### EmoteV3 — 이벤트 kind 19 의 데이터
| 오프셋 | 타입 | 뜻 |
|---|---|---|
| 0 | i32 | 엔티티 id |
| 4 | u32 | 서버가 보낸 이모트 시작 틱 |
| 8 | u8 | loop (0 한 번, 1 반복) |
| 9 | u8 | UTF-8 이름 길이 (0..=255) |
| 10 | 바이트 | kind 3 치장 목록의 이모트 이름 |

자세표·시간 계산은 호스트가 갖지 않는다. 모드는 이 이벤트로 이름·시작 틱만 저장하고 `pose_override` 에서 그릴 자세를 정한다.

### ModelFileV1 — 모델 파일 (JSON, `model_load` 입력)
```json
{"v":1,"tex":[64,32],"cubes":[{"from":[-4,-8,-4],"size":[8,8,8],"uv":[0,0],"pivot":[0,0,0],"rot":[0,0,0],"mirror":false}]}
```
- 단위: **픽셀(블록의 1/16)** — 정품 ModelBox·rotationPoint 와 같다. `from` 은 뼈 기준 좌표, `pivot` 은 회전 중심, `rot` 는 **도** (읽을 때 라디안으로).
- `tex` 는 이 모델이 쓰는 텍스처 크기 (가로·세로, 1..=512). `uv` 와 `size` 로 그린 면이 `tex` 를 넘으면 그 면은 버린다.
- 한도: 큐브 최대 **2048**개, `size` 각 변 0..=256, JSON 최대 **256 KiB**. 블록벤치 JSON 은 **v3 에서 받지 않는다** (형식이 커서 나중 과제).
- 큐브 목록 방식을 택한 이유: 뼈 하나에 여러 상자를 붙이기만 하면 되고, 정품 `ModelRenderer` 와 1:1 로 대응한다.

### 자원 묶음 — wasm 커스텀 섹션 `mc189-res`
| 항목 | 값 |
|---|---|
| 섹션 형식 | `u32 개수` 다음에 항목마다: `u8 이름길이`, `이름`(ASCII, 1..=64, `a-z 0-9 _ . / -`), `u32 길이`, `바이트` |
| 허용 종류 | 확장자 `.png` (텍스처·스킨·망토) 또는 `.json` (ModelFileV1). 소리는 묶음에 넣지 않는다 (정품 이름만, §3 `sound_loop`) |
| 개수 | 최대 **64**개 |
| 총 크기 | 모드 하나당 최대 **8 MiB** (섹션 전체) |
| 텍스처 크기 | 한 장 512×512 이하 (v2 `image_load` 와 같음) |
| 로드·해제 | 모드를 다시 불러오면 묶음도 새로 읽고 옛 핸들은 무효 (`-1`). 모드를 내리면 전부 해제 |

## 2. 모델·애니메이션 API (import 모듈 `mc`)

| 함수 (wasm 시그니처) | 결과 |
|---|---|
| `pose_set(bone i32, rx f32, ry f32, rz f32, px f32, py f32, pz f32) -> i32` | **pose_override 이벤트 처리 중에만.** 회전 rx·ry·rz(라디안), 위치 px·py·pz(픽셀, 1/16 블록). 성공 0, 밖에서 부르거나 뼈 번호가 틀리면 -1. 같은 뼈를 여러 번 부르면 마지막 값 |
| `model_load(ptr i32, len i32, tex i32) -> i32` | **ModelFileV1 JSON 바이트를 메모리에서** 읽는다 (v2 `image_load` 가 PNG 를 메모리에서 읽는 것과 같은 방식). `tex` 는 v2 `image_load` 가 돌려준 핸들. 성공 핸들(≥0), 실패 -1 |
| `model_free(h i32)` | 모델 해제 (붙인 치장이 남아 있으면 그 치장도 떼어짐). 모르는 핸들은 무시 |
| `attach(entity i32, bone i32, model i32, ox f32, oy f32, oz f32, rx f32, ry f32, rz f32, scale f32) -> i32` | 엔티티의 뼈에 모델을 붙임. `ox..oz` 위치(픽셀), `rx..rz` 회전(도), `scale` 배율(0.1..=4 로 자름). 성공 붙임 핸들(≥0), 실패 -1. 붙인 모델도 그 뼈의 자세를 따른다 |
| `detach(h i32)` | 붙임 해제. 모르는 핸들은 무시 |
| `skin_override(kind i32, tex i32) -> i32` | kind 0 = 스킨, 1 = 망토. `tex` = `image_load` 핸들, `-1` = 정품 복구. **v3 에서는 자기 플레이어만** (남의 스킨은 §4 서버 채널 뒤, 미구현). 성공 0, 실패 -1 |
| `entity_model(kind i32, model i32) -> i32` | 커스텀 엔티티 종류(순번, 번호 규칙은 §8) 를 그릴 모델 지정. `model` = `-1` 이면 해제. 성공 0, 실패 -1 |
| `camera_set(mode i32, ox f32, oy f32, oz f32, shake f32) -> i32` | 렌더 카메라만 바꾼다 (C05 시선은 그대로). mode 0 정품 3인칭 기준 보정, 1 탈것 따라가기, 2 운전석. `ox..oz` 픽셀, `shake` 0..1. **매 프레임 다시 불러야 유지** (안 부르면 그 프레임 정품 카메라). 성공 0, 모르는 mode -1 |
| `sound_loop(name_ptr i32, name_len i32, entity i32, vol f32, pitch f32) -> i32` | 엔티티 위치에서 반복 소리. 이름 규칙은 v2 `sound_play` 와 같다. 볼륨 0..1, 피치 0.5..2 로 자름. **매 프레임 다시 불러야 이어진다** (한 프레임 빠지면 멈춤). 모드당 최대 4개. 성공 루프 핸들(≥0), 실패 -1 |
| `sound_loop_stop(h i32)` | 반복 소리 멈춤 |
| `emote_play(id i32) -> i32` | 내 캐릭터 이모트 (0..=15). 40틱 재생 뒤 저절로 끝난다. 움직이면 바로 끝난다. 번호는 서버가 준 kind 3 이모트 이름 목록의 순번이며 목록이 없거나 순번이 없으면 C→S `gesshoku:cosm` EmotePlay 를 보내지 않는다 |

### 제한 (호스트가 강제, 넘으면 조용히 버리고 `-1`)
- 한 프레임 `pose_override` 이벤트 대상: **가까운 순 64 엔티티** (플레이어·사람 모양 몹만 — 정품 `ModelBiped` 를 쓰는 것. 그 밖 몹은 v3 에서 pose 를 받지 않는다).
- 엔티티 하나의 `pose_set` 호출: 한 이벤트에서 **최대 12번** (뼈 수와 같다).
- 붙임 `attach`: 동시에 **256개**, 모델당 큐브 합계는 §1 한도 안에서.
- 한 프레임 그리는 큐브 합계: 모든 모드 합쳐 **16384개**. 넘치면 그 프레임 붙임 모델은 그리지 않는다 (정품 모델은 그린다).

## 3. 뼈 번호 (`pose_set`·`attach` 의 `bone`)

| 번호 | 뼈 | 정품 대응 (1.8.9 ModelBiped / ModelPlayer) |
|---|---|---|
| 0 | head | `bipedHead` |
| 1 | body | `bipedBody` |
| 2 | right_arm | `bipedRightArm` |
| 3 | left_arm | `bipedLeftArm` |
| 4 | right_leg | `bipedRightLeg` |
| 5 | left_leg | `bipedLeftLeg` |
| 6 | head_overlay | `bipedHeadwear` (모자층, **플레이어만**) |
| 7 | body_overlay | `bipedBodyWear` (겉옷층, **플레이어만**) |
| 8 | right_arm_overlay | 오른팔 겉옷층 (**플레이어만**) |
| 9 | left_arm_overlay | 왼팔 겉옷층 (**플레이어만**) |
| 10 | right_leg_overlay | 오른다리 겉옷층 (**플레이어만**) |
| 11 | left_leg_overlay | 왼다리 겉옷층 (**플레이어만**) |
| 12 | cape | 망토 (정품 LayerCape 가 몸통에 붙이는 자리, **플레이어만**) |

- 번호 0..5 는 정품 biped 몹(좀비·스켈레톤 등)에도 있다. 6..12 는 플레이어 전용이며 몹에 쓰면 -1.
- 정품 대조: 망토 부위 enum 은 정품 `wo` 의 `a(0,"cape")` (값 1), 스킨·망토·모델 이름을 같이 든 로더는 `bdc`. 겉옷층 필드의 정확한 난독화 이름은 **미확인** (A3 구현 턴에서 `ModelPlayer` 를 열어 맞춘다).

## 4. 이벤트 kind 와 구독 비트 (v2 에 더함)

| 구독 비트 | 이벤트 kind | 데이터 |
|---|---|---|
| bit11 `SUB_POSE` | 16 `pose_override` | `PoseV3` (32바이트). 정품 `setRotationAngles` 가 끝난 뒤, 그 엔티티를 그리기 직전에 온다. 호출 안에서만 `pose_set` 이 먹는다 |
| bit12 `SUB_EMOTE` | 19 `Emote` | `EmoteV3` (엔티티별 이모트 이름·시작 틱·반복 여부). 서버 `gesshoku:cosm` 0x03 상태가 있는 엔티티를 그리기 전에 온다 |
| (구독 없음) | 17–18 | B3 모드 호출·답 |

- `sub_bit(16)` = `Some(SUB_POSE)`. 화면 이벤트(10–12·14·15)와 겹치지 않는다. 비트 11 을 구독한 모드는 pose 만 받는다.
- 이벤트는 취소할 수 없다 (`cancellable = false`). 그리기 순서는 정품과 같다.

## 5. 경계 (v3 추가 — 시험으로 고정할 것)
1. **보이는 것만 바꾼다.** `pose_set`·`attach`·`skin_override`·`entity_model`·`camera_set`·`sound_loop` 는 그리기 전용이다. 히트박스·충돌·물리·서버로 가는 위치·시선(C03~C06) 에는 들어가지 않는다. 시험: 애니메이션·치장 모드를 켜도 C03·C05 바이트가 같다.
2. **카메라는 그리기 카메라만.** `camera_set` 은 렌더 행렬만 바꾼다. 조준·시선 전송은 정품.
3. **임의 패킷 보내기 없음.** `emote_play` 만 서버가 정한 `gesshoku:cosm` EmotePlay(0x01)로 이름을 보내고, 그 밖의 패킷·채널 송신 import 는 없다.
4. **자기 스킨만.** `skin_override` 는 자기 플레이어에만. 남의 외형은 서버가 알려 줄 때만 (미구현).
5. **셰이더·블록/엔티티 모델 교체는 이 표에 없다.** 설계 메모만 `mods-v3.md` 에 두고, 구현은 A3 가 판단해 뒤로 미룬다.

## 6. 미구현·미확인 목록 (A3 가 구현하며 채운다)
- (연결됨) `pose_set`·`model_load`·`model_free`·`attach`·`detach`·`skin_override`·`entity_model`·`camera_set`·`sound_loop`·`sound_loop_stop`·`emote_play`, 구독 비트 11·12, 이벤트 16·19.
- (연결됨) 자원 묶음 `mc189-res` 읽기, `mc_abi` 3 허용.
- (미확인) LayerCape 의 chasingPos 휘날림 식 (정품 `EntityPlayer` onUpdate 대조 필요), 웅크림 망토 각도.
- (연결됨, 화면 미확인) HD 스킨은 정품 모델의 0..1 정규화 UV를 직접 샘플링해 64×64 배치를 고해상도 그림에서도 유지한다.
- (미확인) 「모델 파일」의 정품 `ModelRenderer` 와의 픽셀 기준 일치 (큐브 하나를 정품 모델 상자와 같은 자리에 그리는지 화면 확인).
- (미확인) 겉옷층 필드 난독화 이름 (§3).

## 7. B3 열 (콘텐츠·모드 간 호출) — B3 문서 `mods-v3-protocol.md` §7 canonical

| import | 시그니처 | 뜻 |
|---|---|---|
| `veh_key_bind` | `(key u32, bit u32) -> u32` | `key_register` 로 만든 키를 탈것 `Input.extra_keys` 의 비트(0~15)에 묶는다. 그 키가 실제로 눌린 동안만 비트가 켜진다. 성공 1 |
| `export_fn` | `(name_ptr, name_len) -> i32` | 모드끼리 API 로 내놓을 함수 이름 (≤32개, 1~64바이트, 공백 없음). 성공 0, 실패 -1 |
| `call_mod` | `(mod_ptr, mod_len, fn_ptr, fn_len, data_ptr, data_len) -> i32` | 다른 모드 함수 부르기. 비동기 티켓(≥1) 또는 -1. 답은 이벤트 17 `ModReply` |
| `call_reply` | `(ptr, len) -> i32` | `mc_call` 처리 안에서 답 두기 (≤16 KiB). 성공 1, 실패 0 |

- 새 export: `mc_call(name_ptr, name_len, data_ptr, data_len) -> u32`. `export_fn`으로 등록된 이름을 호출받으며 성공은 0이다. 답은 `call_reply`로 둔다.
- 이벤트 17 `ModReply` (구독 없음, 부른 모드에만): `u32 ticket(LE)` · `u8 code`(0 성공 · 1 없는 모드 · 2 없는 함수 · 3 순환 · 4 깊이 · 5 시간 예산 · 6 너무 큼 · 7 실패) · 데이터.
- 호스트는 store 사이의 메모리를 빌리지 않고 호출을 콜백 뒤에 처리한다. 순환·깊이 4·pump 전체 2ms·모드당 16호출을 강제한다.
- 기존 SDK 호환: `mod_reply` import를 쓰는 모드는 이벤트 17 `ModCall`과 이벤트 18 `ModReply`를 계속 받는다. 새 모드는 `call_reply` + `mc_call` + 이벤트 17 `ModReply`를 사용한다.

## 8. C3 제안 (확정 여부)

| 제안 | 결정 |
|---|---|
| `attach_set(h, …)` (붙인 모델 자세만 바꾸기) | **받지 않는다.** `detach` + `attach` 로 같은 일을 한다. 매 프레임 호출이 늘면 한도(256)·비용 계산이 복잡해진다 |
| `self_id() -> i32` (내 엔티티 번호, 없으면 -1) | **받는다.** v3 이상. 게임 엔티티 목록(`entities`)엔 내가 빠져 있어 이걸로만 안다 |
| PoseV3 flags 에 「나」 비트 | **받지 않는다.** flags 는 자세 정보만 두고, 「나」는 `self_id` 로 묻는다 (비트를 늘리면 C3 와 두 곳이 어긋난다) |
| `camera_set` 의 mode 1(탈것 따라가기)·2(운전석) | **지금은 -1 로 거절한다** (§2 표의 0·1·2 는 목표). 게임에 탈것·운전석 카메라가 아직 없어서 성공이라고 하면 거짓이다. mode 0 만 받는다. 연결되면 표를 되살린다 |
| `camera_set` 의 위치 기준 | mode 0 에서 `ox..oz` 는 **시점 기준**: x 오른쪽 · y 위 · z 앞, 픽셀 16개 = 1칸. 정품 3인칭 보정(`third_person_camera`) 뒤에 더한다. 조준·시선·패킷은 그대로 |
| `camera_set` 의 흔들림 `shake` | **연결됨.** mode 0 보정 뒤 시점 기준 오른쪽·위 방향으로 적용하며, `shake=1` 은 각 방향 최대 1픽셀(1/16블록), 위상은 보간 클라이언트 틱의 `sin(2πt×1.7)`·`cos(2πt×2.3)` 로 고정한다. 카메라 행렬만 바꾸고 C05/C06 은 건드리지 않는다 |
| `attach` 의 그리기 | **연결됨 (플레이어만).** 붙인 모델은 `Biped::bone_mat` 이 준 뼈 행렬 → 위치(픽셀)·회전(도, Z·Y·X)·배율 순으로 얹어 그린다 (`src/mod_model_gpu.rs`). 뼈 0..=11 만 (12 망토는 None). 몹에는 아직 안 그린다. 정품 엔티티 셰이더와 같은 면 밝기·블록 라이트맵을 적용한다. 큐브 기준은 뼈(회전점) 기준 픽셀 (정품 ModelBox 와 같은 규약) — 화면 확인 필요 |
| `skin_override` 의 그리기 | **연결됨 (내 몸·1인칭 팔).** 내 엔티티의 몸·팔·다리·겉옷·망토를 모드 그림으로 그리며, HD 스킨은 정규화 UV를 그대로 써 64×64 배치를 유지한다. 1인칭 팔도 같은 손 투영·라이트맵 경로를 쓴다. 피격 깜빡임은 미확인 |
| `entity_model` | **연결됨 (화면 미확인).** eid 의 B3 `Bind` 문자열을 `VehicleKinds` 목록에서 찾은 순번으로 바꾸고, `Host::entity_models` 모델을 정품 몸 행렬 위에 그린다. 순서는 B3 목록 수신 순서이며, `Bind` 가 직접 순번을 싣지 않는다 |
| 모드 모델 그림 상한 | 한 프레임 사각형 16384 칸 (`MAX_QUADS`). 넘는 사각형은 버린다 — 붙임 256칸 한도와 별개의 안전장치 |
