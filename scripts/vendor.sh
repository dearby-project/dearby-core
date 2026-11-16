#!/bin/sh
# 묶음을 만들어 클라이언트 저장소 안에 넣는다. 클라이언트는 그 폴더를 커밋해 Rust 없이 빌드한다.
# 넣는 폴더는 통째로 지우고 다시 만든다. 어느 코어 커밋에서 만들었는지는 그 안의 CORE_VERSION에 남는다.
#
# 쓰는 법: scripts/vendor.sh <ios|android|web> <클라이언트 저장소 경로>
#   ios      → <저장소>/Vendor/DearbyCore
#   android  → <저장소>/vendor/dearby-core
#   web      → <저장소>/vendor/dearby-core
set -eu
. "$(dirname "$0")/lib/common.sh"

if [ $# -ne 2 ] || [ ! -d "$2" ]; then
  sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//' >&2
  exit 1
fi
repository=$(cd "$2" && pwd)
case "$1" in
  ios) target="$repository/Vendor/DearbyCore" ;;
  android | web) target="$repository/vendor/dearby-core" ;;
  *)
    echo "ios · android · web 가운데 하나를 고르세요." >&2
    exit 1
    ;;
esac

if [ -n "$(git -C "$root" status --porcelain)" ]; then
  echo "주의: dearby-core에 커밋하지 않은 변경이 있어요. CORE_VERSION에 -dirty가 붙어요." >&2
fi
"$root/scripts/package-$1.sh" "$target"
cat "$target/CORE_VERSION"
