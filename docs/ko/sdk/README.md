# Veil 모드 SDK 문서

月蝕(mc189rs)의 모드는 **wasm 파일 하나**다. Rust 로 `wasm32-unknown-unknown` 에 빌드해서 모드 폴더에 넣으면 게임이 샌드박스 안에서 돌린다. 이 문서는 **하고 싶은 일** 기준으로 찾게 짜여 있다.

> **자바 에디션 모드가 아니다.** Forge·Fabric·Quilt·Bukkit·Spigot·Paper 플러그인, 자바(`.java`)·Gradle 은 쓰지 않고 月蝕 에서 돌아가지도 않는다. 언어는 러스트(`#![no_std]`, `mc189_mod_sdk`) 하나다. AI 에게 모드를 부탁할 때도 이 줄을 같이 붙여 주면 엉뚱한 자바 코드를 덜 만든다.

처음이면 [quickstart.md](quickstart.md) 부터. `mc189 mod new` → `cd` → `mc189 mod dev` 세 줄이면 첫 모드가 화면에 뜬다. 日本語: [../../ja/sdk/README.md](../../ja/sdk/README.md) · English: [../../en/sdk/README.md](../../en/sdk/README.md).

내 모드를 일반 서버에서 시험하려면 [devkey.md](devkey.md) (개발자 키).

## 이름표

| 이름 | 뜻 |
|---|---|
| **月蝕** (겟쇼쿠, 영어 **Eklise**) | 이 게임(클라이언트)·서버·런처를 묶은 이름. 창 제목·런처·홍보에 쓰는 이름이다 |
| **mc189** / **mc189rs** | 같은 것의 저장소·실행 파일 이름. 마인크래프트 1.8.9 클라이언트를 러스트로 1:1 옮긴 것이라 이렇게 부른다. 명령은 `mc189 …` |
| **Veil** | 모드가 게임·서버와 붙는 규격(ABI). 판 번호 `mc_abi` 1·2·3·4·5·7 이 있다 ([abi.md](abi.md)) |
| **Umbra** | 月蝕 서버. 저장소 안 이름은 **isrv**(`server/isrv`). 싱글 플레이도 안에서 Umbra 를 돌린다. 블록·아이템·몹·서버 코드는 여기서 돈다 |
| `mc189-mod-sdk` | 이 SDK 크레이트. 코드에서는 `mc189_mod_sdk` |
| `veil_mod!` | 모드를 선언하는 매크로 (새 길, 하나로 다 된다) |
| `mc189_mod!`·`mc189_mod_v5!` | 옛 매크로 두 갈래. 그대로 동작한다 ([abi.md](abi.md) 「옛 방식」) |
| **gesshoku** | 月蝕 의 로마자. 플러그인 채널 이름(`gesshoku:content` 등)에 남아 있다 |

## 하고 싶은 일로 찾기

모든 일이 같은 매크로 `veil_mod!` 하나로 된다. 오른쪽 칸은 `veil_mod!` 에 적는 칸과 매크로가 고르는 판이다.

| 하고 싶은 일 | 문서 | 칸 · 판 |
|---|---|---|
| 화면에 글자·상자·카드를 띄우고 싶다 | [guides/hud.md](guides/hud.md) | `main` · 4 |
| 키를 등록하고 키 이벤트를 받고 싶다 | [guides/keys.md](guides/keys.md) | `main` · 4 |
| 사용자가 설정을 바꾸게 하고 싶다 (`settings::Table`) | [guides/settings.md](guides/settings.md) | `settings` · 4 |
| 새 블록을 만들고 싶다 | [guides/blocks.md](guides/blocks.md) | `content`·`block_hook` · 5 |
| 새 아이템·도구·음식·조합법 | [guides/items.md](guides/items.md) | `content`·`item_hook` · 5 |
| 새 몹을 만들고 싶다 | [guides/mobs.md](guides/mobs.md) | `content`·`ent_hook` · 5 |
| 창을 띄우고 싶다 (화면·기계 창) | [guides/gui.md](guides/gui.md) | `main` 또는 `container_*` |
| 파티클·소리·화면 효과·후처리 | [guides/effects.md](guides/effects.md) | `main` · 4 |
| 모자·날개·자세·스킨·망토·애니메이션 | [guides/models.md](guides/models.md) | `main` · 4 (3 이면 충분) |
| 카메라를 올리거나 줌을 쓰고 싶다 | [guides/camera.md](guides/camera.md) | `main` · 4 |
| 서버에서 명령·사건·월드 상태를 다루고 싶다 | [guides/server.md](guides/server.md) | `server_init`·`event` · 5 |
| 클라와 서버가 데이터를 주고받게 하고 싶다 | [guides/network.md](guides/network.md) | `net_recv` + 서버 칸 · 5 |
| 값을 저장하고 싶다 | [guides/storage.md](guides/storage.md) | 둘 다 |
| 다른 모드의 함수를 부르고 싶다 | [guides/modapi.md](guides/modapi.md) | `main` · 4 |
| HUD 와 블록(또는 서버 명령)을 한 모드에 | [abi.md](abi.md) | `main` + `content`(서버 칸) · 5 |

예제는 `mods-examples/` 에 있다 (이 저장소에는 9개, 목록은 저장소 README 의 「구성」 표). 새 길(`veil_mod!`)로 쓴 예제 `easy_hud`·`easy_block`·`easy_server` 는 이 저장소에 아직 없다.

## 참고

- [tools.md](tools.md): `mc189 mod` 명령 표, 템플릿, 핫리로드, 패닉 알림 읽는 법.
- [reference.md](reference.md): 모듈별 함수 목록. `mods-sdk/sdkdoc.rs` 가 소스에서 뽑는 것과 같은 내용이다.
- [abi.md](abi.md): 판(v1~v7)과 매크로가 판을 고르는 규칙, 옛 매크로, SDK 버전 표와 약속.
- [rules.md](rules.md): **허용과 금지, 그리고 까닭** (기준 문서).
- [faq.md](faq.md): 자주 막히는 것, `no_std`, 오류 메시지 읽기.
- 옛 통합 문서 `docs/ko/spec/mods-overview.md` 는 판 역사 순서로 쓰인 낮은 층 기록(import 이름·구조체 오프셋)이다. 새로 만들 때는 볼 필요가 없다.

## AI 모드 만들기 MCP 도구 (`eklise-mods`)

런처의 로컬 MCP 서버(`gesshoku mcp`)는 AI 도구가 프로젝트 안에서만 모드를 만들고 시험하도록 아래 도구를 제공한다(판정·입력을 바꾸는 모드는 만들지 않는다).

| 도구 | 하는 일 |
|---|---|
| `read_guide` | 모드 만들기 안내·문서 목차·`topic="sdk"` 전체 요약표 |
| `list_sdk_files` · `read_sdk_file` | 런처에 실린 SDK 소스 조회 |
| `list_examples` · `read_example` | 예제 모드 목록·소스 조회 |
| `list_projects` · `create_project` | 모드 프로젝트 목록·새 프로젝트 생성 |
| `list_files` · `read_file` · `write_file` · `delete_file` | 프로젝트 안 파일(`src/**.rs`, `assets/**`, `README.md`) 읽기·쓰기·삭제 |
| `build` · `build_errors` · `permissions` | 오프라인 `wasm32` 빌드·오류 확인·권한 그룹 요약 |
| `preview` | 런처 「게임에서 확인」 안내 |
| `install` | 빌드된 모드를 「내 모드」 폴더에 설치 (미승인) |
| `run_test` | 모드를 빌드·설치하고 게임을 **헤드리스** 싱글 세계로 띄워 로드 여부·모드 로그/오류·스크린샷(경로·MCP 이미지) 반환 (`id`, `world?`, `secs?` 기본 20 최대 120, `shots?`) |
| `toolchain` | `cargo`·`wasm32-unknown-unknown` 설치 상태 확인 |

## 코드 조각에 대해

- 이 문서의 코드는 둘 중 하나다. **(1)** 실제 예제 `mods-examples/<이름>/src/lib.rs` 에서 가져온 발췌 (`<!-- src:… -->` 표시, 원본 저장소의 `tools/sdk-check.sh` 가 빌드한다 — 이 도구는 이 저장소에 없다). **(2)** 이 문서용으로 쓴 완성 모드 (`<!-- snip:… -->` 표시, 원본 저장소의 `tools/sdk-snips.py`(이 저장소에 없음)가 전부 `wasm32-unknown-unknown` 으로 빌드하고 `tools/mods-check.sh` 에 통과시킨다).
- 확인하지 못한 부분은 본문에 「미확인」이라고 적었다.
- 소스와 이 문서가 다르면 소스가 맞다. SDK 가 바뀌면 `reference.md` 는 다시 뽑아야 한다.
