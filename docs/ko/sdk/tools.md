# 개발 도구: `mc189 mod`

모드를 만들고 빌드하고 설치하고, 저장할 때마다 게임이 다시 불러오게 하는 명령이다. 창을 띄우지 않는다. 처음 한 번은 [quickstart.md](quickstart.md) 를 따라 하면 된다.

> **`mod` 와 `mods`**: 이름이 비슷하다. `mc189 mod …` 는 모드를 **만드는** 쪽(새로 만들기·빌드·설치·핫리로드)이고, `mc189 mods groups|get|approved` 는 **받기·심사** 쪽이다.

## 명령 표

| 명령 | 하는 일 |
|---|---|
| `mc189 mod new <이름> [--template hud\|block\|item\|server] [--dir 부모폴더] [--sdk SDK폴더] [--author 이름]` | 새 모드 크레이트를 만든다 (기본 템플릿 `hud`) |
| `mc189 mod build [폴더] [--debug]` | 빌드 + 검사 (`cargo build --target wasm32-unknown-unknown`, 기본은 `--release`) |
| `mc189 mod install [폴더\|파일.wasm] [--to 모드폴더]` | (폴더면 빌드) + 검사 + 모드 폴더에 `<id>.wasm` 로 설치 |
| `mc189 mod dev [폴더] [--to 모드폴더]` | 저장할 때마다 빌드·설치하고 핫리로드를 켠다. Ctrl+C 로 끝낸다 |
| `mc189 mod check <파일.wasm>` | 검사만: 매니페스트·`mc_abi`·그룹·설정 표·이름 섹션·크기 |
| `mc189 mod hot [on\|off]` | 모드 폴더의 `.hot` 표시 파일을 켜고 끈다 (인수 없이 부르면 지금 상태) |
| `mc189 mod abi` | SDK 판 ↔ Veil 판 표 ([abi.md](abi.md)) |
| `mc189 mod templates` | 템플릿 목록 |

- `new` 는 이름이 곧 크레이트 이름이고 모드 id 다 (`[a-z0-9_]{1,32}`, 숫자로 시작하지 않는다).
- SDK 찾는 순서: `--sdk` > 환경변수 `MC189_MOD_SDK` > 지금 폴더·실행 파일 폴더에서 위로 올라가며 `mods-sdk/`(또는 `sdk/`) > 이 게임을 빌드한 저장소의 `mods-sdk`. 못 찾으면 `mc189-mod-sdk = "0.5.2"` 로 적고 경고한다. 아직 crates.io 에 공개돼 있지 않으니 이때는 `--sdk` 로 폴더를 준다.
- `install` 은 `.<id>.wasm.part` 에 쓰고 이름을 바꾸는 식이라 게임이 반쯤 쓴 파일을 읽지 않는다.
- 예전 길 `tools/mods-check.sh`·`tools/mkmod.sh` 도 그대로 있다 (예제 이름으로 `mkmod.sh fps_cps` 를 부르는 쪽).

템플릿 네 가지:

| 템플릿 | 내용 | 판 |
|---|---|---|
| `hud` | HUD 글 한 줄 + 타입 있는 설정 표 + 켜고 끄는 키 | 4 |
| `block` | 빛나는 블록 하나 + 우클릭 서버 훅 (`decl` 표) | 5 |
| `item` | 아이템 하나 + 조합법 + 우클릭 서버 훅 (`decl` 표) | 5 |
| `server` | 서버 명령 `/hello` + 접속 사건 | 5 |

코드는 [quickstart.md](quickstart.md)(hud)·[guides/blocks.md](guides/blocks.md)·[guides/items.md](guides/items.md)·[guides/server.md](guides/server.md) 에 그대로 있다.

## 핫리로드

모드를 고칠 때마다 게임을 껐다 켤 필요가 없다.

- **켜기**: 모드 폴더에 `.hot` 파일이 있거나 (`mc189 mod hot on`, 또는 `mc189 mod dev` 가 만든다) 환경변수 `MC189_MOD_HOT=1` 로 게임을 띄운다.
- **동작**: 게임이 5초마다 `.hot` 를 다시 보고, 켜져 있으면 1초마다 모드 폴더가 바뀌었는지 본다. 바뀌었으면 백그라운드로 다시 불러온다 (그동안은 옛 모드가 그린다). 다시 불러오면 모든 모드가 `shutdown` 뒤 `init` 부터 다시 시작한다. 꺼 두면 비용은 5초마다 파일 하나 확인하는 정도다.
- **끄기**: `mc189 mod hot off`. 환경변수는 따로 지워야 한다.
- 타이틀 화면과 게임 안 양쪽에서 동작한다.

**접속 중에는 콘텐츠 모드를 바꾸지 않는다.** 서버에 들어가 있는 동안 켜진 모드 중에 콘텐츠 모드(v5·v7, 블록·아이템·몹)가 있거나, 바뀐 파일이 콘텐츠 모드이면 다시 불러오지 않고 알림만 한 번 띄운다 (「접속 중에는 다시 불러오지 않아요 — 나가면 바꿉니다」). 클라와 서버의 등록 해시가 어긋나기 때문이다. 서버에서 나가면 그때 바뀐다. 콘텐츠가 없는 HUD 모드는 접속 중에도 바뀐다.

미확인: 게임 창에서 알림이 실제로 어떻게 보이는지와 `mod dev` 를 실제 게임과 함께 오래 돌린 것은 이 문서 작성 때 확인하지 못했다 (소스 쪽 기록: `docs/ko/spec/sdkdx.md` 의 「미확인」). Windows 에서 `mod build` 도 확인하지 못했다.

## 모드가 죽었을 때: 패닉 알림 읽기

모드가 패닉하거나 트랩이 나면 게임이 그 모드를 끄고 알림 「§c[모드] … 껐습니다」 와 「모드」 목록의 상태에 까닭을 보인다. 패닉이면 이런 꼴이다.

```
패닉(src/lib.rs:27:9: 일부러 멈춤)으로 — my_hud::boom (mc_hud 안)
```

| 부분 | 뜻 |
|---|---|
| `src/lib.rs:27:9` | 패닉이 난 소스 파일·줄·칸 |
| `일부러 멈춤` | 패닉 메시지 |
| `my_hud::boom` | 가장 안쪽의 **모드 함수** 이름 (표준 라이브러리·`unwrap` 안쪽은 건너뛴다) |
| `mc_hud 안` | 게임이 부른 모드의 내보내기 함수 (`mc_init`·`mc_tick`·`mc_hud`·…) |

- **메시지**: SDK 기본은 고정 글만 담는다 (`panic!("…")`, `unwrap()`). `expect("…")`·`panic!("{x}")` 처럼 값을 끼운 메시지까지 보려면 `Cargo.toml` 에 기능 `panic-message` 를 켠다 (`mc189-mod-sdk = { …, features = ["panic-message"] }`). 템플릿은 켜 둔다. 켜면 모드가 8 KB 안팎 커진다. 꺼도 자리(파일:줄:칸)는 나온다.
- **함수 이름**은 wasm 의 `name` 섹션에서 온다. `Cargo.toml` 의 `[profile.release]` 에서 `strip = "debuginfo"` 는 이름을 남기고, `strip = "symbols"` 로 바꾸거나 `strip` 줄을 `true` 로 두면 이름이 사라져 「어느 함수에서」 가 나오지 않는다. 크기를 줄이려는 게 아니면 `"debuginfo"` 로 둔다.
- **패닉이 아닌 트랩**(메모리 범위 밖·시간 한도 등)은 `오류(…)로` 와 함수 이름이 나온다. 소스 줄 번호는 패닉일 때만 나온다.
- 서버(Umbra)에서 도는 모드의 패닉 줄은 모드를 내릴 때 까닭에 붙는다.
- 로그는 `log("…")` 로 남기고 터미널에서 게임을 켰다면 `[mod:<id>]` 로 나온다.

## 버전

SDK 판과 Veil 판의 관계, 「게임을 업데이트하세요」 알림의 뜻은 [abi.md](abi.md) 의 「SDK 버전과 약속」.
