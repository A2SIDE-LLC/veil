# 모드 SDK 문서

月蝕(mc189rs)의 모드는 **wasm 파일 하나**다. Rust 로 `wasm32-unknown-unknown` 에 빌드해서 모드 폴더에 넣으면 게임이 샌드박스 안에서 돌린다. 이 문서는 **하고 싶은 일** 기준으로 찾게 짜여 있다.

처음이면 [quickstart.md](quickstart.md) 부터. `mc189 mod new` → `cd` → `mc189 mod dev` 세 줄이면 첫 모드가 화면에 뜬다.

## 하고 싶은 일로 찾기

| 하고 싶은 일 | 문서 | 틀·판 |
|---|---|---|
| 화면에 글자·상자·카드를 띄우고 싶다 | [guides/hud.md](guides/hud.md) | `mc189_mod!` |
| 키를 등록하고 키 이벤트를 받고 싶다 | [guides/keys.md](guides/keys.md) | `mc189_mod!` |
| 사용자가 설정을 바꾸게 하고 싶다 (`settings::Table`) | [guides/settings.md](guides/settings.md) | `mc189_mod!` |
| 새 블록을 만들고 싶다 | [guides/blocks.md](guides/blocks.md) | `mc189_mod_v5!` |
| 새 아이템·도구·음식·조합법 | [guides/items.md](guides/items.md) | `mc189_mod_v5!` |
| 새 몹을 만들고 싶다 | [guides/mobs.md](guides/mobs.md) | `mc189_mod_v5!` |
| 창을 띄우고 싶다 (화면·기계 창) | [guides/gui.md](guides/gui.md) | 둘 다 |
| 파티클·소리·화면 효과·후처리 | [guides/effects.md](guides/effects.md) | `abi = 4` |
| 모자·날개·자세·스킨·망토·애니메이션 | [guides/models.md](guides/models.md) | `abi = 3` |
| 카메라를 올리거나 줌을 쓰고 싶다 | [guides/camera.md](guides/camera.md) | `abi = 2~3` |
| 서버에서 명령·사건·월드 상태를 다루고 싶다 | [guides/server.md](guides/server.md) | `mc189_mod_v5!` |
| 클라와 서버가 데이터를 주고받게 하고 싶다 | [guides/network.md](guides/network.md) | 둘 다 |
| 값을 저장하고 싶다 | [guides/storage.md](guides/storage.md) | 둘 다 |
| 다른 모드의 함수를 부르고 싶다 | [guides/modapi.md](guides/modapi.md) | `abi = 3` |

## 참고

- [tools.md](tools.md): `mc189 mod` 명령 표, 템플릿, 핫리로드, 패닉 알림 읽는 법.
- [reference.md](reference.md): 모듈별 함수 목록. `mods-sdk/sdkdoc.rs` 가 소스에서 뽑는 것과 같은 내용이다.
- [abi.md](abi.md): 판(v1~v7)별 차이, 지금 쓸 판 고르기, SDK 버전 표와 약속.
- [faq.md](faq.md): 자주 막히는 것, `no_std`, 만들 수 없는 것(허용과 금지).
- 옛 통합 문서 `docs/mods.md` 는 판 역사 순서로 쓰여 있다. 허용과 금지(7장)의 기준 문서로 남아 있다.

## 코드 조각에 대해

- 이 문서의 코드는 둘 중 하나다. **(1)** 실제 예제 `mods-examples/<이름>/src/lib.rs` 에서 가져온 발췌 (줄이 소스와 같은지 확인했고, 그 예제는 빌드된다). **(2)** 이 문서용으로 쓴 완성 모드 (빌드 서버 에서 `wasm32-unknown-unknown` 으로 실제 빌드하고 `tools/mods-check.sh` 를 통과시켰다).
- 확인하지 못한 부분은 본문에 「미확인」이라고 적었다.
- 소스와 이 문서가 다르면 소스가 맞다. SDK 가 바뀌면 `reference.md` 는 다시 뽑아야 한다.
