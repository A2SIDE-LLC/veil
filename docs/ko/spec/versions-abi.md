# 호환 모드 엔진↔버전 모듈 ABI 초안

이 문서는 단계 0의 경계 초안이다. 아직 C ABI를 구현하거나 모듈을 내려받지 않는다. Rust 내부 정적 모듈로 먼저 동작을 고정한 뒤 아래 레이아웃을 `cdylib`와 WASM 양쪽에 적용한다. 모든 숫자·패킷 필드가 정품 jar 대조를 끝낸 것은 아니며, 버전 표의 `미확인`은 공개 프로토콜 지식만으로 적은 부분이다.

## 경계 원칙

* 엔진은 창, 입력, 시간, wgpu 장치, 오디오 장치, 파일/HTTP, 계정 저장, 모드 호스트를 소유한다.
* 모듈은 핸드셰이크부터 플레이까지의 바이트 해석, 버전별 월드/엔티티/인벤토리 상태, 물리·판정, 모델/재료 선택을 소유한다.
* 엔진이 모듈에 주는 것은 받은 바이트, 정규화한 입력, 단조 시각과 틱 시간, 읽기 전용 리소스 식별자다. 모듈은 소켓·GPU·파일을 직접 열지 않는다.
* 모듈이 엔진에 주는 것은 서버로 보낼 바이트, 월드 읽기 뷰, 청크 메쉬/재료·엔티티 자세·HUD·소리 명령이다.
* C ABI에는 Rust slice, `String`, `Vec`, trait object, Rust enum을 노출하지 않는다. 포인터+길이, 고정 폭 정수, `#[repr(C)]` 구조체와 명시적 tag만 사용한다.
* 한 연결의 함수 호출은 직렬화한다. 네트워크 읽기 스레드는 바이트를 엔진 큐에 넣고, 모듈 상태를 만지는 `receive/tick/input/poll`은 게임 스레드에서 순서대로 호출한다. 모듈이 별도 스레드를 만들더라도 ABI 포인터를 게임 스레드 밖으로 보관하지 않는다.

## 공통 C 자료 레이아웃

아래는 C 표기와 동일한 Rust `#[repr(C)]` 설계다. `bool` 대신 `uint8_t`, enum 대신 `uint32_t`를 사용한다. 모든 정수는 little-endian 메모리 순서이며, 구조체 정렬은 각 필드의 C ABI 기본 정렬을 따른다. `size` 필드는 앞으로 필드를 추가할 때의 하위 호환을 위해 항상 구조체 첫 부분에 둔다.

| 자료형 | 레이아웃 | 수명/소유권 |
|---|---|---|
| `McSlice` | `const uint8_t *ptr; uint32_t len;` | 호출 중 읽기 전용. 호출이 끝나면 모듈이 보관하지 않는다. |
| `McMutSlice` | `uint8_t *ptr; uint32_t cap; uint32_t len;` | 엔진이 할당한 출력 버퍼. 모듈은 `cap` 이하만 쓰고 `len`을 채운다. |
| `McStr` | UTF-8 바이트 `ptr/len` (NUL 없음) | 호출 중만 유효. 문자열 내부 NUL은 허용하지 않는다. |
| `McHandle` | `uint64_t value` | 0은 무효. 연결/배치/리소스 핸들은 모듈이 발급하고 같은 모듈 판에서만 쓴다. |
| `McStatus` | `uint32_t code; McStr message;` | code 0=성공. message는 다음 ABI 호출 전까지 읽기 전용이며 비밀 토큰을 포함하지 않는다. |
| `McUuid` | `uint8_t bytes[16]` | 네트워크 UUID의 128비트 원형. 문자열 포맷을 ABI에 넣지 않는다. |
| `McVersionId` | `McStr name; int32_t protocol; uint32_t feature_bits;` | 연결 생성 시 복사된다. 모듈이 정한 이름은 `minecraft:1.8.9` 같은 불변 문자열이다. |

### 모듈 설명과 호스트 표

모듈 파일은 서명 검증 후 다음 심볼을 내보낸다.

```c
const McModuleV1 *mc_version_module_v1(const McHostV1 *host);
```

`McModuleV1`과 `McHostV1`은 모두 `#[repr(C)]` 구조체이며, `size`보다 뒤의 필드는 해당 `size`가 모자라면 없는 것으로 간주한다.

| 함수/필드 | 시그니처(개념) | 호출 시점과 실패 규칙 |
|---|---|---|
| `McModuleV1.abi_major/minor` | `uint16_t` 두 개 | major가 1이 아니면 거부. minor는 엔진이 지원하는 범위만 사용한다. |
| `info` | `McStatus (*)(McModuleInfo *out)` | 전역 모듈을 연 직후 한 번. 버전명, protocol 범위, 기능 비트를 채운다. |
| `open` | `McStatus (*)(const McConnectionConfig *, McHandle *out)` | 접속 직전 연결 상태를 만든다. 소켓은 만들지 않는다. 성공한 핸들은 `close` 전까지 유효하다. |
| `close` | `void (*)(McHandle)` | 연결 종료 후 한 번. 엔진은 이 뒤에 해당 핸들의 모든 배치를 해제한다. |
| `receive` | `McStatus (*)(McHandle, uint8_t phase, McSlice framed_bytes)` | 서버에서 받은 한 프레임 또는 여러 프레임 묶음. `phase`는 handshake/login/configuration/play를 나타낸다. 모듈은 바이트를 복사해도 되고 다음 호출 전에만 읽어도 된다. |
| `tick` | `McStatus (*)(McHandle, const McTick *)` | 20Hz 논리 틱마다 한 번. `dt_ns`는 고정 50,000,000ns를 기본으로 하되 엔진이 실제 경과도 함께 기록한다. |
| `input` | `McStatus (*)(McHandle, const McInput *)` | 한 틱에서 모은 키·마우스·시선·창 동작을 전달한다. 위치·속도를 직접 지정하는 필드는 없다. |
| `poll` | `McStatus (*)(McHandle, McPollOut *)` | `receive/tick/input` 후 호출. 서버 송신 바이트, 이벤트, world view, draw batch를 반환한다. 반환 버퍼는 다음 `poll` 또는 `release` 전까지 유효하다. |
| `release` | `void (*)(McHandle, uint32_t kind, uint64_t token)` | 엔진이 `poll`로 받은 배치/바이트를 더 이상 쓰지 않을 때 호출한다. 모듈 내부 allocator를 C ABI 밖으로 노출하지 않는다. |
| `world_view` | `McStatus (*)(McHandle, McWorldView *out)` | 현재 틱의 읽기 스냅샷을 핀한다. 다음 `tick/receive` 전까지만 유효하다. |
| `set_resource` | `McStatus (*)(McHandle, const McResourceRef *)` | 엔진이 준비한 리소스팩 파일의 이름·해시만 전달한다. 모듈은 파일 경로를 열지 않고 host의 `read_resource` 콜백을 호출한다. |
| `capabilities` | `uint64_t` | 오프핸드, 동적 레지스트리, 채팅 서명, 아이템 구성요소 등 모듈이 실제로 지원하는 기능을 표시한다. |

`McHostV1`은 다음 콜백만 제공한다.

```c
typedef uint64_t (*mc_now_ns_fn)(void *ctx);
typedef McStatus (*mc_read_resource_fn)(void *ctx, McStr name, McMutSlice out);
typedef void (*mc_log_fn)(void *ctx, uint32_t level, McStr msg);
typedef struct McHostV1 {
    uint32_t size;
    void *ctx;
    mc_now_ns_fn now_ns;
    mc_read_resource_fn read_resource;
    mc_log_fn log;
} McHostV1;
```

모듈 진입점과 위 표의 모든 함수 포인터는 C 호출 규약으로 고정한다. Rust 구현에서의 대응 선언은 다음과 같다(구현 코드는 이 단계에서 추가하지 않는다).

```rust
#[no_mangle]
pub unsafe extern "C" fn mc_version_module_v1(
    host: *const McHostV1,
) -> *const McModuleV1;
```

`McModuleV1`의 `info`, `open`, `close`, `receive`, `tick`, `input`, `poll`, `release`, `world_view`, `set_resource`도 각각 `unsafe extern "C" fn` 포인터이며, 구조체와 모든 payload는 앞서 정의한 `#[repr(C)]` 레이아웃을 따른다. 호출자는 `size`를 먼저 쓰고, 모듈은 자신이 이해하는 `size`까지만 읽는다.

`read_resource`는 엔진이 허용한 모듈/버전 리소스팩만 읽게 한다. 네트워크 송신이나 GPU 핸들은 host callback에 넣지 않아 모듈이 경계를 우회하지 못하게 한다.

## 연결 자료와 수명

```c
typedef struct McConnectionConfig {
    uint32_t size;
    McVersionId version;
    McStr server_host;       /* handshake에 넣을 원문 host */
    uint16_t server_port;
    uint8_t online_mode;
    uint8_t view_distance;
    McUuid player_uuid;
    McStr player_name;
    McStr access_token;      /* 필요할 때만, poll 결과에 다시 나오지 않음 */
} McConnectionConfig;

typedef struct McTick {
    uint32_t size;
    uint64_t tick_no;
    uint64_t now_ns;
    uint64_t dt_ns;
    uint32_t partial_num;
    uint32_t partial_den;
} McTick;

typedef struct McInput {
    uint32_t size;
    uint32_t key_bits[4];
    uint32_t mouse_buttons;
    int32_t mouse_dx, mouse_dy;
    float yaw, pitch;
    uint8_t focused, window_open, chat_open;
    uint8_t reserved[5];
} McInput;
```

* 모듈 파일은 엔진 프로세스가 시작될 때 서명·ABI·파일 해시를 확인하고 한 번 로드한다.
* `open`부터 `close`까지가 **접속 단위**다. 연결 중 버전 전환은 금지한다.
* 새 모듈 판은 옆에 로드해 새 `open`부터 사용한다. 기존 연결이 `close`될 때까지 이전 판을 내리지 않는다. `dlclose`/WASM instance drop은 모든 연결과 배치가 해제된 뒤 다음 실행에서 정리한다.
* `poll`의 반환물은 `release` 전까지 모듈이 소유한다. 엔진이 비동기 GPU upload나 오디오 큐에 넣을 때는 즉시 자체 버퍼로 복사한다.
* 연결 오류는 `McStatus.code`와 모듈 이벤트의 `MC_EVENT_DISCONNECT`로 한 번만 보고한다. access token과 서명 개인키는 오류 문자열·draw/text 명령에 넣지 않는다.

## `poll` 출력과 이벤트

```c
typedef struct McByteBuffer { const uint8_t *ptr; uint32_t len; uint64_t token; } McByteBuffer;
typedef struct McEvent { uint32_t kind; uint32_t size; const void *ptr; } McEvent;
typedef struct McPollOut {
    uint32_t size;
    const McByteBuffer *to_server;
    uint32_t to_server_count;
    const McEvent *events;
    uint32_t event_count;
    const struct McWorldView *world;
    const struct McDrawBatch *draw;
    uint32_t draw_count;
} McPollOut;
```

이벤트 payload는 tag별 고정 레이아웃이다. 최소 집합은 `JOIN`, `DISCONNECT`, `CHAT`, `CHUNK_CHANGED`, `BLOCK_CHANGED`, `ENTITY_CHANGED`, `INVENTORY_CHANGED`, `SOUND`, `SCREEN`, `RESOURCE_PACK_REQUEST`다. 패킷 번호를 엔진 이벤트 이름으로 노출하지 않고, 모듈 안에서 버전별 번호를 정규화한다. 모드가 원본 패킷을 구독하는 기존 기능은 별도 `RAW_PACKET` 이벤트로 명시적으로 켠다.

## 월드 읽기 뷰

모듈이 엔진과 모드/devtools에 주는 읽기 전용 스냅샷이다. 거대한 청크를 매 틱 복사하지 않고 함수 포인터로 질의하며, 함수 포인터는 `world_view` 스냅샷 수명 동안만 유효하다.

```c
typedef struct McBlockValue {
    uint32_t size;
    uint32_t state_id;       /* 해당 모듈 판에서만 안정적인 값 */
    McStr namespaced_id;     /* 예: minecraft:stone */
    uint16_t legacy_id;      /* 없으면 0xffff */
    uint8_t legacy_meta;
    uint8_t flags;           /* loaded/opaque/solid/liquid */
} McBlockValue;

typedef McStatus (*mc_get_block_fn)(void *ctx, int32_t x, int32_t y, int32_t z, McBlockValue *out);
typedef McStatus (*mc_get_light_fn)(void *ctx, int32_t x, int32_t y, int32_t z, uint8_t *sky, uint8_t *block);
typedef McStatus (*mc_get_chunk_fn)(void *ctx, int32_t cx, int32_t cz, uint8_t *loaded);
typedef McStatus (*mc_get_entity_fn)(void *ctx, int32_t id, void *out, uint32_t out_cap, uint32_t *out_len);

typedef struct McWorldView {
    uint32_t size;
    void *ctx;
    int32_t min_y, max_y;
    uint32_t flags;           /* has_sky, has_biome, has_namespaced_ids ... */
    mc_get_block_fn get_block;
    mc_get_light_fn get_light;
    mc_get_chunk_fn get_chunk;
    mc_get_entity_fn get_entity;
} McWorldView;
```

1.8.9 구현은 `min_y=0`, `max_y=255`, `legacy_id/meta`를 채우고 `state_id`를 내부 raw/state 번호로 채운다. 1.18+ 구현은 `min_y=-64` 같은 값을 채우고 `legacy_id=0xffff`로 둘 수 있다. `namespaced_id`는 다음 호출 전까지 모듈이 보관하는 정적 문자열이며, 모드가 숫자 ID를 저장하는 것을 금지하고 이름 조회를 우선한다. `get_block`은 청크가 아직 오지 않은 경우 `loaded=0`을 돌려주며 공기와 혼동하지 않는다.

## 그리기·소리 명령

`McDrawBatch`는 `kind`, `size`, `count`, `ptr`, `token`을 가진 tagged array다. 엔진은 명령을 복사해 GPU/오디오 큐에 넣고 `release`한다.

| kind | `#[repr(C)]` payload에 들어갈 값 | 모듈이 결정하는 것 | 엔진이 하는 것 |
|---|---|---|---|
| `MC_DRAW_CHUNK_MESH` | chunk `(cx,sy,cz)`, `layer`, vertex/index slice, `McMaterialRef`, bounds, generation | 면·AO·유체·블록 상태·재료/틴트 | wgpu 버퍼 할당, upload, frustum/정렬, draw |
| `MC_DRAW_ENTITY_POSE` | entity id, namespaced model key, 위치/회전/스케일, limb/swing/use 값, 장비 item handles, light | 엔티티 종류·메타데이터·자세·모델 선택 | `QuadSink`/GPU 정점, 스킨 텍스처, culling |
| `MC_DRAW_HUD_RECT` | x/y/w/h, ARGB, blend, z, clip id | 하트/경험치/보더/포털 등 표시 상태 | 화면 좌표 변환과 quad encode |
| `MC_DRAW_HUD_TEXT` | UTF-8 text, x/y, ARGB, scale, shadow, clip id | 문자열/서식/채팅·탭·스코어보드 내용 | 글꼴 atlas와 glyph vertex |
| `MC_DRAW_HUD_ICON` | resource key 또는 material handle, UV/rect, tint | 아이템·GUI·스펙터 아이콘 선택 | atlas lookup와 draw |
| `MC_DRAW_SOUND` | namespaced event, category, 위치, volume, pitch, seed | 1.8 sound event/변형·효과음 시점 | mixer spatialization, channel 제한 |
| `MC_DRAW_SCREEN` | 화면 id, 버튼/입력 모델, child stack token | 버전 전용 화면(조합법 책, 설정 단계 등) | 공통 화면 스택/입력 전달 |

핵심 payload 예시는 다음과 같다.

```c
typedef struct McMaterialRef {
    uint32_t size;
    McStr namespaced_id;
    uint32_t atlas_layer;
    uint8_t render_layer;     /* solid/cutout/translucent */
    uint8_t tint_mode;
    uint16_t flags;
} McMaterialRef;

typedef struct McChunkMeshCmd {
    uint32_t size;
    int32_t cx, section_y, cz;
    uint64_t generation;
    const void *vertices; uint32_t vertex_count, vertex_stride;
    const uint32_t *indices; uint32_t index_count;
    McMaterialRef material;
    float bounds[6];
} McChunkMeshCmd;

typedef struct McEntityPoseCmd {
    uint32_t size;
    int32_t entity_id;
    McStr model_key;
    double pos[3];
    float yaw, pitch, head_yaw, scale;
    float limb_swing, limb_amount, swing_progress, partial;
    uint32_t flags;
    const void *items; uint32_t item_count;
} McEntityPoseCmd;

typedef struct McSoundCmd {
    uint32_t size;
    McStr event_name;
    double pos[3];
    float volume, pitch;
    uint32_t category, seed;
} McSoundCmd;
```

청크 메쉬 vertex stride는 엔진이 지원하는 정점 ABI와 협상한다. 모듈이 wgpu buffer나 shader pointer를 넘기는 것은 금지한다. 엔티티 자세는 모델 이름과 pose만 넘기므로 엔진 모델 시스템이 다른 버전의 모델을 추가할 수 있다. HUD는 모듈이 직접 화면 픽셀을 쓰지 않고 명령만 낸다.

## 버전 차이 수용성 점검

표의 프로토콜 번호와 큰 구조 차이는 wiki.vg 수준의 공개 지식으로 적었다. 정품 다른 버전 jar·디컴파일은 받지 않았으므로 정확한 필드 순서, 예외 패킷, 렌더 수치는 `미확인`이다.

| 버전 | 공개적으로 알려진 차이 | ABI에서 담는 위치 | 점검 결과/미확인 |
|---|---|---|---|
| **1.7.10 (protocol 5)** | 블록 상태 팔레트가 없고 숫자 block id+metadata 및 `Add` 확장 배열을 사용한다. 로그인 압축 단계가 1.8 이후와 다르고, 청크는 16개 섹션의 Blocks/Meta/BlockLight/SkyLight/biome 계열이다. 블록 모양은 코드 내장 `RenderBlocks` 계열이다. | `McVersionId.feature_bits`의 `LEGACY_BLOCK_META`, `NO_CONFIGURATION`, `NO_ITEM_COMPONENTS`; `McBlockValue.legacy_id/meta`; 모듈의 `receive` 청크 decoder; `MC_DRAW_CHUNK_MESH` material. | **수용 가능.** `state_id`를 쓰지 않고 legacy pair를 채우면 된다. 정확한 압축/Chunk Data 필드와 1.7 리소스팩 경로는 **미확인**. |
| **1.12.2 (protocol 340)** | 1.9 전투 쿨다운·휩쓸기, 오프핸드와 손 슬롯, 겉날개, 조합법 책/발전과제. 청크는 팔레트 기반 상태를 쓰지만 1.13 평탄화 전의 숫자/메타 체계가 남아 있다. 리소스팩 format 3. | `feature_bits`의 `OFFHAND`, `ATTACK_COOLDOWN`, `RECIPE_BOOK`, `ADVANCEMENTS`; `McInput`에는 양손 사용/쿨다운 입력을 추가할 수 있게 `size` 확장; `McWorldView` state/legacy 동시 제공; `McEntityPoseCmd.items` 가변 수. | **수용 가능.** 오프핸드 없는 1.8 모듈도 count=1/slot 0으로 동작한다. 정확한 1.12 슬롯/팔레트 필드와 전투 애니메이션 수치는 **미확인**. |
| **1.16.5 (protocol 754)** | 1.13 평탄화로 namespaced block/item state가 중심이 되고 숫자 legacy ID가 사라진다. 수영/기어가기, Brigadier 명령, 네더 개편과 광원 변화가 있다. 높이는 일반적으로 0..255다. | `McBlockValue.namespaced_id/state_id`, `legacy_id=0xffff`; `McWorldView.min_y=0,max_y=255`; `McInput`/`McEntityPoseCmd.flags`의 swimming/crawling 확장; `MC_DRAW_SOUND` namespaced event. | **수용 가능.** ABI가 이름 기반 조회와 가변 flags를 가지고 있다. 1.16.5의 정확한 광원 배열·명령/플레이 패킷 필드는 **미확인**. |
| **1.19.x (protocol 759–762 범위)** | 1.18 이후 높이 범위가 Overworld -64..319(뷰의 max는 320 경계로 표현 가능), 동굴/지형·광원 변화. 채팅 서명과 Mojang 프로필 키, secure-chat 검증 상태가 추가된다. | `McWorldView.min_y/max_y`를 연결별로 설정; `McEvent::CHAT` payload에 signed body, signature, sender key id, verified flag를 `size` 확장으로 넣음; `McConnectionConfig.player_uuid`와 host profile key. | **수용 가능.** 높이는 고정 상수가 아니며 채팅 payload도 확장 가능하다. 1.19.x 각 minor protocol/채팅 서명 필드의 정확한 순서는 **미확인**. |
| **1.20.2+ (1.20.2 protocol 764부터)** | 로그인 뒤 Configuration 단계가 생기고 레지스트리·태그·리소스 팩/feature flag를 서버가 동적으로 보낸다. 블록/아이템 숫자 ID를 모듈에 하드코딩하면 안 된다. | `receive`의 `phase=CONFIGURATION`; `McEvent::REGISTRY_BEGIN/ENTRY/END`, `McVersionId.feature_bits=DYNAMIC_REGISTRY`; `McBlockValue.namespaced_id`; `set_resource`와 `McWorldView.flags`. | **수용 가능.** `phase`와 가변 event/문자열 레이아웃이 있다. 레지스트리 codec의 모든 필드와 재접속 시 configuration 재진입은 **미확인**. |
| **1.20.5 (protocol 766 계열)** | Item Stack의 NBT 중심 표현이 data components로 전환되고 구성요소별 타입/삭제/패치 규칙이 생긴다. 오프핸드·쿨다운·동적 레지스트리도 계속된다. | `McEvent::ITEM_STACK`는 고정 `(id,count,damage)`가 아니라 `McSlice component_blob`와 namespaced item key를 사용하도록 확장; `McEntityPoseCmd.items`도 `McItemRef` 배열로 교체 가능; `feature_bits=ITEM_COMPONENTS`. | **부분 수용.** 포인터+길이 blob와 `size` 확장으로 운반 가능하지만 구성요소 canonical serialization/patch semantics는 **미확인**. 1.8 모듈은 기존 legacy/NBT path만 사용한다. |

### ABI에서 일부러 고정하지 않은 것

패킷 번호, 상태 ID의 전역 숫자, 블록 높이, 인벤토리 슬롯 수, 채팅 서명 알고리즘, 아이템 구성요소의 내부 tag 번호는 ABI 고정 필드가 아니다. 이런 값은 모듈이 `McEvent`와 `McWorldView`의 `size/feature_bits`로 선언한다. 엔진과 모드는 이름 조회와 길이 검사를 먼저 하고, 모르는 확장은 건너뛴다.

## 네이티브 cdylib와 WASM 비용 측정 계획

실제 측정은 다음 단계에서 한다. 여기서는 재현 가능한 방법과 통과 기준만 정한다. 기준 숫자는 현재 값이 아니라 **판정 임계값**이다.

### 공통 장비·빌드

* 같은 컴퓨터/커널/전원 모드에서 release 빌드, CPU governor 고정, 백그라운드 부하 기록.
* native는 `cdylib` + `libloading`, WASM은 현재 `wasmtime` host와 동일한 최적화 단계(`OptLevel::Speed`와 `OptLevel::SpeedAndSize`를 각각 측정)로 빌드한다.
* 모듈 내부 로그/디버거/네트워크를 끄고 `MC189_PROF`의 monotonic timestamp를 사용한다. 한 번에 하나의 빌드만 실행한다.
* 두 형식이 같은 1.8.9 정적 모듈 로직과 같은 입력을 받아 `to_server` 바이트, world hash, draw command hash가 같은지 먼저 확인한다. 값이 다르면 비용 비교를 무효로 하고 원인을 고친다.

### 고정 replay와 시나리오

1. **빈 경계 호출**: 연결 1개를 열고 20Hz에서 빈 `tick/input/poll`을 120,000회 호출한다. call count, 평균, p50/p95/p99, context switch를 잰다.
2. **패킷 decode**: protocol 47 login→play replay와 10분 플레이 캡처를 사용한다. 작은 패킷 100,000개와 64KiB 청크 패킷 10,000개를 별도로 넣는다. `receive`부터 `poll`까지의 CPU 시간을 잰다.
3. **청크 폭주**: 16×16×256 1.8 청크 20개/틱, 10틱을 재생하고 `decode_column`, world update, mesh command 생성 시간을 잰다. 1.8.9 기존 `mesh-bench` 데이터도 함께 사용한다.
4. **전투/물리**: `physics/vref` 시나리오 전부와 600틱 이동·점프·물·사다리·블록 설치·공격 replay를 사용한다. 결과 bit hash가 정적 모듈과 같은지, 틱 p95/p99를 잰다.
5. **그리기 경계**: 청크 메쉬 2,000개, 엔티티 200개, HUD text 2,000줄, 소리 200개를 한 프레임에 반환한다. 명령 직렬화/복사 바이트, allocation 수, frame CPU 시간을 잰다.
6. **수명/교체**: 모듈을 100회 열고 닫고, 연결 중 새 판을 옆에 로드한다. 로드 시간, peak RSS, 파일 핸들, old instance가 `close` 뒤에만 해제되는지 확인한다.
7. **오류 경로**: 잘린 패킷·잘못된 UTF-8·최대 크기 초과·잘못된 draw count를 10,000회 넣는다. native crash/UB와 WASM trap이 모두 `McStatus`로 회수되는지 확인한다.

### 기록할 지표와 기준 숫자

| 지표 | 측정 단위 | 1차 통과 기준 |
|---|---|---:|
| 빈 `tick+poll` 경계 오버헤드 | 호출당 ns, p99 | native ≤ 2µs, WASM ≤ 10µs |
| 20Hz 틱 추가 비용 | 틱 CPU ms, p99 | native ≤ 0.05ms, WASM ≤ 0.25ms |
| 64KiB 패킷 decode | MiB/s 및 p99 | 두 형식 모두 ≥ 200MiB/s, p99 ≤ 2ms |
| 20청크 폭주 처리 | 틱 CPU ms, p99 | 정적 1.8 baseline 대비 native +1% 이내, WASM +5% 이내; p99 ≤ 8ms |
| draw command 복사 | 프레임 CPU ms, p99 | 2,000 mesh/200 entity/HUD 조건에서 native ≤ 0.50ms, WASM ≤ 2.0ms |
| 추가 RSS | 모듈 로드 후 MiB | native ≤ 16MiB, WASM runtime 포함 ≤ 32MiB |
| cold load | ms, p95 | native ≤ 100ms, WASM compile/cache miss ≤ 500ms; cache hit ≤ 100ms |
| 연결 교체 | old handle use-after-close | 0건; old 판은 마지막 연결 close 전 해제 금지 |
| 결정성 | output/world/draw hash | 같은 입력에서 100회 모두 동일 |

기준을 넘으면 먼저 호출 묶음(`receive` 여러 프레임, 한 번의 `poll`), borrowed batch 복사 횟수, WASM linear-memory 재할당을 프로파일한다. 그래도 WASM이 틱 p99 0.25ms 또는 청크 p99 8ms를 넘으면 1.8.9 기본 모듈은 native cdylib를 사용하고 WASM은 격리된 모드/도구 모듈로 한정한다. 반대로 두 형식이 기준 안이고 결정성이 같으면 보안·배포 비용을 별도 표로 비교해 최종 형식을 정한다. 이 문서에는 측정 결과를 기록하지 않는다.

## 실패·호환 규칙

* `abi_major`, `size`, 필수 함수 포인터, 모듈 서명/해시가 맞지 않으면 로드하지 않는다.
* `McWorldView.min_y/max_y`, component blob, draw count가 모듈이 선언한 범위를 벗어나면 해당 연결을 안전하게 종료하고 오류를 기록한다.
* 모듈은 엔진이 준 `McSlice`를 보관하지 않는다. 보관이 필요하면 모듈 내부 복사본을 만들고 `release` 시점과 연결 수명을 명시한다.
* 서버 접속 중 모듈을 바꾸지 않는다. 버전 선택은 `open` 전에 끝내며, 자동 선택은 상태 ping의 protocol을 모듈 목록과 비교한 뒤 추천만 한다.
* 정품 다른 버전 jar를 이 단계에서 받지 않는다. 공개 프로토콜 지식으로 가능한 레이아웃만 담았고, 각 버전의 정확한 수식·필드·에셋은 해당 버전 대조 작업이 끝날 때까지 `미확인`이다.
