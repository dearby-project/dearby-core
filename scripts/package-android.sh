#!/bin/sh
# Android용 묶음: arm64-v8a · armeabi-v7a · x86_64(에뮬레이터) `.so`와 Kotlin 코드. Android NDK가 필요하다($ANDROID_HOME/ndk/<버전>).
# 쓰는 법: scripts/package-android.sh [나올 폴더]   (기본 out/android/dearby-core)
#   macOS에서는 JVM 단위 테스트가 쓸 호스트용 라이브러리(host/darwin-aarch64)도 넣는다
set -eu
. "$(dirname "$0")/lib/common.sh"
cd "$root"
out=${1:-out/android/dearby-core}

sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}
ndk=${ANDROID_NDK_HOME:-$sdk/ndk/$NDK_VERSION}
toolchain=$(ls -d "$ndk"/toolchains/llvm/prebuilt/*/bin 2>/dev/null | head -n 1)
if [ -z "$toolchain" ]; then
  echo "NDK를 찾지 못했어요: $ndk" >&2
  echo "Android Studio의 SDK Manager에서 NDK $NDK_VERSION 을 깔거나 ANDROID_NDK_HOME을 넘기세요." >&2
  exit 1
fi

rm -rf "$out"
mkdir -p "$out"
bindgen kotlin "$out/kotlin"

# build <Rust 대상> <clang 이름 앞부분> <ABI 폴더>
build() {
  variable=$(echo "$1" | tr 'a-z-' 'A-Z_')
  # 16KB 쪽 크기 기기(Android 15부터)에서도 열리도록 맞춘다
  env "CARGO_TARGET_${variable}_LINKER=$toolchain/$2$ANDROID_API-clang" \
    "CARGO_TARGET_${variable}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384" \
    "CC_$(echo "$1" | tr '-' '_')=$toolchain/$2$ANDROID_API-clang" \
    "AR_$(echo "$1" | tr '-' '_')=$toolchain/llvm-ar" \
    cargo build -q -p dearby-ffi --lib --release --target "$1"
  mkdir -p "$out/jniLibs/$3"
  cp "target/$1/release/libdearby_ffi.so" "$out/jniLibs/$3/"
}
build aarch64-linux-android aarch64-linux-android arm64-v8a
build armv7-linux-androideabi armv7a-linux-androideabi armeabi-v7a
build x86_64-linux-android x86_64-linux-android x86_64

if [ "$(uname -sm)" = "Darwin arm64" ]; then
  mkdir -p "$out/host/darwin-aarch64"
  cargo build -q -p dearby-ffi --lib --release
  cp "$(host_library release)" "$out/host/darwin-aarch64/"
fi

write_version "$out" android
echo "$out 에 만들었어요"
