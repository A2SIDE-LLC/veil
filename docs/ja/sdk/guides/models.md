# モデル・装飾・姿勢

プレイヤーに帽子・翼・尻尾を付け、腕・足の姿勢を変え、スキン・マントを変更します。すべて **描画専用** です。ヒットボックス・衝突・物理・サーバーに送られる位置と視線はバニラのままであるため、判定に有利や不利を与えることはできません。他人に見える装飾はサーバーチャンネル（`gesshoku:cosm`）の役割です。モッド単体では **自分の画面** でしか変わりません。

版 3 以上です。`veil_mod!` に `main` だけを置けばマクロが 4 を選び、この章の機能をすべて使えます（旧方式なら `mc189_mod!(…, abi = 3, …)`）。

## 一覧

| やりたいこと | 使うもの |
|---|---|
| ボーンにモデルを付ける（帽子・翼） | `model::Model`・`Cube` で作り `load` → `model::attach(entity, bone, model, Place{..})` |
| 腕・足の角度を変える | `sub::POSE` を購読 → `Event::Pose(p)` の中で `pose::set(bone, Bone{..})` |
| エモートを再生 | `pose::emote_play(id)` + 上記の姿勢上書き |
| 自分のスキン・マントを差し替え | `model::skin_override(skin::SKIN / skin::CAPE, Some(tex))` |
| サーバーの乗り物・ペットのモデル | `model::entity_model(種類番号, Some(model))` |
| スケルトン（Blockbench）アニメーション | `anim::Model`・`Actor`（abi 4） |

## モデルを付ける

モデルはキューブのリスト（`ModelFileV1`）です。コードで作るか、`.json` ファイルをリソースバンドル（`veil_mod!` の `res:` 欄、旧方式は `mc189_res!`）に入れて `res::model` で読み込みます。テクスチャは PNG を `mc189_res!` に入れ、`res::image("hat.png")` でハンドルを得ます。単位は**ピクセル**（1/16 ブロック）です。

以下は頭の上に帽子を載せるモッドです。

<!-- snip:model_hat -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::model::{self, attach, detach, Cube, Model, Place};
use mc189_mod_sdk::pose::bone;

struct Hat {
    model: Option<i32>,
    /// (自分のエンティティ, 装着ハンドル)
    att: Option<(i32, i32)>,
}

/// つば 1 つ + 筒 1 つ
fn hat_model() -> Model {
    let mut m = Model::new(32, 32);
    m.cube(Cube::new([-5.0, -9.0, -5.0], [10.0, 1.0, 10.0], [0, 0]));
    m.cube(Cube::new([-3.5, -15.0, -3.5], [7.0, 6.0, 7.0], [0, 12]));
    m
}

impl Mod for Hat {
    fn init() -> Self {
        subscribe(sub::TICK);
        let model = res::image("hat.png").and_then(|tex| hat_model().load(tex));
        Hat { model, att: None }
    }

    fn tick(&mut self) {
        let me = ents::self_id();
        if self.att.map(|a| a.0) != me {
            if let Some((_, h)) = self.att.take() {
                detach(h);
            }
            if let (Some(me), Some(m)) = (me, self.model) {
                // 頭のボーンに付けると、首の動きとしゃがみをそのまま追従する
                self.att = attach(me, bone::HEAD, m, Place::default()).map(|h| (me, h));
            }
        }
    }

    fn shutdown(&mut self) {
        if let Some((_, h)) = self.att.take() {
            detach(h);
        }
        if let Some(m) = self.model.take() {
            model::free(m);
        }
    }
}

veil_mod! {
    id: "hat",
    name: "帽子",
    version: "1.0.0",
    description: "頭に帽子（見た目だけ）",
    authors: ["me"],
    main: Hat,
    res: ["hat.png" => include_bytes!("hat.png")],
}
```

- `Place { offset, rot, scale }`: 位置はピクセル、回転は**度**、`scale` は 0.1..=4 に切り詰められます。`Place::default()` はその場・無回転・1 倍です。
- `ents::self_id()` は自分のエンティティ番号です。接続の前後で変わるので、ティック内で比較します。
- ボーン番号：`bone::HEAD BODY RIGHT_ARM LEFT_ARM RIGHT_LEG LEFT_LEG`（0..5）、外側のレイヤー `…_OVERLAY`（6..11）、`CAPE`（12）。6~12 はプレイヤー専用です。
- モデルを解放（`model::free`）すると、取り付けていたものも外れます。モッドを切るときは `shutdown` で片付けます。
- 上限：モデルキューブ 2048 個、JSON 256 KiB、同時装着 256 個。1 フレームに描画される装着キューブは全モッド合計で 16384 個で、**超えるとそのフレームでは装着モデルが丸ごと描画されません**。キューブを数百個単位で使わないでください。

羽のように毎フレームひらひら動くものは `Pose` イベントで再装着します（サンプル `wings`）。同じ方式で `top_hat`（キーで被せる・外す）・`anim_tail` があります。

## 姿勢の上書きとエモート

`sub::POSE` を購読すると、バニラの処理が腕・脚の角度をすべて計算した後、**描画の直前**にエンティティごとに `Event::Pose(p)` が来ます（カメラに近い 64 人）。このイベント**の中でのみ** `pose::set` が動作します。1 イベントあたり最大 12 回。範囲外なら -1。

- 回転は**ラジアン**、位置はピクセル。（`attach` の回転は度です。混同しやすいので注意。）
- `p.entity` が自分でない場合を除外して、自分の姿勢だけを変えるのが普通です。
- `p.age`（ageInTicks）、`p.limb_swing_amount`（歩行の度合い）、`p.has(Pose::FLAG_SNEAK)` などで動きを決めます。
- `pose::biped(&p)` はバニラの歩行姿勢を再計算して返します。そこを出発点に腕だけ直す形で使います。

<!-- src:mods-examples/emote_wave/src/lib.rs -->
```rust
pub fn wave_arm(base: Bone, t: f32) -> Bone {
    let up = if t < 4.0 { t / 4.0 } else { 1.0 };
    Bone { rot: [base.rot[0] * (1.0 - up) - 2.8 * up, 0.0, 0.25 + 0.35 * sin(t * 0.8)], pos: base.pos }
}
// …
        let arm = wave_arm(biped(&p)[bone::RIGHT_ARM as usize], t);
        pose::set(bone::RIGHT_ARM, arm);
        pose::set(bone::RIGHT_ARM_OVERLAY, arm);
```

`no_std` には `f32::sin` がないので、`pose::sin`・`pose::cos` を使います。`pose::emote_play(id)` は自分のエモートを開始します（id 0..=15、40 ティック後か動くと終了）。エモートの動作自体は上のようにモッドが `Pose` で描画します。

## スキン・マント

`model::skin_override(skin::CAPE, Some(tex))` は**自分の**マントを変更します。`None` ならバニラに戻します（モッドが切られるときに必ず戻してください）。スキンは `skin::SKIN`。1 枚 512×512 以下です。

<!-- src:mods-examples/cape_custom/src/lib.rs -->
```rust
impl CapeCustom {
    fn apply(&self) {
        skin_override(skin::CAPE, if self.on { self.tex } else { None });
    }
}
```

マントの画像が 22:17 の比率なら、マントの部分だけを収めた画像として扱い UV を引き伸ばします。それ以外はバニラの 64×32 配置（の倍数）として扱います。他人のスキン PNG は使わないでください。オプションでマント部分を切ると表示されません。

## Blockbench アニメーション

`anim` モジュールは `.bbmodel`（または `.glb`）と Bedrock の `.animation.json` クリップで骨格アニメーションを作ります。モデルを読み込んで `Actor` を作り、プレイヤーのバニラのボーンに付けると体に合わせて動きます。`Actor::play(クリップ, フェード秒, 再始動)` で切り替え、`layer` で 2 つのクリップを混ぜられます。版 4 です（`veil_mod!` の既定）。サンプル `anim_tail`（体にしっぽ、idle・wag・run）。

<!-- src:mods-examples/anim_tail/src/lib.rs -->
```rust
        let model = hud::image_load(PNG).and_then(|t| Model::load(BB, t));
        let mut clips = [None; 3];
        let mut actor = None;
        if let Some(m) = model {
            m.add_clips(ANIM);
            clips = [m.clip("idle"), m.clip("wag"), m.clip("run")];
            actor = Actor::new(m);
        }
```

## よくあるつまずき

- **`pose::set` が -1**: `Event::Pose` 処理の外で呼んだか、モブに 6..12 番のボーンを使ったか、1 イベントで 12 個を超えました。
- **アタッチしたモデルが時々見えない**：1 フレームのアタッチキューブ 16384 個を超えました。
- **モデルが反転する、または合わない**：回転単位（attach は度、pose はラジアン）とモデルのキューブ基準点を確認してください。バニラの頭のボックスは（-4, -8, -4）、サイズ 8×8×8 です。
- **`res::image` が None**：名前が `mc189_res!` と違うか、PNG ではありません。`image_load` の画像はモッドごとに 16 枚までです（`ui2` を使うモッドは 64 枚と `docs/ja/spec/mods-overview.md` に書かれていますが、ソースでは確認できていません。未確認）。
- **スキン・マントの変更が他人に見えない**：モッドは自分の画面だけを変更します。他人に見せるにはサーバーの装飾チャンネルが必要です。

参考になるサンプル：`top_hat`, `wings`, `emote_wave`, `cape_custom`, `hd_skin`, `smooth_anim`, `anim_tail`。
