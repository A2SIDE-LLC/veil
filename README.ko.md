<p align="center"><img src="assets/logo.png" alt="Veil" width="256"></p>

[日本語](README.md) | [English](README.en.md) | **한국어**

# Veil

**Veil은 Eklise 클라이언트를 위한 모드 ABI와 SDK입니다. 모드는 wasm 파일 하나(`wasm32-unknown-unknown`)이고, 클라이언트와 서버 양쪽에서 샌드박스 안에서 돕니다. 이 저장소에는 러스트 SDK, 문서, 예제 모드가 들어 있습니다.**

月蝕 Eklise는 러스트로 만든 마인크래프트 1.8.9 클라이언트이고, [Umbra](https://github.com/A2SIDE-LLC/umbra) 서버도 같은 규격을 씁니다. 샌드박스는 wasmtime, SDK는 러스트 크레이트 `mc189-mod-sdk`입니다. **클라이언트는 따로 있고 비공개**이며, Umbra 서버 쪽 실행부는 Umbra 저장소에 있습니다.

> 라이선스: MIT 또는 Apache-2.0. [라이선스](#라이선스)를 보세요.

## 구성

| 경로 | 내용 |
|---|---|
| `mods-sdk/` | SDK 크레이트, 템플릿(`templates/`), 문서 생성기 `sdkdoc.rs`, AI용 안내 `aiguide.md` |
| `mods-sdk/hosttest/` | 시험용 호스트(wasmtime) — SDK를 실제 호스트 쪽에서 돌려 확인하는 도구 |
| `docs/ko/sdk/` | 하고 싶은 일로 찾는 문서(quickstart·guides·reference·abi·tools·faq), 허용과 금지 `rules.md`, 개발자 키 `devkey.md` |
| `docs/ko/spec/` | ABI 설계와 확정된 표(v2·v3·v4·v5·v6 일부), 전체 안내 `mods-overview.md` |
| `docs/ja/`, `docs/en/` | 같은 문서의 일본어판·영어판(목차는 `docs/README.md`). 한국어가 원문입니다 |
| `mods-examples/` | 예제 모드 10개(모두 옛 매크로 `mc189_mod!`·`mc189_mod_v5!`로 쓰여 있음): `sdkdx_demo`, `settings_demo`, `keystrokes`, `top_hat`, `mod_api_demo/{provider,consumer}`, `zoom_sprint`, `blocks_basic`, `items_basic`, `item_variants` |
| `tools/` | `mkmod.sh`(빌드·검사·설치), `mods-check.sh`(wasm 검사) |

## 빌드

```sh
rustup target add wasm32-unknown-unknown
cd mods-examples/keystrokes
cargo build --release --target wasm32-unknown-unknown
bash ../../tools/mods-check.sh target/wasm32-unknown-unknown/release/keystrokes.wasm
```

예제마다 독립된 크레이트이고, SDK를 `../../mods-sdk` 경로로 씁니다. 게임에 넣으려면 모드 폴더(`~/.config/mc189rs/mods/`)에 `.wasm`을 복사하세요. 처음이면 `docs/ko/sdk/quickstart.md`부터 읽으세요.

`mc189 mod new/dev/build/install/check/hot/abi` 명령은 **비공개 클라이언트 바이너리에 들어 있습니다.** 이 저장소만으로 작업할 때는 위처럼 `cargo`와 `tools/*.sh`를 씁니다.

## 구현 현황

표의 값: **완료** · **일부** · **미구현** · **미확인**(코드·문서는 있지만 실제 게임 화면에서는 확인 안 함). 상태는 원래 저장소의 `merge1112`(198ba35d, 2026-12-11) 기준입니다. 「근거」는 원래 저장소의 문서 경로이고, `docs/ko/spec/`·`docs/ko/sdk/`에 사본이 있는 것도 있습니다. `docs/state/mods-abi.md`는 2026-10-26 기준 문서라서 그 뒤의 변화는 반영되어 있지 않습니다(그 문서를 근거로 든 줄은 미확인으로 보세요).

| 영역 | 상태 | 내용 | 근거 |
|---|---|---|---|
| ABI 버전 | 완료 | 게임이 받는 판은 1·2·3·4·5·7(6은 판 번호가 아니고, v6 기능은 4·5에 `groups`로 붙음). 같은 판 안에서는 추가만 하고 판을 지우지 않는다는 약속. SDK 0.5.2 | docs/ko/sdk/abi.md |
| 모드 선언 매크로 | 완료 | 새 매크로 `veil_mod!` 하나로 HUD·블록·서버 코드를 선언하고, 적은 칸을 보고 판(4 또는 5)을 고름. `use mc189_mod_sdk::prelude::*;` 한 줄로 시작. 만드는 wasm은 옛 매크로와 같은 모양이고, 옛 `mc189_mod!`·`mc189_mod_v5!`도 그대로 동작함. 이 저장소의 예제 10개는 아직 옛 매크로로 쓰여 있음 | docs/ko/sdk/abi.md, quickstart.md |
| 읽기·HUD·키·채팅·설정(v1·2) | 완료 | HUD 글자·상자·아이템·그림, 키 등록, 채팅, 인벤토리·엔티티·블록 읽기, 점수판, 모드 화면·바닐라 버튼, 타입이 있는 설정 표 | docs/ko/sdk/guides/hud·keys·settings.md, spec/mods-v2-abi.md |
| 그리기·모델·효과(v3·4) | 일부 | 뼈 자세·이모트·장식 모델·스킨·카메라·리소스팩·후처리 효과·파티클·소리·애니메이션(`animlib` 포함)·3D 메시(`draw3`, 판 4)·자유 UI(`ui2`). 화면·소리 대부분은 실기 확인 대기(미확인), 망토 물리·카메라 흔들림(shake) 등 일부는 미구현(2026-10-26 기준 문서, 그 뒤는 미확인) | docs/state/mods-abi.md, spec/mods-v3-abi.md, mods-v4*.md |
| 엔티티·블록·아이템(v5) | 완료 | 블록·아이템·몹·조합법을 JSON 정의로 등록하고, 같은 wasm이 클라이언트와 서버 양쪽에서 돎(등록 해시가 다르면 접속 불가, 같은 id에 내용만 다른 내 모드는 그 접속 동안 서버 판으로 바꿔 낌). 서버 명령어·이벤트·모드 패킷·월드 상태 | docs/ko/sdk/guides/blocks·items·mobs·server.md, spec/mods-v5.md |
| GUI·저장소(v6) | 완료 | 칸이 있는 블록 화면(`container`), 키-값 저장소(`store`), 자유 그리기. 실기 화면 확인은 대기 중 | docs/ko/sdk/guides/gui·storage.md, spec/mods-v6-*.md |
| 네트워크 | 완료 | 클라이언트↔서버 모드 패킷(서버→클라이언트는 틱당 16통·256KiB, 클라이언트→서버는 8통·64KiB), 모드끼리 API 호출(`modapi`, 권한 밖이면 `E_PERM`(8)로 거절, 공개 함수는 `mc189_public!`) | docs/ko/sdk/guides/network·modapi.md |
| 서버 바디·소리(v7) | 일부 | 서버에서 엔티티 배치·탑승·충돌·예산 나누기, 모드 소리(.ogg), 서버 팩 읽기. 철도 모드를 옮기면서 만든 기능이라 범용성 검증은 부족 | docs/ko/sdk/abi.md(원래는 docs/lanes/mods-v7.md) |
| 권한·승인 | 일부 | 쓰는 기능을 `groups`로 선언하고, 적지 않은 그룹의 import는 링크를 거부. 게임 쪽에는 서명·승인(해시 단위)·서버 정책·모드별 틱 예산이 있고, 게임플레이에 영향을 주는 그룹(`gameplay`·`caps`)과 `server`는 사람이 심사. 일반 서버에서 만드는 중인 모드를 시험하는 개발자 키가 있음(발급은 운영 쪽). **승인 키·승인 목록·정책 서버·개발자 키 발급은 이 저장소에 없음**(운영 쪽). 허용과 금지의 기준은 `rules.md` | docs/ko/sdk/abi.md·rules.md·devkey.md, spec/mods-v4.md(원래는 mods-v6.md·modapprove.md) |
| SDK 도구 | 일부 | `mc189 mod new/build/install/dev/check/hot/abi`와 핫 리로드(접속 중에는 콘텐츠 모드를 바꾸지 않음). 명령은 비공개 클라이언트에 들어 있음. 게임 화면 알림 표시·윈도우에서 빌드는 미확인 | docs/ko/sdk/tools.md |
| 안정성 | 일부 | SDK 0.x: minor가 오르면 새 ABI 판이 나오거나 러스트 API가 깨질 수 있음. 판 6·7 쪽 기능과 `groups`의 `net`(예약)은 바뀔 수 있음. `srvdata`·`srvevent`·`net`(모드 패킷)은 `server` 그룹(사람 심사)으로 정해짐. `mc_input`·`mc_p4`·`mc_srv_anim`·`mc_plugin`(서버 플러그인)의 판·도는 곳은 문서에도 미확인 | docs/ko/sdk/abi.md |
| 알려진 미구현 | — | 망토 텍스처 불러오기 일부·카메라 흔들림·모드로 시선 조작, 크로스 모드 약속 일부(`p4`)의 화면 확인, 게임플레이 계열 입력은 승인 없이 못 씀(2026-10-26 기준 문서, 그 뒤는 미확인) | docs/state/mods-abi.md |

## 알아 둘 것

- `docs/ko/spec/`은 개발 기록에서 가져온 설계 자료(원래는 `docs/lanes/`)라서 「레인」「integ」 같은 내부 작업 용어와 이 저장소에 없는 문서를 가리키는 곳이 남아 있습니다. 기준은 `docs/ko/sdk/`와 소스 코드입니다.
- `mods-sdk/hosttest`: 이 저장소에 있는 예제를 쓰는 시험 6개는 통과합니다(먼저 예제를 wasm으로 빌드해야 합니다). 이 저장소에 없는 예제 모드가 필요한 33개는 `#[ignore]`로 해 뒀습니다.

## 라이선스

[MIT](LICENSE-MIT)와 [Apache-2.0](LICENSE-APACHE) 중 골라 쓸 수 있습니다.

- 이 SDK로 만든 모드의 라이선스는 만든 사람이 자유롭게 정할 수 있습니다(비공개도 됩니다).
- 「Veil」·「Eklise」 이름과 로고(`assets/`)는 A2SIDE LLC가 모든 권리를 가집니다.
- 자세한 내용은 [NOTICE.md](NOTICE.md)를 보세요.

---

<p align="center">
  <sub>Developed by</sub><br>
  <a href="https://a2side.com"><img src="assets/a2side.png" alt="A2SIDE" width="200"></a>
</p>
