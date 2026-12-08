# Draft ABI for Compatibility Mode Engine↔Version Modules

This document is the boundary draft for step 0. It does not yet implement the C ABI or download modules. First, behavior is pinned down with a static in-tree Rust module, then the layout below is applied to both a `cdylib` and WASM. Not every number or packet field has been verified against the vanilla jar; `unconfirmed` entries in the version table are based only on publicly known protocol knowledge.

## Boundary Principles

* The engine owns the window, input, time, the wgpu device, the audio device, file/HTTP, account storage, and the mod host.
* The module owns byte interpretation from handshake through play, per-version world/entity/inventory state, physics and hit detection, and model/material selection.
* What the engine gives the module is the received bytes, normalized input, monotonic time and tick time, and read-only resource identifiers. Modules do not open sockets, GPU, or files directly.
* What the module gives the engine is bytes to send to the server, a world read view, chunk mesh/material, entity pose, HUD, and sound commands.
* The C ABI does not expose Rust slices, `String`, `Vec`, trait objects, or Rust enums. Only pointer+length, fixed-width integers, `#[repr(C)]` structs, and explicit tags are used.
* Function calls for a single connection are serialized. The network read thread pushes bytes into an engine queue, and `receive/tick/input/poll`, which touch module state, are called in order on the game thread. Even if a module spawns its own threads, it must not retain ABI pointers outside the game thread.

## Common C Data Layout

Below is a Rust `#[repr(C)]` design identical to the C notation. `uint8_t` is used instead of `bool`, and `uint32_t` instead of enums. All integers are little-endian in memory, and struct alignment follows the default C ABI alignment of each field. The `size` field is always placed at the start of the struct for backward compatibility when fields are added later.

| Data type | Layout | Lifetime/ownership |
|---|---|---|
| `McSlice` | `const uint8_t *ptr; uint32_t len;` | Read-only for the duration of the call. The module must not retain it after the call ends. |
| `McMutSlice` | `uint8_t *ptr; uint32_t cap; uint32_t len;` | An output buffer allocated by the engine. The module writes at most `cap` bytes and fills `len`. |
| `McStr` | UTF-8 bytes `ptr/len` (no NUL) | Valid only during the call. Embedded NULs in strings are not allowed. |
| `McHandle` | `uint64_t value` | 0 is invalid. Connection/batch/resource handles are issued by the module and used only within the same module instance. |
| `McStatus` | `uint32_t code; McStr message;` | code 0 = success. The message is read-only until the next ABI call and contains no secret tokens. |
| `McUuid` | `uint8_t bytes[16]` | The raw 128 bits of a network UUID. String formatting is not put into the ABI. |
| `McVersionId` | `McStr name; int32_t protocol; uint32_t feature_bits;` | Copied at connection creation. The name chosen by the module is an immutable string such as `minecraft:1.8.9`. |

### Module Description and Host Table

After signature verification, the module file exports the following symbol.

```c
const McModuleV1 *mc_version_module_v1(const McHostV1 *host);
```

Both `McModuleV1` and `McHostV1` are `#[repr(C)]` structs; fields beyond `size` are considered absent if the given `size` is too small to include them.

| Function/field | Signature (conceptual) | Call timing and failure rules |
|---|---|---|
| `McModuleV1.abi_major/minor` | two `uint16_t` | Rejected if major is not 1. minor is limited to the range the engine supports. |
| `info` | `McStatus (*)(McModuleInfo *out)` | Called once immediately after loading the global module. Fills in the version name, protocol range, and feature bits. |
| `open` | `McStatus (*)(const McConnectionConfig *, McHandle *out)` | Creates the connection state just before connecting. Does not create a socket. A successful handle remains valid until `close`. |
| `close` | `void (*)(McHandle)` | Called once after the connection ends. The engine frees all batches for that handle after this. |
| `receive` | `McStatus (*)(McHandle, uint8_t phase, McSlice framed_bytes)` | One frame or a batch of frames received from the server. `phase` indicates handshake/login/configuration/play. The module may copy the bytes or read them only until the next call. |
| `tick` | `McStatus (*)(McHandle, const McTick *)` | Called once per 20 Hz logic tick. `dt_ns` defaults to a fixed 50,000,000ns, and the engine also records the actual elapsed time. |
| `input` | `McStatus (*)(McHandle, const McInput *)` | Delivers key, mouse, look, and window actions gathered during a tick. There are no fields for directly specifying position or velocity. |
| `poll` | `McStatus (*)(McHandle, McPollOut *)` | Called after `receive/tick/input`. Returns bytes to send to the server, events, the world view, and draw batches. Returned buffers remain valid until the next `poll` or `release`. |
| `release` | `void (*)(McHandle, uint32_t kind, uint64_t token)` | Called when the engine no longer uses a batch/bytes obtained via `poll`. The module's internal allocator is not exposed outside the C ABI. |
| `world_view` | `McStatus (*)(McHandle, McWorldView *out)` | Pins a read snapshot of the current tick. Valid only until the next `tick/receive`. |
| `set_resource` | `McStatus (*)(McHandle, const McResourceRef *)` | Passes only the name and hash of the resource pack file prepared by the engine. The module does not open file paths and instead calls the host's `read_resource` callback. |
| `capabilities` | `uint64_t` | Indicates features the module actually supports, such as offhand, dynamic registries, chat signing, and item components. |

`McHostV1` provides only the following callbacks.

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

The module entry point and all function pointers in the table above are fixed to the C calling convention. The corresponding declarations in a Rust implementation are as follows (implementation code is not added at this step).

```rust
#[no_mangle]
pub unsafe extern "C" fn mc_version_module_v1(
    host: *const McHostV1,
) -> *const McModuleV1;
```

The `info`, `open`, `close`, `receive`, `tick`, `input`, `poll`, `release`, `world_view`, and `set_resource` members of `McModuleV1` are also each `unsafe extern "C" fn` pointers, and the struct and all payloads follow the `#[repr(C)]` layout defined earlier. The caller writes `size` first, and the module reads only up to the `size` it understands.

`read_resource` may only read resource packs for modules/versions permitted by the engine. Network transmission and GPU handles are not placed in host callbacks, preventing modules from bypassing the boundary.

## Connection Resources and Lifetimes

```c
typedef struct McConnectionConfig {
    uint32_t size;
    McVersionId version;
    McStr server_host;       /* raw host to put in the handshake */
    uint16_t server_port;
    uint8_t online_mode;
    uint8_t view_distance;
    McUuid player_uuid;
    McStr player_name;
    McStr access_token;      /* only when needed; never appears again in poll results */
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

* Module files are verified for signature, ABI, and file hash and loaded once when the engine process starts.
* From `open` to `close` is one **connection unit**. Version switching during a connection is forbidden.
* A new module build is loaded alongside the old one and used starting from a new `open`. The previous build is not unloaded until existing connections have been `close`d. `dlclose`/WASM instance drops are cleaned up in the next run after all connections and batches are released.
* The result of `poll` is owned by the module until `release`. When the engine places it into an asynchronous GPU upload or audio queue, it immediately copies it into its own buffers.
* Connection errors are reported exactly once via `McStatus.code` and `MC_EVENT_DISCONNECT` in the module events. Access tokens and signature private keys are never placed in error strings or draw/text commands.

## `poll` Output and Events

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

Event payloads have a fixed layout per tag. The minimal set is `JOIN`, `DISCONNECT`, `CHAT`, `CHUNK_CHANGED`, `BLOCK_CHANGED`, `ENTITY_CHANGED`, `INVENTORY_CHANGED`, `SOUND`, `SCREEN`, and `RESOURCE_PACK_REQUEST`. Packet numbers are not exposed as engine event names; version-specific numbers are normalized inside the module. The existing feature where mods subscribe to raw packets is turned on explicitly as a separate `RAW_PACKET` event.

## World Read View

A read-only snapshot the module provides to the engine, mods, and devtools. Instead of copying large chunks every tick, it queries through function pointers, and the function pointers are valid only for the lifetime of the `world_view` snapshot.

```c
typedef struct McBlockValue {
    uint32_t size;
    uint32_t state_id;       /* stable only within the module's board */
    McStr namespaced_id;     /* e.g. minecraft:stone */
    uint16_t legacy_id;      /* 0xffff if unavailable */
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

The 1.8.9 implementation fills `min_y=0`, `max_y=255`, and `legacy_id/meta`, and fills `state_id` with an internal raw/state number. A 1.18+ implementation may fill values like `min_y=-64` and leave `legacy_id=0xffff`. `namespaced_id` is a static string that the module keeps valid until the next call, and mods are forbidden from storing numeric IDs; name lookup is preferred. `get_block` returns `loaded=0` when the chunk has not yet arrived, without confusing it with air.

## Draw and Sound Commands

`McDrawBatch` is a tagged array with `kind`, `size`, `count`, `ptr`, and `token`. The engine copies the commands into GPU/audio queues and then `release`s them.

| kind | Values in the `#[repr(C)]` payload | What the mod decides | What the engine does |
|---|---|---|---|
| `MC_DRAW_CHUNK_MESH` | chunk `(cx,sy,cz)`, `layer`, vertex/index slice, `McMaterialRef`, bounds, generation | Faces, AO, fluids, block states, material/tint | wgpu buffer allocation, upload, frustum/sorting, draw |
| `MC_DRAW_ENTITY_POSE` | entity id, namespaced model key, position/rotation/scale, limb/swing/use values, equipment item handles, light | Entity type, metadata, pose, model selection | `QuadSink`/GPU vertices, skin textures, culling |
| `MC_DRAW_HUD_RECT` | x/y/w/h, ARGB, blend, z, clip id | Display state such as hearts/experience/borders/portals | Screen coordinate transform and quad encoding |
| `MC_DRAW_HUD_TEXT` | UTF-8 text, x/y, ARGB, scale, shadow, clip id | String/format/chat/tab/scoreboard content | Font atlas and glyph vertices |
| `MC_DRAW_HUD_ICON` | resource key or material handle, UV/rect, tint | Item/GUI/spectator icon selection | Atlas lookup and draw |
| `MC_DRAW_SOUND` | namespaced event, category, position, volume, pitch, seed | 1.8 sound event/variant and effect timing | Mixer spatialization, channel limits |
| `MC_DRAW_SCREEN` | screen id, button/input model, child stack token | Version-specific screens (recipe book, settings steps, etc.) | Common screen stack/input forwarding |

Core payload examples:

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

The chunk mesh vertex stride is negotiated with the vertex ABI supported by the engine. Passing wgpu buffers or shader pointers from the mod is forbidden. Entity poses only pass the model name and pose, so the engine model system can add models from other versions. The HUD does not write screen pixels directly from the mod; it only issues commands.

## Version Difference Compatibility Review

The protocol numbers and major structural differences in the table are documented at the wiki.vg level of public knowledge. We did not obtain or decompile jars of other official versions, so exact field orders, exceptional packets, and render values are `unverified`.

| Version | Publicly known differences | Where the ABI carries them | Review result/Unverified |
|---|---|---|---|
| **1.7.10 (protocol 5)** | No block state palette; uses numeric block id+metadata and the `Add` extended array. The login compression step differs from 1.8+, and chunks consist of the Blocks/Meta/BlockLight/SkyLight/biome arrays of 16 sections. Block shapes use the code-embedded `RenderBlocks` family. | `LEGACY_BLOCK_META`, `NO_CONFIGURATION`, `NO_ITEM_COMPONENTS` in `McVersionId.feature_bits`; `McBlockValue.legacy_id/meta`; the module's `receive` chunk decoder; the `MC_DRAW_CHUNK_MESH` material. | **Acceptable.** Just fill the legacy pair without using `state_id`. Exact compression/Chunk Data fields and 1.7 resource pack paths are **unverified**. |
| **1.12.2 (protocol 340)** | 1.9 combat cooldown/sweep, off-hand and hand slots, elytra, recipe book/advancements. Chunks use palette-based states but retain the pre-1.13-flattening numeric/meta scheme. Resource pack format 3. | `OFFHAND`, `ATTACK_COOLDOWN`, `RECIPE_BOOK`, `ADVANCEMENTS` in `feature_bits`; `size` extension in `McInput` to allow both-hand use/cooldown inputs; `McWorldView` provides both state and legacy; variable-length `McEntityPoseCmd.items`. | **Acceptable.** A 1.8 mod without off-hand also works with count=1/slot 0. Exact 1.12 slot/palette fields and combat animation values are **unverified**. |
| **1.16.5 (protocol 754)** | The 1.13 flattening makes namespaced block/item states central and numeric legacy IDs disappear. Adds swimming/crawling, Brigadier commands, the Nether overhaul, and light changes. Height is typically 0..255. | `McBlockValue.namespaced_id/state_id`, `legacy_id=0xffff`; `McWorldView.min_y=0,max_y=255`; swimming/crawling extensions in `McInput`/`McEntityPoseCmd.flags`; namespaced event for `MC_DRAW_SOUND`. | **Acceptable.** The ABI has name-based lookup and variable-length flags. Exact light arrays and command/play packet fields for 1.16.5 are **unverified**. |
| **1.19.x (protocol 759–762 range)** | After 1.18 the height range is Overworld -64..319 (the view max can be expressed as the 320 boundary), plus cave/terrain and light changes. Chat signing, Mojang profile keys, and secure-chat verification status are added. | Set `McWorldView.min_y/max_y` per connection; `McEvent::CHAT` payload carries signed body, signature, sender key id, and verified flag via `size` extension; `McConnectionConfig.player_uuid` and host profile key. | **Acceptable.** Height is not a fixed constant, and the chat payload is extensible. Exact order of each 1.19.x minor protocol's chat signing fields is **unverified**. |
| **1.20.2+ (from 1.20.2 protocol 764)** | A Configuration phase appears after login; the server dynamically sends registries, tags, resource packs/feature flags. Block/item numeric IDs must not be hardcoded in mods. | `phase=CONFIGURATION` in `receive`; `McEvent::REGISTRY_BEGIN/ENTRY/END`, `McVersionId.feature_bits=DYNAMIC_REGISTRY`; `McBlockValue.namespaced_id`; `set_resource` and `McWorldView.flags`. | **Acceptable.** There is a `phase` and variable-length event/string layouts. All registry codec fields and re-entering configuration on reconnect are **unverified**. |
| **1.20.5 (protocol 766 family)** | Item Stack's NBT-centered representation switches to data components, with per-component type/remove/patch rules. Off-hand, cooldown, and dynamic registries continue. | `McEvent::ITEM_STACK` is extended to use a `McSlice component_blob` and namespaced item key instead of a fixed `(id,count,damage)`; `McEntityPoseCmd.items` can likewise be replaced with a `McItemRef` array; `feature_bits=ITEM_COMPONENTS`. | **Partially accepted.** Transportable via a pointer+length blob and `size` extension, but component canonical serialization/patch semantics are **unverified**. 1.8 mods use only the existing legacy/NBT path. |

### Things Deliberately Not Pinned in the ABI

Packet numbers, global numeric state IDs, block height, inventory slot counts, the chat signing algorithm, and internal tag numbers of item components are not ABI-fixed fields. Mods declare these values via `size/feature_bits` on `McEvent` and `McWorldView`. The engine and mod perform name lookup and length checks first, and skip unknown extensions.

## Native cdylib vs WASM Cost Measurement Plan

Actual measurement happens in the following steps. This section only defines the reproducible method and pass criteria. The reference numbers are **judgment thresholds**, not current values.

### Common Equipment and Build

* Release build on the same machine/kernel/power mode, fixed CPU governor, recorded background load.
* Native builds as `cdylib` + `libloading`; WASM builds with the current `wasmtime` host and the same optimization levels (measure `OptLevel::Speed` and `OptLevel::SpeedAndSize` separately).
* Disable in-mod logging/debugger/network and use the monotonic timestamps of `MC189_PROF`. Run only one build at a time.
* First verify that both formats receive the same 1.8.9 static mod logic and inputs and produce identical `to_server` bytes, world hash, and draw command hash. If values differ, invalidate the cost comparison and fix the cause.

### Fixed Replays and Scenarios

1. **Empty boundary calls**: open one connection and call empty `tick/input/poll` 120,000 times at 20Hz. Measure call count, mean, p50/p95/p99, context switches.
2. **Packet decode**: use a protocol 47 login→play replay and a 10-minute gameplay capture. Feed 100,000 small packets and 10,000 64KiB chunk packets separately. Measure CPU time from `receive` to `poll`.
3. **Chunk flood**: replay 10 ticks of 20 16×16×256 1.8 chunks per tick, and measure `decode_column`, world update, and mesh command generation times. Also use the existing 1.8.9 `mesh-bench` data.
4. **Combat/physics**: use all `physics/vref` scenarios plus a 600-tick replay of movement, jumping, water, ladders, block placement, and attacks. Measure whether the result bit hash matches the static mod and tick p95/p99.
5. **Draw boundary**: return 2,000 chunk meshes, 200 entities, 2,000 lines of HUD text, and 200 sounds in one frame. Measure command serialization/copy bytes, allocation count, and frame CPU time.
6. **Lifetime/replacement**: open and close the mod 100 times, and load a new instance alongside during a connection. Check load time, peak RSS, file handles, and that the old instance is only released after `close`.
7. **Error paths**: feed truncated packets, invalid UTF-8, oversized input, and invalid draw counts 10,000 times. Verify that both native crash/UB and WASM traps are recovered as `McStatus`.

### Metrics to Record and Reference Numbers

| Metric | Unit | First pass criteria |
|---|---|---:|
| Empty `tick+poll` boundary overhead | ns per call, p99 | native ≤ 2µs, WASM ≤ 10µs |
| 20Hz tick added cost | tick CPU ms, p99 | native ≤ 0.05ms, WASM ≤ 0.25ms |
| 64KiB packet decode | MiB/s and p99 | both formats ≥ 200MiB/s, p99 ≤ 2ms |
| 20-chunk flood processing | tick CPU ms, p99 | native within +1% and WASM within +5% of the static 1.8 baseline; p99 ≤ 8ms |
| Draw command copy | frame CPU ms, p99 | 2,000 mesh/200 entity/HUD conditions: native ≤ 0.50ms, WASM ≤ 2.0ms |
| Added RSS | MiB after mod load | native ≤ 16MiB, WASM including runtime ≤ 32MiB |
| Cold load | ms, p95 | native ≤ 100ms, WASM compile/cache miss ≤ 500ms; cache hit ≤ 100ms |
| Connection replacement | old handle use-after-close | 0 occurrences; old instance must not be released before the last connection `close` |
| Determinism | output/world/draw hash | identical across 100 runs with the same input |

If a threshold is exceeded, first profile call batching (`receive` across multiple frames, a single `poll`), borrowed batch copy counts, and WASM linear-memory reallocation. If WASM still exceeds tick p99 0.25ms or chunk p99 8ms, the default 1.8.9 module uses a native cdylib and WASM is restricted to isolated mod/tool modules. Conversely, if both formats are within thresholds and determinism matches, compare security and deployment costs in a separate table and decide the final format. Measurement results are not recorded in this document.

## Failure and Compatibility Rules

* Do not load if `abi_major`, `size`, required function pointers, or module signature/hash mismatch.
* If `McWorldView.min_y/max_y`, component blobs, or draw counts exceed the range declared by the module, safely terminate that connection and log the error.
* Modules must not retain the `McSlice` given by the engine. If retention is needed, make an internal copy within the module and explicitly tie the copy's lifetime to `release`.
* Do not swap modules while connected to a server. Version selection must complete before `open`; automatic selection only makes a recommendation after comparing the protocol from the status ping against the module list.
* Do not download jars of other versions for vanilla accounts at this stage. Only layouts derivable from public protocol knowledge are included; the exact formulas, fields, and assets for each version remain `unverified` until version-specific comparison work is complete.
