# mods v6 레인 B — 모드 블록 컨테이너 창 · 모드 저장소 · 공용 아이템 핸들러

브랜치 `claude/v6b` (integ 39842eb 에서). 공유 파일 수정은 `---- mods v6 컨테이너 ----` 표시.
새 import 모듈 두 개: `mc_container` (그룹 `container`, 서버 전용) · `mc_store` (그룹 `store`, 서버·클라 둘 다). 모듈 → 그룹 매핑은 레인 A 몫.

## 1. 한눈에

| 무엇 | 어디 |
|---|---|
| 정의 JSON `inventory` (칸 규칙·면·진행값·훅·GUI) | `server/isrv/src/v5/inv.rs` (서버·클라 같은 코드) |
| 타일 (`TKind::V5`, 청크와 같이 저장) | `server/isrv/src/container/tiles.rs` |
| 창 열기·클릭·쉬프트·드래그·닫기 (정품 패킷) | `server/isrv/src/container/mod.rs` (`open_v5`, `Kind::V5`, `St::Pad`) |
| 호퍼 (정품 alj + ot ISidedInventory) | `server/isrv/src/hopper.rs` |
| `mc_container` · `mc_store` import, `mc_container_hook` 부르기 | `server/isrv/src/v5/container.rs`, `run.rs` |
| 저장소 파일 | `server/isrv/src/v5/store.rs` |
| 클라 창 (`gesshoku:win` + S2D) | `src/v6_container.rs`, `src/inventory.rs` (`Screen::V5`, `CKind::V5`, `Kind::V5/Pad`) |
| 클라 `mc_store`, `mc_container` 트랩, `mc_container_draw` | `src/mods/v5.rs` (`link_store`), `src/mods/host.rs` (`v5_container_draw`) |
| SDK | `mods-sdk/src/container.rs`, `mods-sdk/src/store.rs`, `mc189_mod_v5!` 의 `container_hook =` · `container_draw =` |
| 예제 | `mods-examples/moon_furnace` (달빛 화로) |

## 2. 정의 JSON

블록 정의(`reg::block_def`)에 `inventory` 를 더한다. `inventory` 가 있으면 정규 바이트 끝에 `inv-v6` + 정의가 붙어 **등록 해시가 바뀐다**. 없으면 v1~v5 모드 해시가 그대로다 (시험 `인벤토리가_없으면_정규_바이트가_그대로`).
블록에 `"tile": true` 가 필요하다 (모드 상태 바이트 `te_get/te_set` 와 같은 타일 줄에 `Items` 가 들어간다).

```json
"inventory": {
  "slots": 3,                 // 1..54
  "title": "달빛 화로",        // ≤32자, 비면 블록 이름. 이름 붙인 블록(CustomName)이면 그것
  "rules": [                  // 칸마다 (빠지면 기본: any · 64 · 꺼내기 됨)
    {"accept": "smeltable"},  // any | none(=output) | fuel | smeltable | ["minecraft:coal", "모드id:이름", ...]
    {"accept": "fuel", "extract": false},
    {"accept": "none", "max": 64}
  ],
  "faces": {"up": [0], "down": [2, 1], "side": [1]},  // ISidedInventory.getSlotsForFace. 키: down up north south west east side. 없으면 모든 면 모든 칸
  "props": 4,                 // 창 진행값 수 (S31), ≤32
  "hooks": ["tick", "changed", "open", "close"],
  "comparator": true,         // 정품 Container.calcRedstoneFromInventory
  "drop_on_break": true,      // 기본 true (InventoryHelper.dropInventoryItems)
  "gui": {                    // 우리 클라만 (바닐라 클라는 정품 상자 창으로 본다)
    "width": 176, "height": 166,          // 기본 높이 114 + 줄×18
    "background": "moon_furnace_gui.png", // 모드 자원 묶음 PNG, 비면 자동 틀
    "tex_w": 256, "tex_h": 256,
    "slots": [[56,17],[56,53],[116,35]],  // 비면 상자 배치
    "bars": [{"prop":2, "max_prop":3, "x":79, "y":34, "w":24, "h":17, "dir":"right", "u":176, "v":14},
             {"prop":0, "max_prop":1, "x":56, "y":36, "w":14, "h":14, "dir":"up", "u":176, "v":0}],
    "texts": [{"prop": 0, "x": 8, "y": 70, "argb": 4210752, "text": "남은 불 %d"}],
    // ---- sbwengine ---- (선택, 없으면 정규 바이트·등록 해시 그대로)
    "player": [8, 84],                    // 가방 3×9 왼쪽 위 칸 (핫바는 +58). 기본 (8, 높이−83)
    "images": [{"tex": "inv.png", "x": 0, "y": 76, "w": 176, "h": 90, "u": 0, "v": 0, "tex_w": 256, "tex_h": 256}],  // 배경 다음 덧그림 ≤8
    "inventory_label": true               // 「인벤토리」 글 (가방 y−11). false = 안 그림
  }
}
```

- (sbwengine) `"cols": c, "rows": r` (c ≤ 17, r ≤ 6) 를 `slots` 대신 쓰면 칸 = c·r, 기본 배치는 c 열 격자, 9 열이 아니면 가방은 가운데. 블록 정의는 그래도 54 칸까지 — 54 넘는 것은 엔티티 상자 `ent_open_def`(102 까지, docs/ko/spec/sbwengine.md §10).

- 막대 `u,v` 가 있으면 배경 그림의 그 자리를 잘라 그린다(정품 GuiFurnace drawTexturedModalRect). 없으면 `fill` 색 사각형. 길이 = 값·길이/최대 (최대 = `max_prop` 진행값 또는 `max`).
- 모드 칸 수가 9 의 배수가 아니면 창은 올림한 칸 수의 `minecraft:chest` 이고, 나머지는 **잠긴 빈칸**(`St::Pad`: 항상 비었고 놓을 수 없다). 우리 클라는 화면 밖에 둬 안 보인다. 바닐라 클라에서는 빈 상자 칸으로 보이고 넣으려 해도 서버가 되돌린다.

## 3. 정품 대조 (1:1)

| 정품 | 우리 |
|---|---|
| xi Container.slotClick / mergeItemStack / canAddItemToSlot | 기존 `container::click` 그대로 — V5 는 `valid`·`limit` 만 칸 규칙 |
| xo ContainerChest.transferStackInSlot | 규칙이 모두 기본인 정의(`chest_like`)의 쉬프트 클릭: 모드 칸 → 가방 뒤에서부터, 가방 → 모드 칸 앞에서부터 |
| xu ContainerFurnace.transferStackInSlot | 그 밖: 결과(none) 칸 → 가방 뒤에서부터 · 다른 모드 칸 → 가방 앞에서부터 · 가방 → 받는 첫 칸과 같은 규칙인 칸들 (구울 것 → 입력, 연료(alh.c, 빈 양동이 제외) → 연료), 없으면 가방 ↔ 핫바. 개수가 그대로면 실패 |
| xt SlotFurnaceFuel.isItemValid / getItemStackLimit | `fuel` = alh.c(탈 시간 > 0) 또는 빈 양동이, 빈 양동이는 1 개 |
| xv SlotFurnaceOutput.isItemValid | `none` = 놓기 안 됨 |
| ot ISidedInventory getSlotsForFace / canInsertItem / canExtractItem | `faces` · `accepts` · `extract` (호퍼·`mc_container.insert/extract`) |
| alj TileEntityHopper (insert/pull, 쿨다운 8) | 기존 hopper.rs 에 V5 대상 추가. 칸 최대가 64 보다 작으면 넘는 몫은 안 넣는다 (yg.a getSlotStackLimit, og.q_ getInventoryStackLimit) |
| alh TileEntityFurnace update/canSmelt/smeltItem | 호스트가 아니라 **예제 모드**가 옮김 (굽는 시간만 100) |
| BlockFurnace/BlockChest.breakBlock | `drop_on_break` 면 부술 때 내용물을 떨군다 (한 번만) |
| lf.a(og) displayGUIChest + S2D/S30/S31 | `open_v5` 가 정품 상자 창으로 연다. 진행값은 정품 화로처럼 바뀐 것만 S31 |
| Container.calcRedstoneFromInventory | `comparator: true` 면 비교기 값 |

## 4. 서버 훅·API

`mc_container_hook(ev, blk, x, y, z, a, b) -> i32` (SDK `container_hook = fn(&Hook) -> i32`). 정의 `hooks` 에 적은 것만 온다.

| ev | 언제 | a | b |
|---|---|---|---|
| 1 OPEN | 플레이어가 창을 연 뒤 | eid | 창 번호 |
| 2 CLOSE | 닫은 뒤 (C0D·접속 끊김) | eid | 창 번호 |
| 3 CHANGED | 칸이 바뀐 뒤 (클릭·호퍼·다른 모드). 자기 `set` 은 안 온다 | 칸 | 0 클릭 · 1 그 밖 |
| 4 TICK | 틱마다 (정품 ITickable — 타일이 있는 청크가 돌 때) | 0 | 0 |

**미뤄진 알림**: CHANGED 는 바꾼 그 자리에서 부르지 않고 클릭 처리 끝·컨테이너 틱 끝에 모아 부른다 (모드 호출 안에서 또 모드를 부르지 않게). 정품 setInventorySlotContents 처럼 같은 호출 안에서 되돌릴 수는 없다.

`mc_container` (서버 전용, 클라에서 부르면 트랩):

| 함수 | 뜻 |
|---|---|
| `size(x,y,z)` | 칸 수 (아무 인벤토리 — 상자·화로·호퍼·모드), 없으면 -1 |
| `get(x,y,z,slot,out8)` | 8바이트: id i16le · 개수 u8 · 플래그 u8(1=태그 있음) · 손상값 i16le · 0 0. 빈칸 id -1 |
| `set(x,y,z,slot,id,count,damage)` | **자기 모드 블록만**. id -1 = 비우기. 알림 안 옴 |
| `prop(x,y,z,k,v)` / `prop_get` | 창 진행값 (자기 블록만 쓰기). 연 플레이어에게 S31 |
| `viewers(x,y,z)` | 연 플레이어 수 |
| `insert(x,y,z,face,id,count,damage,simulate)` | 넣은 개수 (호퍼 규칙: 면 칸·받는 아이템·칸 최대) |
| `extract(x,y,z,face,max,simulate,out8)` | 꺼낸 것 (꺼내기 되는 칸 앞에서부터, 태그 있는 아이템은 건너뜀) |
| `transfer(x1,y1,z1,f1,x2,y2,z2,f2,max)` | 옮긴 개수 (태그 보존) |
| `smelt(id,damage,out8)` / `fuel(id,damage)` / `max_stack(id)` | 정품 abo FurnaceRecipes / alh.b getItemBurnTime / 아이템 최대 |

face: 0 아래 1 위 2 북 3 남 4 서 5 동, -1 = 면 없음(모든 칸).

## 5. 공용 아이템 전달 약속 (모드끼리)

다른 모드의 기계와 아이템을 주고받을 때는 **그 모드 API 를 부르지 않고 호스트 핸들러 `mc_container.insert/extract/transfer` 를 쓴다**. 호스트가 대상이 정품 블록이든 어느 모드 블록이든 같은 규칙(정품 IInventory·ISidedInventory: 면 칸·받는 아이템·꺼내기 됨·칸 최대)을 적용하므로:

1. 받는 쪽 모드는 정의 JSON(`rules`·`faces`)만 바르게 쓰면 된다 — 코드가 필요 없다.
2. 주는 쪽은 `simulate=1` 로 먼저 물어보고 진짜로 옮긴다. `transfer` 는 한 번에 해 준다(태그 보존).
3. 남의 칸을 직접 `set` 할 수 없다 (자기 블록만). 바뀌면 받는 모드는 CHANGED(b=1) 를 받는다.
4. 면은 **받는 블록 쪽 면**이다 (호퍼가 위에서 넣으면 face 1).

시험 `다른_모드가_공용_핸들러로_옮긴다` 가 WAT 파이프 모드로 이 약속을 본다.

## 6. 저장소 `mc_store`

| | 서버 (isrv) | 클라 |
|---|---|---|
| 범위 | 세계마다 모드마다 | 이 컴퓨터에서 모드마다 |
| 파일 | `<세계>/gesshoku-store/<모드id>.kv` | 모드 폴더(기본 `~/.config/mc189rs/mods`)의 `<모드id>.kv` — 모드 wasm 옆 |
| 쓰는 때 | 세계 저장(save_all) | 모드 설정 저장 때 |

한도 (같은 코드 `v5/store.rs`): 키 1..128 바이트, 값 ≤256 KiB, 모드 하나 합 ≤4 MiB, 키 ≤16384 개. 넘으면 -1 이고 아무것도 안 바뀐다. 임시 파일 → 이름 바꾸기로 쓴다. 깨진 파일은 `.kv.bad` 로 옮기고 빈 저장소로 시작.
모드 파일 칸(`mc_srv.file_*`)과 폴더가 달라 모드가 저장소 파일을 직접 덮어쓸 수 없다.

함수: `get(k,kl,out,cap)` → 값 길이(-1 없음, cap 보다 길면 앞부분만) · `set(k,kl,v,vl)` · `del(k,kl)` · `keys(prefix,pl,out,cap)` (u16le 길이 + 키 이어 붙임) · `used()` · `quota()`.

## 7. 클라 창

1. 서버가 `gesshoku:win` (창 번호 u8 · x,y,z i32be · 블록 이름 u16be+utf8) 을 보낸 바로 뒤 S2D `minecraft:chest` 를 연다 (v5 접속 절차를 마친 클라에게만).
2. 클라는 창 번호·칸 수가 맞고 블록 정의에 `inventory` 가 있으면 `Screen::V5`. 아니면 정품 상자 창.
3. 칸 판정(`valid`·`limit`·쉬프트 계획)은 서버와 같은 `v5::inv` 코드 — 예측이 서버와 같다. 서버가 S2F/S30 으로 고치는 것도 그대로.
4. 그리기: 배경 PNG → 막대 → 모드 `mc_container_draw(blk,x,y,z,left,top,mx,my)` (그 안에서 `hud_*` 만) → 칸 아이템 → 제목 (8,6)·「인벤토리」 (8, h-94) → 글.

## 8. 시험

- `server/isrv/src/v5/inv.rs` 단위: 정의 읽기·기본값·틀린 정의·쉬프트 계획이 정품 xo/xu 와 같은지. → 4 개 통과.
- `server/isrv/src/v5/store.rs`: 한도·파일 왕복·깨진 파일. → 1 개 통과.
- `server/isrv/src/v5/container_tests.rs` → 3 개 통과:
  - `호퍼로_넣고_굽고_빼고_저장_왕복` — 위·옆 호퍼가 광석·석탄을 넣고, 아래 호퍼가 결과를 상자로 뺀다. 정품 화로와 같은 불 시간(1600)·meta·비교기 0→3·저장 왕복·부수면 한 번만 떨굼·`mc_store` 개수.
  - `다른_모드가_공용_핸들러로_옮긴다` — §5.
  - `인벤토리가_없으면_정규_바이트가_그대로`.
- `server/isrv/tests/v6_container.rs` (진짜 서버 + 봇) → 1 개 통과: 놓기 → 우클릭 → `gesshoku:win` + S2D 9칸 → C0E 클릭으로 연료 → `/setblock` 호퍼에 클릭으로 광석 → 결과 주괴 2 · S31 진행값 · 서버 껐다 켜기 → 내용물·불 시간 남음 → 결과 칸 쉬프트 클릭 → 핫바 8.
- 클라 `src/inventory.rs` 시험 `v6_모드_블록_창`: `gesshoku:win` + S2D → `Screen::V5`, 잠긴 빈칸에 못 놓음, 쉬프트 클릭 예측. → 통과.
- 클라 `src/mods/v5_tests.rs` `v6_클라_저장소_mc_store_파일_왕복`: wasm import 로 `set·get·del·keys` → 호스트 Drop 때 `<모드폴더>/<id>.kv` 로 저장 → 파일에서 다시 읽기. 또 `v5_로드_규칙` 에서 `mc_container` 클라 트랩·`mc_store` 없는 이름 거부. → 통과.
- 전체: isrv `cargo test --release --no-fail-fast` **541 통과 / 0 실패 / 4 무시** (40 묶음), 클라 `cargo test --release --bin mc189` **829 통과 / 0 실패 / 5 무시** (부하 때 시간 예산 시험 둘이 흔들려 `--test-threads=4` 로 돌렸다), mods-sdk 19 통과, `tools/mods-check.sh moon_furnace.wasm` 통과.

## 9. 미확인·정품과 다른 점

- **화면은 미확인** — SHOTS-TODO.md `mods v6 달빛 화로 창`. 배경 PNG 가 v5 모드 자원 묶음에서 읽히는지도 화면으로만 확인 가능하다. (코드 경로·시험은 통과)
- CHANGED 훅은 미뤄진 알림 (§4).
- 연료 칸 `extract:false` — 정품 화로는 아래 면에서 빈 양동이만 꺼낼 수 있는데(alh.b(int, zx, cq)), 규칙이 칸 단위라 그 예외는 없다.
- 막대 길이는 `값·길이/최대` 하나뿐 — 정품 불꽃은 `값·13/최대 + 1` 줄을 그려 1 줄 다르다.
- 결과 칸에서 꺼낼 때 정품 화로 경험치(xv.c)는 없다.
- 모드의 canSmelt 가 쓰는 최대 개수는 호스트 `max_stack` (정품 zx.c()).
- 바뀐 칸 표(`V5_CHANGED`)가 차원별로 나뉘지 않는다 — 다른 차원의 같은 좌표가 같은 틱에 바뀌면 알림이 섞일 수 있다 (미확인, 실제로는 거의 없음).
- `insert/extract(simulate=1)` 도 비교기 갱신 표시를 남긴다 (값은 그대로라 다시 계산만 한 번 더).
- 클라 `limit` 은 칸 최대만 본다 (빈 양동이 1 개는 서버가 고친다).
- 모듈 → 그룹(`container`, `store`) 권한 매핑은 레인 A 가 붙인다 (이 레인은 이름만 정함). 지금은 링커가 이름·시그니처만 보고, 권한 검사는 레인 A 의 정책 계층 몫이다.
- 실물 바닐라 1.8.9 클라로 같은 서버에 붙는 것은 미확인 (S2D `minecraft:chest`·S30/S2F/S31 은 기존 상자 창과 같은 경로라 코드상 같다).
- **이번에 확인한 것**: isrv 541·클라 828·sdk 19 통과, 진짜 서버+봇 e2e(호퍼 넣기·굽기·빼기·저장 왕복·쉬프트), 모드끼리 `mc_container` 전달, `mc_store` 세계 파일·클라 파일, 등록 해시 불변.
