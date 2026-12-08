# Mod-to-Mod API

One mod **exports** a function and another mod **calls it by name.** This is for read-only data exchange within the same client. Requires `abi = 3` or higher.

## Rules

- The caller's `modapi::call(target mod id, function name, data)` returns a ticket (`Option<u32>`). **The reply does not arrive immediately.** It arrives later as `Event::ModReply { ticket, code, data }` (no subscription needed, delivered only to the calling mod). It does not arrive inside the called callback.
- The exporting side calls `modapi::export("name")` in `init`, and when called receives `Event::ModCall { caller, name, data }` (no subscription needed). It replies there via `modapi::reply(bytes)`. If it doesn't reply, the answer is empty.
- Limits: 16 KiB data, call chain depth 4, 16 calls per mod (2 ms per processing batch), 64-character names, 32 exports. Besides the `modapi::OK` code, there are `E_NO_MOD`, `E_NO_FN`, `E_CYCLE`, `E_DEPTH`, `E_BUDGET`, and `E_TOO_BIG`.
- **If my permissions are fewer than the target's, the call is rejected.** If the target uses a permission group (content·server·gameplay) or input/transmit functions that I don't have, the reply code is 8 (denied).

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
- **`E_NO_FN`**: the other side did not `export`, or the name differs.
- **`E_CYCLE`/`E_DEPTH`**: a mutual call loop, or a chain deeper than 4 levels.
- **Pre-v3 mods cannot be used**: requires `abi = 3` or higher.
