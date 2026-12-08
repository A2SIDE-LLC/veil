# mods v4 — 概要（core・anim・caps の 3 レーン）

状態：2026-10-25 v4-core レーン（claude/v4-core）が共通の枠組みとエフェクト（`mc_fx`）をアップ。v4-anim・v4-caps は同時進行中。
まず読むべきもの：`docs/ko/spec/mods-roadmap.md`（v3.5 エフェクト・v4 アニメーション・§2.5 権限機能）、`mods-v3-abi.md`（レイアウト規則はそのまま）。
レーン別の詳細：`mods-v4-core.md`（このレーン）、`mods-v4-anim.md`、`mods-v4-caps.md`。

## 0. 原則
- **add-only。** v1・v2・v3 のモッドはそのまま動きます（`mc_abi()` 1・2・3・4）。既存の `mc` import・イベント番号・レイアウトは変更されません。
- v4 は `mc` モジュールに名前を追加せず、**機能ごとに新しい wasm import モジュール**を設けます。そのためレーン同士で名前が衝突せず、
  モジュール単位でリンクを拒否できます（caps の門 1）。
- `mc_fx`・`mc_anim` は見えるもの/聞こえるもののみ。プレイに影響を与えるのは `mc_caps` のみです（roadmap §2.5 の 2 つの門：月蝕の署名 + サーバーの許可、
  署名がなければ `--dev-mod` で入れたモッドは自分のローカルワールドでのみ）。

## 1. バージョン・ロード規則（v4-core が実装、`src/mods/host.rs` `instantiate`・`src/mods/v4.rs`）
| 規則 | 内容 |
|---|---|
| `mc_abi` | 1・2・3・4 を受け付けます（`abi::ABI_V4 = 4`）。それ以外はロード失敗 |
| v4 モジュールリンク | モッドが `MODULES` にあるモジュール（`mc_fx` …）を 1 つでも import すれば **v4 リンカー**（v1〜v3 リンカー + すべての v4 モジュール）でインスタンスを作成します。使わなければ v1〜v3 リンカーのまま（コスト 0） |
| 版の検査 | v4 モジュールを import したモッドの `mc_abi < 4` ならロード拒否：`mc_abi = 3 모드가 v4 import 모듈 \`mc_fx\` 를 쓴다 — mc_abi 를 4 로`（mc_abi = 3 のモッドが v4 import モジュールを使っている — mc_abi を 4 に） |
| 門番 | 使う v4 モジュールごとに `gate(&LinkCtx)` を**インスタンス化の前に**呼びます。Err ならロード拒否（`\`mc_caps\` 링크 거부: …`、リンク拒否）。`mc_fx` は `allow` |
| 不明な名前 | 登録モジュールに存在しない関数、未登録のモジュール（`mc_zzz`）は wasmtime インスタンス化失敗 |
| v4 モッドの `mc` | v1〜v3 の `mc` import をすべて使えます |

`LinkCtx` = `{ info: &ModInfo, origin: &Origin, modules: &[&str] }`、`Origin` = `{ path, sha256(wasm 全体), dev }`。
`dev` は v4-core では常に false — `--dev-mod` の扱いは v4-caps です。

## 2. マニフェスト（`mc189-mod` セクション JSON、`src/mods/meta.rs`）— 追加された欄
| 欄 | 型 | 意味 | ない場合 |
|---|---|---|---|
| `caps` | 文字列配列 | 要求する権限機能（`move`・`hitbox`・`combat`・`world`）。記載していない権限の import はリンクしない（v4-caps 検査） | `[]` |
| `sig` | 文字列 | 署名ファイル名（モッドフォルダー基準、空なら `<wasm 名>.sig`）。検証は v4-caps | `""` |
| `sdk` | 文字列 | 作成に使った mods-sdk の版（SDK マクロ `abi = 4` が記録、現在 `0.4.0`） | `""` |

SDK: `mc189_mod!(T, abi = 4, id = …, name = …, version = …, description = …, authors = [...], caps = ["move"])`（`caps` は省略可能）。

## 3. v4 import モジュール表
| モジュール | レーン | ファイル（ホスト / SDK） | 内容 | 門番 |
|---|---|---|---|---|
| `mc_fx` | v4-core | `src/mods/fx.rs` / `mods-sdk/src/fx.rs` | パーティクル・カスタム音（.ogg）・ビーム・画面の色・揺れ（`mods-v4-core.md` §3） | なし（`allow`） |
| `mc_anim` | v4-anim | `src/mods/anim.rs` / `mods-sdk/src/anim.rs` | 多関節スケルトン・スキニングメッシュ・アニメクリップ | なし（見えるもののみ） |
| `mc_caps` | v4-caps | `src/mods/caps.rs` / `mods-sdk/src/caps.rs` | 権限機能（移動・ヒットボックス・戦闘・ワールド規則） | 門 1（署名・開発モード）、実行中は門 2（サーバー許可） |
| `mc_render` | v4-render | `src/mods/render.rs` / `mods-sdk/src/render.rs` | ポストプロセス・影・水面反射・ブロック/エンティティモデル置き換え・動的ライティング（`mods-v4-render.md`） | なし（`allow`、見えるもののみ） |

共通 SDK 型：`mods-sdk/src/v4.rs`（`Vec3`・`Argb`・`ok()`・`MAX_TICKS`）。結果の規則は v2・v3 と同じです（成功 0 またはハンドル ≥ 0、失敗 -1、メモリ外はトラップ）。

## 4. 他のレーンが参加する方法（登録ポイント）
1. 自分のファイルにモジュールを 1 つ：
   ```rust
   // src/mods/anim.rs
   pub const MODULE: super::v4::V4Module = super::v4::V4Module { name: "mc_anim", link, gate: super::v4::allow };
   fn link(l: &mut wasmtime::Linker<super::host::State>) { l.func_wrap("mc_anim", "…", …).unwrap(); }
   ```
2. `src/mods/mod.rs` に `pub mod anim;` の 1 行、`src/mods/v4.rs` の `MODULES` に `super::anim::MODULE,` の 1 行を追加します（コメントで場所が用意されています）。
3. モッドごとの状態は `State::ext::<AnimState>()`（Default + Send の型を 1 つ）— host.rs の `State` にフィールドを追加しません。
   import の中では `super::host::mem_of(&mut c)?` で（メモリ, State）を取得し、`mem_str`・`mem_write` も `pub(super)` です。
   `State::mod_id()`・`mod_abi()`・`res_bundle()`・`in_init()` は読み取り可能。ホスト側の取り出しは `impl Host` を自分のファイルに置き、
   `Live::state()`/`state_mut()`（死んだモッドは None）で読み取ります（例：`fx.rs` の `fx_take`）。
4. ゲーム側の接続は新しいファイル（`src/play/mods_<レーン>.rs` + `src/mod_<レーン>.rs`）に行い、`play.rs` には呼び出しを 1 行ずつ追加します。
5. `tools/mods-check.sh` の `V4_MODULES` に自分のモジュールのシグネチャ表を追加します（I=i32 J=i64 F=f32 D=f64）。
6. caps の門番は `gate: caps::gate` — `ctx.info.caps`・`ctx.origin.sha256`・`ctx.origin.dev`・`ctx.info.sig` で判定します。

## 5. ABI の盤
| 盤 | `mc_abi` | import | 内容 |
|---|---|---|---|
| v1 | 1 | `mc`（V1_IMPORTS 14 個） | HUD・チャット・キー・設定 |
| v2 | 2 | + `mc` v2 | 読み取り・描画・一度だけの動作・モッド画面・チャンネル |
| v3 | 3 | + `mc` v3（V3_IMPORTS） | 姿勢・モデル・装飾・カメラ・反復音・コンテンツ・モッド間 |
| v4 | 4 | + `mc_fx`（+ `mc_anim`・`mc_caps`） | エフェクト・アニメーション・権限機能 |

## 6. 境界（テストで固定）
- `mc_fx` を有効にしても C03~C06 のバイトが同じであること：`src/mod_fx.rs` `fx_모드를_켜도_c03_c06_바이트가_같다`（60 ティックの歩行・回転・ジャンプ・走行）。
- エフェクトはチャット・チャンネル・動作・カメラ要求・ズーム・ホールドを作らないこと（同じテスト、`v4_예제_fx_spell_fx_trail`）。
- v1~v3 のモッドが v4 モジュールを使うとロードを拒否します（`v4_모드만_v4_import_모듈을_링크한다`）。
