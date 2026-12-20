// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "tmux-name",
    platforms: [.macOS(.v26)],
    targets: [
        .target(name: "TmuxNameCore"),
        .executableTarget(name: "tmux-name", dependencies: ["TmuxNameCore"]),
        .testTarget(name: "TmuxNameCoreTests", dependencies: ["TmuxNameCore"]),
    ]
)
