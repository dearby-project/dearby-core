#!/bin/sh
# 웹용 묶음: `.wasm`을 글자로 넣은 ES 모듈과 타입 선언. wasm-bindgen 도구가 필요하다(scripts/tools.sh).
# 쓰는 법: scripts/package-web.sh [나올 폴더]   (기본 out/web/dearby-core)
set -eu
. "$(dirname "$0")/lib/common.sh"
cd "$root"
out=${1:-out/web/dearby-core}

if [ "$(wasm-bindgen --version 2>/dev/null)" != "wasm-bindgen $WASM_BINDGEN_VERSION" ]; then
  echo "wasm-bindgen $WASM_BINDGEN_VERSION 이 필요해요. scripts/tools.sh를 먼저 돌리세요." >&2
  exit 1
fi

work=target/package-web
rm -rf "$work" "$out"
mkdir -p "$out"
# wasm-bindgen이 읽는 구역(target_features)이 남도록 여기서는 strip을 끄고, 이름 구역은 wasm-bindgen이 뗀다
CARGO_PROFILE_RELEASE_STRIP=false \
  cargo build -q -p dearby-wasm --release --target wasm32-unknown-unknown
# 기본 경로(new URL(…, import.meta.url))를 빼야 번들러가 .wasm 파일을 따로 찾지 않는다
wasm-bindgen target/wasm32-unknown-unknown/release/dearby_wasm.wasm \
  --target web --omit-default-module-path --remove-name-section --remove-producers-section \
  --out-dir "$work"

# 연결 코드와 준비(init)를 한 파일로 만든다: wasm-bindgen의 끝줄(init 내보내기)을 떼고 준비 코드를 잇는다
tail_line='export { initSync, __wbg_init as default };'
if [ "$(grep -cFx "$tail_line" "$work/dearby_wasm.js")" != 1 ] ||
  ! grep -q '^export type InitInput' "$work/dearby_wasm.d.ts"; then
  echo "wasm-bindgen이 만든 파일의 모양이 달라졌어요. scripts/package-web.sh를 맞춰 고치세요." >&2
  exit 1
fi
{
  echo "// dearby-core에서 만든 파일이에요. 손으로 고치지 말고 dearby-core의 scripts/vendor.sh로 다시 만드세요."
  grep -vFx "$tail_line" "$work/dearby_wasm.js"
  cat packaging/web/init.js
} > "$out/index.js"
# 타입은 준비 함수(init) 선언 앞까지만 쓴다
sed '/^export type InitInput/,$d' "$work/dearby_wasm.d.ts" > "$out/index.d.ts"
{
  echo "// dearby-core에서 만든 파일이에요. dearby_wasm_bg.wasm을 base64로 적은 것"
  printf 'export default "'
  base64 < "$work/dearby_wasm_bg.wasm" | tr -d '\n'
  echo '";'
} > "$out/dearby_wasm_bg.js"
cp packaging/web/package.json "$out/"
write_version "$out" web
echo "$out 에 만들었어요"
