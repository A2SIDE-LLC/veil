# P4 Mod-to-Mod Transfer Protocol (Sheet 1)

This is the protocol for common transfer and information queries across the large mod table of v6, tables 1·2·3·4·7·9·22. It is a feature not present in vanilla and applies only to registered mod blocks. It does not change vanilla hoppers, chests, redstone, or basic game behavior. Machine GUIs, cable appearance (P6), and fluid rendering (P8) are out of scope.

## Calls and Determination Location

The v3 `mc_call`/`call_mod` retain their read-only path, handled via tickets after callbacks. P4 uses a separate, approved synchronous path. The reason is that producers must receive accepted within the same call to preserve remaining energy.

- Both hosts import: `mc_p4.p4_call(kind:i32, ptr:i32, len:i32, out:i32, capacity:i32) -> i32`. The result is the reply length or one of the negative errors below. Input and output are each at most 16384 bytes. The output capacity must be at least 16384 and is validated for the entire output region before the call. This prevents committing with an insufficient buffer and then retrying, which would cause duplicate transfers.
- Provider export: `mc_p4(kind:i32, ptr:i32, len:i32) -> i64`. low32 = reply pointer, high32 = reply length. The host copies immediately. `u64::MAX` indicates a provider error. Input is allocated with the existing `mc_alloc`.
- `mc_p4.is_server() -> i32`: isrv=1, client=0. The same wasm, SDK, and provider are used on both sides.
- Actual transfer determination and storage happen only on isrv. Clients are only allowed stored/capacity/slots and simulate; actual offer/extract/insert return -5. Client queries return copies received via `mc_client_te`. It is not a path for sending transfer requests to a remote server or mutating server state.
- The `mc_srv_block` environment from the server hook is temporarily passed to the target provider. The existing Runner is kept detached from the server. The provider can use `te_get/te_set/te_sync` as-is.

Block ownership: loaded raw block state at the coordinates >>4 → v5 number table/BlockDef → registered name `mod_id:name` → the currently live export of that mod. On isrv, it must also be registered in `V5.owner`. Missing chunks, vanilla blocks, missing mods, or mods without a provider return -2. In this case the SDK changes energy to accepted=0, item insert returns the input stack unchanged, extract returns an empty stack, and slots returns 0. Vanilla containers are not implicitly linked.

## Recursion, Lifetime, and Limits

The chain length counted by the host starting from the caller is at most 8 mods. Calls to a mod already in the chain, or to itself, are rejected. Other blocks of the same mod must handle their own storage logic directly to avoid wasm re-entry. The host counts SDK call depth rather than trusting it. Each outer callback scope has a 64-call and 20ms elapsed limit; target wasm calls have an epoch limit of 6 ticks. The existing outer v5 tick budget also applies.

Mediation addressing exists only within a single host callback scope. It does not move the mod vector; it enters the target while borrowing only the current caller's Store. It mediates between different Stores and does not re-borrow the current chain's Store. When the scope ends, the addressing is cleared so that an ended scope cannot be reused. The mediation code is in the shared `server/isrv/src/p4_runtime.rs` for both hosts.

Errors: -1 invalid kind/payload/buffer, -2 missing owner/provider, -3 depth exceeded, -4 cycle/self-call, -5 client actual writes forbidden, -6 provider trap/invalid reply, -7 call budget exceeded. Errors other than missing owner remain SDK `Result`s. This is not a distributed transaction protocol that reverses arbitrary side effects of a trapped mod. Providers must not write before failure and must be implemented so that successful results and writes match.

## Names and Bytes

`kind` is a fixed number corresponding to v3 function names. The numbers and lengths in Sheet 1 do not change; future extensions use new numbers. Coordinates, quantities, lengths, and returned integers are all LE. However, the NBT body remains vanilla BE as-is.

Common target is 13 bytes: `x:i32 · y:i32 · z:i32 · side:u8`. Faces follow vanilla EnumFacing (`re/src/cq.java:9`–14): down=0, up=1, north=2, south=3, west=4, east=5. This number is the **face of the target block**. Other values are rejected. simulate is exactly 0 or 1.

| kind | Name | Request | Reply |
|---|---|---|---|
| 1 | energy.offer | target · amount:u64 · simulate:u8 (22B) | accepted:u64 (8B) |
| 2 | energy.extract | same as above | extracted:u64 |
| 3 | energy.stored | target | stored:u64 |
| 4 | energy.capacity | target | capacity:u64 |
| 5 | item.insert | target · simulate:u8 · P4Stack | remaining P4Stack |
| 6 | item.extract | target · slot:u32 · max:u8 · simulate:u8 (19B) | extracted P4Stack |
| 7 | item.slots | target | number of logical slots exposed on the face:u32 |
| 8 | fluid.fill | after P8 | after P8 |
| 9 | fluid.drain | after P8 | after P8 |

The energy unit is a single **EK (Eklise energy unit)**. It uses an independent name to avoid implying compatibility ratios with EU/RF from external mods. It is a non-negative u64 integer with no fractions or negatives. offer returns the smaller of the remaining capacity and the input amount; extract returns at most the smaller of the stored amount and the requested amount. There is no automatic unit conversion. Whether semantic exchanges of separate resources such as mana are allowed is decided by the mod in question.

The fluid amount unit is **mB**, reserved as 1000mB = one bucket. Only the fluid.fill/drain names and numbers are fixed; the current host rejects execution. Fluid IDs, tags, tanks, and reply bytes are finalized after P8.

### P4Stack

The existing SDK ItemV2/container::Stack is unchanged. The meaning of id/count/damage is reused, but P4 adds the original NBT:

`id:i16 · count:u8 · damage:i16 · nbt_len:u32 · nbt[nbt_len]` (minimum 9 bytes).

- id is 0..32767, count is 0..127. An empty stack is exactly one thing: id=0, count=0, damage=0, nbt_len=0. If only one of id/count is 0, it is rejected.
- Absent NBT is length 0. When present, it is an uncompressed named TAG_Compound: type=10, name as u16BE + modified UTF-8, body, TAG_End. This was checked against the DataInput/DataOutput formats of the vanilla `dn` (Compound), `du` (List), and `dx` (CompressedStreamTools). It is not re-wrapped with gzip/zlib.
- NBT is limited to 16352 bytes, depth 64, and vanilla 1.8.9 tag types 0..11. Lengths, terminators, and array/list counts are validated, and trailing bytes are also rejected. String encoding bytes are preserved as-is without conversion. Tag name order and enchant/name/mode data are not lost.
- The item's actual max stack count and per-face slots are determined by the provider via `ItemSlots::limit` and slot mapping. The default is 64, maximum 127. Only stacks with identical id/damage/NBT are merged. This convention does not increase vanilla's allowed counts.

## SDK Provision and Consumption

`mods-sdk/src/p4.rs` provides the `EnergyStorage` and `ItemSlots` traits, and `p4_provider!(factory)`. The provider type implements both traits; traits it does not need can be left with empty default implementations. The macro exports `mc_p4`, and this export is the function registration. There is no separate global function list. The factory creates a storage adapter per call. State itself lives in the tile or the mod's storage.

Reads on `EnergyStorage` take &self, and writes are consolidated into set_energy only. `ItemSlots` likewise separates get/limit/can_extract from set_item. simulate skips all write methods, so values, storage, and synchronization remain unchanged. The provider's read methods must also be side-effect free. The host does not roll back arbitrary wasm code.

Consumption functions are `energy::offer(pos,side,n)`, `offer_simulated`, `extract`, `stored`, `capacity`, and `item::insert/extract/slots`. A raw `call` also exists. Serialization, constants, and validation are shared between the SDK and the two hosts from a single source, `p4/wire.rs`.

## Examples and Approval

- `p4_generator:generator`: schedules every 1 tick when placed. Produces 10 EK per tick and offers it to the West face of the eastern neighbor. Unaccepted amounts are kept in its own tile D.
- `p4_battery:battery`: capacity 1000 EK. It modifies the server tile D and syncs K via te_sync. The client keeps a copy per coordinate and displays the stored amount in the HUD. The same EnergyStorage implementation reads the server D and the client copy via an is_server branch.

No new permission bits are needed. `mc_p4` is registered under the `content` group and is subject to human review. Server tile access declares the existing `server`, and the HUD also declares `base`. The example manifest declares all three groups. The same mappings and signatures are added to the static checker tool. The first-approval list, keys, AUTO_GROUPS, and remote default policy are not changed. Since the mod hash changes, remote use goes through the existing approval or server Hello/policy procedure.

Test results and reproduction commands are recorded in [mods-p4.md](mods-p4.md).
