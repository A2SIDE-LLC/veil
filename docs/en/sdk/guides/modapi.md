# Mod-to-Mod API

One mod **exports** functions and another mod **calls them by name.** It's for exchanging read-only data within the same client. Version 3 or higher (the `veil_mod!` default is 4).

## Rules

- The caller's `modapi::call(target mod id, function name, data)` returns a ticket (`Option<u32>`). **The reply does not arrive immediately.** It arrives later as `Event::ModReply { ticket, code, data }` (no subscription needed, delivered only to the calling mod). It does not arrive inside the called callback.
- The exporting side calls `modapi::export("name")` in `init`, and when called receives `Event::ModCall { caller, name, data }` (no subscription needed). It replies there via `modapi::reply(bytes)`. If it doesn't reply, the answer is empty.
- Limits: 16 KiB of data, call chain depth 4, 16 calls per mod (2 ms per processing pass), 64-character names, 32 exports. Codes are in the table below.
- **If you have fewer permissions than the target, the call is refused (`E_PERM` = 8).** See "Permission refusals" below.
- Functions the target exports as **public** are called without a permission check. See "Public functions" below.

## Reply codes (`Event::ModReply { code, .. }`)

| Code | Constant | Meaning |
|---|---|---|
| 0 | `modapi::OK` | Replied (`data` = the bytes the other side `reply`'d; an empty reply if it set none) |
| 1 | `E_NO_MOD` | No mod with that id is running right now (disabled, stopped on this server, not downloaded yet) |
| 2 | `E_NO_FN` | The mod exists but did not `export` that name |
| 3 | `E_CYCLE` | Called a mod already in the chain again (cycle) |
| 4 | `E_DEPTH` | The chain exceeded 4 |
| 5 | `E_BUDGET` | Used up this pass's time budget (2 ms) — try again next tick |
| 6 | `E_TOO_BIG` | Data exceeds 16 KiB |
| 7 | `E_FAILED` | The other mod died while processing |
| 8 | `E_PERM` | **Refused: outside the caller's permissions** (below) |

## Permission refusals (`E_PERM` = 8)

So that nobody can borrow someone else's permissions through dependencies or calls, the host decides with **the caller's permissions** (`deps::call_allowed`):

- Every **human-review group** the target mod uses (outside the auto-approved `base`, `fx`, `render`, `ui`, `store` = `caps`, `content`, `server`, `container`, `gameplay`, `net`)
  **must also be present on the caller.**
- "Present" means the mod **actually imports** functions of that group's modules. If you only write the name in the manifest's `groups` and use none of that group's functions,
  it is not among the "used groups" of the link result and is still refused (the "used groups" shown by `mc189 mods groups mymod.wasm` is the value used for the decision).
- If the target uses input or send functions (`chat_send`, `channel_send`, `action`, `set_hold`, `freelook` …), the caller must use such functions too.
- For a chain (A → B → C), every mod in the chain must pass.
- If the target uses only auto-approved groups (ExtendVERSION, etc.), anyone can call it.

When refused, what's missing is written to the game log **once** (once per connection for the same pair of mods):

```
[mods] my_addon → big_mod 호출 거절 (code=8 E_PERM): 부르는 쪽에 없는 권한 그룹 content, server, container — …
```

A mod that imports `content` or `server` functions (`mc_reg`, `mc_block`, `mc_srv*`, `mc_net` …) must be **abi 5 or higher** to link.
The old `mc189_mod!(…, abi = 4, …)` doesn't enable with the "set mc_abi to 5" error. With `veil_mod!(…, main: MyType, abi: 7, groups: [...])`
you can keep the `Mod` trait (tick, `Event::ModReply`) and import those groups (checked on the build server).

Using those groups makes the calling mod subject to human approval review too (the approval system and server policy still apply — on "allow all" servers or in single player it runs right away).

## Public functions (functions callable without permissions)

A target mod can expose individual functions as **public and read-only**. Public functions skip the "Permission refusals" check above and can be called by **anyone** (even mods that use only `base`).
To prevent permission laundering (a mod without permissions getting a mod with permissions to do the work), the host ties the mod's hands while a public function runs.

The exporting side — keep `export` as is and list the public names with one macro line (anywhere at the top level of the module, once):

```rust
use mc189_mod_sdk::modapi;

mc189_mod_sdk::mc189_public!("info", "version");

// in init
modapi::export("info");
modapi::export("version");
modapi::export("teleport"); // not public — decided by the caller's permissions as before
```

- The macro creates the wasm custom section `mc189-public` (JSON `{"public":["info","version"]}`). There's no new import, so the mod still enables on old clients that don't know this section (on old clients it is judged as not public → possibly `E_PERM`).
- A name listed as public but not `export`ed gives `E_NO_FN`. Naming rules and counts are the same as `export` (64 bytes, no spaces, 32).
- Nothing changes for the caller: `modapi::call(target, "info", &[])` as is.

**What is blocked while a public function runs** (inside that mod's `Event::ModCall` handling or `mc_call`):

| Blocked | Examples |
|---|---|
| Every function of human-review group modules | `caps` (`mc_caps`) · `content` (`mc_reg`·`mc_block`·`mc_item`·`mc_ent`·`mc_p4`) · `server` (`mc_srv*`·`mc_net`) · `container` (`mc_container`) · `gameplay` (`mc_input`·`mc_collide`) · `net` (`mc_http`) |
| Input and send functions of `mc` | `chat_send` · `channel_send` · `action` · `set_hold` · `freelook` · `stop_sprint` · `pos_set` · `wheel_grab` |
| Modules whose group is unknown | (blocked, failing closed) |

What stays open are the functions of the auto-approved groups (`base`, `fx`, `render`, `ui`, `store`) — reading state (`player()`, `client()`…), leaving a reply (`modapi::reply`), logging, calling other mods (`modapi::call`), and so on.

Calling a blocked function **traps instead of running**: that mod is disabled for the rest of this run, and the caller gets `E_FAILED` (7). Game log:

```
[mods] 대상 공개 함수 `이름` 안에서 사람 심사 import `mc.chat_send` 를 불러 막음 (부른 모드 부른쪽) — 공개 함수는 읽기 전용: …
```

Why it traps instead of returning an error code: host functions return different shapes, so there is no common place to report a "refusal", and stopping right away is safer than leaving a mod that trusts the function's result running in a half-changed state. Public functions must be read-only from the start, so hitting this is a bug in that mod.

- If a public function calls another mod (`modapi::call`), that call is **judged along the chain up to the permissions of the mod that called first** (A → B.public → C: if C is not public, A's permissions are checked too).
- What is blocked is "what is done directly inside that call". The host cannot stop a mod from keeping data received in a public function in memory and using it later with its own permissions — in a public function, don't act on the received data; only return a reply.
- Functions that aren't public work as before (permission check; anything can be called inside).

Example: a large mod exposes only read-only functions such as `info` and `version` as public.

## Example Pair

Exporting side (`mod_api_demo/provider`):

<!-- src:mods-examples/mod_api_demo/provider/src/lib.rs -->
```rust
    fn init() -> Self {
        subscribe(sub::TICK | sub::CHAT_RECV | sub::JOIN);
        modapi::export(F_SESSION);
        modapi::export(F_ECHO);
        Provider { ticks: 0, chats: 0 }
    }
// …
            Event::ModCall { name: F_SESSION, .. } => {
                modapi::reply(&session_bytes(self.ticks, self.chats));
            }
            Event::ModCall { name: F_ECHO, data, .. } => {
                modapi::reply(data);
            }
```

Calling side (`mod_api_demo/consumer`):

<!-- src:mods-examples/mod_api_demo/consumer/src/lib.rs -->
```rust
        if self.n % 20 == 1 {
            self.want = modapi::call(PROVIDER, "session", &[]);
            if self.want.is_none() {
                self.line = none();
            }
        }
// …
        if let Event::ModReply { ticket, code, data } = ev {
            if self.want == Some(ticket) {
                self.want = None;
                self.line = if code == modapi::OK { session_line(data).unwrap_or_else(none) } else { none() };
            }
        }
```

The byte layout is decided by the two mods (the example uses two big-endian u32 values). If the other mod is missing or blocked, `call` returns `None` or the reply arrives with `code != OK`.

## Other server-side mod-to-mod paths

The protocol by which blocks and machines exchange items and energy is P4 (`mc_p4`, `p4::energy` and `p4::item`). See the `p4_generator` and `p4_battery` examples. Between containers, items are moved with `container::insert`, `extract`, and `transfer`. I could not verify the code for these two in this document (only confirmed that the examples build; unverified).

## Common pitfalls

- **No reply arrives**: you must store the ticket and compare it in `ModReply`. There is no reply immediately after `call`.
- **`E_NO_FN`**: the other side didn't `export` it, or the name differs. (If permissions are missing, `E_PERM` comes before `E_NO_FN`.)
- **`E_PERM` (8)**: the missing groups are in the `호출 거절` (call refused) line of the game log. Your mod must actually use functions of those groups ("Permission refusals" above). Otherwise the target has to expose that function as public (`mc189_public!`) ("Public functions" above).
- **Calling a public function returned 7 and the target got disabled**: the target called a blocked function inside the public function (the `공개 함수 … 막음` (public function … blocked) line in the game log). The target mod has to be fixed.
- **`E_CYCLE`/`E_DEPTH`**: a mutual call loop, or a chain deeper than 4 levels.
- **Mods before v3 can't use it**: version 3 or higher (the `veil_mod!` default is 4).
