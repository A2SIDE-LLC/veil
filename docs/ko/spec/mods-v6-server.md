# mods v6 레인 D — 서버 쪽 접근 (자료·사건·모드 패킷)

브랜치 `claude/v6d`. 묶음: `server` (`mc_srv_data`·`mc_srv_event`·`mc_net` 서버 쪽), 클라 쪽 `mc_net` = `net`.
같은 wasm 이 클라·isrv 양쪽에서 돌 수 있고, 서버 쪽 export 는 `mc_server_init`·`mc_server_event`·`mc_net_recv` 다
(클라 v1~v4 `mc_event(u32,u32,u32)` 와 이름이 겹치지 않게). 공용 파일 수정은 `---- mods v6 서버 ----` 로 표시했다.

## 1. `mc_srv_data` — 서버 상태 읽기·쓰기 (묶음 `server`, isrv 만)

`mc_srv_block`(3단계)·`mc_srv_ent`(5단계)와 같은 규칙: **훅·`mc_server_tick`·`mc_server_event` 안에서만** 서버를 본다.
밖에서 부르면 실패 값(-1/false/None). 클라에서 부르면 링크는 되지만 부르는 순간 그 모드만 내려간다(트랩).
등록류(`cmd_register`·`ench_register`)만 `mc_server_init` 에서도 된다.

쓰기는 정품 코드를 다시 만들지 않고 **정품 길**을 부른다:
피해 = `tick::hurt_ex`/`living::hurt_mob` (정품 `pr.a(ow,float)` attackEntityFrom),
순간이동 = `/tp` (`CommandTeleport`), 엔티티·타일 NBT 합치기 = `/entitydata`·`/blockdata`,
효과 = `/effect`, 장비 = `/replaceitem`, 시간·날씨·게임 규칙·스폰·점수·op·xp = 그 정품 명령을 **콘솔(op 4)**로.
아이템·타일·엔티티 자료는 **이진 NBT (루트 이름 "")** 바이트다 — 아이템은 `zx.b(dn)` writeToNBT 모양
`{id:"minecraft:…" 또는 "모드id:…", Count, Damage, tag}`.

| import | 서명 | 뜻 |
|---|---|---|
| `block` | `(x,y,z)->i32` | state = `id<<4|meta`, 안 읽힌 칸 -1 |
| `set_block` | `(x,y,z,state,notify)->i32` | 정품 `adm.a(cj,alz,3)` setBlockState — notify 면 이웃 갱신·S23 |
| `tile_get` | `(x,y,z,ptr,cap)->i32` | 타일 NBT (전체 길이, 없으면 -1) |
| `tile_merge` | `(x,y,z,ptr,len)->i32` | `/blockdata` — 키를 덮어쓴다 |
| `near` | `(x,y,z,r,mask,ptr,cap)->i32` | 반지름 r(≤512) 안 eid, 가까운 순(≤256). mask 1 플레이어 2 몹 4 그 밖 |
| `info` | `(eid,ptr)->i32` | 96바이트 표 (kind·flags·좌표·속도·yaw/pitch·체력·크기·hurt_time·fire) |
| `type_name` | `(eid,ptr,cap)->i32` | 정품 `EntityList` 이름, v5 몹은 `모드id:이름` |
| `nbt_get` / `nbt_merge` | `(eid,…)` | `writeToNBT` / `/entitydata` (플레이어는 정품처럼 거절) |
| `spawn` | `(np,nl,x,y,z,tp,tl)->i32` | `/summon 이름 x y z {nbt}` — 새 eid(0 = 실패) |
| `remove` | `(eid)->i32` | `setDead` (플레이어 안 됨) |
| `teleport` | `(eid,x,y,z,yaw,pitch)->i32` | `/tp` |
| `motion` | `(eid,mx,my,mz)->i32` | `setVelocity` (플레이어 S12) |
| `damage` | `(eid,amount,src,by)->i32` | 정품 `attackEntityFrom` — 1 = 들어감. src 는 `mc_srv_ent` 와 같은 번호, by = 때린 eid(-1) |
| `heal` | `(eid,amount)->i32` | 최대 체력까지 |
| `effect` | `(eid,id,secs,amp,hide)->i32` | `/effect` (secs 0 = 지우기) |
| `set_name` | `(eid,ptr,len)->i32` | 이름표 (빈 글 = 지우기) |
| `equip_get`/`equip_set` | `(eid,slot,…)` | 장비 0 손 1 발 2 다리 3 가슴 4 머리, 빈칸 = 빈 NBT |
| `players` | `(ptr,cap)->i32` | 이 차원 플레이어 eid |
| `name`/`by_name` | … | 이름 ↔ eid |
| `player` | `(eid,ptr)->i32` | 48바이트: 체력·food·saturation·level·xp_bar·xp_total·gamemode·held·op(-1 아님)·dim |
| `slot_get`/`slot_set` | `(eid,slot,…)` | 창 0 칸 1..44, **-1 = 든 칸** |
| `xp_add` / `food` / `gamemode` | … | `/xp` · food/saturation · `/gamemode` |
| `chat` / `actionbar` / `title` / `title_times` | … | S02 JSON (eid -1 = 모두) · S02 action 2 · S45 · S45 times |
| `score` / `team` | … | `/scoreboard players set|add` · `teams join|leave` |
| `op_level` / `op_set` | … | op 단계(-1 = 아님) · `/op`·`/deop` |
| `pdata_get`/`pdata_set` | `(eid,…)` | `playerdata` NBT 의 `Gesshoku.<모드id>` (≤16 KiB, 저장 왕복) |
| `ench_register` | `(ptr,len,max)->i32` | 모드 마법 부여 (넘기는 이름에 모드 id 없이 — isrv 가 `모드id:` 를 붙인다) |
| `ench_add`/`ench_level` | `(eid,slot,ptr,len[,lvl])` | 정품 `zx.a(aci,int)` / 모드 이름은 `tag.Gesshoku.Ench` + 빈 `ench` 목록(반짝임). v5 아이템 포함, 슬롯 -1 = 든 칸 |
| `time`/`time_set`/`weather`/`gamerule`/`gamerule_set` | … | 세계 시각·날씨(0 맑음 1 비 2 천둥)·게임 규칙 |
| `spawn_get`/`spawn_set` | … | 월드 스폰 (정품 `/setworldspawn`) |
| `explode` | `(x,y,z,power,grief)->i32` | `adm.e` newExplosion (주인 없음) |
| `sound`/`particle` | … | S29 (eid -1 = 근처 모두) · S2A |
| `cmd_register` | `(ptr,len,perm)->i32` | `/이름` (perm = op 단계 0..4). 정품 명령 이름은 못 가린다 |
| `exec` | `(ptr,len,op,cap)->i32` | 정품 명령 하나를 콘솔로, 출력(성공/실패)까지 |

## 2. `mc_srv_event` — 사건 버스 (묶음 `server`, isrv 만)

`subscribe(kind, phases, priority)`(phases = PRE 1 | POST 2) → isrv 가 정품 코드 자리마다
`mc_server_event(kind, phase)->i32` 를 부른다. 안에서 `get(ptr,cap)`(사건 바이트 2회 호출: 먼저 전체 길이)으로 읽고,
PRE 에서 `cancel`·`set_num`·`set_data`·`set_list`·`suggest`. 돌려준 1 = 막기. 막을 수 없는 종류·단계에서 `cancel` 은 -1.

사건 바이트(LE): `u16 kind · u8 phase · u8 flags(1 막을 수 있음, 2 막힘) · u16 n · u16 0 · f64×n · u32 len+data · u32 count+(i32 x,y,z)×count`.

| kind | 이름 | nums | 고칠 수 있음 | 막기 = 정품 거절 |
|---|---|---|---|---|
| 1 | JOIN | eid, data=이름 | — (POST 만) | — |
| 2 | QUIT | eid, data=이름 | — (POST 만) | — |
| 3 | CHAT | eid, data=글 | data | 안 퍼뜨림 |
| 4 | COMMAND | eid, data=줄(`/` 없이) | — | 정품·모드 명령 모두 안 함 |
| 5 | MOVE | eid, fx,fy,fz, tx,ty,tz, yaw, pitch | — | S08 되돌림 (정품 「moved too quickly」) |
| 6 | INTERACT_BLOCK | eid,x,y,z,face,id,count,damage,든 칸 | — | 우클릭 동작 없음 |
| 7 | INTERACT_ENTITY | eid,target,action(0 쓰기 1 때리기 2 쓰기-자리) | — | 아무 일 없음 |
| 8 | BLOCK_BREAK | eid,x,y,z,state | — | 정품 `lg.b` tryHarvestBlock false: 블록 그대로·안 떨굼·S23(+타일 S35) |
| 9 | BLOCK_PLACE | eid,x,y,z,state, dx,dy,dz | — | 놓기 취소 + 그 칸 S23·손 S2F |
| 10 | ENTITY_DAMAGE | eid, 1 플레이어/2 몹, src, by, amount(, POST 에 맞은 뒤 체력) | amount(4) | `attackEntityFrom` false (피해·넉백·소리 없음) |
| 11 | ENTITY_DEATH | eid,1/2,x,y,z, data=종류 | — (POST 만) | — |
| 12 | ENTITY_SPAWN | eid,x,y,z, data=종류 | — | 그 몹이 세계에 안 들어감 |
| 13 | ITEM_USE | eid,든 칸,id,count,damage | — | 든 칸 S2F |
| 14 | ITEM_DROP | eid,id,count,damage,통째(1) | — | 든 칸 S2F |
| 15 | ITEM_PICKUP | eid,아이템 eid,id,count,damage | — | 안 줍음 |
| 16 | INV_CLICK | eid,window,slot,button,mode,action | — | S32 false + 창 전체 다시 (정품 불일치 길) |
| 17 | CHUNK_LOAD | cx,cz, 새로 만듦(1) | — (POST 만) | — |
| 18 | CHUNK_POPULATE | cx,cz | — (POST 만, 꾸미기 뒤) | — |
| 19 | TICK_START | 틱 | — (POST 만) | — |
| 20 | TICK_END | 틱 | — (POST 만) | — |
| 21 | PROJECTILE_HIT | 화살 eid, 쏜 eid, 맞은 eid(-1), bx,by,bz, 1 엔티티/2 블록 | — | 맞힘 없음 |
| 22 | EXPLOSION | 주인 eid, x,y,z, size, grief | grief(5), list | 폭발 전체 없음 (피해·소리·S27) |
| 23 | CMD_RUN | eid, 내 명령 번호, data=인수 | — (이 모드에만) | — |
| 24 | CMD_COMPLETE | eid, 내 명령 번호, data=친 줄 | `suggest` | — |
| 25 | NET_RECV | eid, data=바이트 | — (이 모드에만) | — |

`EXPLOSION.list` 는 부술 칸 목록이고 `set_list` 는 **원래 목록의 부분집합**만 남긴다(grief 0 과 달리 엔티티 피해·소리는 그대로).

### 순서·겹침·예산 (결정적)

- 순서: **priority 오름차순 → 모드 id 사전순 → 등록 순번**. 파일 이름·로드 순서와 무관하다.
- 막힌 사건도 뒤 구독자에게 계속 간다(`cancelled` 깃발). 뒤에서 `cancel(false)` 로 풀 수 있고 **마지막 상태**가 정한다(Bukkit 규칙).
  POST 는 막을 수 없다(`cancel` = -1).
- 모드 호출(훅·틱·사건) **안에서 생긴 사건은 그 자리에서 부르지 않는다**: PRE 는 건너뛰고 POST 만 줄에 세웠다가
  바깥 호출이 끝난 뒤 순서대로 준다(재진입 없음, 줄 상한 `PENDING_MAX = 1024`).
- 예산: v5 규칙 그대로 모드당 틱 창 2 ms + 트랩·epoch 넘김은 그 모드만 내림. 여기에 **종류마다 모드당 틱 상한**
  (`kind_cap_us`): MOVE 500 µs, CHUNK_LOAD·CHUNK_POPULATE·INV_CLICK·ITEM_PICKUP·PROJECTILE_HIT 1000 µs, 그 밖은 0(틱 창만).
  상한을 넘긴 종류는 그 틱 남은 동안 그 모드에 안 간다(`ev_skipped`).
- 이동은 정품 `PlayerMoveEvent` 식으로 **1/256 칸² 또는 10° 넘게 움직였을 때만** 사건을 만든다(가만히 서 있는 클라가 틱을 굶기지 못한다).

### 막은 사건이 남기는 상태 (정품 거절과 같게)

부수기 → 블록 그대로·아이템 안 떨굼·S23(+S35) · 놓기 → S23·손 S2F · 떨구기/쓰기 → 든 칸 S2F ·
이동 → S08 되돌림 · 피해 → false · 창 클릭 → S32 false+전체 다시 · 투사체 → 맞힘 없음 ·
폭발 → 아무 일 없음(칸 목록만 줄이면 폭발은 일어남) · 줍기 → 안 줍음 · 스폰 → 세계에 안 들어감.

## 3. `mc_net` — 같은 모드의 클라 쪽 ⇄ 서버 쪽 (채널 `gesshoku:net`)

한 통 = `u8 모드 id 길이 ‖ 모드 id ‖ 바이트`. 한 통 ≤ `NET_MAX = 32000` 바이트 (C17 정품 32767 한도에서 머리 뺌).

- **서버 → 클라**: `send_to(eid, ptr, len)` (`eid -1` = v5 확인을 마친 이 차원 모든 플레이어). 플레이어·모드마다
  한 틱 16 통·256 KiB 까지, 넘치면 버림. 상대는 v5 접속(`St::Ready`)을 마친 月蝕 클라만.
- **클라 → 서버**: C17 `gesshoku:net` → 서버가 모드 id 로 찾아 `NET_RECV` 사건. 플레이어·모드마다 한 틱 8 통·64 KiB.
- **클라 쪽**: `mc_net.send(ptr,len)` 은 v5 접속 Done 뒤에만 열리고(`NET_OPEN`), 1 초 20 통. 받으면 export `mc_net_recv(ptr,len)`.
- 서버 사건 쪽은 `event` 함수의 `kind::NET_RECV`, 클라 쪽은 매크로 `net_recv = 함수`.

## 4. SDK (`mods-sdk`)

새 모듈 `srvdata`·`srvevent`(kind 표·`Event::decode`)·`net`. `mc189_mod_v5!` 끝에 선택 인수:

```rust
mc189_mod_v5!(id = "…", …, common = common,
    server_init = init,     // isrv 만 한 번 — 구독·명령·마법 부여 등록
    event = on_event,       // fn(&srvevent::Event) -> bool (true = 막기)
    net_recv = on_packet);  // 클라: fn(&[u8])
```

`mc_server_init` 는 `mc_common_init` 바로 뒤에 isrv 만 부른다(클라에서는 export 만 있고 안 불림).

## 5. 예제 `mods-examples/srv_showcase`

- `/home`·`/home set` — 모드 명령 등록·탭 완성(`/home s` → `set`)·`player_data`(f64 x,y,z)·정품 `/tp`.
- 지역 TNT — 월드 스폰 ±24 칸 안 `PrimedTnt` 폭발의 칸 목록을 `set_list` 로 비운다(폭발·엔티티 피해·소리는 정품).
- 흡혈 검 `srv_showcase:leech_blade` — v5 아이템 + 모드 마법 부여 `srv_showcase:lifesteal`(최대 3).
  `ENTITY_DAMAGE` POST 에서 때린 쪽이 든 검 단계×피해 25%를 `heal_entity`. 든 검이 흡혈 검이면 2단계를 붙인다.
- `/ping` — 서버 `send_to` "ping:N" → 클라 `net_recv` 가 "pong:N" → 서버 `NET_RECV` 가 채팅으로 왕복 보고.

## 6. 시험

- isrv 단위 `v5::v6_tests` 9 개: 순서(priority→모드 id), 막기/풀기·POST 취소 -1, 막은 부수기(S23 한 번·블록 그대로),
  폭발 막기/칸 줄이기, 트랩·종류 상한, 모드 명령·탭 완성·권한, mc_net 왕복·한도, pdata 저장 왕복, 구독 없음.
- 클라 `mods::v6_tests` 5 개: NET_OPEN 전 -1, 20통/초·모드 id 머리, gesshoku:net → mc_net_recv,
  서버 전용 import 트랩(mc_srv_data·mc_srv_event·mc_net.send_to), 같은 모드에서 send 는 진짜.
- E2E `server/isrv/tests/v6_server.rs` 4 개 (진짜 isrv + 47 프로토콜 봇, 25960~25963): /home 저장·이동,
  지역 TNT 안/밖(불 점화 80틱), 흡혈 검 회복+NBT, 모드 패킷 왕복.
- 전체: isrv 423 lib + 모든 통합 (green), 클라 832 (+5 ignored), SDK 0/5 ignored, `tools/mods-check.sh` 통과.
  v1~v5 등록 해시는 v5 시험 전체 통과로 그대로임을 확인.

## 7. 묶음·정책 (v6a 와 연결)

- 묶음 이름: 서버 쪽 `server` (`mc_srv_data`·`mc_srv_event`·`mc_net.send_to`), 클라 쪽 `mc_net` = `net`.
- ---- modgroups (11-26) ---- `v6::MODULES` 에 셋 다 `server` 로 넣었다 (클라 `mc_net.send` 도 — 묶음 `net` 은 바깥 네트워크 `mc_http` 자리이고 LEGACY 밖이라 groups 없는 옛 모드가 링크 거부된다). 이제 이 셋을 쓰면 「쓰는 것」 에 server, 자동 승인 아님(사람 심사).
- 클라 링커는 서버 전용 import 를 **트랩**으로 채운다. 실제 정책 검사(승인·allow-all·해시 목록·기능별 허용)는
  v6a(`mc_v6`/정책) 병합 뒤 이 묶음 이름으로 붙여야 한다 — 이 레인에서는 링크 거부·트랩까지만 했다.

## 8. 미확인

- 크리에이티브 부수기를 모드가 막았을 때 S23 이 두 번(도우미 + 원래 코드) 가는 것을 정품 1.8.9 클라로 실측하지 않았다
  (중복 S23 은 같은 값이라 해롭지 않을 것으로 보나 미확인).
- 폭발 원인 종류 이름 `Bed` 는 정품 `EntityList` 이름이 아니라 자체 이름이다(PrimedTnt·MinecartTNT·Fireball·WitherSkull·
  EnderCrystal 은 정품 이름).
- `exec` 출력 평문 변환(`cmd_tr::plain`)이 모든 정품 메시지에서 맞는지는 명령마다 확인하지 않았다.
- `tile_get` 은 타일 NBT 를 정품 `writeToNBT` 모양으로 주지만, 타일 종류에 따라 정품과 칸 이름이 다른지는 전수 확인하지 않았다.
- `near` 반지름 512·256 개 상한은 ABI 결정값(정품 Bukkit getNearbyEntities 와 같은 값이라는 근거는 없음).
- 정책(v6a) 실제 거부 코드와의 연결은 미확인 — 위 §7.
