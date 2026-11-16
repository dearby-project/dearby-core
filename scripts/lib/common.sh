# 묶는 스크립트가 함께 쓰는 것. `. scripts/lib/common.sh`로 불러 쓴다.

# rustup을 Homebrew로 깔면 PATH에 없다
if [ -d /opt/homebrew/opt/rustup/bin ]; then
  PATH="/opt/homebrew/opt/rustup/bin:$PATH"
fi
PATH="$HOME/.cargo/bin:$PATH"
export PATH

# 고정한 도구 버전. crates/wasm/Cargo.toml의 wasm-bindgen과 같아야 한다
WASM_BINDGEN_VERSION=0.2.130
# Android NDK. $ANDROID_HOME/ndk/<버전>
NDK_VERSION=27.1.12297006
# 앱의 minSdk와 같거나 낮아야 한다
ANDROID_API=26

root=$(cd "$(dirname "$0")/.." && pwd)

# 호스트용 라이브러리의 경로: host_library <debug|release>
host_library() {
  case "$(uname -s)" in
    Darwin) echo "$root/target/$1/libdearby_ffi.dylib" ;;
    *) echo "$root/target/$1/libdearby_ffi.so" ;;
  esac
}

# bindgen <swift|kotlin> <나올 폴더>
# UniFFI는 호스트용 라이브러리에서 선언을 읽는다. release는 기호를 떼어(strip) 읽을 것이 없으므로 debug로 만든다
bindgen() {
  cargo build -q -p dearby-ffi --features cli
  cargo run -q -p dearby-ffi --features cli --bin uniffi-bindgen -- \
    generate --library "$(host_library debug)" --language "$1" --out-dir "$2" --no-format
}

# 어느 코어 커밋에서 만들었는지 적는다: write_version <폴더> <묶음 이름>
write_version() {
  commit=$(git -C "$root" rev-parse HEAD)
  if [ -n "$(git -C "$root" status --porcelain)" ]; then
    commit="$commit-dirty"
  fi
  {
    echo "# dearby-core에서 만든 파일이에요. 손으로 고치지 말고 dearby-core의 scripts/vendor.sh로 다시 만드세요."
    echo "commit=$commit"
    echo "committed_at=$(git -C "$root" log -1 --format=%cI)"
    echo "bundle=$2"
    echo "rustc=$(rustc --version | cut -d' ' -f2)"
  } > "$1/CORE_VERSION"
}
