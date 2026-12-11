//! [예제 · 판 5 · 보통] 아이템 하나에 종류(손상값) 여러 개 — 종류별 이름·그림·탭 칸. 전체 표: mods-examples/README.md
//!
//! 원본 포지 모드(RTM `installedObject` 등)처럼 아이템 **하나**가 손상값으로 종류를 나눈다 (SDK 0.5.2, docs/lanes/mods-v5.md §13 `variants`).
//! - `item_variants:installed_object` — `subtypes:true` + `variants`: 3 = 애자 · 8 = 커넥터(입력) · 10 = ATC 지상자.
//!   손상값이 다르면 한 칸에 안 합쳐지고, 이름은 종류마다 (리소스 팩 `item.item_variants:installed_object.<손상값>.name` 이 덮는다).
//! - 그림: 기본 `object.png`(회색) + `item::model_meta` 로 3 = `insulator.png`, 10 = `atc.png`, 8 = `item::model_bytes`(아래). 0 처럼 종류 그림이 없으면 기본 그림.
//! - 탭: 이름만 적으면 종류 셋이 차례로 펼쳐지고, `{"item":…,"damage":n}` 으로 한 칸씩(정품 양털 14 = 빨강)도 넣는다. 아이콘 = ATC 지상자.
//! - 조합: 막대기 2 → ATC 지상자 (결과 meta 10 — 조합법은 이미 meta 를 받는다).
//! - 옛 이름 별칭: 옛 판에서 따로 있던 `old_insulator` 아이템을 `reg::item_alias` 로 `installed_object:3`(애자)에 잇는다.
//!   서버가 세계·플레이어 데이터를 읽을 때 상자·떨어진 아이템·액자·인벤토리 속 `item_variants:old_insulator` 를 바꾼다 (NBT 그대로).
//!   옛 아이템 등록은 남겨 두어도 별칭이 이긴다 (탭에서는 숨김).
//! - (rtmgaps) 원본과 같게 보이기: `lang` = 원본 번역 열쇠 이름 `installedObject` (팩 `item.item_variants:installedObject.3.name` 이 먼저),
//!   애자(3)만 마법 부여 없이 반짝임 + 종류 고정 설명 줄 `Insulator01`, 아이템 설명 9 줄(예전 한도 8 을 넘는다).
//!   커넥터(8) 그림은 자원 묶음이 아니라 `item::model_bytes` 로 실행 중 바이트에서 (원본 jar 에서 읽은 아이콘을 쓰는 자리).
//! 주의: `item::model_meta`·`model_bytes`·`reg::item_alias` 를 부르는 이 모드는 SDK 0.5.1 까지의 옛 게임에서 로드가 실패한다 (import 가 없다).
#![no_std]

use mc189_mod_sdk::{item, mc189_mod_v5, mc189_res, reg};

mc189_res!(
    "object.png" => include_bytes!("object.png"),
    "insulator.png" => include_bytes!("insulator.png"),
    "atc.png" => include_bytes!("atc.png"),
);

const OBJECT: &str = r#"{"name":"installed_object","display":"설치물","subtypes":true,"lang":"installedObject",
  "lore":["우클릭: 놓기","웅크리고 우클릭: 방향","1","2","3","4","5","6","7"],
  "variants":[{"damage":3,"display":"애자","glint":true,"lore":["Insulator01"]},{"damage":8,"display":"커넥터(입력)"},{"damage":10,"display":"ATC 지상자"}]}"#;

/// 실행 중 바이트로 내는 그림 (자원 묶음 `mc189_res!` 에 안 넣는다 — 원본 jar 에서 읽은 PNG 를 넘기는 자리)
const CONNECTOR_PNG: &[u8] = include_bytes!("insulator.png");
const R_ATC: &str = r#"{"type":"shapeless","ingredients":["minecraft:stick","minecraft:stick"],"result":{"item":"item_variants:installed_object","meta":10}}"#;
const TAB: &str = r#"{"id":"main","title":"설치물","icon":{"item":"installed_object","damage":10},"items":["installed_object",{"item":"minecraft:wool","damage":14}],"hide":["old_insulator"]}"#;
const ALIAS: &str = r#"{"from":"old_insulator","to":"installed_object","damage":3}"#;

fn common() {
    reg::item_def(OBJECT);
    reg::recipe(R_ATC);
    reg::creative_tab(TAB);
    // 옛 판 아이템 (세계에 남은 것을 읽을 수 있게 등록은 남긴다) + 별칭
    reg::item("old_insulator");
    reg::item_alias(ALIAS);
}

fn client() {
    item::model("installed_object", "object.png");
    item::model_meta("installed_object", 3, "insulator.png");
    item::model_meta("installed_object", 10, "atc.png");
    item::model_bytes("installed_object", Some(8), CONNECTOR_PNG);
}

mc189_mod_v5!(
    id = "item_variants",
    name = "종류 있는 아이템 (v5 예제)",
    version = "1.0.0",
    description = "아이템 하나에 종류별 이름·그림·탭 칸 (SDK 0.5.2)",
    authors = ["shino"],
    common = common,
    client = client,
);
