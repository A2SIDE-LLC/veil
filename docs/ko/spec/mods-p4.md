# P4 모드 사이 전송 규약 (판 1)

v6 큰 모드 표 1·2·3·4·7·9·22의 공통 전송 및 정보 조회를 위한 규약이다. 정품에는 없는 기능이며 등록된 모드 블록에만 적용한다. 정품 호퍼·상자·레드스톤·기본 게임 동작은 바꾸지 않는다. 기계 GUI·케이블 모양(P6)·액체 그리기(P8)는 범위 밖이다.

## 호출과 판정 위치

v3 `mc_call`/`call_mod`는 콜백 뒤 티켓으로 처리하는 읽기 전용 경로를 유지한다. P4는 승인된 별도 동기 경로를 사용한다. 이유는 생산자가 같은 호출 안에서 accepted를 받아 남은 에너지를 보존해야 하기 때문이다.

- 양쪽 호스트 import: `mc_p4.p4_call(kind:i32, ptr:i32, len:i32, out:i32, capacity:i32) -> i32`. 결과는 답 길이 또는 아래 음수 오류. 입력과 출력은 각각 최대 16384바이트. 출력 capacity는 16384 이상이어야 하며 전체 출력 영역을 호출 전에 검사한다. 부족한 버퍼로 커밋한 뒤 재시도해서 중복 전송되는 일을 막는다.
- 제공자 export: `mc_p4(kind:i32, ptr:i32, len:i32) -> i64`. low32=답 포인터, high32=답 길이. 호스트가 즉시 복사한다. `u64::MAX`는 제공자 오류. 입력은 기존 `mc_alloc`으로 확보한다.
- `mc_p4.is_server() -> i32`: isrv=1, 클라=0. 같은 wasm·SDK·제공자를 양쪽에서 사용한다.
- 실제 전송 판정과 저장은 isrv에서만 한다. 클라는 stored/capacity/slots와 simulate만 허용하고 실제 offer/extract/insert는 -5를 반환한다. 클라 조회는 `mc_client_te`로 받은 사본이다. 원격 서버에 전송 요청을 보내거나 서버 상태를 바꾸는 경로가 아니다.
- 서버 훅의 `mc_srv_block` 환경을 대상 제공자에게 일시적으로 전달한다. 기존 Runner를 서버에서 떼는 구조를 유지한다. provider에서 `te_get/te_set/te_sync`를 그대로 사용할 수 있다.

블록 소유권: 좌표의 로드된 raw 블록 상태 >>4 → v5 번호표/BlockDef → 등록 이름 `mod_id:name` → 현재 살아 있는 해당 모드의 export. isrv에서는 `V5.owner`에도 등록돼 있어야 한다. 없는 청크·정품 블록·빠진 모드·제공자 없는 모드는 -2다. SDK 에너지는 이 경우 accepted=0, 아이템 insert는 입력 스택 그대로, extract는 빈 스택, slots는 0으로 바꾼다. 바닐라 컨테이너를 암묵적으로 연결하지 않는다.

## 재귀·수명·한도

호스트가 호출자부터 센 사슬 길이는 최대 8개 모드다. 이미 사슬에 있는 모드 및 자기 자신으로의 호출은 거부한다. 같은 모드의 다른 블록도 wasm 재진입을 피하기 위해 직접 자기 저장소 로직으로 처리해야 한다. SDK 호출 깊이를 믿지 않고 호스트에서 센다. 각 바깥 콜백 범위는 64회 및 경과 20ms 한도, 대상 wasm 호출은 epoch 6틱 한도다. 바깥 기존 v5 틱 예산도 적용된다.

중개 주소표는 한 호스트 콜백 범위에서만 존재한다. 모드 벡터를 이동하지 않고 현재 호출자의 Store만 빌린 채 대상에 진입한다. 서로 다른 Store를 중개하고 현재 사슬의 Store는 다시 빌리지 않는다. 범위가 끝나면 주소표를 비워 종료된 스코프를 다시 사용할 수 없다. 중개 코드는 두 호스트 공통 `server/isrv/src/p4_runtime.rs`에 있다.

오류: -1 잘못된 kind/페이로드/버퍼, -2 주인/제공자 없음, -3 깊이 초과, -4 순환/자기 호출, -5 클라 실제 쓰기 금지, -6 제공자 트랩/잘못된 답, -7 호출 예산 초과. 없는 주인 외의 오류는 SDK `Result`로 유지한다. 트랩 난 모드의 임의 부작용을 되돌리는 분산 트랜잭션 규약은 아니다. 제공자는 실패 전에 쓰지 않고, 성공 결과와 쓰기가 일치하도록 구현해야 한다.

## 이름과 바이트

`kind`는 v3 함수 이름에 대응하는 고정 번호다. 판 1의 번호와 길이는 바꾸지 않으며 이후 확장은 새 번호를 사용한다. 좌표·수량·길이와 반환 정수는 모두 LE. 단, NBT 본문은 정품 BE 그대로다.

공통 target 13바이트: `x:i32 · y:i32 · z:i32 · side:u8`. 면은 정품 EnumFacing(`re/src/cq.java:9`~14)을 대조한 down=0, up=1, north=2, south=3, west=4, east=5. 이 번호는 **대상 블록의 면**이다. 다른 값은 거부한다. simulate는 정확히 0 또는 1.

| kind | 이름 | 요청 | 답 |
|---|---|---|---|
| 1 | energy.offer | target · amount:u64 · simulate:u8 (22B) | accepted:u64 (8B) |
| 2 | energy.extract | 위와 같음 | extracted:u64 |
| 3 | energy.stored | target | stored:u64 |
| 4 | energy.capacity | target | capacity:u64 |
| 5 | item.insert | target · simulate:u8 · P4Stack | 남은 P4Stack |
| 6 | item.extract | target · slot:u32 · max:u8 · simulate:u8 (19B) | 꺼낸 P4Stack |
| 7 | item.slots | target | 면에 노출된 논리 슬롯 수:u32 |
| 8 | fluid.fill | P8 이후 | P8 이후 |
| 9 | fluid.drain | P8 이후 | P8 이후 |

에너지 단위는 **EK(월식 에너지 단위)** 하나다. 외부 모드의 EU/RF와 호환 비율을 암시하지 않기 위해 독립된 이름을 쓴다. u64 비음수 정수이며 분수·음수는 없다. offer는 남은 용량과 입력량 중 작은 값, extract는 저장량과 요청량 중 작은 값 이하를 반환한다. 자동 단위 변환은 없다. 마나 등 별도 자원의 의미상 교환 여부는 해당 모드가 결정한다.

액체 양 단위는 **mB**, 1000mB=한 양동이로 예약한다. fluid.fill/drain 이름과 번호만 고정하며 현재 호스트는 실행을 거부한다. 액체 ID·태그·탱크 및 반환 바이트는 P8 이후 확정한다.

### P4Stack

기존 SDK ItemV2/container::Stack은 바꾸지 않는다. id/count/damage 의미를 재사용하되 P4에서는 원본 NBT를 추가한다:

`id:i16 · count:u8 · damage:i16 · nbt_len:u32 · nbt[nbt_len]` (최소 9바이트).

- id는 0..32767, count는 0..127. 빈 스택은 id=0,count=0,damage=0,nbt_len=0 한 가지. id/count 중 하나만 0이면 거부한다.
- NBT 없음은 길이 0. 있을 때는 비압축 named TAG_Compound: type=10, 이름 u16BE+modified UTF-8, 본문, TAG_End. 정품 `dn`(Compound)·`du`(List)·`dx`(CompressedStreamTools)의 DataInput/DataOutput 형식을 대조했다. gzip/zlib로 다시 감싸지 않는다.
- NBT 최대 16352바이트, 깊이 64, 판 1.8.9 태그 종류 0..11. 길이·끝·배열/리스트 수를 검사하며 뒤에 남는 바이트도 거부한다. 문자열 인코딩 바이트는 변환하지 않고 그대로 보존한다. 태그 이름 순서와 인첸트·이름·모드 데이터가 손실되지 않는다.
- 아이템의 실제 최대 스택 수·면별 슬롯은 제공자가 `ItemSlots::limit`·슬롯 매핑으로 결정한다. 기본은 64, 최대 127. 같은 id/damage/NBT인 스택만 합친다. 이 규약이 바닐라의 허용 개수를 늘리지 않는다.

## SDK 제공과 소비

`mods-sdk/src/p4.rs`는 `EnergyStorage`와 `ItemSlots` trait, `p4_provider!(factory)`를 제공한다. 제공자 타입이 두 trait를 구현하고 필요 없는 trait는 빈 기본 구현으로 두면 된다. 매크로가 `mc_p4`를 export하며 이 export가 함수 등록이다. 별도 전역 함수 목록은 없다. factory는 매 호출의 저장소 어댑터를 만든다. 상태 자체는 타일이나 모드 저장소에 둔다.

`EnergyStorage`의 조회는 &self, 쓰기는 set_energy에만 모인다. `ItemSlots`도 get/limit/can_extract와 set_item을 분리한다. simulate는 모든 쓰기 메서드를 건너뛰어 값·저장·동기화가 변하지 않는다. 제공자의 조회 메서드 역시 부작용이 없어야 한다. 호스트가 임의 wasm 코드를 롤백하지는 않는다.

소비 함수는 `energy::offer(pos,side,n)`, `offer_simulated`, `extract`, `stored`, `capacity`, `item::insert/extract/slots`. 원시 `call`도 있다. 직렬화·상수·검사는 `p4/wire.rs` 한 소스를 SDK와 두 호스트가 공유한다.

## 예제와 승인

- `p4_generator:generator`: 놓으면 매 1틱 예약. 틱당 10 EK 생산해 동쪽 이웃의 West 면에 offer. 수락되지 않은 양은 자신의 타일 D에 보존한다.
- `p4_battery:battery`: 용량 1000 EK. 서버 타일 D를 변경하고 K를 te_sync. 클라는 좌표별 사본을 유지하고 HUD로 저장량을 표시한다. 같은 EnergyStorage 구현이 is_server 분기로 서버 D와 클라 사본을 조회한다.

새 권한 비트는 필요 없다. `mc_p4`는 `content` 그룹으로 등록하며 사람 심사 대상이다. 서버 타일 접근은 기존 `server`, HUD는 `base`도 선언한다. 예제 매니페스트는 세 그룹을 모두 선언한다. 정적 검사 도구에도 같은 매핑과 시그니처를 추가한다. 첫 승인 목록·키·AUTO_GROUPS·원격 기본 정책은 바꾸지 않는다. 모드 해시가 바뀌므로 원격에서 쓸 때는 기존 승인 또는 서버 Hello/정책 절차를 거친다.

시험 결과와 재현 명령은 [mods-p4.md](mods-p4.md)에 기록한다.
