// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "AccountingApp",
    platforms: [.iOS(.v17)],
    products: [
        .library(name: "AccountingApp", targets: ["AccountingApp"]),
    ],
    targets: [
        .target(
            name: "AccountingApp",
            path: "App",
            sources: [".", "../Features"]
        ),
        .testTarget(
            name: "AccountingAppTests",
            dependencies: ["AccountingApp"],
            path: "Tests"
        ),
    ]
)
