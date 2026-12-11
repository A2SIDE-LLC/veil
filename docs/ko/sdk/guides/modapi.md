# 모드끼리 API

한 모드가 함수를 **내보내고**, 다른 모드가 **이름으로 부른다.** 같은 클라 안에서의 읽기 전용 데이터 주고받기용이다. 판 3 이상 (`veil_mod!` 기본 4).

## 규칙

- 부르는 쪽 `modapi::call(대상 모드 id, 함수 이름, 데이터)` 는 티켓(`Option<u32>`)을 돌려준다. **답은 바로 오지 않는다.** 다음에 `Event::ModReply { ticket, code, data }` 로 온다 (구독 없이, 부른 모드에만). 부른 콜백 안에서는 오지 않는다.
- 내보내는 쪽은 `init` 에서 `modapi::export("이름")` 을 하고, 불리면 `Event::ModCall { caller, name, data }` 가 온다 (구독 없이). 거기서 `modapi::reply(바이트)` 로 답한다. 안 두면 빈 답이다.
- 한도: 데이터 16 KiB, 호출 사슬 깊이 4, 모드당 16호출(처리 한 번에 2 ms), 이름 64글자, 내보내기 32개. 코드는 아래 표.
- **내가 가진 권한이 대상보다 적으면 거부된다 (`E_PERM` = 8).** 아래 「권한 거부」 절.
- 대상이 **공개**로 내놓은 함수는 권한 판정 없이 부른다. 아래 「공개 함수」 절.

## 답 코드 (`Event::ModReply { code, .. }`)

| 코드 | 상수 | 뜻 |
|---|---|---|
| 0 | `modapi::OK` | 답함 (`data` = 상대가 `reply` 한 바이트, 안 두면 빈 답) |
| 1 | `E_NO_MOD` | 그 id 의 모드가 지금 안 떠 있다 (꺼짐·이 서버에서 멈춤·아직 안 받음) |
| 2 | `E_NO_FN` | 모드는 있지만 그 이름을 `export` 하지 않았다 |
| 3 | `E_CYCLE` | 사슬에 이미 있는 모드를 다시 부름 (순환) |
| 4 | `E_DEPTH` | 사슬이 4 를 넘음 |
| 5 | `E_BUDGET` | 이번 처리의 시간 예산(2 ms)을 다 씀 — 다음 틱에 다시 |
| 6 | `E_TOO_BIG` | 데이터가 16 KiB 를 넘음 |
| 7 | `E_FAILED` | 상대 모드가 처리 중 죽음 |
| 8 | `E_PERM` | **거부: 부르는 쪽 권한 밖** (아래) |

## 권한 거부 (`E_PERM` = 8)

의존이나 부르기로 남의 권한을 빌리지 못하게, 호스트는 **부르는 쪽 권한**으로 판정한다 (`deps::call_allowed`):

- 대상 모드가 쓰는 **사람 심사 그룹**(자동 승인 `base`·`fx`·`render`·`ui`·`store` 밖 = `caps`·`content`·`server`·`container`·`gameplay`·`net`)이
  **부르는 쪽에도 모두 있어야** 한다.
- 「있다」 = 그 그룹 모듈의 함수를 **실제로 import 한다**는 뜻이다. 매니페스트 `groups` 에 이름만 적고 그 그룹 함수를 하나도 안 쓰면
  링크 결과의 「쓰는 그룹」에 들어가지 않아 여전히 거부된다 (`mc189 mods groups 내모드.wasm` 이 보이는 「쓰는 그룹」이 판정에 쓰는 값).
- 대상이 입력·송신 함수(`chat_send`·`channel_send`·`action`·`set_hold`·`freelook` …)를 쓰면 부르는 쪽도 그런 함수를 써야 한다.
- 사슬(A → B → C)이면 사슬의 모든 모드가 통과해야 한다.
- 대상이 자동 승인 그룹만 쓰면(ExtendVERSION 등) 누구나 부를 수 있다.

거부되면 게임 로그에 **한 번**(같은 두 모드 쌍은 접속당 한 번) 모자란 것이 적힌다:

```
[mods] my_addon → big_mod 호출 거절 (code=8 E_PERM): 부르는 쪽에 없는 권한 그룹 content, server, container — …
```

`content`·`server` 함수(`mc_reg`·`mc_block`·`mc_srv*`·`mc_net` …)를 import 하는 모드는 **abi 5 이상**이어야 링크된다.
옛 `mc189_mod!(…, abi = 4, …)` 는 「mc_abi 를 5 로」 오류로 안 켜진다. `veil_mod!(…, main: 내타입, abi: 7, groups: [...])` 로 쓰면
`Mod` 트레이트(틱·`Event::ModReply`)를 그대로 쓰면서 그 그룹을 import 할 수 있다 (빌드 서버에서 확인).

그 그룹들을 쓰면 부르는 모드도 사람 승인 심사 대상이 된다 (승인제·서버 정책은 그대로 걸린다 — 「모두 허용」 서버나 싱글에서는 바로 돈다).

## 공개 함수 (권한 없이 부를 수 있는 함수)

대상 모드가 함수 하나하나를 **공개·읽기 전용**으로 내놓을 수 있다. 공개 함수는 위 「권한 거부」 판정을 건너뛰어 **누구나**(`base` 만 쓰는 모드도) 부른다.
권한 세탁(권한 없는 모드가 권한 있는 모드를 시켜 일을 하는 것)이 안 되게, 공개 함수가 도는 동안 호스트가 그 모드의 손을 묶는다.

내놓는 쪽 — `export` 는 그대로 하고, 공개할 이름을 매크로 한 줄로 적는다 (모듈 맨 위 어디든, 한 번만):

```rust
use mc189_mod_sdk::modapi;

mc189_mod_sdk::mc189_public!("info", "version");

// init 에서
modapi::export("info");
modapi::export("version");
modapi::export("teleport"); // 공개 아님 — 예전처럼 부르는 쪽 권한으로 판정
```

- 매크로는 wasm 커스텀 섹션 `mc189-public`(JSON `{"public":["info","version"]}`)을 만든다. 새 import 가 없어서 이 섹션을 모르는 옛 클라에서도 모드는 그대로 켜진다 (옛 클라에서는 공개가 아닌 것처럼 판정 → `E_PERM` 일 수 있다).
- 공개로 적었어도 `export` 하지 않은 이름은 `E_NO_FN`. 이름 규칙·개수는 `export` 와 같다 (64바이트·공백 없음·32개).
- 부르는 쪽은 바뀌는 것이 없다: `modapi::call(대상, "info", &[])` 그대로.

**공개 함수가 도는 동안 막히는 것** (그 모드의 `Event::ModCall` 처리 또는 `mc_call` 안):

| 막힘 | 예 |
|---|---|
| 사람 심사 그룹 모듈의 함수 전부 | `caps`(`mc_caps`) · `content`(`mc_reg`·`mc_block`·`mc_item`·`mc_ent`·`mc_p4`) · `server`(`mc_srv*`·`mc_net`) · `container`(`mc_container`) · `gameplay`(`mc_input`·`mc_collide`) · `net`(`mc_http`) |
| `mc` 의 입력·송신 함수 | `chat_send` · `channel_send` · `action` · `set_hold` · `freelook` · `stop_sprint` · `pos_set` · `wheel_grab` |
| 그룹을 모르는 모듈 | (닫힌 쪽으로 막음) |

열려 있는 것은 자동 승인 그룹(`base`·`fx`·`render`·`ui`·`store`) 함수다 — 상태 읽기(`player()`·`client()`…), 답 두기(`modapi::reply`), 로그, 다른 모드 부르기(`modapi::call`) 등.

막힌 함수를 부르면 **실행하지 않고 트랩**: 그 모드는 이번 실행 동안 꺼지고, 부른 쪽은 `E_FAILED`(7)을 받는다. 게임 로그:

```
[mods] 대상 공개 함수 `이름` 안에서 사람 심사 import `mc.chat_send` 를 불러 막음 (부른 모드 부른쪽) — 공개 함수는 읽기 전용: …
```

오류 코드로 돌리지 않고 트랩으로 끊는 까닭: 호스트 함수마다 돌려주는 꼴이 달라 「거부」를 알릴 같은 자리가 없고, 그 함수의 결과를 믿고 계속 도는 모드가 반쯤 바뀐 상태로 남는 것보다 바로 멈추는 쪽이 안전하다. 공개 함수는 처음부터 읽기 전용이어야 하므로 여기에 걸리는 것은 그 모드의 버그다.

- 공개 함수 안에서 다른 모드를 부르면(`modapi::call`) 그 호출은 **처음 부른 모드의 권한까지 사슬로 판정**한다 (A → B.공개 → C: C 가 공개가 아니면 A 권한도 본다).
- 막는 것은 「그 호출 안에서 바로 하는 일」이다. 공개 함수에 받은 데이터를 모드가 메모리에 두었다가 나중에 자기 권한으로 쓰는 것까지는 호스트가 막지 못한다 — 공개 함수에는 받은 데이터로 일을 하지 말고 답만 돌려줄 것.
- 공개가 아닌 함수는 예전 그대로다 (권한 판정, 그 안에서 무엇이든 부름).

예: 큰 모드가 `info`·`version` 같은 읽기 전용 함수만 공개로 내놓는다.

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
- **`E_NO_FN`**: 상대가 `export` 를 안 했거나 이름이 다르다. (권한이 모자라면 `E_NO_FN` 보다 `E_PERM` 이 먼저 온다.)
- **`E_PERM`(8)**: 게임 로그의 `호출 거절` 줄에 모자란 그룹이 있다. 그 그룹의 함수를 내 모드가 실제로 써야 한다 (위 「권한 거부」). 아니면 대상이 그 함수를 공개(`mc189_public!`)로 내놓아야 한다 (위 「공개 함수」).
- **공개 함수를 불렀더니 7 이고 대상이 꺼짐**: 대상이 공개 함수 안에서 막힌 함수를 불렀다 (게임 로그 `공개 함수 … 막음` 줄). 대상 모드 쪽을 고쳐야 한다.
- **`E_CYCLE`/`E_DEPTH`**: 서로를 부르는 고리나 4단 넘는 사슬이다.
- **v3 이전 모드는 못 쓴다**: 판 3 이상 (`veil_mod!` 기본 4).
