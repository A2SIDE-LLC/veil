# カメラ

描画カメラのみを変更します。エイム・視線・サーバーへの座標（C05 など）はバニラのままのため、カメラを回してもエイムは変わりません。

## ズームとフリールック（v2）

| 関数 | 意味 |
|---|---|
| `ctl::set_zoom(mul)` | FOV 倍率。0.1..1.0 のみ受け付けます（ズームのみで、広げることはできません）。毎フレーム維持されるため、解除するには `1.0` |
| `ctl::freelook(on)` | カメラだけを別に回します。サーバーに送られる視線はそのまま |

ズームキーとフリールックキーを使った全体の形は [keys.md](keys.md) の `zoom_sprint` 抜粋を参照。キーを押している間だけ有効にし、離したら `1.0` に戻します。モッドを切るときも戻さないと、画面がズーム状態のまま残ります。

## オフセットと揺れ（v3）

`cam::camera_set(mode, [x, y, z], shake)` は**バニラの三人称視点への補正**を加えます。オフセットはピクセル単位、`shake` は 0..1 です。

- 現在のホストは `mode::VANILLA`（0）のみ受け付けます（ソース `src/mods/host.rs` の `camera_set` を確認）。`FOLLOW`・`SEAT` は -1 を返します。
- **毎フレーム呼び直さないと維持されません。** 呼ばなかったフレームはバニラカメラになります。そのため `hud` ではなく `world(partial)`（`sub::WORLD`）で呼びます。ホストは `mc_world` の直前にカメラを消去します。
- オフセットはレンダー行列に適用されます。`shake` はホストが値を保存するだけで、まだレンダーには使用しません（`docs/mods.md` の 6.7 時点のもので、この文書では再確認できていません）。画面の揺れが必要な場合は `fx::camera_shake(strength, ticks)` を使ってください（[effects.md](effects.md)）。

<!-- snip:cam_min -->
```rust
#![no_std]
extern crate alloc;

use mc189_mod_sdk::cam::{self, mode};
use mc189_mod_sdk::{mc189_mod, sub, subscribe, Mod};

struct Lift;

impl Mod for Lift {
    fn init() -> Self {
        subscribe(sub::WORLD);
        Lift
    }

    // 毎フレーム呼ばないと維持されない
    fn world(&mut self, _partial: f32) {
        // バニラ視点から上へ8ピクセル
        cam::camera_set(mode::VANILLA, [0.0, 8.0, 0.0], 0.0);
    }
}

mc189_mod!(Lift, abi = 3, id = "cam_lift", name = "カメラ持ち上げ", version = "1.0.0",
           description = "描画カメラを少し持ち上げる", authors = ["me"]);
```

## ループサウンド

エンティティを追いかけるループサウンドは `cam::sound_loop(名前, eid, ボリューム, ピッチ)` です（バニラのサウンド名、ボリューム 0..1、ピッチ 0.5..2）。これも **毎フレーム** 呼ばないと途切れ、1 フレームでも欠けると止まります。モッドあたり最大 4 個まで。止めるには `sound_loop_stop(ハンドル)`。

乗り物に乗ったときにカメラとエンジン音を付けるサンプルが `vehicle_demo` の `world` です。

<!-- src:mods-examples/vehicle_demo/src/lib.rs -->
```rust
    fn world(&mut self, _partial: f32) {
        let Some((s, _)) = &self.ride else { return };
        let frac = (s.speed_bps() / self.max_speed_bps).clamp(0.0, 1.0);
        // 描画カメラのみ: バニラの視点（3人称ならバニラの3人称位置）から1ブロック上へ、速いほどわずかに揺れる（揺れはホストがまだ描画しない）。
        // A3 ホストは mode 0(VANILLA) のみ受け付ける — FOLLOW・SEAT はゲームに乗り物カメラが実装されるまで -1 (mods-v3-abi.md §8)。
        cam::camera_set(mode::VANILLA, [0.0, 16.0, 0.0], frac * 0.3);
        cam::sound_loop(ENGINE, s.eid, 0.3 + 0.5 * frac, 0.6 + 1.2 * frac);
    }
```

abi 7 の `sound::loop_on` は毎フレーム呼び直す必要がありません（[effects.md](effects.md) の末尾）。

## よくあるつまずき

- **カメラが 1 フレームだけ動いて戻る**：毎フレーム呼んでいません。`world` の中で呼びます。
- **`camera_set` が -1 を返す**：`mode` が 0 でないか、値が NaN です。
- **ズームを切ったのにズーム状態のまま**：`set_zoom(1.0)` を呼んでいません。`shutdown` でも呼びます。
- **視点を回してエイムを補正したい**：できません。そう作れないよう設計されています（[faq.md](../faq.md)）。
