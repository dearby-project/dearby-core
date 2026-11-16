#!/bin/sh
# iOS용 묶음: 기기(arm64) · 시뮬레이터(arm64 + x86_64) xcframework와 Swift 코드를 SwiftPM 꾸러미로 만든다. macOS와 Xcode가 필요하다.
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

# build <Rust 대상>: 그 대상의 정적 라이브러리를 만들어 $work/<대상>/ 에 둔다
build() {
  cargo build -q -p dearby-ffi --lib --release --target "$1"
  mkdir -p "$work/$1"
  cp "target/$1/release/libdearby_ffi.a" "$work/$1/"
  # 디버그 정보를 뗀다(20MB → 3MB). 앱에 링크되는 코드는 같다
  xcrun strip -S -x "$work/$1/libdearby_ffi.a" 2> /dev/null
}

build aarch64-apple-ios
# 시뮬레이터 조각은 arm64와 x86_64를 한 파일로 합친다: Xcode가 시뮬레이터용을 두 구조로 함께 빌드한다(generic/platform=iOS Simulator)
build aarch64-apple-ios-sim
build x86_64-apple-ios
mkdir -p "$work/simulator"
lipo -create "$work/aarch64-apple-ios-sim/libdearby_ffi.a" "$work/x86_64-apple-ios/libdearby_ffi.a" \
  -output "$work/simulator/libdearby_ffi.a"
libraries="-library $work/aarch64-apple-ios/libdearby_ffi.a -headers $work/headers"
libraries="$libraries -library $work/simulator/libdearby_ffi.a -headers $work/headers"
if [ "${DEARBY_CORE_MACOS:-}" = 1 ]; then
  build aarch64-apple-darwin
  libraries="$libraries -library $work/aarch64-apple-darwin/libdearby_ffi.a -headers $work/headers"
fi
# shellcheck disable=SC2086
xcodebuild -create-xcframework $libraries -output "$out/DearbyCoreFFI.xcframework" > /dev/null

cp packaging/ios/Package.swift "$out/Package.swift"
write_version "$out" ios
echo "$out 에 만들었어요"
