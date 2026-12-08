#!/bin/bash
# 모드 예제를 빌드해 검사하고 모드 폴더로 복사한다.
#   bash tools/mkmod.sh <예제이름|크레이트 경로>
#     예) bash tools/mkmod.sh fps_cps        -> mods-examples/fps_cps 빌드
#         bash tools/mkmod.sh ~/my_mod        -> ~/my_mod 빌드
# 복사 위치: ${MC189RS_MODS_DIR:-~/.config/mc189rs/mods}/<크레이트 이름>.wasm
# 빌드: cargo build --target wasm32-unknown-unknown --release (rustup target add 필요)
set -euo pipefail

usage() { echo "사용법: bash tools/mkmod.sh <예제이름|크레이트 경로>" >&2; exit 2; }
[ $# -eq 1 ] || usage

root="$(cd "$(dirname "$0")/.." && pwd)"
arg="$1"

# 예제 이름이면 mods-examples/<이름>, 경로면 그대로
if [ -d "$arg" ]; then
  dir="$(cd "$arg" && pwd)"
elif [ -d "$root/mods-examples/$arg" ]; then
  dir="$root/mods-examples/$arg"
else
  echo "예제 '$arg' 가 없다 (mods-examples/$arg 폴더가 없다)." >&2
  if [ -d "$root/mods-examples" ]; then
    echo "지금 있는 예제:" >&2
    ls -1 "$root/mods-examples" | sed 's/^/  - /' >&2
  else
    echo "mods-examples/ 가 아직 없다. 예제는 모드 SDK 레인이 추가한다 (docs/lanes/mods.md §4)." >&2
  fi
  exit 1
fi

[ -f "$dir/Cargo.toml" ] || { echo "$dir 에 Cargo.toml 이 없다." >&2; exit 1; }

# 크레이트 이름 (첫 name = "..." 줄 — [package] 섹션)
crate="$(sed -n 's/^name *= *"\([^"]*\)".*/\1/p' "$dir/Cargo.toml" | head -n 1)"
[ -n "$crate" ] || { echo "$dir/Cargo.toml 에서 package name 을 찾지 못했다." >&2; exit 1; }
wasm_base="${crate//-/_}"

command -v cargo >/dev/null 2>&1 || { echo "cargo 가 없다." >&2; exit 1; }
if ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "wasm32-unknown-unknown 타깃이 없다. 먼저: rustup target add wasm32-unknown-unknown" >&2
  exit 1
fi

echo "빌드: $dir ($crate)"
cargo build --manifest-path "$dir/Cargo.toml" --target wasm32-unknown-unknown --release

target_dir="${CARGO_TARGET_DIR:-$dir/target}"
built="$target_dir/wasm32-unknown-unknown/release/$wasm_base.wasm"
[ -f "$built" ] || { echo "빌드 결과를 찾지 못했다: $built" >&2; exit 1; }

echo "검사:"
bash "$root/tools/mods-check.sh" "$built"

dest_dir="${MC189RS_MODS_DIR:-$HOME/.config/mc189rs/mods}"
mkdir -p "$dest_dir"
cp "$built" "$dest_dir/$wasm_base.wasm"
echo "복사: $dest_dir/$wasm_base.wasm"
echo "게임을 다시 켜거나 「모드」 화면에서 켜면 적용된다 (끈 모드는 다음 실행부터)."
