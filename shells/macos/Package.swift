// swift-tools-version: 6.4

import PackageDescription

let package = Package(
    name: "Synchronous",
    platforms: [.macOS(.v26)],
    targets: [
        .executableTarget(
            name: "Synchronous",
            dependencies: ["SynchronousEngine"],
            swiftSettings: [
                .enableUpcomingFeature("ExistentialAny"),
                .enableUpcomingFeature("ImmutableWeakCaptures"),
                .enableUpcomingFeature("MemberImportVisibility"),
                .enableUpcomingFeature("InferIsolatedConformances"),
                .enableUpcomingFeature("InternalImportsByDefault"),
                .enableUpcomingFeature("NonisolatedNonsendingByDefault"),
                .strictMemorySafety(),
                .treatAllWarnings(as: .error),
            ],
        ),
        .target(
            name: "SynchronousEngine",
            dependencies: ["SynchronousEngineFFI"],
            path: "Generated/SynchronousEngine",
        ),
        .binaryTarget(
            name: "SynchronousEngineFFI",
            path: "Generated/SynchronousEngineFFI.xcframework",
        ),
    ],
)
