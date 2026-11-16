// swift-tools-version: 6.0
// dearby-core에서 만든 파일이에요. 손으로 고치지 말고 dearby-core의 scripts/vendor.sh로 다시 만드세요.
import PackageDescription

let package = Package(
  name: "DearbyCore",
  platforms: [.iOS(.v17), .macOS(.v14)],
  products: [.library(name: "DearbyCore", targets: ["DearbyCore"])],
  targets: [
    .binaryTarget(name: "DearbyCoreFFI", path: "DearbyCoreFFI.xcframework"),
    .target(name: "DearbyCore", dependencies: ["DearbyCoreFFI"]),
  ],
  swiftLanguageModes: [.v6]
)
