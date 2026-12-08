# 저장

모드가 값을 저장하는 곳이 넷이다. 크기와 주인이 다르다.

| 무엇을 | 어디에 | 함수 |
|---|---|---|
| 사용자 설정 (글자 값 하나 1 KiB 이하) | 모드 폴더 `<id>.json` | `config::get`·`config::set` |
| 바이트 덩어리 (세계 전체 상태, 퀘스트·점수판·디스크) | 키-값 저장소 | `store::get`·`set`·`del`·`keys` |
| 플레이어 한 명의 모드 자료 (서버) | 플레이어 데이터 `Gesshoku.<모드id>` | `srvdata::player_data`·`set_player_data` (16 KiB) |
| 몹 하나의 모드 바이트 / 기계 블록의 바이트 | 몹·타일 NBT 줄 | `srvent::data_get/data_set`, `srvblock::te_get/te_set` |

## 설정: `config`

값은 문자열이다. 읽을 때 파싱하고, 없으면 기본값을 둔다. 저장은 호스트가 종료·모드 끄기·다시 불러오기 때 한다. 설정 화면과 같이 쓰는 모양은 [settings.md](settings.md).

## 키-값 저장소: `store`

`groups` 에 `"store"` 가 있어야 한다. 키는 바이트열 1..128 바이트, 값은 256 KiB, 합 4 MiB, 키 16384개까지다. 넘는 쓰기는 `Err` 이고 아무것도 안 바뀐다.

- **서버(isrv)에서 부르면 세계마다** 저장된다 (`<세계>/gesshoku-store/<모드id>.kv`, 세계를 저장할 때 같이).
- **클라에서 부르면 이 컴퓨터에서 모드마다** `<모드 폴더>/<모드id>.kv` 에 저장된다. (소스 주석 기준. 클라 쪽을 이 문서에서 실행해 보지는 않았다. 미확인.)
- `store::keys(prefix)` 는 접두사로 시작하는 키를 정렬 순서로 준다. 키를 `b"smelted"` 같은 이름으로 두거나 `b"p/<이름>/…"` 처럼 묶는다.

쓰는 모양을 예제 `moon_furnace` 의 세계 전체 카운터에서 가져왔다.

<!-- src:mods-examples/moon_furnace/src/lib.rs -->
```rust
    let n = store::get(b"smelted").and_then(|v| v.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap()))).unwrap_or(0) + 1;
    let _ = store::set(b"smelted", &n.to_le_bytes());
```

아래는 컴파일을 확인한 최소형이다. 서버 틱마다 센 값을 저장소에 쓴다.

<!-- snip:store_min -->
```rust
#![no_std]

use mc189_mod_sdk::{mc189_mod_v5, store};

fn common() {}

fn tick() {
    let n = store::get(b"ticks")
        .and_then(|v| v.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap())))
        .unwrap_or(0)
        + 1;
    // 한도를 넘으면 Err 이다. 실패해도 모드가 꺼지지는 않는다.
    let _ = store::set(b"ticks", &n.to_le_bytes());
}

mc189_mod_v5!(
    id = "tick_count",
    name = "틱 세기",
    version = "1.0.0",
    description = "서버 틱 수를 세계에 저장",
    authors = ["me"],
    groups = ["base", "store"],
    common = common,
    server_tick = tick,
);
```

(매 틱 디스크에 쓰자는 뜻이 아니라 호출 모양만 보인 것이다. 자주 바뀌는 값은 메모리에 두고 가끔 쓴다.)

## 플레이어 자료

서버 함수 `sd::set_player_data(eid, 바이트)` 가 그 플레이어의 모드 자료를 저장하고 `sd::player_data(eid)` 가 읽는다 (모드당 16 KiB). `/home` 위치 저장이 이 예다 ([server.md](server.md) 발췌).

## 몹·블록 자료

몹은 `srvent::data_set(eid, 바이트)` 로 몹과 같이 저장되고, 타일 블록은 `srvblock::te_set(x, y, z, 바이트)` (서버용 64 KiB)·`te_sync`(클라용, 30 KiB, 바로 보냄) 로 저장된다. 블록 정의에 `"tile": true` 가 있어야 한다.

## 파일

서버에는 `srv::file_read`·`file_write` 가 있다. 세계 폴더 안 `gesshoku/<모드id>/` 에서만 되고, 칸 이름은 `[a-z0-9_.-]`, 깊이 4, 4 MiB 까지다. 클라 모드는 파일을 만질 수 없다.

## 자주 막히는 것

- **`store::set` 이 Err**: 키·값·합계 한도를 넘었다. `store::used()` 와 `quota()` 로 본다.
- **링크 거부 (`mc_store` 그룹)**: `groups` 에 `"store"` 를 더한다.
- **설정이 사라진다**: `config::set` 만 부르고 모드가 비정상 종료했다. 중요한 값은 바뀔 때 저장하지 말고 `shutdown` 에서도 쓴다.
- **세계를 지웠는데 값이 남았다/반대**: 서버 저장소는 세계와 같이 움직인다. 클라 저장소는 컴퓨터에 남는다.
