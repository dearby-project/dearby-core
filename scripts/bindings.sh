#!/bin/sh
# Swift(iOS)와 Kotlin(Android)에서 부를 코드를 out/ 아래에 만든다.
# 쓰는 법: scripts/bindings.sh
set -eu
cd "$(dirname "$0")/.."

cargo build -p dearby-ffi
case "$(uname -s)" in
  Darwin) library=target/debug/libdearby_ffi.dylib ;;
  *) library=target/debug/libdearby_ffi.so ;;
esac

rm -rf out/swift out/kotlin
cargo run -q -p dearby-ffi --bin uniffi-bindgen -- generate --library "$library" --language swift --out-dir out/swift
cargo run -q -p dearby-ffi --bin uniffi-bindgen -- generate --library "$library" --language kotlin --out-dir out/kotlin
echo "out/swift, out/kotlin에 만들었어요"
