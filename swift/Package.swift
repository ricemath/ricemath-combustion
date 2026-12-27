// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathCombustion",
    products: [
        .library(name: "RiceMathCombustion", targets: ["RiceMathCombustion"]),
        .executable(name: "RiceMathCombustionExample", targets: ["RiceMathCombustionExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathCombustion", path: "Sources/CRiceMathCombustion"),
        .target(name: "RiceMathCombustion", dependencies: ["CRiceMathCombustion"]),
        .executableTarget(
            name: "RiceMathCombustionExample", dependencies: ["RiceMathCombustion"]),
        .testTarget(
            name: "RiceMathCombustionTests", dependencies: ["RiceMathCombustion"],
            path: "tests/RiceMathCombustionTests"),
    ],
    swiftLanguageModes: [.v6]
)
