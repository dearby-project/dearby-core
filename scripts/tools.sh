#!/bin/sh
# 묶는 데 드는 도구를 고정한 버전으로 깐다. 이미 그 버전이면 넘어간다.
# 쓰는 법: scripts/tools.sh
set -eu
. "$(dirname "$0")/lib/common.sh"

if [ "$(wasm-bindgen --version 2>/dev/null)" != "wasm-bindgen $WASM_BINDGEN_VERSION" ]; then
  cargo install wasm-bindgen-cli --version "$WASM_BINDGEN_VERSION" --locked
fi
echo "wasm-bindgen $WASM_BINDGEN_VERSION"
