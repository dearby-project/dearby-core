#!/bin/sh
# iOS용 묶음: 기기(arm64) · 시뮬레이터(arm64) xcframework와 Swift 코드를 SwiftPM 꾸러미로 만든다. macOS와 Xcode가 필요하다.
# 쓰는 법: scripts/package-ios.sh [나올 폴더]   (기본 out/ios/DearbyCore)
#   DEARBY_CORE_MACOS=1 을 주면 macOS(arm64) 조각도 넣는다(Mac에서 꾸러미를 돌려 볼 때)
set -eu
. "$(dirname "$0")/lib/common.sh"
cd "$root"
out=${1:-out/ios/DearbyCore}

work=target/package-ios
rm -rf "$work" "$out"
mkdir -p "$work/headers/DearbyCoreFFI" "$out/Sources/DearbyCore"

bindgen swift "$work/swift"
cp "$work/swift/DearbyCoreFFI.h" "$work/headers/DearbyCoreFFI/"
# xcframework는 헤더 폴더의 module.modulemap을 읽는다
cp "$work/swift/DearbyCoreFFI.modulemap" "$work/headers/DearbyCoreFFI/module.modulemap"
cp "$work/swift/DearbyCore.swift" "$out/Sources/DearbyCore/"

targets="aarch64-apple-ios aarch64-apple-ios-sim"
if [ "${DEARBY_CORE_MACOS:-}" = 1 ]; then
  targets="$targets aarch64-apple-darwin"
fi
libraries=""
for target in $targets; do
  cargo build -q -p dearby-ffi --lib --release --target "$target"
  mkdir -p "$work/$target"
  cp "target/$target/release/libdearby_ffi.a" "$work/$target/"
  # 디버그 정보를 뗀다(20MB → 3MB). 앱에 링크되는 코드는 같다
  xcrun strip -S -x "$work/$target/libdearby_ffi.a" 2> /dev/null
  libraries="$libraries -library $work/$target/libdearby_ffi.a -headers $work/headers"
done
# shellcheck disable=SC2086
xcodebuild -create-xcframework $libraries -output "$out/DearbyCoreFFI.xcframework" > /dev/null

cp packaging/ios/Package.swift "$out/Package.swift"
write_version "$out" ios
echo "$out 에 만들었어요"
