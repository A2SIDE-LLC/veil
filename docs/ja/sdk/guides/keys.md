# キー入力

二つの方法があります。モッドが**自分のキーを登録**してユーザーが操作設定で変更できるようにする方法と、**キー押下イベント**を受け取る方法です。

## 自分のキーを登録する

`keys::register(名前, デフォルトキーコード)` は操作設定の「モッド」カテゴリに一行を作ります。ユーザーがキーを変更すると、その値は保存され、次回の実行でも使われます。必ず **`init` の中で**呼び出してください。外で呼び出すとそのモッドは無効になります。

デフォルトのキーコードは LWJGL の番号です（H = 35、R = 19、C = 46 …）。よく使う W・A・S・D・スペース・マウス左右は `keys::code` にあります。マウスボタンは `-100 + n`（左 -100、右 -99）です。

押されているかは `keys::is_down(id)` で問い合わせます。**「押した瞬間」** は前回の値と比較して検出します。このパターンはほぼすべてのモッドが使います。

<!-- snip:keys_toggle -->
```rust
#![no_std]
extern crate alloc;

use mc189_mod_sdk::{hud, keys, mc189_mod, sub, subscribe, Mod};

struct Toggle {
    key: keys::KeyId,
    was_down: bool,
    on: bool,
}

impl Mod for Toggle {
    fn init() -> Self {
        subscribe(sub::TICK | sub::HUD);
        Toggle { key: keys::register("表示切り替え", 35), was_down: false, on: true }
    }

    fn tick(&mut self) {
        let down = keys::is_down(self.key); // ユーザーが変更したキーにも従う
        if down && !self.was_down {
            self.on = !self.on; // 押した瞬間に一度だけ
        }
        self.was_down = down;
    }

    fn hud(&mut self, _partial: f32, _gw: u32, _gh: u32) {
        if self.on {
            hud::text(2.0, 2.0, 0xFFFF_FFFF, true, "オン");
        }
    }
}

mc189_mod!(Toggle, id = "key_toggle", name = "キートグル", version = "1.0.0",
           description = "キーで文字をオン・オフする", authors = ["me"]);
```

## キーイベントの受け取り

`sub::KEY` を購読すると、`event` に `Event::Key { code, down }` が届きます。キーが離されたときにも届きます（`down == false`）。押している間の状態を保持する必要があるモッド（キー表示インジケーターなど）に向いています。`Event` はバリアントが増え続けるので、`match` には必ず `_ => {}` を置いてください。`event` が `true` を返すとイベントをキャンセルします（キーイベントはキャンセル不可のため、何も起きません）。

<!-- src:mods-examples/keystrokes/src/lib.rs -->
```rust
    fn event(&mut self, ev: Event<'_>) -> bool {
        if let Event::Key { code: c, down } = ev {
            match c {
                code::W => self.w = down,
                code::A => self.a = down,
                code::S => self.s = down,
                code::D => self.d = down,
                code::SPACE => self.space = down,
                code::MOUSE_LEFT => self.lmb = down,
                code::MOUSE_RIGHT => self.rmb = down,
                _ => {}
            }
        }
        false
    }
```

## キー 1 つで行う操作（v2）

`mc189_mod_sdk::ctl` には、キー 1 つに行動 1 つを割り当てるツールがあります。**人がキーを押す行為の代わりはしない**というのが設計です。

- `ctl::set_zoom(0.25)`: FOV 倍率。0.1〜1.0 のみを受け付けます（ズームのみで、広げることはできません）。毎フレーム維持されるので、解除するには 1.0 を設定します。
- `ctl::freelook(true)`: カメラだけを別途動かします。サーバーへ送られる視線はそのままです。
- `ctl::set_hold(Hold::Sprint, on)`: トグル式のダッシュ・スニーク。キーを押し続けているのと同じ状態になります。
- `ctl::action(Action::Hotbar(n))` など：**実際のキー押下イベントを処理している間のみ、その押下につき 1 回**だけ成功します。ティックや HUD から呼んだり、1 回の押下で 2 回呼んだりすると `false` になります。

<!-- src:mods-examples/zoom_sprint/src/lib.rs -->
```rust
    fn sync(&mut self) {
        let z = keys::is_down(self.zoom_key);
        if z != self.zooming {
            self.zooming = z;
            ctl::set_zoom(if z { self.zoom_mul } else { 1.0 });
        }
        let s = keys::is_down(self.sprint_key);
        if s && !self.sprint_was_down {
            self.sprint_on = !self.sprint_on;
            ctl::set_hold(Hold::Sprint, self.sprint_on);
        }
        self.sprint_was_down = s;
        let l = keys::is_down(self.look_key);
        if l != self.looking {
            self.looking = l;
            ctl::freelook(l);
        }
    }
```

`set_hold`・`action`・`freelook` は入力に触れる関数なので、公開サーバーで使うには人による審査が必要です（[faq.md](../faq.md)）。モッドを終了するときは、`shutdown` で `set_zoom(1.0)`、`set_hold(.., false)`、`freelook(false)` と元に戻すのがマナーです（上のサンプルはそれを行っています）。サンプル `combat_keys` は `action` で剣・釣り竿・エンダーパールのスロットを選択します。

## よくあるつまずき

- **`keys::register` を `init` の外で呼んでモッドが無効になる**：構造体を作るときに一度だけ呼びます。
- **押した瞬間が何度も検出される**：`was_down` のように前回の値を持っておく必要があります。`is_down` は状態であって、イベントではありません。
- **GUI が開いているときは反応しないようにしたい**：`client().gui_open()` でフィルターします（`ClientV1::FLAG_GUI_OPEN`）。イベントが GUI 中にも届くかどうかは確認できていません（未確認）。
- **マウスキーが来ない**：ホストによってはマウスキーイベントが来ない場合があるため、`keystrokes` は `client().cps_left`・`cps_right` で補助します。

参考になるサンプル：`keystrokes`, `zoom_sprint`, `combat_keys`, `emote_wave`。
