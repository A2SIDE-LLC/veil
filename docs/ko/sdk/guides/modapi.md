# 모드끼리 API

한 모드가 함수를 **내보내고**, 다른 모드가 **이름으로 부른다.** 같은 클라 안에서의 읽기 전용 데이터 주고받기용이다. `abi = 3` 이상.

## 규칙

- 부르는 쪽 `modapi::call(대상 모드 id, 함수 이름, 데이터)` 는 티켓(`Option<u32>`)을 돌려준다. **답은 바로 오지 않는다.** 다음에 `Event::ModReply { ticket, code, data }` 로 온다 (구독 없이, 부른 모드에만). 부른 콜백 안에서는 오지 않는다.
- 내보내는 쪽은 `init` 에서 `modapi::export("이름")` 을 하고, 불리면 `Event::ModCall { caller, name, data }` 가 온다 (구독 없이). 거기서 `modapi::reply(바이트)` 로 답한다. 안 두면 빈 답이다.
- 한도: 데이터 16 KiB, 호출 사슬 깊이 4, 모드당 16호출(처리 한 번에 2 ms), 이름 64글자, 내보내기 32개. 코드 `modapi::OK` 외에 `E_NO_MOD`·`E_NO_FN`·`E_CYCLE`·`E_DEPTH`·`E_BUDGET`·`E_TOO_BIG` 이 있다.
- **내가 가진 권한이 대상보다 적으면 거부된다.** 대상이 내게 없는 권한 묶음(content·server·gameplay)이나 입력·송신 함수를 쓰면 답 코드 8(거부)이다.

## 예제 한 쌍

내보내는 쪽 (`mod_api_demo/provider`):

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

부르는 쪽 (`mod_api_demo/consumer`):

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

바이트 모양은 두 모드가 정한다 (예제는 빅엔디안 u32 둘). 상대 모드가 없거나 막히면 `call` 이 `None` 이거나 `code != OK` 로 답이 온다.

## 그 밖의 서버 쪽 모드끼리 길

블록·기계가 서로 아이템·에너지를 주고받는 약속은 P4 (`mc_p4`, `p4::energy`·`p4::item`)다. 예제 `p4_generator`·`p4_battery`. 컨테이너끼리는 `container::insert`·`extract`·`transfer` 로 아이템을 옮긴다. 이 둘은 이 문서에서 코드를 따로 확인하지 못했다 (예제가 빌드되는 것만 확인, 미확인).

## 자주 막히는 것

- **답이 안 온다**: 티켓을 저장하고 있다가 `ModReply` 에서 비교하는 구조여야 한다. `call` 직후에는 답이 없다.
- **`E_NO_FN`**: 상대가 `export` 를 안 했거나 이름이 다르다.
- **`E_CYCLE`/`E_DEPTH`**: 서로를 부르는 고리나 4단 넘는 사슬이다.
- **v3 이전 모드는 못 쓴다**: `abi = 3` 이상.
