# エフェクトとサウンド

**見えるものと聞こえるものだけ**を変更します。パーティクル・サウンド・ビーム・画面の色・画面の揺れ・ポストプロセスがここにあります。サーバーへのパケット、自分の位置と視線、ヒットボックスと物理には影響しません。

## どれを使うか

| やりたいこと | 関数 | abi |
|---|---|---|
| バニラのパーティクル（炎・ハート・魔法…） | `fx::particles`, `fx::particle1`, `fx::particle_tinted` | 4 |
| バニラのサウンドを 1 回（自分にのみ） | `ctl::sound("random.orb", volume, pitch)` | 2 |
| 自分のサウンドファイル（.ogg） | リソースバンドル（`res:` 欄）に入れて `fx::sound_at`・`fx::sound_ui` | 4 |
| ビーム・剣の軌跡 | `fx::beam_line`, `fx::Trail` | 4 |
| 画面のフラッシュ・揺れ | `fx::tint`, `fx::camera_shake` | 4 |
| ブルーム・ビネット・カラーグレーディング・霧・動的ライティング | `render::set_pass`·`set_uniform`·`light` | 4 |
| サーバーが鳴らすサウンド・エンティティに追従するループ音 | `body::sound`（サーバー）, `sound::loop_on`（クライアント） | 7 |

`fx` と `render` は版 4 です（`veil_mod!` に `main` だけを置けば 4）。`groups` を書かない版 4 のモッドは `fx`・`render` を暗黙に使います。`groups` を書いた時点で、使うグループを**すべて**書く必要があります（`fx`、`render`）。

## 最小例

キー 1 回でパーティクル + サウンド + 画面フラッシュ。

<!-- snip:fx_min -->
```rust
#![no_std]
use mc189_mod_sdk::prelude::*;
use mc189_mod_sdk::v4::{Argb, Vec3};

struct Burst {
    key: keys::KeyId,
    was_down: bool,
}

impl Mod for Burst {
    fn init() -> Self {
        subscribe(sub::TICK);
        Burst { key: keys::register("ドン", 19), was_down: false } // 19 = R
    }

    fn tick(&mut self) {
        let down = keys::is_down(self.key);
        if down && !self.was_down {
            let p = player();
            let at = Vec3::new(p.x, p.y + 1.0, p.z);
            // エフェクト関数は上限(毎秒の個数)を超えると Err を返します。無視しても構いません。
            let _ = fx::particles("flame", at, [0.3, 0.5, 0.3], 24, 0.05);
            let _ = fx::particles("heart", at, [0.4, 0.4, 0.4], 4, 0.0);
            fx::tint(Argb(0x40FF_C0FF), 6);
            ctl::sound("random.orb", 1.0, 1.2);
        }
        self.was_down = down;
    }
}

veil_mod! {
    id: "burst",
    name: "ポン",
    version: "1.0.0",
    description: "キー 1 回でパーティクルと音",
    authors: ["me"],
    main: Burst,
}
```

パーティクル名はバニラの S2A の名前です（`flame` `crit` `magicCrit` `reddust` `spell` `portal` `heart` …）。`count == 1` なら `vel` が速度であり、複数なら `vel` は拡散（ガウス半径）、`speed` が速度の大きさになります。バニラと同じく 16 ブロック以遠、または「パーティクル：最小」設定の場合は描画されません。

上限：パーティクルは毎秒 2000 個（1 回あたり 64 個）、サウンドは毎秒 20、ビームは同時 256・長さ 200 ティック。超過した場合はその呼び出しだけが `Err(())` になります。

## 自作サウンドファイル

`.ogg` は自作のものだけを使います（[faq.md](../faq.md)）。モッドの中にリソースバンドルとして入れ（`veil_mod!` の `res: ["zap.ogg" => include_bytes!("zap.ogg")]`、旧方式は下のように `mc189_res!`）、名前で呼びます。

<!-- src:mods-examples/fx_spell/src/lib.rs -->
```rust
mc189_mod_sdk::mc189_res!("zap.ogg" => include_bytes!("zap.ogg"));
// …
        let _ = fx::sound_at("zap.ogg", at, 0.9, 1.0);
        fx::tint(Argb(0x60A040FF), 6);
        fx::camera_shake(0.6, 8);
        // 空から降り注ぐ稲妻ビーム(3本)
        for (i, dx) in [-0.2f64, 0.0, 0.25].iter().enumerate() {
            let top = at.add(Vec3::new(*dx, 6.0, 0.15 * i as f64));
            let _ = fx::beam_line(top, at, Argb(0xFFD8C8FF), 3.0, 8);
        }
        let _ = fx::particles("flame", at, [0.15, 0.6, 0.15], 24, 0.02);
```

音量は 0..1、ピッチは 0.5..2 に丸められます。バンドルの上限は 8 MiB、項目 512 個、名前 64 文字までです（リソースバンドルはモッドごとに 1 回 — `res:` 欄か `mc189_res!` のどちらか一方だけ）。

`no_std` では `f64::sin`・`cos` がありません。ループ・螺旋状の図形は `fx_spell` の例のように自前で近似するか、`pose::sin`・`pose::cos`（f32）を使います。

## 剣の軌跡

`fx::Trail::new(色, 太さ, 残存ティック)` に `push(点)` で点を追加します。直前の点とビームで結ばれます。区切りたいときは `cut()`。サンプルは `fx_trail` です。

## ポストプロセス

`render::set_pass(render::pass::BLOOM, true)` でエフェクトを有効化し、`render::set_uniform(render::uniform::BLOOM_STRENGTH, 0.9)` で値を調整します。エフェクトは `BLOOM` `VIGNETTE` `LUT` `FOG` `WATER` `DYN_LIGHT` `SHADOW`。**モッドを取り外す際は、`shutdown` で有効化したエフェクトを必ず無効化してください。**

<!-- src:mods-examples/render_glow/src/lib.rs -->
```rust
    fn apply(&self) {
        let _ = render::set_pass(render::pass::BLOOM, self.on);
        let _ = render::set_pass(render::pass::VIGNETTE, self.on);
        let _ = render::set_pass(render::pass::LUT, self.on);
        if self.on {
            let _ = render::set_uniform(render::uniform::BLOOM_STRENGTH, 0.9);
            let _ = render::set_uniform(render::uniform::BLOOM_THRESHOLD, 0.62);
            let _ = render::set_uniform(render::uniform::VIGNETTE_STRENGTH, 0.5);
            let _ = render::set_uniform(render::uniform::LUT_MIX, 0.65);
            let _ = render::set_uniform(render::uniform::SATURATION, 1.15);
            let _ = render::set_uniform(render::uniform::CONTRAST, 1.05);
        }
    }
```

動的照明 1 つは `render::light(at, 色, 半径, ティック)`。

## abi 7 のサウンド（v5 の雛形）

`mc_sound`（クライアント）と `body::sound`（サーバー）は `mc_abi() == 7` のモッドでのみリンクされます。この版は `veil_mod!` に `abi: 7` を書いて作ります（旧方式では `mc189_mod_v5!(abi = 7, …)` だけが使え、`mc189_mod!` は abi 7 を受け付けません）。マクロは関数本体を見られないので、7 を自動では選びません。サウンド名はモッドのバンドル内の `.ogg` の名前で、ループは `sound::loop_on(名前, eid, 音量, ピッチ)` で始まり、`Loop::stop()` で止めるまで鳴り続けます。毎フレーム呼び直す必要はありません。サンプルは `mods-examples/rtm`。この行のコードはこのドキュメントではコンパイル確認できていません（未確認）。

## よくあるつまずき

- **版 3 以下のモッドで `fx` を使うとロードが拒否される**：`veil_mod!` なら `abi:` 欄を消します（4 を選びます）。旧方式なら `abi = 4`。
- **パーティクルが見えない**:16 ブロックより遠いか、パーティクル設定が「最小」です。座標が自分の位置（`player()`）と同じ単位（ブロック）かも確認します。
- **音が鳴らない**：`ctl::sound` はバニラのサウンド名（`random.orb` など）です。自分の .ogg は `fx::sound_at` です。拡張子までリソースバンドルの名前と一致している必要があります。
- **Err が続く**:毎秒の上限を超えました。毎フレーム多く発生させず、ティック単位で減らします。

参考になるサンプル：`fx_spell`、`fx_trail`、`render_glow`。
