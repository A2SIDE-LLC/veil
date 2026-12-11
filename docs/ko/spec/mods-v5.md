# mods v5 — 새 블록·아이템·몹·차원 (자바 모드 방식) · 계획서

상태: 2026-11-06 **1단계 구현** (claude/v5, §10) · **2단계 정적 블록 구현** (claude/v5b, §11). 3단계부터는 계획만. shino 확정: **"자바처럼 가자"** — 포지/패브릭처럼 **같은 모드가 클라와 서버 양쪽에서** 돈다.
먼저 읽을 것: `mods-roadmap.md`(§2 v5 줄·§4 순서), `mods-v4.md`(모듈 단위 add-only 규칙), `docs/state/rust-server.md`(isrv 현황).

## 0. 결정과 원칙
- **같은 wasm 을 양쪽에서.** 모드 파일 하나(`.wasm`)에 공통·클라·서버 코드가 다 들어 있다. 클라(mc189)와 서버(isrv)가 같은 wasmtime 으로 같은 파일을 연다.
  싱글은 내장 isrv 가 같은 mods 폴더를 연다 → 포지의 "통합 서버" 와 같은 구조.
- **v5 콘텐츠는 isrv 전용.** Paper·바닐라 서버에서는 v5 모듈이 꺼지고 v1~v4(보이는 것만) 모드만 돈다. Paper 다리 플러그인은 만들지 않는다
  (ItemsAdder 식 블록 상태 빌리기는 충돌 모양을 못 바꿔서 v5 목표와 안 맞음). 꼭 필요해지면 그때 따로 설계.
- **서버가 주인.** 블록 동작·몹 AI·드롭·조합 결과는 서버(isrv)가 정한다. 클라는 같은 정의로 예측·그리기만 한다.
- **충돌·모양은 코드가 아니라 데이터.** 블록 상태별 충돌 상자는 등록 때 낸 표(AABB 목록)로만 정한다. 양쪽이 같은 표를 읽으니
  이동 예측과 서버 판정이 비트 단위로 같다(안티치트 오탐 0의 바탕).
- **add-only.** `mc_abi = 5`. v1~v4 모드는 그대로 돈다. v5 기능은 v4 처럼 **새 import 모듈**로 붙인다.
- **이름 기반 id.** 모든 v5 블록·아이템·엔티티·차원은 `모드id:이름`. 숫자 id 는 서버가 세계마다 붙이고 접속 때 클라에 알려 준다.
  나중의 멀티버전(1.13+ 이름 체계)과 같은 방향.
- v1~v4 경계 그대로: 패킷 직접 송신·자동 입력·벽 너머 그리기 금지. 플레이 규칙을 클라 혼자 바꾸는 것은 여전히 `mc_caps` 만.

## 1. 모드 묶음 구조
| 부분 | 어디서 도나 | 하는 일 |
|---|---|---|
| `mc_common_init` (export) | 양쪽 | 등록: 블록·아이템·엔티티·차원·조합법·태그. **양쪽 결과가 같아야 한다** — 호스트가 등록 결과 해시를 비교 |
| `mc_client_init` (export, 있으면) | 클라만 | 모델·텍스처·애니·소리·하늘/안개·GUI |
| `mc_server_init` (export, 있으면) | isrv 만 | 블록 동작, 타일 엔티티, 몹 AI, 월드 생성 훅, 명령 |
- 클라 쪽 import 모듈은 클라에서만, 서버 쪽 import 모듈은 isrv 에서만 링크한다(포지 `@SideOnly` 대신 링크 단계에서 가름).
  서버 import 를 클라 코드 경로에서 부르면 링크가 없어 트랩 → 그 모드만 내림.
- 매니페스트(`mc189-mod` 섹션)에 더할 칸: `side`(`both`·`client`·`server`, 기본 `both`), `requires`(다른 모드 id·판 범위), `id_hint`(없음 가능).

## 2. 등록표와 숫자 id
- 블록: 프로토콜 47 청크는 칸마다 `id << 4 | meta`(u16) → 블록 id 0..4095. 정품이 쓰는 건 0..197.
  **v5 블록은 256..4095** 에서 서버가 붙인다(정품 빈자리 198..255 는 쓰지 않음 — 1.12 블록 198..255 와 안 겹침).
  블록 아이템 id = 블록 번호라서 **정품 아이템 id 256..=453(1.12.2 까지)·여유 454..=511·음반 2256..=2267 은 건너뛴다 → 새 세계 첫 블록 512** (§17).
- 아이템: 정품 아이템 id(i16) 빈 범위 **4096..31999** 에서 붙인다. 블록 아이템은 블록 id 와 같게(정품 규칙).
- 엔티티: S0F 몹 종류는 u8 이라 모자란다 → §5 의 "운반 엔티티" 방식.
- 세계마다 고정: 처음 등록 때 붙인 번호를 `level.dat` 의 `Gesshoku.Registry`(이름→번호)로 저장. 다음에 열 때 같은 번호를 다시 쓴다.
  모드가 빠지면 그 블록은 **빈칸이 아니라 "없는 블록" 자리표시**로 남기고 데이터 보존(포지의 missing mapping 처리). 다시 넣으면 살아남.
- 접속 때: 서버가 플러그인 채널 `gesshoku:reg` 로 (모드 목록: id·판·sha256) + (이름→번호 표) 를 보낸다. 클라는 자기 등록 결과를 그 번호로 다시 매핑한다.

## 3. 접속 절차 (포지 핸드셰이크와 같은 역할)
1. 로그인 성공 직후, 클라가 `REGISTER gesshoku:reg` (클라 브랜드 `gesshoku` 는 이미 보냄).
2. 서버 → 모드 목록. 클라는 sha256 이 같은 파일이 mods 폴더/캐시에 있는지 본다.
3. 없으면 받기:
   - **月蝕 서명된 모드**: 月蝕 운영 서버(비공개)에서 sha256 으로 바로 받는다(서명 확인 → 캐시). 묻지 않음.
   - **서명 없는 모드**: 서버(`gesshoku:modfetch`)에서 받되, 리소스팩처럼 **"이 서버가 모드 N개를 보냅니다 — 받기/거절"** 화면을 띄운다. 거절하면 접속 끊김.
   - wasm 은 샌드박스라 파일·네트워크가 없다. 그래도 남의 코드라서 서명 없는 건 반드시 묻는다.
   - **같은 id 인데 sha256 이 다른 내 모드** (v5swap, 2026-11-26 — 판 번호가 같아도, 예: 제작자가 번호를 안 올리고 다시 빌드):
     끊지 않고 **이 접속 동안만 서버 판으로 바꿔 낀다**. 서버 판은 없는 모드와 같은 길(캐시 `<sha>.wasm` → 月蝕 서명(묻지 않음) →
     받기/거절 화면)로 얻는다. 받기 화면에는 `id: 내 판 X → 서버 판 Y 로 바꿈` (같은 번호면 `(같은 판 번호, 내용 다름)`) 으로 따로 보이고,
     거절하면 `모드 판이 서버와 다릅니다: id — 같은 판 번호(X)지만 내용이 다릅니다. 서버 판 받기를 거절해 접속을 끊었습니다`
     (번호가 다르면 `id (서버 Y, 내 것 X)`) 로 끊는다.
     - 구현: 서버 판을 올리는 `Host::add_session_mod` 가 같은 id 내 판(켜짐·멈춤)을 보면 그 id 를 `swapped` 에 넣고 `apply_gate` —
       호스트의 `v6_decide` 가 정책 판정 **앞에서** 그 id 를 `서버 판 사용 중 …` 사유로 멈춤 칸(Held)에 둔다(정책·승인 판정 `policy.rs` 는 그대로,
       서버 판도 기존 session mod 판정·서명 확인을 그대로 거침). 접속이 끝나면(`drop_session_mods` = 나감·끊김·서버 바꿈) 서버 판을 내리고
       `swapped` 를 비워 `apply_gate` → 내 판 되올림. 모드 폴더의 wasm 은 건드리지 않는다(내 판을 멈출 때 설정 저장은 다른 멈춤과 같음).
     - 모드 화면: 그 모드 옆에 「서버 판 사용 중」(빨강 아님), 「이 서버에서 멈춘 모드 N개」·접속 알림 카드에는 안 센다.
     - 서버(isrv)는 바뀌지 않는다: 등록 해시가 다르면 끊는 그대로 — 클라가 서버 판으로 바꿔 끼우면 해시가 같아진다.
4. 등록표를 받아 다시 매핑 → 맞지 않으면(`mc_common_init` 해시 다름) 끊고 "모드 판이 서버와 다릅니다: xxx" 표시.
   (같은 sha 인데 등록 해시만 다른 경우 — 바꿔 낄 것이 없으니 그대로 끊는다.)
5. 끝나면 서버가 청크를 보내기 시작한다(등록표가 먼저 와야 청크의 v5 번호를 그릴 수 있음).
- **바닐라 클라가 v5 모드 서버에 오면**: 서버 설정 `v5.vanilla_clients = refuse|fallback`. 기본 `refuse`("이 서버는 月蝕 클라가 필요합니다").
  `fallback` 이면 블록마다 등록 때 적은 `fallback`(예: `minecraft:stone`)으로 바꿔 보낸다 — 충돌 모양이 달라질 수 있으니 그 서버의 이동 검사를 넉넉하게.

## 4. 블록
| 칸 (등록 데이터) | 뜻 |
|---|---|
| `name` | `모드id:이름` |
| `states` | 상태 속성(최대 16 = meta 4비트). 예: `facing`(4)·`powered`(2) |
| `collision` | 상태별 AABB 목록(0..1 단위, 최대 16개). 비면 통과 |
| `outline` | 선택 상자(없으면 collision) |
| `hardness`·`resistance`·`tool`·`harvest_level` | 캐는 시간(정품 공식 그대로)·폭발 저항·도구 |
| `light`·`opacity`·`translucent` | 빛 내기 0..15·빛 막기·투명 |
| `sound` | 정품 소리 묶음 이름 또는 모드 소리 |
| `drops` | 드롭 표(데이터) 또는 서버 훅 |
| `fallback` | 바닐라 클라용 대체 블록 |
| `item_display` | (sbwengine) 블록 아이템 display — `{"gui": {"rotation": [30,-135,0], "translation": [0,0,0], "scale": [0.3,0.3,0.3]}, "ground": …, "fixed": …}` (키 thirdperson·firstperson·head·gui·ground·fixed, 준 키만 정품 돌 display 를 덮음) |
- 클라: 모델(ModelFileV1·bbmodel·glb — v4 와 같은 읽개)과 텍스처를 **아틀라스 추가 레이어**로(v4-render 남은 일을 여기서 끝냄). 청크 메싱에 굽는다.
- 서버 훅(`mc_srv_block`): `on_place`·`on_break`·`on_use`·`on_neighbor`·`random_tick`·`scheduled_tick`·`on_entity_inside`·레드스톤 세기 입출력.
- 타일 엔티티: 모드가 NBT 를 정하고 isrv 가 청크와 같이 저장. 클라에 보낼 것만 `gesshoku:te` 로.

## 5. 아이템·몹·차원
- **아이템**: 등록 데이터(최대 개수·내구도·도구 종류·음식 값) + 서버 훅(`on_use`·`on_hit_entity`·`on_use_on_block`) + 클라 모델·텍스처.
  조합법·화로·양조는 데이터(JSON)로 등록 → isrv 의 정품 조합 엔진에 더한다.
- **몹**: 서버는 "운반 엔티티"(정품 종류 하나를 고정해 씀, 예: 보이지 않는 갑옷 거치대)로 스폰하고, `gesshoku:ent` 로 `엔티티 eid → 모드 엔티티 이름` 을 알린다.
  우리 클라는 v4 `mc_anim` 모델로 그린다. AI 는 서버 훅(`mc_srv_ent`: tick·피격·죽음)에서, 길찾기·시야·이동 물리는 isrv 몹 코드의 도우미로 연다.
  히트박스는 등록 데이터(너비·높이) — 양쪽 같음.
- **차원**: 프로토콜 47 차원 번호는 -1·0·1 뿐 → 새 차원은 셋 중 하나의 하늘 종류로 보내고 `gesshoku:dim` 으로 이름·하늘·안개·빛 곡선을 알린다.
  월드 생성 훅은 isrv-worldgen 에 붙인다.

## 6. 서버 쪽 샌드박스 (isrv)
- 클라와 같은 wasmtime 설정(epoch 끊기·메모리 상한). 더해서 **틱당 시간 예산**(모드당 기본 2 ms, 넘기면 그 틱 남은 호출 건너뜀, 계속 넘기면 모드 내림 + 서버 로그).
- 모드가 트랩하면 그 모드만 내리고 세계는 계속 돈다. 그 모드 블록은 자리표시로 남음(§2).
- 파일 = 세계 폴더 안 `gesshoku/<모드id>/` 만, 네트워크 없음.

## 7. 단계
| 단계 | 내용 | 끝 기준 |
|---|---|---|
| 0 | **isrv 바닐라 빈칸 채우기** (2026-11-05 시작) | 정품 서버 대비 빠진 기능 표가 비거나 "의도적 제외" 만 남음 |
| 1 | 모드 묶음·`mc_common_init`·등록표·`level.dat` 저장·접속 절차·모드 받기 화면 | 빈 등록 모드로 싱글·멀티 접속, 해시 불일치 끊김 시험 |
| 2 | 정적 블록(모델·텍스처 레이어·충돌·캐기·드롭·빛) | 충돌 일치 시험(§8) 통과, 사진 |
| 3 | 블록 동작·타일 엔티티·레드스톤 | 예제: 파이프·기계 하나 |
| 4 | 아이템·조합·화로 | 예제: 새 도구·음식 |
| 5 | 몹(운반 엔티티·AI 훅·모델) | 예제: 몹 하나, 저장 왕복 |
| 6 | 차원·하늘·월드 생성 훅 | 예제 차원 |
| 7 | SDK·문서·예제 모드 묶음, 月蝕 서명 받기 웹 | mods-sdk 0.5 |

## 8. 시험
- **충돌 일치**: 같은 모드를 클라 물리(`src/physics`)와 isrv `player_phys` 에 넣고, 무작위 입력 수천 틱을 양쪽에서 돌려 위치가 비트 단위로 같은지.
- 등록표: 모드 넣기/빼기/다시 넣기 후 저장 왕복 — 번호 고정·자리표시·데이터 보존.
- 접속: 해시 다름·모드 없음(서명/무서명)·거절·바닐라 클라 refuse/fallback.
- 샌드박스: 무한 루프·메모리 초과·트랩 모드가 세계를 안 멈추는지.
- 시험은 127.0.0.1 로컬만.

## 9. 정할 것 (shino)
- 서명 없는 모드 자동 받기를 아예 막을지(지금 안: 묻고 받음).
- 바닐라 클라 기본값 `refuse` 로 둘지.
- 모드당 서버 틱 예산 기본값.
- 기본 싱글 서버를 바닐라(자바) → isrv 로 바꿀 때(v5 가 싱글에서 돌려면 isrv 여야 함).

## 10. 1단계 구현 (2026-11-06, claude/v5)
### 어디에
| 무엇 | 파일 |
|---|---|
| 공용(클라·isrv): 매니페스트 v5 칸·판 범위·등록 해시·export 훑기 | `server/isrv/src/v5/mod.rs` (`mc189_isrv::v5`) |
| 세계 번호표 `level.dat` `Gesshoku.Registry` | `server/isrv/src/v5/table.rs` |
| 접속 메시지 `gesshoku:reg`·`gesshoku:modfetch` 형식 | `server/isrv/src/v5/wire.rs` (형식 표가 파일 머리에) |
| isrv wasm 실행기 (epoch·64 MiB·틱 예산·파일) | `server/isrv/src/v5/run.rs` (feature `mods`, 기본 켬) |
| isrv 연결 (세계 열기·접속 절차·바닐라 refuse·청크 보류) | `server/isrv/src/v5/srv.rs`, `server.rs` 호출 몇 줄, `Options.mods_dir`, `serve --mods 폴더` |
| 클라 호스트 (v5 링커·`mc_reg`·`mc_srv` 트랩·순서) | `src/mods/v5.rs`, `src/mods/host.rs` (`instantiate`, 끝의 `impl Host` v5 창구) |
| 클라 접속 절차 | `src/v5_join.rs`, `src/pkt.rs`(`on_payload` 앞 가로채기), `src/play.rs`(받기 화면·끊김 사유), `src/pkt_gui.rs` `ModPromptScreen` |
| 싱글 | `src/single.rs` `preferred_kind`·`v5_mods`, `src/single_rust.rs` `start` |
| SDK·예제·검사 | `mods-sdk/src/reg.rs`·`srv.rs`·`mc189_mod_v5!`, `mods-examples/reg_empty`, `tools/mods-check.sh` |

### import 표 (1단계)
| 모듈 | 함수 (I=i32) | 어디서 | 뜻 |
|---|---|---|---|
| `mc_reg` | `block(II)->I`·`item(II)->I` | 양쪽, `mc_common_init` 안에서만 (밖은 -1) | 이름 `[a-z0-9_./]{1,64}` 등록, 돌려주는 값 = 이 모드 안 순번 |
| `mc_srv` | `log(II)->I`·`file_read(IIII)->I`·`file_write(IIII)->I` | isrv 만 (클라는 트랩) | 로그(틱당 16줄), `gesshoku/<모드id>/` 안 파일(칸마다 `[a-z0-9_.-]`, 깊이 4, 4 MiB) |
export: `mc_abi`(=5)·`memory`·`mc_alloc`·`mc_common_init` 필수, `mc_client_init`·`mc_server_init`·`mc_server_tick`·`mc_init` 선택.
서버에서 클라 모듈(`mc`·`mc_fx`·`mc_anim`·`mc_render`·`mc_caps`)은 트랩으로, 클라에서 `mc_srv` 는 트랩으로 링크한다. 그 밖의 모듈·이름은 로드 실패.

### 계획서와 달라진 점·정한 것
- **月蝕 클라 알아보기**: 계획서는 「클라 브랜드 gesshoku 는 이미 보냄」이라 했지만 우리 클라 브랜드는 `vanilla` 다(net.rs, 안 바꿈).
  대신 서버가 S3F `REGISTER gesshoku:reg\0gesshoku:modfetch` 를 보내면 우리 클라가 C17 `REGISTER` 로 답한다.
  200틱(10초) 안에 답이 없으면 바닐라 클라로 보고 `refuse`. `fallback` 은 자리만 — 로그 남기고 refuse 처럼 끊는다.
- **순서**: 서버는 join 그대로(S01·브랜드·위치·인벤토리 …) 보내고 그 끝에 REGISTER + Hello. **청크만** Ready 까지 보류한다
  (`PlayerV5::holds_chunks`). 등록표는 첫 청크보다 반드시 먼저 간다(시험).
- **Ready 에 해시**: 클라가 Ready 에 모드별 등록 해시를 실어 보내고 서버가 다시 대조한다(다르면 서버도 끊음). 메시지는 둘 다
  「모드 판이 서버와 다릅니다: id」. 클라는 **같은 id·다른 sha256** 인 모드가 있으면 받지 않고 바로 끊는다(판 표시를 붙여).
- **requires**: `{"id": "판 범위"}` 객체 또는 `["id", "id@범위"]` 배열. 범위 `>=1.0,<2`·`^1.2`·`=1.0`·`*`. 못 채우면 그 모드만 로드 실패(사슬로).
- **id_hint**: `{"이름": 번호}` — 처음 번호를 붙일 때 그 번호가 비어 있고 범위 안이면 쓴다. 이미 붙은 번호는 안 바뀐다.
- **번호표 저장 모양**: `Data.Gesshoku.Registry` 한 컴파운드 `{"모드id:이름": Int}`. 블록(256..4095)·아이템(4096..31999) 범위가 안 겹쳐
  종류는 번호로 안다. 표가 비었고 원래 키가 없던 세계는 안 쓴다(바닐라 세계 level.dat 그대로).
- **자리표시**: 모드가 빠진 번호는 표에서 지우지 않고(Hello 에 `missing` 표시), 청크의 그 칸은 번호 그대로 둔다.
  번호표가 있는 세계만 청크 읽기에서 256..4095 를 지키고(`World.v5_keep`), 없는 세계는 예전처럼 공기로 지운다(비트 그대로 — 시험).
- **틱 예산**: 모드마다 `mc_server_tick` 한 번의 시간이 2 ms(`v5.tick_budget_ms`)를 넘긴 틱이 20번 이어지면 내린다. 무한 루프는
  epoch 마감(6 ms, 예산×3 중 큰 것)에서 끊겨 바로 내린다. 1단계엔 틱당 호출이 하나뿐이라 「그 틱 남은 호출 건너뜀」은 해당 없음.
  내린 모드도 등록은 남아 접속 목록·번호표에 그대로(블록 데이터 보존).
- **서명 모드 받기**: 서버는 모드 옆 `<wasm>.sig`(또는 매니페스트 `sig`)를 Hello 에 실어 넘기고, 클라가 `caps::verify_mod_sig` 로
  믿는 키에 다시 확인한다(서버 말을 믿지 않음). 1단계는 eklise 대신 `MC189RS_V5_SIGNED_SRC` 폴더의 `<sha256>.wasm` 만 본다 —
  없으면 서명 없는 모드처럼 묻는다. 받은 모드 캐시 `~/.cache/mc189rs/v5mods/<sha256>.wasm`(읽을 때 sha 다시 확인).
- **받은 모드**: 모드 폴더에 넣지 않고 그 접속 동안만 올린다(`Host::add_session_mod`, 나가면 내림, 설정 파일 안 남김).
- **싱글**: `MC189RS_SERVER_KIND` 를 안 골랐고 모드 폴더에 v5 모드가 있으면 isrv 로 연다(§9 의 「기본 싱글 서버」 결정을 v5 모드가 있을 때만 앞당김).
  직접 java/paper 를 고르면 v5 꺼짐 로그. 내장 isrv 는 클라와 같은 mods 폴더(`mods_dir()`)를 연다.
- **side = server** 모드는 클라에서 안 올리고(모드 화면에 「서버 전용」 실패로 보임) Hello 목록에도 안 넣는다(번호는 붙는다).
- 받기 화면 문구: 「이 서버가 모드 N개를 보냅니다」 + 설명 + 목록(5줄, 넘으면 「외 N개」) + 「받기」「거절」(Esc = 거절). 모양은 정품 GuiYesNo(awy).

### 시험 (모두 127.0.0.1)
- isrv `tests/v5.rs`(25990~25995): 멀티 접속·등록표가 청크보다 먼저·Ready 전 청크 없음 / 해시 불일치 끊김 / 바닐라 refuse·v5 없는 서버 그대로 /
  서명 없는 모드 받기(조각 조립·sha)·거절 끊김 / 빼기·다른 모드·다시 넣기 저장 왕복(번호 고정·자리표시·칸 보존·번호표 없으면 예전처럼 지움) /
  트랩·무한 루프 모드가 있어도 틱 계속. `v5::run` 단위: 로드 거부 규칙·트랩·무한 루프·클라 import 트랩·예산 20틱·파일 경로.
- 클라 `src/mods/v5_tests.rs`(25996~25998): 클라 호스트와 isrv 실행기의 등록 해시 비트 일치(시험 모드·`reg_empty` 예제), 로드 규칙
  (mc_init 선택·abi 4 거부·`mc_srv` 를 클라 경로에서 부르면 그 모드만 실패·side=server), 접속 절차(같은 모드·판 다름·받기/거절·손상·캐시·
  月蝕 서명(시험용 새 키)·남의 키 서명은 묻기), 진짜 net 코드 + 같은 프로세스 isrv(single_rust::options 경로) 끝까지 4가지.
- 헤드리스 본 바이너리(serve 25999 + `mc189 play --headless`): 받기 → 받음 → Ready → 청크 1369, 거절 → 「모드 받기를 거절했습니다」,
  같은 id 다른 파일 → 「모드 판이 서버와 다릅니다: reg_empty (서버 1.0.0, 내 것 1.0.0)」.

### 미확인
- 타이틀 → 싱글플레이 창 경로(같은 프로세스 isrv + 같은 mods 폴더)는 창에서 안 해 봄 — SHOTS-TODO 「싱글에서 v5 모드」. 같은 경로를 시험은 `single_rust::options` 로 흉내냈다.
- 받기 화면 그림(SHOTS-TODO 「모드 받기 화면」).
- 청크에 v5 번호(256+) 칸이 실제로 있을 때 우리 클라 그리기·물리: 1단계엔 블록을 놓을 방법이 없어 안 봄. isrv 쪽은 표들이 `id & 255` 로
  읽어서 v5 칸이 정품 블록(id&255)처럼 굴 수 있다 — 2단계에서 v5 블록 자기 줄(충돌·빛·단단함)을 붙일 때 같이 고칠 것.
- 진짜 eklise 서명 받기(없음, 자리만).

## 11. 2단계 구현 — 정적 블록 (2026-11-06, claude/v5b)
### 어디에
- isrv: `server/isrv/src/v5/block.rs`(정의 JSON 읽기·정규 바이트·상자·도구 표·드롭·놓기 meta·`BlockSet`·스레드별 설치),
  `block.rs`(row/item 이 256 이상이면 v5 줄 또는 `UNKNOWN`), `mob/blocks.rs`(충돌 v5 갈래 — isrv 물리는 플레이어도 이 하나), `dig.rs`·`drops.rs`·
  `place.rs`·`cmd_build.rs`·`cmd_item.rs`·`cmd_tr.rs`(give 메시지 이름)·`proto.rs`(이름공간 있는 이름에 `minecraft:` 안 붙임)·`server.rs`(설치).
- 클라: `src/v5_blocks.rs`(접속 Done 뒤 설치·메셔 표 패치·모양 굽기·블록 아이템 모델), `src/mods/v5.rs`(`mc_block.model`·`mc_reg.block_def` 링크),
  `src/physics/blocks.rs`(충돌 v5 갈래), `src/mod_render.rs`(block_variant 맨 앞 v5 갈래), `src/assets.rs`(`push_layer_png`, load 끝에서 v5 레이어·아이템 모델),
  `src/item.rs`(model_name·display_name v5 갈래), `src/play.rs`(`v5_enter`·캐기 세기), `src/pkt.rs`(`v5_done`), `src/sound.rs`.
- SDK: `mods-sdk/src/reg.rs` `block_def(json)`, `mods-sdk/src/block.rs` `model(name, meta, model, tex)`, `mc189_mod_v5!` 에 `client = 함수` 칸.
- 예제: `mods-examples/blocks_basic` — `ledge`(상태 8: 방향 4 × 위/아래 반 칸 + 등받이, facing4_half, 곡괭이 등급 0)·`moon_lamp`(빛 15, glass 소리).

### 블록 정의 JSON (`mc_reg.block_def`, 64 KiB 까지)
| 칸 | 기본 | 뜻 |
|---|---|---|
| `name` | (필수) | 모드 안 이름 `[a-z0-9_./]{1,64}` |
| `states` | 1 | 1..16 (meta) |
| `collision` | 꽉 찬 칸 | 상자 목록 `[[x0,y0,z0,x1,y1,z1], …]`(모든 상태) 또는 `{"meta": 목록, …}`(빠진 상태는 꽉 찬 칸). 0..1, 16개까지. 빈 목록 = 통과 |
| `outline` | collision 을 감싼 상자 | 상자 하나(모든 상태) 또는 `{"meta": 상자}` |
| `hardness`·`resistance` | 1.5·hardness×5 | -1 = 못 부숨 |
| `push` | normal | (engfix) 피스톤 반응 normal·destroy·block (정품 Material mobility). normal 이면 정규 바이트 그대로 |
| `fire_spread`·`flammability` | 0·0 | (engfix) 정품 BlockFire setFireInfo 값. 훅 `caught_fire` (ev 10) = 불이 태워 없앰 |
| `tool`·`harvest_level` | pickaxe·-1 | pickaxe/axe/shovel/sword/shears/none, harvest_level -1..3 (-1 = 맨손도 드롭) |
| `light`·`opacity`·`translucent` | 0·(꽉 찬 칸이고 투명 아니면 255, 아니면 0)·false | |
| `sound` | stone | 정품 소리 묶음 이름 (stone/wood/gravel/grass/metal/glass/cloth/sand/snow/ladder/anvil/slime) |
| `place` | fixed | fixed · facing4 · half · facing4_half |
| `drops` | `[{"item":"self"}]` | `{"item": "self"/"minecraft:이름"/"모드id:이름", "count": N 또는 [최소,최대], "meta", "chance"}` 8줄까지. harvest_level 을 못 채우면 드롭 없음 |
| `fallback` | 없음 | 자리만 (바닐라 클라 대체는 아직 안 함) |
- 정규 바이트(`canon`)가 등록 해시 `blocks-v2` 칸에 들어가 양쪽이 같은 정의인지 접속 때 맞춘다. `mc_reg.block(name)` 은 위 기본값 정의.

### import 표 (2단계 추가)
| 모듈 | 함수 | 어디서 | 뜻 |
|---|---|---|---|
| `mc_reg` | `block_def(II)->I` | 양쪽, `mc_common_init` 안 | JSON 정의로 블록 등록, 순번 (실패 -1) |
| `mc_block` | `model(IIIIIII)->I` | 클라 `mc_client_init` 안 (서버는 트랩) | (이름, meta 또는 -1, 모델 파일, 텍스처 파일) — 파일은 `mc189_res!` 묶음에서. 1 = 됨 |
| `mc_block` | `res_put(IIII)->I` | 클라 `mc_client_init` 안 (서버는 트랩) | ---- rtmorig ---- (이름, PNG 바이트) — 이 모드 자원 묶음의 PNG 하나를 이 실행 동안 바꾸거나 더함 (사용자 팩에서 읽은 원본 그림). `model` 보다 먼저. 0 = 됨 (docs/ko/spec/rtm-orig.md) |

### 계획서와 달라진 점·정한 것
- **블록 번호는 정품 아이템 id 를 건너뛴다**: 블록 아이템 id = 블록 id 라서 256..=431·2256..=2267 은 안 쓴다. 첫 블록은 **432**(1단계 기대값 256 → 432 로 고침).
  → 11-15 §17 에서 1.12.2 아이템까지 건너뛰도록 **512** 로 고침(432.. 는 1.12 의 후렴과·분광 화살·방패…와 겹쳤다).
- **isrv `& 255` 고침**: 256 이상은 v5 줄, 묶음이 없거나 빠진 번호는 `UNKNOWN`(공기처럼, known=false). 클라 메셔는 v5 raw 를 돌 RawInfo 사본에서 고친다.
- **자리표시**(모드가 빠진 번호): 꽉 찬 칸·못 부숨·드롭 없음·돌 모양에 빠진 텍스처. 계획서는 「없는 블록」 그림만 말했다.
- **이웃 의존 블록**(울타리·판유리·레드스톤선 등 정품 이웃 모양)은 v5 블록을 공기로 본다 — 3단계 훅에서.
- **깨짐 오버레이**는 꽉 찬 칸 모양 그대로.
- **섬세한 손길·행운**은 v5 드롭에 아직 안 들어감.
- **fallback**: 자리만 (바닐라 클라가 붙으면 1단계처럼 refuse).
- **블록 아이템 그림**: 블록 모양(meta 0)을 정품 돌 아이템의 display 변환으로 아이템 모델에 더함. 이름은 번역표가 없어 `모드id:이름` 그대로 (클라 툴팁·서버 give 메시지).
- 예제 텍스처(`ledge.png` 64×48·`lamp.png`)는 UV 를 픽셀 단위로 맞추려고 python 으로 직접 찍었다 (menimg 아님).

### 시험 (모두 127.0.0.1)
- isrv `v5::block` 단위 7개, `dig::tests::v5_블록_캐기_시간_드롭_빛`(상대 단단함·늦은 파기 5틱·드롭·맨손 빈 드롭·이름 찾기·놓기 meta·빛 15/14/13·해제 뒤 known=false), `tests/v5.rs` 6개.
- 클라 `v5_phys_tests`: **충돌 일치** — 같은 `blocks_basic` 정의를 클라 Host 와 isrv Runner 에 올려 등록 해시가 같은지 본 뒤, 48×48 들판(16% ledge 8상태·4% lamp)에서
  씨앗 4개 × 1500틱 무작위 입력(점프·방향 8~20틱 유지)을 클라 `physics::Player` 와 isrv `mob::phys::Body` 로 돌려 위치·속도 비트·땅닿음·부딪힘이 매 틱 같음
  (v5 블록에 닿은 틱 1182/6000). **대조군**: 서버 쪽 묶음을 빼면 갈라짐. **빛**: 클라 relight 로 lamp 15·이웃 14·13.
- 헤드리스 E2E(unshare -rn, serve 25990 + `mc189 play --headless`, `MC189RS_V5_AUTO=accept`): 서버에서 모드 받음 → 번호표 432/433 → `/setblock blocks_basic:ledge N`·`moon_lamp`·`/give` 성공,
  사진에서 8상태 모양·텍스처·램프 블록빛(F3 `7 block` = 15 − 거리 8) 확인. 사진은 `.scratch/v5b-*.png`(커밋 안 함).

### 미확인
- 창에서: 선택 상자 모양, 캐기 소리·깨짐 조각, 손에 든 블록 아이템 3D, 인벤토리 툴팁 — SHOTS-TODO 「mods v5 2단계」.
- 실제 플레이어가 서버에서 v5 블록을 놓고 캐는 끝까지(패킷 경로)는 헤드리스로 안 함 — isrv 단위 시험(place/dig)과 /setblock 만.
- 저장 왕복: v5 블록 칸이 청크에 저장·다시 읽히는 것은 1단계 시험(번호 고정·칸 보존)에 기대며, 2단계 블록으로 따로 다시 돌리지 않음.
- glb·bbmodel 블록 모양은 코드만 있고 예제·시험 없음 (ModelFileV1 만 시험).

### 다른 레인과 겹칠 파일
- perf 레인(렌더·청크 메싱): `src/mod_render.rs`(block_variant 맨 앞 4줄), `src/assets.rs`(load 끝·`push_layer_png`), `src/play.rs`(apply_packs 안 한 줄·v5_enter), `src/physics/blocks.rs`(add_boxes 맨 앞).
  `src/mesh.rs`·`src/render.rs`·`src/net.rs`·relay 는 안 건드림.

## 12. 3단계 구현 — 블록 동작·타일 엔티티·레드스톤 (2026-11-06, claude/v5c)
### 어디에
- isrv: `server/isrv/src/v5/logic.rs`(훅 부르기 [`fire`]·줄 세우기·타일 엔티티·전력/비교기 값 읽기·`block_changed`),
  `v5/srvblock.rs`(import 모듈 `mc_srv_block`, feature `mods`), `v5/run.rs`(`mc_block_hook` export·`call_hook`·`tick_with`·예산 창),
  `v5/block.rs`(정의 칸 `hooks`·`power_source`·`comparator`·`tile`, `hook` 번호, `neighbor_full`), `v5/srv.rs`(`owner` 표·`pending`·`busy`),
  `v5/logic_tests.rs`(단위), `tests/v5_logic.rs`(진짜 서버 + 봇), `v5/testkit.rs` `example_wasm`(예제를 시험 때 빌드).
- 정품 자리에 끼운 v5 갈래 (모두 `---- mods v5 3단계 ----` 주석, v5 블록이 없으면 지나가지 않음):
  `tick.rs`(set_block·set_block_quiet 의 breakBlock/onBlockAdded, neighbor_changed, world_tick 예약 틱, place 의 onBlockActivated·onBlockPlacedBy,
  break_block 의 onBlockHarvested), `redstone.rs`(update_consumer), `redstone_power.rs`(can_provide_power·weak_power·strong_power_from),
  `redstone_diode.rs`(has_override·override_value), `randtick.rs`(ticks_randomly·random_tick), `player_env.rs`(after_move doBlockCollisions),
  `tileticks.rs`(v5 이름 쓰기·읽기), `tile.rs`(remove 가 v5 타일을 남김·청크 보낼 때 `gesshoku:te`), `mob/blocks.rs`(울타리·벽·판유리).
- 클라: `src/mods/v5.rs`(`mc_srv_block` 트랩 링크·`decode_te`), `src/mods/host.rs` `v5_te`(→ `mc_client_te`), `src/mods/mod.rs` `v5_te`,
  `src/pkt.rs`(on_payload `gesshoku:te`), `src/physics/blocks.rs`(울타리·벽·판유리), `src/v5_blocks.rs`(투명 꽉 찬 칸 `mat_solid` 끔).
- SDK: `mods-sdk/src/srvblock.rs`, `mc189_mod_v5!` 에 `block_hook = 함수`·`client_te = 함수`. `tools/mods-check.sh` 에 `mc_srv_block` 표.
- 예제: `mods-examples/blocks_logic` — `lamp`/`lamp_lit`·`dial`·`counter`·`breaker` (텍스처 16×16 은 python 으로 직접 찍음).

### 정의 JSON 칸 (3단계 추가)
| 칸 | 기본 | 뜻 |
|---|---|---|
| `hooks` | `[]` | 받을 사건 이름: `added`·`removed`·`use`·`neighbor`·`random_tick`·`scheduled_tick`·`entity_inside`·`placed_by`·`harvested` |
| `power_source` | false | 정품 canProvidePower — 가루가 붙고, 꽉 찬 칸이어도 normal cube 아님(전력이 블록을 건너 안 감). 출력은 `power_out` 값 |
| `comparator` | false | 정품 hasComparatorInputOverride — 비교기가 `comparator_out` 값을 읽음 |
| `tile` | false | 타일 엔티티 (`te_set`·`te_sync` 허락) |
- 넷 다 비었으면 정규 바이트가 2단계와 같다(2단계 블록·등록 해시 그대로). 하나라도 있으면 끝에 `logic-v3` ‖ hooks u16be ‖ 깃발 u8.

### 훅 (export `mc_block_hook(ev, blk, x, y, z, meta, a, b) -> i32`, 선택)
| ev | 이름 | 정품 | a / b | 부르는 자리 |
|---|---|---|---|---|
| 1 | added | afh.c onBlockAdded | 옛 상태 | tick::set_block·set_block_quiet (블록 **종류**가 바뀔 때, 이웃 알림 앞 — 정품 Chunk.setBlockState) |
| 2 | removed | afh.b breakBlock | 새 상태 | 같은 자리, 그 뒤 v5 타일 지움 (BlockContainer.breakBlock) |
| 3 | use | afh.a onBlockActivated | 플레이어 eid / 누른 면 | tick::place, 웅크림·빈손 규칙 그대로, 정품 activate 앞. 1 이면 놓기 안 함 |
| 4 | neighbor | afh.a onNeighborBlockChange | 0 | tick::neighbor_changed + redstone::update_consumer (가루·원천 둘레) |
| 5 | random_tick | afh.b randomTick | | randtick (섹션 `ticks` 수에도 들어감) |
| 6 | scheduled_tick | afh.b updateTick | | world_tick 예약 틱 (그 칸 블록 = 예약한 블록일 때만, le.a(boolean)) |
| 7 | entity_inside | afh.a onEntityCollidedWithBlock | eid | player_env::after_move (pk.Q, 0.001 줄인 상자) — **플레이어만** |
| 8 | placed_by | afh.a onBlockPlacedBy | eid / 면 | tick::place 의 set_block 바로 뒤 |
| 9 | harvested | afh.a onBlockHarvested | eid | tick::break_block, 부수기 바로 앞 |
- `blk` = 그 모드가 `reg::block_def` 로 받은 순번. 돌려준 값은 use 만 본다.
- **겹친 호출**: 훅 안에서 세계를 바꿔 다른 v5 훅이 깨면 (같은 wasm 재진입 불가) 줄에 세웠다가 바깥 훅이 끝난 뒤 순서대로 부른다.
  정품 블록 쪽 반응(가루·피스톤 등)은 그 자리에서 곧바로 — 순서가 정품과 다른 건 v5→v5 사슬뿐. 바깥 호출 하나당 1024 개까지(넘으면 버리고 로그).
- 예산·트랩: 1단계 규칙 그대로. 예산 창 = 지난 `mc_server_tick` 부터 이번 것까지의 훅 + 틱 호출. 창 안에서 2 ms 를 다 쓰면 남은 훅은 건너뜀(0),
  창이 넘친 틱이 20번 이어지면 내림. 한 호출이 6 ms(epoch) 넘으면·트랩하면 바로 내림 — 블록은 세계에 그대로, 훅만 안 돈다.

### import `mc_srv_block` (isrv 만 — 클라는 트랩. 훅·`mc_server_tick` 안에서만 서버를 봄, 밖이면 -1)
| 함수 | 뜻 |
|---|---|
| `get(x,y,z)->I` · `set(x,y,z,raw)->I` · `set_quiet(x,y,z,raw)->I` | 상태 raw 읽기 / setBlockState 3(이웃 알림) / 2(알림 없음). 정품 표에 있는 상태·살아 있는 v5 상태만 |
| `schedule(x,y,z,delay,prio)->I` | 그 칸 지금 블록에 예약 틱 (updateBlockTick, prio −3..3) — TileTicks 로 저장됨 |
| `powered(x,y,z)` · `power_in(x,y,z)` · `side_power(x,y,z,side)` | adm.z isBlockPowered · adm.A 여섯 면 최대 · adm.c(pos.offset(side), side) |
| `power_out(x,y,z,weak,strong,mask)` | 면별 출력(mask 비트 k = cq k 쪽 칸으로). 바뀌면 notify(자리) + 강전력 바뀐 면 칸 notify + 가루 갱신 |
| `comparator_out(x,y,z,v)` | 비교기 값 0..15, 바뀌면 updateComparatorOutputLevel |
| `te_get(x,y,z,ptr,cap)->len` · `te_set(x,y,z,ptr,len)` · `te_sync(x,y,z,ptr,len)` | 타일 서버 바이트(64 KiB) / 클라 바이트(30 KiB, 바로 보냄) |
| `sound(x,y,z f32, 이름, vol, pitch)` · `particle(id, x,y,z, dx,dy,dz, speed, count)` | S29 / S2A (입자 0..41, 자료가 붙는 36..38 빼고, 거리² 256) |
| `drop_item(x,y,z f32, item, count, meta)` · `break_block(x,y,z,drop)` | spawnAsEntity / destroyBlock (못 부수는 블록 -1) |
| `entity(eid, ptr)` | 32바이트: 종류 i32(1 플레이어 2 몹 3 아이템 등)·0·x·y·z f64 — 그 밖은 안 줌 |
| `rand(n)` · `time()->i64` · `num(이름 ptr,len)` | 세계 난수(isrv 무작위 틱과 같은 JRand) / 세계 시각 / 내 블록 이름 → 이 세계 번호 |

### 타일 엔티티
- 청크 `TileEntities` 한 줄 `{id:"gesshoku:te", x,y,z, B: 블록 이름, D: 서버 바이트, K: 클라 바이트, W·S: 면별 약·강 6바이트, C: 비교기}`.
  isrv 청크 저장·읽기가 그대로 들고 다닌다. B 가 그 칸 블록과 다르면 없는 것으로(블록이 다른 길로 바뀐 찌꺼기), 쓰면 비우고 새로.
- `tile::remove`(정품 타일 지우기)는 v5 타일을 남기고, 블록 종류가 바뀐 뒤 removed 훅 다음에 지운다 — 훅이 마지막 값을 읽을 수 있게.
- 클라: S3F `gesshoku:te` = x·y·z i32be ‖ 블록 이름(u16be+utf8) ‖ K. `te_sync` 때 v5 확인을 마친 플레이어 모두에게, 청크를 보낼 때 그 청크 것.
  클라는 그 블록 모드의 export `mc_client_te(blk, x, y, z, ptr, len)` 를 부른다 (없으면 버림, 트랩하면 그 모드만 내림).
- **상자식 인벤토리(설계만, 이번엔 안 함)**: isrv `container::tiles` 의 Tile 종류에 `V5 { slots: N }` 를 더하고, 정의 칸 `inventory: {slots, title}` →
  우클릭(use 가 0 을 돌려주면) isrv 가 정품 상자 창(S2D `minecraft:chest`, 9의 배수)을 열어 슬롯을 그대로 다룬다(C0E 클릭 규칙은 isrv 상자 코드).
  저장은 같은 타일 줄에 정품 `Items` 목록으로, 비교기 값은 정품 calcRedstoneFromInventory. 모드에는 `inv_get/inv_set(x,y,z,slot)` import 와
  `inventory_changed` 훅. 호퍼·드로퍼가 넣고 빼는 것도 정품 IInventory 경로에 끼우면 된다 — 파이프는 이 위에서 만든다.

### 예제 `blocks_logic` (끝 기준 「파이프·기계 하나」)
- (a) `lamp`/`lamp_lit`: 정품 ajr BlockRedstoneLight 를 그대로 — 두 블록(빛 0/15), onBlockAdded·onNeighborBlockChange 에서 켜기는 바로(set_quiet = flag 2),
  끄기는 예약 틱 4 → updateTick 에서 아직 꺼져 있으면 끔. 켜진 램프 드롭은 꺼진 램프.
- (b) `dial`: 우클릭마다 상태 0→3→0, 상태×5 약전력을 모든 면으로(`power_source`), 레버 소리.
- (c) `counter`: 타일에 u32, 예약 틱 20 마다 +1, 비교기 값 = 값 % 16, `te_sync` 로 클라에, 우클릭 = 0.
- (d) `breaker` (기계): 정품 agg 디스펜서 신호 규칙 — isBlockPowered(자리 또는 위)가 오르면 triggered(bit 4) 세우고 예약 틱 4, 그때 앞 칸을 destroyBlock.
  아이템 파이프는 위 상자식 인벤토리 설계 뒤로 미룸(아이템 엔티티 줍기·컨테이너 import 가 필요).

### 2단계 남은 것 처리
- **울타리·벽·판유리 ↔ v5**: 정품 agt/akn canConnectTo(`material.isOpaque && isFullCube`), aiq canPaneConnectToBlock(`isFullBlock`) — v5 는 셋 다
  `opaque_cube()`(꽉 찬 칸이고 투명 아님). isrv·클라 물리 add_boxes 와 클라 메셔(RawInfo: 꽉 찬 불투명 v5 는 돌 사본, 투명 꽉 찬 칸은 `mat_solid` 끔)가 같은 규칙.
- **저장 왕복**: 단위(청크 쓰고 비우고 다시 읽기 — 블록·타일 D·TileTicks `blocks_logic:counter`)와 끝까지(서버 끄고 다시 열기 — 번호·다이얼 상태·카운터 값이 이어짐).
- **플레이어 패킷 흐름**: 봇이 C10 창작 칸 → C08 놓기 → C08 우클릭(use) → `/gamemode 0` → C07 0·2 캐기(맨손 9틱) → 떨굼 엔티티, 창작 C07 0 즉시 부수기.

### 계획서와 달라진 점·정한 것
- 훅은 import 가 아니라 **export 하나**(`mc_block_hook`) — isrv 가 부르는 쪽이라서. 서버가 내주는 쪽이 import 모듈 `mc_srv_block`.
- 레드스톤 출력은 콜백(정품 getWeakPower)이 아니라 **적어 둔 값**이다. 가루 갱신 안에서 wasm 을 다시 부르지 않으려고. 그래서 출력이 주변 상황에 따라
  즉석에서 달라지는 블록(정품 가루처럼)은 모드가 neighbor 훅에서 다시 계산해 `power_out` 해야 한다.
- 겹친 v5 훅은 줄 세움(위). 정품 블록은 그대로 즉시.
- `entity_inside` 는 플레이어만 (몹·아이템 엔티티 doBlockCollisions 갈래는 아직).
- `neighbor` 의 a(알린 블록)는 isrv neighbor_changed 가 출처를 모르니 늘 0.
- 바닐라 클라 `fallback` 은 여전히 자리만.

### 시험 (모두 127.0.0.1)
- isrv `v5::logic_tests` 8개: 램프(정품 레버 → v5 램프·정품 램프와 tick 마다 같은 켜짐/꺼짐 열, 끄는 중 다시 켜기, 전원 옆에 놓기, 빛 15→14) ·
  다이얼(정품 가루 세기 = 상태×5, 정품 피스톤 밀림/당김) · 카운터(20틱마다, 정품 비교기 출력, 17%16, 우클릭 0, 저장 왕복, 부수면 타일 지움) ·
  깨는 기계(정품 레드스톤 블록, 4틱 지연, 떨굼, 다시 안 부숨, triggered 내림) · 울타리 85·철창 101·벽 139 ↔ 꽉 찬/투명/반 칸 v5(대조군 돌·공기) ·
  트랩·무한 루프 훅(그 모드만, 500 ms 안) · 서로 깨우는 블록 사슬(끊김, 세계 계속) · 훅 밖 -1.
- isrv `tests/v5_logic.rs`(25980·25981): 위 「플레이어 패킷 흐름」 + 서버 다시 열기.
- 클라 `v5_tests::v5_3단계_블록_동작_모드_클라`: 예제가 클라에 올라옴(모양 8)·등록 해시가 isrv 와 같음·`mc_client_te` 전달·트랩이면 그 모드만·`mc_srv_block` 을 클라 경로에서 부르면 실패.
- 전체: isrv `cargo test --release`(unshare -rn) 통과 502·실패 0 (38 묶음) · 클라 `cargo test --release --bin mc189` 813 통과
  (예제 wasm 을 `target/mod-examples` 에 미리 빌드해야 하는 시험 3개는 빌드 뒤 통과, `sound::tests::ticker_switches_menu_game` 은 첫 실행만 실패하고
  다시 돌리면 통과 — 이 레인이 안 건드린 파일, 시간 타는 시험으로 봄) · mods-sdk 19 통과 · `tools/mods-check.sh` 통과.
- 헤드리스 E2E(unshare -rn, serve 25982 + `mc189 play --headless --still`, `MC189RS_V5_AUTO=accept`, `/setblock` 로 장면): 사진 `.scratch/v5c-scene.png`(커밋 안 함).
  보이는 것 — 정품 레버 양옆의 정품 램프·v5 램프 둘 다 켜짐, 전원 없는 v5 램프는 꺼짐(옆 가루 꺼짐), v5 다이얼(상태 2) 옆 정품 가루 켜짐·정품 끈끈이 피스톤이
  돌을 밀어 팔이 나옴, 카운터 앞 정품 비교기·가루 켜짐, 울타리·철창이 v5 블록 쪽으로 붙음. 클라 로그 `gesshoku:te 38 바이트 → 모드 1` (카운터 숫자 매초).
  서버 `/testforblock` 로 피스톤 머리·밀린 돌 자리 확인. 주의: 장면을 만들 때 피스톤 앞 블록을 피스톤보다 늦게 놓으면 피스톤이 먼저 빈칸으로 밀어
  머리가 덮인다(정품과 같은 동작, 버그 아님).
- 미확인(창): 가루가 v5 전원 쪽으로 「붙은 모양」으로 그려지는지(클라 메셔 mesh.rs 는 perf 레인 파일이라 안 건드림 — 사진에서 다이얼 옆 가루는 점 모양),
  소리(딸깍), 카운터 숫자 그리기(예제는 값만 받음) — SHOTS-TODO 「mods v5 3단계」.

## 13. 4단계 구현 — 아이템·조합·화로 (2026-11-07, claude/v5d)
### 어디에
- isrv: `server/isrv/src/v5/item.rs`(정의·조합법 JSON 읽기, 정규 바이트, `ItemSet` = 번호표 + 정의 + 해석된 조합법, 스레드 설치 `install/with/def/row/tool/food`,
  정품 도구 대조 `tool_vs_block`), `v5/srvitem.rs`(import 모듈 `mc_srv_item`·훅 부르기, feature `mods`), `v5/run.rs`(`mc_item_hook` export·`call_item_hook`,
  `mc_reg.item_def/recipe`), `v5/mod.rs`(`Reg.items/recipes`·해시), `v5/srv.rs`(`items`·`item_owner`), `v5/item_tests.rs`(단위).
- 정품 자리에 끼운 v5 갈래 (모두 `---- mods v5 4단계 ----` 주석, v5 아이템이 없으면 지나가지 않음):
  `block.rs`(item 표·item_by_name), `craft.rs`(find·remaining·smelt·info), `dig.rs`(tool·tool_wear), `drops.rs`(pick_level·is_shovel),
  `items.rs`(food·attack_damage·use_item·use_on_block 맨 앞 훅), `mob/living.rs`·`tick.rs`(때리기 hit_entity 훅, 칼·도구 닳기), `v5/block.rs`(v5 블록 캐기 도구).
- 클라: `src/v5_items.rs`(접속 묶음·그림 굽기), `src/mods/v5.rs`(`link_items`: `mc_reg.item_def/recipe`, 클라 전용 `mc_item.model`, `mc_srv_item` 트랩),
  `src/mods/host.rs`·`mod.rs` `v5_item_vis`, `src/item.rs`(최대 개수·내구도·모델 이름·이름·툴팁 설명 줄·F3+H 내구도/등록 이름),
  `src/assets.rs`(append), `src/play.rs`(v5_enter·캐기 힘 tool_strength), `src/act/item_use.rs`(칼 막기·먹기), `src/pkt.rs`(끊길 때 leave).
- SDK: `mods-sdk/src/reg.rs`(`item_def`·`recipe`), `mods-sdk/src/item.rs`(`model`), `mods-sdk/src/srvitem.rs`, `mc189_mod_v5!` 에 `item_hook = 함수`.
  `tools/mods-check.sh` 에 `mc_item`·`mc_srv_item`·새 `mc_reg` 함수.
- 예제: `mods-examples/items_basic` — `moon_shard`(재료)·`moon_pickaxe`(새 도구)·`moon_bun`(새 음식) + 조합법 3 (텍스처 16×16 은 python 으로 직접 찍음).

### 아이템 정의 JSON (`mc_reg.item_def`, 16 KiB 까지)
`mc_reg.item(이름)`(1단계)은 그대로 「모양만 있는 재료」(최대 64, 내구도 0). `item_def` 는 같은 번호 자리(4096..31999)에 값이 붙은 아이템.
| 칸 | 기본 | 뜻 (정품) |
|---|---|---|
| `name` | (필수) | `[a-z0-9_./]{1,64}`, 앞에 `모드id:` 가 붙는다 |
| `tool` | 없음 | `{kind, level, speed, damage}` — kind `pickaxe`(aag)·`axe`(yl)·`shovel`(aaq)·`sword`(aay), level 0..3(zw.a d() 나무·돌·철·다이아), speed 기본 2.0(재질 효율), damage 기본 0(재질 c()) |
| `food` | 없음 | `{heal 0..20, saturation 기본 0.6, always}` (zs(int, float, boolean) — always = 배불러도 먹음) |
| `stack` | 도구 1, 그 밖 64 | 1..64 (zw.h maxStackSize) |
| `durability` | 0 | 0..32767 (zw.d setMaxDamage) — 0 이면 안 닳음 |
| `fuel` | 0 | 화로 연료 틱 (aks.b getItemBurnTime) |
| `hooks` | `[]` | `use`·`hit_entity`·`use_on_block`·(eng3) `craft` — 이 아이템이 결과인 조합이 맞을 때, 모드가 결과 손상값(재료 손상값·NBT 로)을 정하거나 결과를 없앤다 (정품 xq/xy onCraftMatrixChanged 결과 칸) |
| `display` | 이름 그대로 | 1..64 글자 (보이는 이름, 번역 키 없이 그대로) |
| `lore` | `[]` | 최대 8 줄 × 128 글자, 툴팁 회색 줄 |
| `subtypes` | false | (eng4) 하위 종류 (zw.k getHasSubtypes): 손상값이 「종류」 — Shift 옮기기(xi.a mergeItemStack)·클라 합치기가 손상값 다르면 안 합침, F3+H 툴팁 `#번호/손상값`, 안 닳음(zw.m isDamageable = 최대 내구 > 0 && !hasSubtypes — 내구 막대·Durability 줄·닳기·모루 수리 없음). 크리에이티브 탭 목록은 탭 정의의 (아이템, 손상값) 그대로 |
- tool 과 food 는 같이 못 쓴다(정품 아이템 클래스 하나). 정의가 틀리면 그 모드 로드 실패.
- **도구 동작은 정품 공식 그대로**: 블록마다 「효과 있음」은 같은 종류 정품 나무 도구가 효과를 보는 블록(덤프 dig_table: 나무 도구 값 == 2.0 이면 효과)과 같다 →
  그 블록이면 힘 = speed, 아니면 1.0. 칼은 정품 칼 값(거미줄 15, 식물·덩굴·잎·호박 1.5)을 쓴다. 캐기 가능(canHarvestBlock)은 같은 등급 정품 도구와 같다
  (곡괭이: 흑요석 == 3, 다이아·에메랄드·금 ≥ 2, 철·청금석 ≥ 1 — aag.b). 닳기: za.a onBlockDestroyed (단단함 ≠ 0 이면 1), 칼은 aay 2.
  공격력 = 1 + 종류 기본(칼 4·도끼 3·곡괭이 2·삽 1) + damage (za/aay 의 attribute modifier). 시험 `도구는_정품_도구와_같다`가 4 종류 × 5 재질 × 블록 256 을 덤프와 비교.
- **먹기는 정품 zs 그대로**: 32틱, `heal`·`heal×saturation×2` 포만감(zr.a), 하나 줄어듦. 시작 조건 = wn.j(always || 배고픔 < 20).
- **번호 고정**: 1단계 번호표(`Gesshoku.Registry`)가 그대로 맡는다. 모드를 빼면 자리표시(최대 64, 도구·음식 아님, 이름만) — 인벤토리 아이템은 지워지지 않고, 다시 넣으면 같은 번호.

### 조합법 JSON (`mc_reg.recipe`, 모드당 1024 개, 16 KiB 까지)
| type | 칸 | 정품 |
|---|---|---|
| `shaped` | `pattern`(1..3 줄, 모두 같은 길이 1..3, 빈칸 = 빈 칸), `key`(글자 → 재료), `result` | abt.a(zx, Object...) — 너비 = 줄 길이, 재료가 블록이면 meta 32767(아무거나), 아이템이면 0. 거울 모양도 맞음(abr) |
| `shapeless` | `ingredients`(1..9), `result` | abt.b — 재료 meta 0 (블록·아이템 모두) |
| `smelting` | `input`, `result`, `xp` | abo.a — 입력 meta 32767 |
- 재료 = `"이름"` 또는 `{"item": 이름, "meta": n}`, 결과 = `"이름"` 또는 `{"item", "count" 1..64, "meta"}`. 이름에 `:` 가 없으면 `minecraft:`. 정품 아이템·블록·v5 아이템·v5 블록 다 됨.
- **정품 엔진에 붙인다**: isrv craft.rs 정품 조합법 표 뒤에 이어 붙임(포지 GameRegistry.addRecipe 자리 — 정품 것이 먼저 맞음). 번호 = 정품 개수 + k.
  화로 표는 정품에 없으면 v5. 이름을 못 찾는 조합법은 그 줄만 버리고 로그(`v5 조합법을 못 씀`) — 모드는 그대로.
- 클라는 조합법을 해석하지 않는다(결과 칸은 서버가 보냄, 정품 클라도 그렇다). 정의 바이트는 등록 해시에 들어간다.

### 등록 해시
- 아이템 정의(`item_def`)나 조합법이 **하나도 없으면 해시 공식이 3단계와 같다** (`item(이름)` 만 쓴 1~3단계 모드는 해시 그대로 — 시험 `등록_해시는_아이템이_있을_때만_바뀐다`).
  있으면 끝에 `items-v4` ‖ (모든 아이템 정규 바이트) ‖ `recipes-v4` ‖ (조합법 정규 바이트, 등록 순서).

### 훅 (export `mc_item_hook(ev, item, eid, x, y, z, c, damage) -> i32`, 선택, isrv 만)
| ev | 이름 | 정품 자리 | 인수 | 돌려준 값 |
|---|---|---|---|---|
| 1 | use | zw.a(zx, adm, wn) onItemRightClick — items::use_item 맨 앞 | eid, damage | 1 이면 정품 쓰기·먹기 안 함 |
| 2 | hit_entity | zw.a(zx, pr, pr) hitEntity — 때린 뒤, 정품 닳기 앞 | eid, c = 맞은 eid | 안 봄 |
| 3 | use_on_block | zw.a(zx, wn, adm, cj, cq, ...) onItemUse — items::use_on_block 맨 앞 | eid, x·y·z, c = 면 | 1 이면 처리함(놓기 안 함) |
- `item` = 그 모드가 `item_def` 를 부른 순번. 예산·트랩·epoch·내림 규칙은 3단계 블록 훅과 같다. 훅 안에서 `mc_srv_block` 도 쓸 수 있고 블록 훅 줄도 그 뒤에 비운다.

### import `mc_srv_item` (isrv 만 — 클라는 트랩. 훅 안에서만, 밖이면 -1)
| 함수 | 뜻 |
|---|---|
| `held(eid, ptr)->I` | 든 칸 8바이트: id i16le·count u8·0·damage i16le·0·0, 빈손이면 id -1 |
| `damage_held(eid, n)->I` | zx.a(int, pr) damageItem — 창작은 안 닳음, 깨지면 stat.breakItem·칸 비움, 칸 보냄 |
| `consume_held(eid, n)->I` | 개수 줄이기 (창작은 그대로), 남은 개수 |
| `give(eid, item, count, meta)->I` | 인벤토리에 넣기(wm.a addItemStackToInventory), 못 넣은 것은 발밑에 떨굼 |
| `num(이름 ptr, len)->I` | 등록 이름 → 이 세계 아이템 번호 |

### 클라
- 접속 끝(`v5_join` Done)에 서버 번호표 + 내 모드 정의로 `ItemSet` 를 만들어 설치 — 최대 개수·내구도 막대·이름·툴팁·캐기 힘(예측)·먹기(32틱 자세·소리·입자)·칼 막기가 본다.
- 그림: `mc_item.model(이름, 텍스처 PNG)`(`mc_client_init` 에서) → 2단계와 같은 아틀라스 추가 레이어 길 + 정품 ItemModelGenerator(bgp: 앞뒤 판 + 픽셀 테두리)로 굽기.
  1인칭·3인칭·GUI 변환은 정품 모델에서 빌림 — 도구는 같은 종류 나무 도구(`wooden_pickaxe` …), 그 밖은 `apple`.

### 계획서와 달라진 점·정한 것
- 음식·도구는 정품 클래스 갈래로만 (도구 종류 4개, 괭이·활·갑옷·물약 효과 음식은 아직 — 필요하면 kind 를 더함).
- v5 아이템의 마법 부여는 안 됨(isrv info: 마법 부여 능력 0). 모루 수리는 durability > 0 이면 정품 규칙.
- 조합법은 서버 쪽만 해석, 클라 레시피 책·NEI 같은 것은 정품 1.8.9 에도 없음.

### 시험
- isrv `v5::item::tests` 5개(정의 읽기·정규 바이트·조합법 읽기·정품 기본 meta·도구 = 정품 도구 덤프 대조) + `v5::item_tests` 7개
  (해시 그대로·예제 번호/표/빼고 다시 넣기·조합(곡괭이·빵·모자람·정품 나무 곡괭이)·화로 끝까지 200틱·캐기 공식/떨굼/닳기/공격력·먹기·예제 훅·WAT 훅/트랩/훅 밖 -1).
- 클라 `v5_tests::v5_4단계_아이템_모드_클라`: 예제가 클라에 올라옴(그림 3)·등록 해시가 isrv 와 같음·접속 묶음에서 최대 개수/내구도/음식·클라에서 `mc_srv_item` 은 실패.
- 클라 `v5_items::tests` 2개: 생성 모델 면 수(정품 bgp 는 같은 줄 테두리를 한 조각으로 합침)·접속 묶음 조회/leave.
- 전체 (빌드 서버, unshare -rn): isrv `cargo test --release` 521 통과·1 실패(`mt_save::server_autosave_tick_900` — 저장 워커 시간 시험, 빌드 서버 부하 중 실패,
  따로 돌리면 2/2 통과, 이 레인 밖 파일) · 클라 `cargo test --release --bin mc189` 826 통과(한 번은 `v3_call_mod_roundtrip_and_errors`·`v3_call_cycle_is_blocked`
  가 부하 때 R5 로 실패, 다시 돌리면 통과 — v3 호출 예산 시험, 이 레인이 안 건드림) · mods-sdk 19 통과 · `tools/mods-check.sh items_basic.wasm` 통과.
- 미확인: 진짜 접속(봇 패킷 C08/C0E·헤드리스 클라)으로 조합 결과 칸·먹기·훅을 끝까지 돈 E2E 는 안 함 — 단위 시험은 같은 wasm 을 isrv 서버 구조체와 클라 호스트에 올려 본 것.
- 미확인(창): 인벤토리·핫바 그림, 손에 든 모양, 툴팁, 내구도 막대, 먹는 자세 — SHOTS-TODO 「mods v5 4단계」.

### 미확인·정품과 다른 점 (이 레인 밖, 안 고침)
- isrv 는 창작 모드에서도 먹기를 시작한다(정품 wn.j 는 disableDamage 면 거짓), 먹기 끝 random.burp 소리 없음, 클라는 canEat 를 안 본다.
- isrv 에 서버 쪽 칼 막기(피해 반감)가 없다 — 정품 칼·v5 칼 같음.
- 공격력 attribute 툴팁 줄(「+5 공격 피해」)은 정품 아이템에도 아직 안 그린다.

## 14. 5단계 구현 — 몹 (2026-11-07, claude/v5e)
### 어디에
- isrv: `server/isrv/src/v5/ent.rs`(정의 `EntDef`·묶음 `EntSet`·몹 상태 `V5Mob`·저장·운반 패킷·`spawn`/`summon_cmd`·훅 부르기),
  `v5/srvent.rs`(import 모듈 `mc_srv_ent`, feature `mods`), `v5/run.rs`(`mc_reg.entity_def`·`mc_ent_hook` export·`call_ent_hook`),
  `v5/mod.rs`(`Kind::Entity` 32000..32767·`Reg.ents`·해시 `ents-v5` 칸), `v5/srv.rs`(`V5.ents`, owner 표에 엔티티), `v5/logic.rs` `drain_pending`,
  `v5/ent_tests.rs`(단위), `tests/v5_ent.rs`(진짜 서버 + 봇).
- 정품 몹 코드에 끼운 v5 갈래 (모두 `---- mods v5 5단계 ----`, v5 몹이 없으면 지나가지 않음): `mob/kinds.rs`(`Kind::V5` — ALL 에는 없음),
  `mob/mod.rs`(`Extra::V5`·눈높이·크기·`mob::tick` 앞뒤 훅), `mob/living.rs`(attack_base → hurt 사건·정의 소리, on_death → death 사건, drop_few → 정의 drops,
  경험치·talk·living 소리·불 면역·despawn·죽음 메시지 이름), `mob/track.rs`(첫 추적 때 `gesshoku:ent` + S0E 78, 메타 = carrier_meta),
  `mob/store.rs`(태그 읽기·쓰기), `cmd_item.rs`(/summon 맨 앞), `server.rs`(스레드에 `ent::install`).
- 클라: `src/v5_ents.rs`(새 파일: 번호표 → 묶음, 모양 올리기, `gesshoku:ent` 짝, 그릴 배우), `src/mods/v5.rs`(`mc_ent.model`·`entity_def`·`mc_srv_ent` 트랩),
  `src/entity.rs`(거치대 78 + v5 짝이면 생물로: 보간·hurt/death 틱·팔다리, 등록 크기·눈높이, 그리기 갈래), `src/mod_anim_draw.rs` `push_body_red`,
  `src/pkt.rs`(채널·끊길 때 leave), `src/play.rs`(v5_enter 에서 enter).
- SDK: `mods-sdk/src/srvent.rs`(`mc_srv_ent` 감싸개·`ev`·`src`·`Hook`·`Info`), `mods-sdk/src/ent.rs`(`mc_ent.model`), `reg::entity_def`,
  `mc189_mod_v5!` 에 `ent_hook = 함수`, `res` 이름 규칙에 `.glb`·`.bbmodel`(클라 읽개는 이미 받던 것). `tools/mods-check.sh` 에 `mc_srv_ent`·`mc_ent` 표, 자원 `.bbmodel`·`.glb`·`.animation.json`.
- 예제: `mods-examples/mob_basic` — 몹 `puff` (모델·클립·텍스처 직접 만듦, 텍스처는 python 으로 칠함).

### 엔티티 정의 JSON (`mc_reg.entity_def`, 16 KiB 까지, `mc_common_init` 안)
| 칸 | 기본 (정품) | 뜻 |
|---|---|---|
| `name` | (필수) | `[a-z0-9_./]{1,64}`, 실제 이름 `모드id:name` |
| `width`·`height` | 0.6·1.8 (pk.<init> setSize) | 히트박스 0.1..4 · 0.1..8 — 서버 충돌·피격·클라 겨누기 모두 이 값 |
| `eye` | 높이×0.85 (pk.aS) | 눈높이 (시야·길찾기 시선·클라 이름표) |
| `health` | 20 (pr.aX maxHealth) | 1..1024 |
| `speed` | 0.7 (pr.aX movementSpeed) | 이동 속도 속성 — `nav_to` 의 speed 는 여기에 곱하는 배수 (정품 PathNavigate 와 같은 뜻) |
| `follow` | 16 (ps.aX followRange) | 길찾기 거리 |
| `kb_resist` | 0 | knockbackResistance 0..1 |
| `attack` | 2 (vv.aX attackDamage) | `mc_srv_ent.attack` 이 쓰는 값 (효과 포함, vv.r 과 같은 계산) |
| `xp` | 0 (ps.b_) | 죽을 때 경험치 |
| `living_sound`·`hurt_sound`·`death_sound` | ""·`game.neutral.hurt`·`game.neutral.die` (ps.z·pr.bo·pr.bp) | 정품 소리 이름, "" = 없음 |
| `talk_interval` | 80 (ps.w) | living 소리 간격 |
| `fire_immune`·`despawn` | false | pk.ab / ps.C canDespawn |
| `hanging` | false | (eng3) 걸이 전용 (정품 un EntityHanging): 산 것 아닌 엔티티 — 주먹·화살·폭발·번개·떨어지는 블록·공허에 한 번 맞으면 부서진다(`hurt` 훅이 없으면 엔진이 지우고 drops, 있으면 HURT 사건만 — 모드가 `remove` 로 부수거나 무시). 불·용암·물·낙하·포션·스스로 입는 피해는 안 받음, 화살이 안 꽂히고 불도 안 붙음, `death` 훅 없음. 주먹은 정품 wn.f → un.l(pk) 처럼 피해 0·허기·내구도 없음 |
| `drops` | `[]` | `{item, count: n 또는 [최소,최대], meta, chance}` 8줄까지 — item 은 `minecraft:이름` 또는 v5 블록·아이템 `모드id:이름`(4단계와 합친 뒤). 떨굴 때 이 세계 번호로 찾고, 없는 이름·모드가 빠진 자리표시 아이템은 건너뜀 |
| `hooks` | `[]` | `tick`·`hurt`·`death`·`spawn` |
- 정규 바이트(이름·크기·속성·소리·깃발·훅·드롭)가 등록 해시의 `ents-v5` 칸 — **엔티티가 있는 모드만** 그 칸이 붙는다. 1~3단계 모드 해시는 그대로
  (시험 `엔티티_없는_등록_해시는_그대로` 가 2단계 식을 따로 계산해 비교). 히트박스가 0.1 만 달라도 접속 때 끊긴다 (양쪽 같은 값).
- 번호표: `Kind::Entity` = 32000..32767 (블록 256..4095·아이템 4096..31999 다음). level.dat `Gesshoku.Registry` 에 같이 저장, 모드가 빠져도 자리표시.

### 운반 엔티티 — 보이지 않는 갑옷 거치대 (S0E 78)
- 프로토콜 47 의 S0F 몹 종류는 u8 이고 정품 클라는 모르는 번호면 엔티티를 만들지 않는다 → 모드 몹을 직접 보낼 수 없다. 정품 종류 하나를 빌린다.
- **갑옷 거치대(um, 물체 78)를 고른 까닭**: ① pr(EntityLivingBase) 이라 정품 클라에서 체력·hurt 메타·S19 상태 2/3·S12 속도·S18/S15~17 이동이 다 통한다
  ② 메타 0 깃발 0x20(보이지 않음)이면 정품 bjl RendererLivingEntity.a(renderModel) 가 `!ax()` 거짓이라 몸을 안 그린다 (관전자만 0.15 반투명 — 정품 규칙 그대로), 거치대 렌더러 big 의 갑옷·손 층은 장비가 없어 빈다 — 바닐라 클라에 이상한 몹이 안 보임
  ③ AI·소리가 클라에 없다 (um 은 bo/bp 를 안 덮어 pr 기본, 클라는 소리를 서버 S29 로만) ④ 정품 lh.c 가 거치대를 S0E(fk(pk, 78), 자료 0)로 보내므로 우리도 그대로.
  대안: 박쥐·은빛좀벌레(S0F, 보이는 몹이라 바닐라 클라에 이상한 모양), 아이템 엔티티(생물 아님 — 체력·피격 없음) → 거치대.
- 메타는 거치대(um.h)가 가진 칸만: pk 0~4 · pr 6~9 · um 10(=0). **ps 15(NoAI 바이트)는 안 보낸다** — 거치대는 15 를 Rotations(회전 목록)로 등록해 둬서
  바이트가 오면 정품 클라가 ClassCastException 으로 끊긴다. 0 깃발에 0x20 을 늘 세운다.
- 순서: 첫 추적 때 v5 확인(St::Ready)을 마친 플레이어에게만 S3F `gesshoku:ent` = eid i32be ‖ 번호 u16be ‖ 이름(u16be+utf8), **그다음** S0E.
  우리 클라는 S0E 가 올 때 이미 짝을 알고 있어 처음부터 거치대가 아니라 모드 몹으로 만든다(크기 = 등록 너비·높이, 다시 가운데 맞춤).
- 바닐라 클라(서버 전용 모드일 때만 들어올 수 있다)는 거치대만 받는다: 안 보이고, 겨누기 상자는 정품 거치대 0.5×1.975 (미확인 — 아래).

### 훅 (export `mc_ent_hook(ev, ent, eid, src, by, amount: f32) -> i32`, 선택)
| ev | 이름 | 정품 자리 | src / by / amount |
|---|---|---|---|
| 1 | tick | ps.bK updateEntityActionState 의 작업(tasks) 자리 | — |
| 2 | hurt | pr.a(ow, float) attackEntityFrom 이 참일 때 (무적 틱에 막힌 피해는 안 옴) | 원인 번호·때린 쪽 eid(-1)·피해 (갑옷 전) |
| 3 | death | pr.a(ow) onDeath (정의 drops 는 이미 떨굼) | 원인·때린 쪽 |
| 4 | spawn | `mc_srv_ent.spawn`·/summon 으로 세계에 처음 들어올 때 (저장에서 읽을 때는 안 옴) | — |
- `ent` = 이 모드가 `reg::entity_def` 로 받은 순번. 돌려준 값은 아직 안 본다. 원인 번호: 0 그 밖·1 플레이어·2 몹·3 화살·4 폭발·5 불·6 용암·7 익사·8 낙하·9 공허·10 마법·11 벽 낌.
- **부르는 때**: `mob::tick` 의 몹 틱 앞(`before_mobs`: 쌓인 spawn/hurt/death 사건 → tick 훅) · 몹 틱 뒤(`after_mobs`: 그 틱에 생긴 사건).
  hurt·death 는 isrv 몹 코드 한가운데(몹 목록을 빌린 채)에서 생기므로 그 자리에서 wasm 을 부르지 않고 몹의 `events` 에 쌓았다가(몹당 64 개까지) 부른다 —
  **알림**이지 막기가 아니다(피해를 취소·바꿀 수 없음, 미확인 아님: 정한 것). tick 훅 뒤 같은 틱에 isrv 가 길·이동·시선·점프·물리(moveEntityWithHeading)를 돌린다.
- 예산·트랩: 3단계 블록 훅과 같은 창·규칙(`call_ent_hook` 이 `call_hook` 과 같은 계산). 엔티티 훅 안에서 블록을 바꿔 깬 블록 훅은 줄에 세웠다가 끝난 뒤
  (`drain_pending`). 훅 안에서 다른 엔티티 훅은 부르지 않는다(`busy`). 내린 모드의 몹은 몸만 남아 정품 몹 코드(피해·물리·저장)로 산다.

### import `mc_srv_ent` (isrv 만 — 클라는 트랩. 훅·`mc_server_tick` 안에서만, 밖이면 -1)
움직이는 함수는 **이 모드가 등록한 살아 있는 몹**에만 된다(정품 몹·남의 모드 몹 -1). 읽기(`info`·`can_see` 대상)는 아무 엔티티.
도우미는 모두 isrv 몹 코드를 그대로 부른다 (정품 몹과 같은 코드, 다시 만들지 않음):
| 함수 | 정품 | 뜻 |
|---|---|---|
| `spawn(이름 ptr,len, x,y,z f64)->eid` | ps 생성자 + adm.d spawnEntityInWorld | 내 몹 하나 (yaw = rand×360, 청크가 올라와 있어야) |
| `remove(eid)` | pk.J setDead | 떨굼·경험치 없이 |
| `info(eid, ptr)` | — | 64바이트 LE: 종류(1 플레이어 2 몹 3 그 밖)·내 순번(-1)·x·y·z f64·yaw·pitch·체력·최대·너비·높이 f32·깃발(1 땅 2 물 4 살아 있음 8 크리에이티브/관전)·hurtTime |
| `nav_to(eid,x,y,z,speed)->1/0` · `nav_to_entity(eid,t,speed)` | sw.a tryMoveToXYZ / tryMoveToEntityLiving | 길찾기 (isrv `mob::path`) |
| `nav_stop` · `nav_idle` | sw.n clearPathEntity / sw.m noPath | |
| `move_to(eid,x,y,z,speed)` | qq.a EntityMoveHelper.setMoveTo | 길 없이 곧장 |
| `look_at(eid,x,y,z,dyaw,dpitch)` | qp.a EntityLookHelper.setLookPosition | |
| `jump(eid)` | qo.a EntityJumpHelper.setJumping | |
| `can_see(eid,t)` | ta.a EntitySenses.canSee (pr.t 캐시) | |
| `nearest_player(eid,range)` | adm.a(pk,double) | 살아 있는 서바이벌 플레이어만 (range<0 무한) |
| `target` · `set_target(eid,t)` | ps.u / ps.d(pr) | |
| `attack(eid,t)` | vv.r attackEntityAsMob | 정의 attack + 효과 — 거리 검사는 부르는 쪽(정품도 rl 이 본다) |
| `swing(eid)` | pr.bw 의 서버 쪽 | S0B 동작 0 |
| `data_get(eid,ptr,cap)->len` · `data_set(eid,ptr,len)` | — | 모드 바이트 4 KiB, 저장 D |
| `heal(eid,amount)` | pr.h heal | |
| `random_pos(eid,xz,y,ptr)->1/0` | tc.a(py,int,int) findRandomTarget | x·y·z f64 (EntityAIWander rz 가 쓰는 것) |

### 저장
- 청크 `Entities` 한 줄 `{id:"gesshoku:ent", E:"모드id:이름", D: 모드 바이트, …정품 생물 칸(Pos·Motion·Rotation·Health·HurtTime·DeathTime·UUID·Attributes 등 store::write 그대로)}`.
  읽을 때 번호는 **E(이름) → 이 세계 번호표**로 다시 찾는다 — 숫자는 저장하지 않으니 번호가 바뀔 일이 없다(번호표 자체가 고정).
- 모드가 빠진 세계: `is_live_tag` 가 거짓 → 몹으로 꺼내지 않고 청크 목록에 그대로 둔다(저장해도 남음). 모드를 다시 넣으면 살아난다.
  정품 서버는 EntityList 에 없는 id 라 읽을 때 건너뛴다(로그) — 정품 서버로 열면 사라진다 (블록 자리표시와 같은 한계).

### 클라 그리기
- 모양: `mc_ent.model(json)` (`mc_client_init` 안) — `{"entity","model":".bbmodel|.glb","texture":".png","clips"?:".animation.json","idle"?,"walk"?,"death"?,"scale"?}`.
  v4 mc_anim 읽개(`mods::anim::load`·`load_clips`)를 그대로 쓴다. 접속 끝(`v5_enter`)에 번호표와 짝지어 올린다.
- 거치대(78) + v5 짝이면 entity.rs 가 **생물로** 다룬다: 보간·hurtTime/deathTime·limbSwing(정품 pr.l 클라 쪽), 크기 = 등록 너비·높이, 눈높이 = 정의.
  그리기: idle·walk 를 limbSwingAmount(0..1) 로 섞음(우리 규칙), 맞으면 빨강(정품 RendererLivingEntity 의 hurt 색 — 정점 알파로 넘김, m3d 와 같은 방법),
  죽으면 death 클립, 없으면 정품 rotateCorpse(deathTime 으로 90° 옆으로 쓰러짐, sqrt 곡선).

### 예제 `mob_basic` (끝 기준 「몹 하나, 저장 왕복」)
- `puff`: 0.6×0.9, 체력 8, 속도 0.25, 공격 2, 경험치 3, 떨굼 슬라임볼 0..2·실 50%, 훅 tick·hurt·spawn.
- tick 훅이 정품 작업 둘을 옮김: **rl** EntityAIAttackOnCollide.e — 대상 보기(30,30), 보이면 4+rand(7) 틱마다 길 다시(거리² >1024 +10, >256 +5, 길 실패 +15),
  거리² ≤ (너비×2)²+대상 너비 이고 쿨다운 0 이면 20틱 쿨다운으로 공격 / **rz** EntityAIWander — 길이 없으면 1/120 로 tc.a(10,7) 자리로.
  대상 = 8칸 안 보이는 가장 가까운 서바이벌 플레이어(EntityAINearestAttackableTarget 쪽을 줄인 것).
- 모드 바이트 6: [0] 공격 쿨다운 · [1] 길 다시 찾기 틱 · [2..4] 맞은 횟수 · [4..6] 때린 횟수 — 저장 왕복 시험이 이 값을 본다.

### 계획서와 달라진 점·정한 것
- tick 훅은 정품 updateEntityActionState 의 작업 자리에 들어가지만 **모든 몹 틱 앞에 몰아서** 부른다(몹 목록을 빌린 채로 wasm 을 못 부름). 그래서 같은 틱 안
  몹끼리의 순서(정품: 몹마다 AI → 이동)가 「모든 모드 몹 AI → 모든 몹 이동」이 된다 — 다른 몹 위치를 보는 AI 는 한 몹 차이로 정품과 다를 수 있다.
- hurt·death 는 알림 (위). 정품 하위 클래스처럼 attackEntityFrom 을 덮어 피해를 바꾸는 길은 없다.
- AI 작업 목록(tasks·targetTasks)은 비어 있다 — 정품 작업 조각(rl·rz 등)을 import 로 열지 않고 도우미만 연다. 예제가 rl·rz 를 모드 쪽에서 옮겨 보인다.
- 떨굼은 정의 표뿐(약탈 looting 보너스·희귀 떨굼 없음, recentlyHit 무관하게 늘). v5 아이템 이름은 `block::item_by_name`(4단계가 v5 아이템까지 찾게 함)으로.
- 등록 해시: `blocks-v2` 뒤에 4단계 `items-v4`·`recipes-v4`(아이템 정의·조합법이 있을 때만), 그 뒤 `ents-v5`(엔티티가 있을 때만). 세 규칙이 따로 서므로 1~3단계 모드는 그대로, 아이템만 있는 모드는 4단계 해시 그대로.

### 시험 (모두 127.0.0.1)
빌드·시험은 빌드 서버(`nice -n 19`, MemoryMax=16G, `unshare -rn` 망 격리)에서 돌렸다. integ(4단계) 병합 뒤 결과:
- isrv `v5::ent_tests` 9 개 (정의 기본값·틀린 정의, 엔티티 없는 해시 그대로, 번호·훅·저장 왕복, 모드 빠지면 태그 남음, 운반 패킷, 트랩·무한루프 격리, 길찾기 도우미, 정품 떨굼, 모드 아이템 떨굼)
- isrv `tests/v5_ent.rs` 2 개 (포트 25970~25972): 진짜 서버+봇으로 summon→`gesshoku:ent`→S0E 78(S0F 아님)→C02 공격→S1A 상태 2→저장(D 맞은 횟수 1)→재시작 같은 번호→모드 빼면 태그 남음→다시 넣으면 살아남. 정품 봇은 거치대만 받고 메타 15·`gesshoku:ent` 없음, 안 끊김.
- isrv 전체 533 통과 / 0 실패 (39 묶음), SDK 19 통과, 클라 `--bin mc189` 827 통과 / 0 실패 (`v5_5단계_몹_모드_클라` 포함).
- 헤드리스 끝까지(빌드 서버 GTX 750, Vulkan): serve 예제 + `mob_basic.wasm` + `mc189 play --headless`. 클라 로그 「[v5] 엔티티 1 개 (모양 1 개)」·「gesshoku:ent 22 바이트 → 모드 몹」. 처음엔 몹이 안 그려졌다 — `Ent::invisible()` 이 운반 거치대의 0x20 을 그대로 읽어 그리기 고리에서 건너뜀. v5 로 매핑된 거치대는 0x20 을 무시하게 고친 뒤 보라 몹 윗부분이 보임. 지형(Roofed Forest)이 가려 전신 사진은 못 찍음 → SHOTS-TODO.
- 병합 전 한 번, 병렬 실행에서 `render::tests::end_sky_box_drawn_dark_and_overworld_not` 가 한 번 실패(혼자 돌리면 통과, 이 레인이 안 건드린 파일). 마지막 실행에선 통과.

### 미확인
- 바닐라 클라(서버 전용 모드)에서 겨누기·때리기 상자가 거치대 0.5×1.975 — 등록 히트박스와 다르다(서버 판정은 등록 값). 정품 클라 창으로 안 봄.
- 거치대 메타 15 를 빼면 정품 클라가 안 끊기는지는 정품 코드(um.h·pz 등록) 대조와 봇(프로토콜 수준)까지만 — 진짜 정품 1.8.9 클라로는 안 봄.
- 죽음 메시지 이름은 등록 이름(`mob_basic:puff`) 그대로 (번역 키 없음).
- EntityMob 쪽 규칙(평화로움이면 사라짐·빛 수준 스폰·자연 스폰) 없음 — 몹은 /summon·`spawn` 으로만 나온다.
- 클라 걷기 섞기 가중치(limbSwingAmount 그대로)는 우리 규칙, 빨강은 정점 알파로 넘김(m3d 와 같은 가정) — 창 확인 SHOTS-TODO 「mods v5 5단계」.
- 탈것·끈·이름표 붙이기·모드 몹끼리 밀기 세부 미확인.
- 모드 몹을 진짜로 투명하게 할 길이 없다 (운반 거치대는 늘 0x20, 우리 클라는 v5 거치대의 0x20 을 무시). 투명 물약 효과는 미확인.
- 우리 클라에서 모드 몹 전신이 제대로 그려지는지(모양·텍스처·걷기·빨강)는 헤드리스에서 윗부분만 봄 — 전신은 미확인.

## 16. 크리에이티브 탭·소환 알 (2026-11-15, ctab)
포지에서 모드를 넣으면 크리에이티브 창에 그 모드 탭이 생기듯, isrv 가 v5 모드 등록으로 탭을 만들어 보낸다. 클라 쪽 탭·◀ ▶ 쪽 그리기(`src/content/tabs.rs`·`src/inventory.rs`)는 v3 때 이미 있었고, 빠져 있던 것은 **isrv 가 TabDefs 를 안 보낸 것**이었다.

### 어디에
- isrv `server/isrv/src/v5/ctab.rs`(새 파일: 탭 나누기 JSON·탭 만들기·TabDefs 바이트·보내기), `v5/srv.rs`(세계 열 때 `V5.tabs` 만들기, Ready 직후 보내기, C17 `gesshoku:content` 삼킴),
  `v5/mod.rs`(`Reg.tabs`·`add_tab`, `REG_IMPORTS` 에 `creative_tab`), `v5/run.rs`(import), `v5/ent.rs`(`egg`·`display`), `spawn_egg.rs`·`dispenser.rs`(모드 몹 알).
- 클라 `src/mods/v5.rs`(import — 검사·보관만), `src/v5_ents.rs` `egg`, `src/item.rs`(알 색·이름), `src/inventory.rs`(시험용 조회 3개), `src/play.rs` `--test ctab`.
- SDK `mods-sdk/src/reg.rs` `creative_tab`, `tools/mods-check.sh`. 예제 RTM: 탭 `RTM`(아이콘 전동차, 레일 몸 블록 숨김), 차체 `egg: false`(열차는 레일에 전동차 아이템으로만 — RTM train_tick 이 아이템 밖에서 생긴 차를 바로 지운다). 알 시험은 mob_basic(자동 탭, 기본 색 puff 알).

### 보내는 것
- 세계를 열 때 클라에 보일 모드(`side` ≠ server)마다: 블록 → (블록 번호, 0) · 아이템 → (번호, 0) · 엔티티 → 소환 알 (383, 엔티티 번호). 등록 순서 그대로, meta 0 만(정품 getSubBlocks 기본).
- 접속 확인(Ready) 바로 뒤 S3F `REGISTER gesshoku:content` → `gesshoku:content` 0x02 TabDefs (첫 것 mode 1 = 전부 바꿈, 30000 바이트 넘으면 mode 0 으로 이어 보냄). 탭 64·탭당 2048 한도(클라와 같음).
- 모드를 켜고 끄면(싱글은 세계를 다시 엶) 새 접속마다 새 표. 접속이 끊기면 클라가 스스로 비운다. 클라가 REGISTER 에 답해 보내는 콘텐츠 Hello 는 isrv 가 받고 버린다.
- `ctab::resend_all` 은 실행 중 모드 상태가 바뀔 때 쓰려고 두었지만 지금 부르는 곳은 없다 (isrv 에 실행 중 모드 켜기·끄기가 없다. 트랩으로 내린 모드도 아이템은 그대로 남아 탭도 그대로).

### 탭 나누기 `mc_reg.creative_tab(json) -> 순번` (`mc_common_init` 안에서만, 밖은 -1, 모드당 16개, 16 KiB)
| 칸 | 기본 | 뜻 |
|---|---|---|
| `id` | (필수) | `[a-z0-9_./]{1,64}`, 실제 탭 id `모드id:id` (자동 탭 id 는 `모드id`) |
| `title` | 매니페스트 `name` | 1..64 글자 |
| `icon` | 탭 첫 칸 | 이름 하나 |
| `items` | 없음 = 이 모드에서 다른 탭이 안 가져간 나머지 전부 | 이름 목록 — 이 모드 이름·`모드id:이름`(다른 모드 것도)·`minecraft:이름`, 엔티티 이름이면 그 알 |
| `hide` | `[]` | `items` 가 없을 때 뺄 이름 (기술 블록) |
- 한 번도 안 부르면 자동 탭 하나. 등록 해시에 **안 들어간다** (보이기만 — 시험 `탭은_등록_해시를_안_바꾼다`). 못 찾는 이름은 그 칸만 버리고 isrv 로그.

### 소환 알
- 정품 aax(ItemMonsterPlacer) 와 같은 자리: spawn_egg 383 + 손상값 = **이 세계 엔티티 번호**(32000..32767, 번호표로 고정). 새 아이템 번호를 안 써서 등록 해시·번호표가 그대로다.
- `entity_def` 새 칸 (둘 다 해시 밖): `egg` = 없음/true(이름 FNV 해시로 고른 두 색) · `false`(알 없음 — 정품 거인·용·위더처럼 탭에도 안 나옴) · `[바탕, 점]`(0xRRGGBB 정수 또는 `"#rrggbb"`), `display` = 보이는 이름(기본 등록 이름).
- 클라 그리기: 이름 = 정품 aax.a(zx) 처럼 「스폰」(item.monsterPlacer, meta 0 줄) + " " + `display`, 색 = aax.a(zx, int) 처럼 pass 0 바탕·1 점.
- 쓰기(isrv `spawn_egg.rs`, 정품 aax.a onItemUse 대조): 누른 면 너머 칸 가운데 (윗면 + 울타리·네더 울타리면 y+0.5) 에 `v5::ent::spawn`(yaw = rand×360, spawn 훅),
  이름 붙은 알이면 CustomName, **크리에이티브가 아니면 하나 줄임**. 몹 스포너에 쓰면 아무것도 안 함(정품 스포너는 모드 몹을 못 만듦 — 정품은 pm.b 이름을 적는 자리). 디스펜서도 같은 갈래.
- 정품 aax 의 허공 우클릭(물 위 소환, onItemRightClick)은 isrv 에 정품 알부터 없다 — 모드 알도 없음.

### C10 (크리에이티브 칸)
- isrv `server.rs` 0x10 은 이미 정품 lm.a 대로 **크리에이티브만** 받고, `block::item` 이 v5 블록·아이템 번호를 안다 — 고칠 것 없었다. 소환 알은 정품 383 이라 그대로 통과.
  시험 `tests/v5_ctab.rs`(RTM + mob_basic) 가 진짜 서버에서 모드 아이템 C10 → `/clear` 성공, 알 C10 → C08 소환, 서바이벌 C10 무시·알 하나 줄어듦을 본다.

### 미확인·정품과 다른 점
- 정품 lm.a 의 itemDropThreshold(창 밖 버리기 200 한도)는 isrv 에 없다 (이 레인 전부터).
- RTM 원본의 크리에이티브 탭 구성(탭 이름·숨김)은 원본과 대조하지 않았다 — 레일 몸 블록을 숨긴 것은 우리 판단.
- RTM 원본에 열차 알이 있는지는 원본과 대조하지 않았다 (없다고 보고 `egg: false`).

## 17. 모드 번호와 1.12 정품 아이템 번호 겹침 (2026-11-15, modid)
### 증상
1.12.2 로 접속하면 크리에이티브 「RTM」「RTM 철도」 탭의 모드 블록 칸이 후렴과·튀긴 후렴과·비트 수프·드래곤 숨결·분광 화살·물약 화살·잔류형 물약·방패·겉날개·불사의 토템·셜커 껍데기… 로 보였다.

### 원인 (코드 확인)
- isrv `v5/block.rs` `VANILLA_ITEMS = [(256, 431), (2256, 2267)]` — 블록 번호가 **1.8.9 정품 아이템까지만** 건너뛰어 v5 블록이 **432** 부터 붙었다(`v5/table.rs` `assign`).
- 블록 아이템 id = 블록 번호라서 v5 블록 아이템 432..=453 이 1.12 정품 아이템(aip 등록 432 chorus_fruit … 453 knowledge_book, `data/items1122.json`)과 같은 번호.
- 1.12 길은 둘 다 정품 표를 먼저 본다: 클라 `src/item.rs` `model_name`·`display_name`·`color` 가 `ver::v1122::items/names` 를 v5 보다 먼저, isrv `block::item` 도 `v1122::item::row` 를 v5 보다 먼저 (주석에 「겹치므로 먼저 본다」).
- v5 아이템(4096..)·엔티티(32000..)는 정품과 안 겹친다. v5 블록 칸 자체(256..)도 1.12 정품 블록(0..255)과 안 겹친다 — 겹친 건 **블록 아이템 번호**뿐.

### 고친 것
- (가) `VANILLA_ITEMS = [(256, 511), (2256, 2267)]`, `FIRST_FREE = 512`. 모드 id 힌트(`id_hint`)도 같은 검사라 432..511 힌트는 무시된다.
- 옛 세계 옮기기 (`v5/table.rs`): `Table::from_level` 이 읽은 번호표에서 지금 규칙으로 블록 번호가 못 되는 블록(옛 432..511)을 가장 작은 빈 번호로 옮기고
  `level.dat` `Gesshoku.Moved { "432": 512, … }` 에 남긴다(지우지 않음). isrv `World.v5_moved` → `Chunk::from_nbt_v5` 가 청크를 읽을 때 옛 번호 칸을 새 번호로 바꾸고 그 청크를 dirty 로 둬 다음 저장에 새 번호로 쓴다.
  옛 번호는 다시는 블록 번호가 안 되므로 여러 번 읽어도 같다. 아이템 스택·피스톤(`blockId`)·떨어지는 블록(`Block`)은 **이름**으로 저장돼 옮길 게 없다.
- (나) 클라 방어 `ver::v1122::items::v5_owned`: 지금 서버의 v5 블록 번호면 1.12 표(`def`·`display_name`·`color`)를 건너뛴다 — 아직 옛 isrv 를 쓰는 서버에 붙어도 모드 그림이 나온다(그 서버에선 같은 번호의 정품 1.12 아이템이 모드 블록으로 보인다 — 서버를 고쳐야 풀림).

### 번호 범위 표 (모드 번호 = 세계 번호표, 숫자 id 버전 공통)
| 범위 | 쓰임 |
|---|---|
| 0..=197 / 0..=255 | 정품 블록 (1.8.9 / 1.12.2 — 198..255 는 1.12 의 관측기·셜커 상자·콘크리트 등). v5 안 씀 |
| 256..=453 | 정품 아이템 (1.7.10 ..=422, 1.8.9 ..=431, 1.12.2 ..=453). v5 블록 안 씀 |
| 454..=511 | 여유 (v5 블록 안 씀) |
| **512..=4095** (2256..=2267 빼고) | **v5 블록** (= 그 블록 아이템 번호). 1.12 청크 팔레트 전역 13비트(4096 블록 × 메타 16)에 들어감 |
| 2256..=2267 | 정품 음반 |
| **4096..=31999** | **v5 아이템** |
| **32000..=32767** | **v5 엔티티** (알은 383 + 손상값) |

### 1.13 ~ 1.16.5 를 붙일 때 (1.16.5 는 content1165 에서 함 — 아래 「1.16.5 콘텐츠」)
1.13 평탄화부터 블록·아이템에 숫자 id·메타가 없다(블록 상태 id·아이템 프로토콜 id 는 판마다 다른 등록 순서). 그때는 세계 번호표(이름→내부 번호)를 그대로 두고,
그 버전 길이 **접속마다 내부 번호 → 그 판 프로토콜 id 표를 따로 만들어** 보낸다(정품 등록 끝 뒤에 모드 이름을 이어 붙이는 포지 방식). 내부 번호가 정품 숫자 id 와 안 겹치는 것은 1.12.2 까지의 문제이고, 1.13+ 에서는 겹침이 생길 수 없다.

### 1.16.5 지금 상태 (2026-11-26, v1165fix)
- 접속 절차는 1.16.5 와이어로도 된다: isrv `v1165::wire` 가 S3F `REGISTER`↔pk `minecraft:register`, C17↔sm 의 namespaced 채널(`gesshoku:*`)을 본문 그대로 옮기고,
  클라 `ver::v1165::proto` 도 받은 `minecraft:register`/`minecraft:brand` 를 1.8 이름으로, 보내는 `REGISTER` 를 `minecraft:register` 로 바꾼다.
  고치기 전에는 양쪽 다 이 채널을 버려 Hello·REGISTER 답이 안 가고 청크를 잡은 채(`holds_chunks`) 10초 뒤 「이 서버는 月蝕 클라가 필요합니다」로 끊겼다.
- **콘텐츠 모드(블록·아이템·엔티티·조합법·탭을 등록한 모드)는 1.16.5 에서 아직 못 쓴다**: 와이어에 v5 번호 → 1.16 상태·아이템·엔티티 번호 표가 없어
  `v1165::tables::state16` 이 모드 블록을 공기(0)로, `item16` 이 모드 아이템을 None 으로 보낸다(서버 속에선 그대로라 부딪힘·캐기가 어긋난다).
  그래서 싱글 1.16.5 세계는 `v5.content = off`(src/single_rust.rs options)로 열어 isrv 가 콘텐츠 모드와 그것을 requires 하는 모드를 올리지 않고(`Runner::drop_content`),
  들어갈 때 채팅으로 「1.16.5 세계에서는 콘텐츠 모드 N개(…)가 꺼집니다」를 보인다. 콘텐츠 없는 v5 모드(gesshoku:net 만 쓰는 것 등)는 그대로 켜진다.
  번호표는 그대로 두므로 그 세계에 저장된 모드 블록은 「없는 블록」 자리표시로 남는다. 전용 1.16.5 서버는 끄지 않고 시작 로그에 경고만 (`v5.content=off` 로 끌 수 있음).

### 1.16.5 콘텐츠 (2026-11-26, content1165 — docs/ko/spec/content1165.md)
- v1165fix 의 「싱글 1.16.5 콘텐츠 모드 끔+알림」과 전용 서버 경고는 걷어냈다. 1.16.5 와이어는 v5 번호를 **정품 번호 끝 뒤**로 옮긴다
  (`server/isrv/src/v1165/v5map.rs`, 서버·클라 같은 셈): 블록 상태 17112 + (raw − 4096), 블록 레지스트리 763 + (id − 256), 아이템 976 + (번호 − 256)(알은 엔티티 번호).
- 1.16.5 세계의 번호 범위: 블록 **1024..3072**(클라 엔진의 1.16 새 블록 256..926 · 서버 확장 3072.. 피함), 아이템 **..29999**(클라 1.16 새 아이템 30000..). 옛 번호는 `Moved` 로 옮기고, `Moved` 는 이제 어느 버전으로 열어도 지킨다.
- `v5.content = off` 는 관리자 선택으로 남음(자동으로 켜는 곳 없음).

### 시험
- 단위: `v5::block` 번호 검사, `v5::table` `번호_고정과_자리표시`(512/513/514)·`힌트와_종류_바뀜`(440 힌트 무시)·`옛_세계_번호_옮기기`(432→512·433→513, Moved 왕복·두 번 안 옮김).
- 통합 `tests/v5.rs` `옛_규칙_세계의_432번_블록은_512로_옮겨진다`: 옛 번호표(432)+청크 432 칸 → 서버 열기 → Hello 512·봇이 받은 청크 512·level.dat Moved·저장 청크 512.
- isrv lib 616/624 (병렬), 실패 8 개 중 한 줄씩 다시 돌리면 `램프는_정품_램프와_같은_지연으로_켜지고_꺼진다` 하나만 남고 이것은 고치기 전 merge1112 에서도 실패(이 수정과 무관).
  통합 v5_ctab 11·v5 7·v1122 1, 클라 `v1122` 37 통과.
- 헤드리스 (rtm + mob_basic, `play --single … --test ctab` / `--test ctab12`, 960x540): 1.12.2·1.8.9·1.7.10 「RTM」 탭 44 개가 모두 같은 모드 이름·번호(519.., 4164..),
  1.12.2 「RTM 철도」 79 개(마커 512.., 레일 4096..). 1.12 정품 탭(`ctab12` — 싱글에서도 /gamemode 1, 432..453 줄 출력): 모드 켬·모드 끔·**Paper 1.12.2 정품 서버** 세 경우
  분광 화살·물약 화살·투척/잔류형 물약·드래곤의 숨결·방패·불사의 토템 108 줄이 글자까지 같고, 방패 C10 → 핫바·왼손.
  빌드 서버 GTX750(1GB)은 RTM 그림을 더한 뒤 wgpu Out of Memory 라 개발 PC에서 빌드 서버 빌드 바이너리로 헤드리스(창 없음) 촬영.

### 미확인·한계
- 고치기 전에 **1.12 isrv** 로 저장한 세계에서 432..453 번 모드 블록 아이템 스택은 isrv `block::item` 이 정품 1.12 줄을 먼저 봐서 `minecraft:shield` 등 **정품 이름으로 저장됐을 수 있다** — 진짜 방패와 구별할 수 없어 옮기지 않는다.
- 모드가 자기 저장소(v6 store 등)에 블록 **번호**를 직접 적어 뒀다면 옮겨지지 않는다(모드는 이름으로 번호를 묻는 게 약속).
