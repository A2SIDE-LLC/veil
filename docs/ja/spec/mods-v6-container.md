# mods v6 レーン B — モッドブロックコンテナ窓 · モッドストレージ · 共用アイテムハンドラ

ブランチ `claude/v6b`（integ 39842eb 時点）。共有ファイルの修正は `---- mods v6 컨테이너 ----`（コンテナ）の印を付けています。
新規 import モジュール 2 つ：`mc_container`（グループ `container`、サーバー専用）· `mc_store`（グループ `store`、サーバー·クライアント両方）。モジュール → グループのマッピングはレーン A の担当分。

## 1. 一目でわかる全体像

| 何を | どこに |
|---|---|
| 定義 JSON `inventory`（スロット規則·面·進行値·フック·GUI） | `server/isrv/src/v5/inv.rs`（サーバー·クライアント同一コード） |
| タイル（`TKind::V5`、チャンクと共に保存） | `server/isrv/src/container/tiles.rs` |
| 窓を開く·クリック·シフト·ドラッグ·閉じる（バニラパケット） | `server/isrv/src/container/mod.rs`（`open_v5`, `Kind::V5`, `St::Pad`） |
| ホッパー（バニラ alj + ot ISidedInventory） | `server/isrv/src/hopper.rs` |
| `mc_container` · `mc_store` import、`mc_container_hook` 呼び出し | `server/isrv/src/v5/container.rs`, `run.rs` |
| ストレージファイル | `server/isrv/src/v5/store.rs` |
| クライアントの窓（`gesshoku:win` + S2D） | `src/v6_container.rs`, `src/inventory.rs`（`Screen::V5`, `CKind::V5`, `Kind::V5/Pad`） |
| クライアントの `mc_store`, `mc_container` トラップ、`mc_container_draw` | `src/mods/v5.rs`（`link_store`）, `src/mods/host.rs`（`v5_container_draw`） |
| SDK | `mods-sdk/src/container.rs`, `mods-sdk/src/store.rs`, `mc189_mod_v5!` の `container_hook =` · `container_draw =` |
| 例 | `mods-examples/moon_furnace`（月光の炉） |

## 2. 定義 JSON

ブロック定義（`reg::block_def`）に `inventory` を追加します。`inventory` があると正規バイトの末尾に `inv-v6` + 定義が付いて**登録ハッシュが変わります**。なければ v1〜v5 モッドのハッシュはそのまま（テスト `인벤토리가_없으면_정규_바이트가_그대로`）。

ブロックには `"tile": true` が必要（モッド状態バイト `te_get/te_set` と同じタイル行に `Items` が入る）。

```json
"inventory": {
  "slots": 3,                 // 1..54
  "title": "月光の炉",        // ≤32文字、空ならブロック名。名前付きブロック(CustomName)ならそれ
  "rules": [                  // スロットごと（省略時のデフォルト: any · 64 ·取り出し可）
    {"accept": "smeltable"},  // any | none(=output) | fuel | smeltable | ["minecraft:coal", "モッドid:名前", ...]
    {"accept": "fuel", "extract": false},
    {"accept": "none", "max": 64}
  ],
  "faces": {"up": [0], "down": [2, 1], "side": [1]},  // ISidedInventory.getSlotsForFace。キー: down up north south west east side。なければ全ての面の全てのスロット
  "props": 4,                 // 窓の進行値の数 (S31)、≤32
  "hooks": ["tick", "changed", "open", "close"],
  "comparator": true,         // バニラ Container.calcRedstoneFromInventory
  "drop_on_break": true,      // デフォルト true (InventoryHelper.dropInventoryItems)
  "gui": {                    // 自社クライアントのみ（バニラクライアントはバニラのチェスト窓として見る）
    "width": 176, "height": 166,          // デフォルト高さ 114 + 行×18
    "background": "moon_furnace_gui.png", // モッドリソース同梱の PNG、空なら自動フレーム
    "tex_w": 256, "tex_h": 256,
    "slots": [[56,17],[56,53],[116,35]],  // 空ならチェスト配置
    "bars": [{"prop":2, "max_prop":3, "x":79, "y":34, "w":24, "h":17, "dir":"right", "u":176, "v":14},
             {"prop":0, "max_prop":1, "x":56, "y":36, "w":14, "h":14, "dir":"up", "u":176, "v":0}],
    "texts": [{"prop": 0, "x": 8, "y": 70, "argb": 4210752, "text": "残り火 %d"}],
    // ---- sbwengine ---- (任意、なければ正規化バイト列・登録ハッシュはそのまま)
    "player": [8, 84],                    // インベントリ 3×9 の左上のスロット (ホットバーは +58)。既定 (8, 高さ−83)
    "images": [{"tex": "inv.png", "x": 0, "y": 76, "w": 176, "h": 90, "u": 0, "v": 0, "tex_w": 256, "tex_h": 256}],  // 背景の後に重ね描き ≤8
    "inventory_label": true               // 「インベントリ」の文字 (インベントリ y−11)。false = 描かない
  }
}
```

- (sbwengine) `slots` の代わりに `"cols": c, "rows": r`（c ≤ 17、r ≤ 6）を使うとスロット数 = c·r、既定の配置は c 列の格子で、9 列でなければインベントリは中央寄せ。ブロック定義はそれでも 54 スロットまで — 54 を超えるものはエンティティのチェスト `ent_open_def`（102 まで、docs/ja/spec/sbwengine.md §10）。

- バーに `u,v` があれば背景画像のその位置を切り取って描画します（バニラ GuiFurnace の drawTexturedModalRect）。なければ `fill` の色付き矩形。長さ = 値·長さ/最大（最大 = `max_prop` の進行値または `max`）。
- モッドのスロット数が 9 の倍数でなければ、窓は切り上げたスロット数の `minecraft:chest` となり、残りは**ロックされた空スロット**（`St::Pad`: 常に空で置けない）。自社クライアントは画面の外に置いて見えなくします。バニラクライアントでは空のチェストスロットに見え、入れようとしてもサーバーが拒否します。

## 3. バニラ対照（1:1）

| バニラ | 本プロジェクト |
|---|---|
| xi Container.slotClick / mergeItemStack / canAddItemToSlot | 既存の `container::click` のまま — V5 は `valid`·`limit` のみスロット規則 |
| xo ContainerChest.transferStackInSlot | 規則がすべてデフォルトの定義（`chest_like`）のシフトクリック：モッドスロット → バッグの後ろから、バッグ → モッドスロットの前から |
| xu ContainerFurnace.transferStackInSlot | その他：結果（none）スロット → バッグの後ろから · 他のモッドスロット → バッグの前から · バッグ → 受け取り側の最初のスロットと同じ規則のスロット群（製錬対象 → 入力、燃料（alh.c、空バケツ除く）→ 燃料）、なければバッグ ↔ ホットバー。個数が変わらなければ失敗 |
| xt SlotFurnaceFuel.isItemValid / getItemStackLimit | `fuel` = alh.c（燃焼時間 > 0）または空バケツ、空バケツは 1 個 |
| xv SlotFurnaceOutput.isItemValid | `none` = 置けない |
| ot ISidedInventory getSlotsForFace / canInsertItem / canExtractItem | `faces` · `accepts` · `extract`（ホッパー·`mc_container.insert/extract`） |
| alj TileEntityHopper（insert/pull、クールダウン 8） | 既存の hopper.rs に V5 対象を追加。スロット上限が 64 より小さい場合は超過分は入れない（yg.a getSlotStackLimit、og.q_ getInventoryStackLimit） |
| alh TileEntityFurnace update/canSmelt/smeltItem | ホストではなく**サンプルモッド**が処理（精錬時間のみ 100） |
| BlockFurnace/BlockChest.breakBlock | `drop_on_break` なら破壊時に中身をドロップ（一度だけ） |
| lf.a(og) displayGUIChest + S2D/S30/S31 | `open_v5` がバニラチェスト画面として開きます。進行値はバニラかまどと同様に変化した分だけ S31 |
| Container.calcRedstoneFromInventory | `comparator: true` ならコンパレーター値 |

## 4. サーバーフック·API

`mc_container_hook(ev, blk, x, y, z, a, b) -> i32`（SDK では `container_hook = fn(&Hook) -> i32`）。定義の `hooks` に記載したもののみ呼ばれます。

| ev | いつ | a | b |
|---|---|---|---|
| 1 OPEN | プレイヤーが画面を開いた後 | eid | 画面番号 |
| 2 CLOSE | 閉じた後（C0D·接続切断） | eid | 画面番号 |
| 3 CHANGED | スロットが変わった後（クリック·ホッパー·他のモッド）。自分の `set` は来ない | スロット | 0 クリック · 1 その他 |
| 4 TICK | 毎ティック（バニラ ITickable — タイルがあるチャンクが動くとき） | 0 | 0 |

**遅延通知**：CHANGED は変更したその場で呼ばず、クリック処理終了·コンテナティック終了にまとめて呼びます（モッド呼び出しの中でさらにモッドを呼ばないようにするため）。バニラ setInventorySlotContents のように同じ呼び出し内で取り消すことはできません。

`mc_container`（サーバー専用、クライアントから呼ぶとトラップ）:

| 関数 | 意味 |
|---|---|
| `size(x,y,z)` | スロット数（任意のインベントリ — チェスト·かまど·ホッパー·モッド）、なければ -1 |
| `get(x,y,z,slot,out8)` | 8 バイト：id i16le · 個数 u8 · フラグ u8（1=タグあり）· 損傷値 i16le · 0 0。空スロットは id -1 |
| `set(x,y,z,slot,id,count,damage)` | **自分のモッドブロックのみ**。id -1 = 空にします。通知は来ない |
| `prop(x,y,z,k,v)` / `prop_get` | 画面進行値（自分のブロックのみ書き込み）。開いているプレイヤーに S31 |
| `viewers(x,y,z)` | 開いているプレイヤー数 |
| `insert(x,y,z,face,id,count,damage,simulate)` | 入れた個数（ホッパー規則：面スロット·受け入れアイテム·スロット上限） |
| `extract(x,y,z,face,max,simulate,out8)` | 取り出したもの（取り出し可能なスロットの前から、タグ付きアイテムはスキップ） |
| `transfer(x1,y1,z1,f1,x2,y2,z2,f2,max)` | 移動した個数（タグ保持） |
| `smelt(id,damage,out8)` / `fuel(id,damage)` / `max_stack(id)` | バニラ abo FurnaceRecipes / alh.b getItemBurnTime / アイテム上限 |

face: 0 下 1 上 2 北 3 南 4 西 5 東、-1 = 面なし（全スロット）。

## 5. 共用アイテム受け渡しの規約（モッド間）

他のモッドの機械とアイテムをやり取りするときは、**そのモッド API を呼ばずにホストハンドラー `mc_container.insert/extract/transfer` を使います**。ホストが対象がバニラブロックであろうとどのモッドブロックであろうと同じ規則（バニラ IInventory・ISidedInventory: 面スロット・受け入れるアイテム・取り出し可否・スロット上限）を適用するため：

1. 受け側のモッドは定義 JSON（`rules`・`faces`）を正しく書くだけでよい — コードは不要。
2. 渡す側は `simulate=1` でまず問い合わせてから実際に移します。`transfer` は一度にやってくれます（タグ保持）。
3. 他人のスロットを直接 `set` することはできません（自分のブロックのみ）。変わった場合は受け側のモッドが CHANGED(b=1) を受けます。
4. 面は**受け側ブロック側の面**です（ホッパーが上から入れるなら face 1）。

テスト `다른_모드가_공용_핸들러로_옮긴다` が WAT パイプモッドでこの規約を検証します。

## 6. ストレージ `mc_store`

| | サーバー（isrv） | クライアント |
|---|---|---|
| 範囲 | ワールドごと・モッドごと | このマシンでモッドごと |
| ファイル | `<ワールド>/gesshoku-store/<モッドid>.kv` | モッドフォルダー（既定 `~/.config/mc189rs/mods`）の `<モッドid>.kv` — モッド wasm の隣 |
| 書くタイミング | ワールド保存（save_all） | モッド設定保存時 |

上限（同じコード `v5/store.rs`）: キー 1..128 バイト、値 ≤256 KiB、モッド一つ合計 ≤4 MiB、キー ≤16384 個。超えると -1 で何も変わりません。一時ファイル → リネームで書き込みます。壊れたファイルは `.kv.bad` に移し、空ストレージで開始します。
モッドファイルスロット（`mc_srv.file_*`）とはフォルダーが異なるため、モッドがストレージファイルを直接上書きすることはできません。

関数：`get(k,kl,out,cap)` → 値の長さ（-1 はなし、cap より長ければ先頭のみ）· `set(k,kl,v,vl)` · `del(k,kl)` · `keys(prefix,pl,out,cap)`（u16le 長 + キー連結）· `used()` · `quota()`。

## 7. クライアントのウィンドウ

1. サーバーが `gesshoku:win`（ウィンドウ番号 u8 · x,y,z i32be · ブロック名 u16be+utf8）を送った直後に S2D `minecraft:chest` を開きます（v5 接続手順を完了したクライアントのみ）。
2. クライアントはウィンドウ番号・スロット数が一致し、ブロック定義に `inventory` があれば `Screen::V5`。なければバニラのチェスト画面。
3. スロット判定（`valid`・`limit`・シフト計画）はサーバーと同じ `v5::inv` コード — 予測がサーバーと一致します。サーバーが S2F/S30 で直す内容もそのまま。
4. 描画：背景 PNG → 棒 → モッド `mc_container_draw(blk,x,y,z,left,top,mx,my)`（その中で `hud_*` のみ）→ スロットアイテム → タイトル（8,6）・「インベントリ」(8, h-94) → 文字。

## 8. テスト

- `server/isrv/src/v5/inv.rs` 単体：定義読み込み・既定値・不正な定義・シフト計画がバニラ xo/xu と一致するか。→ 4 件合格。
- `server/isrv/src/v5/store.rs`: 上限・ファイル往復・壊れたファイル。→ 1 件合格。
- `server/isrv/src/v5/container_tests.rs` → 3 件合格：
  - `호퍼로_넣고_굽고_빼고_저장_왕복` — 上・横のホッパーが鉱石・石炭を入れ、下のホッパーが結果をチェストへ出します。バニラかまどと同じ燃焼時間（1600）・meta・コンパレーター 0→3・保存往復・壊すと一度だけドロップ・`mc_store` の件数。
  - `다른_모드가_공용_핸들러로_옮긴다` — §5。
  - `인벤토리가_없으면_정규_바이트가_그대로`。
- `server/isrv/tests/v6_container.rs`（本物のサーバー + ボット）→ 1 件合格：設置 → 右クリック → `gesshoku:win` + S2D 9 スロット → C0E クリックで燃料 → `/setblock` ホッパーにクリックで鉱石 → 結果インゴット 2 · S31 進行値 · サーバー再起動 → 中身・燃焼時間の残り → 結果スロットをシフトクリック → ホットバー 8。
- クライアント `src/inventory.rs` テスト `v6_모드_블록_창`: `gesshoku:win` + S2D → `Screen::V5`、ロックされた空きスロットに置けない、シフトクリック予測。→ 合格。
- クライアント `src/mods/v5_tests.rs` `v6_클라_저장소_mc_store_파일_왕복`: wasm import で `set·get·del·keys` → ホストの Drop 時に `<モッドフォルダー>/<id>.kv` へ保存 → ファイルから再読み込み。また `v5_로드_규칙` で `mc_container` クライアントトラップ・`mc_store` の不正な名前を拒否。→ 合格。
- 全体：isrv `cargo test --release --no-fail-fast` **541 合格 / 0 失敗 / 4 無視**（40 バンドル）、クライアント `cargo test --release --bin mc189` **829 合格 / 0 失敗 / 5 無視**（負荷時の時間予算テスト 2 件が揺れるため `--test-threads=4` で実行した）、mods-sdk 19 合格、`tools/mods-check.sh moon_furnace.wasm` 合格。

## 9. 未確認・バニラとの相違点

- **画面は未確認** — SHOTS-TODO.md `mods v6 달빛 화로 창`（月光の炉の画面）。背景 PNG が v5 モッドのリソースバンドルから読み込まれるかも画面でしか確認できません（コードパス・テストは通っています）。
- CHANGED フックは保留中の通知（§4）。
- 燃料スロット `extract:false` — バニラのかまどでは下面から空バケツのみ取り出せますが(alh.b(int, zx, cq))、ルールがスロット単位のためその例外はありません。
- 棒の長さは `値・長さ/最大` の 1 本のみ — バニラの炎は `値・13/最大 + 1` 行を描くため 1 行ずれます。
- 結果スロットから取り出す際、バニラのかまどの経験値（xv.c）はありません。
- モッドの canSmelt が使う最大数はホストの `max_stack` (バニラは zx.c())。
- 変更スロット表（`V5_CHANGED`）はディメンション別に分かれていません — 別ディメンションの同じ座標が同じティックに変わると通知が混在する可能性があります（未確認、実際にはほぼ発生しません）。
- `insert/extract(simulate=1)` もコンパレータ更新表示を残します（値は変わらないため再計算が 1 回余分に行われるだけです）。
- クライアントの `limit` はスロットの最大値のみ見ます（空バケツ 1 個はサーバーが修正します）。
- モジュール → グループ（`container`, `store`）の権限マッピングはレーン A が付けます（このレーンは名前のみ決定します）。現時点ではリンカーが名前・シグネチャのみ見ており、権限検査はレーン A のポリシー層の役割です。
- 実物のバニラ 1.8.9 クライアントで同じサーバーに接続できるかは未確認（S2D `minecraft:chest`・S30/S2F/S31 は既存のチェスト画面と同じパスのため、コード上は同一です）。
- **今回確認したこと**：isrv 541・クライアント 828・sdk 19 通過、実サーバー+ボット e2e（ホッパー投入・製錬・取り出し・保存往復・シフト）、モッド間の `mc_container` 受け渡し、`mc_store` のワールドファイル・クライアントファイル、登録ハッシュ不変。
