#!/bin/sh
# Swift(iOS)와 Kotlin(Android)에서 부를 코드만 out/ 아래에 만든다(라이브러리는 묶지 않는다).
# 쓰는 법: scripts/bindings.sh
set -eu
. "$(dirname "$0")/lib/common.sh"
cd "$root"

rm -rf out/swift out/kotlin
bindgen swift out/swift
bindgen kotlin out/kotlin
echo "out/swift, out/kotlin에 만들었어요"
