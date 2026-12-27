import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    func headerNames() throws -> [String] {
        var names: [String] = []
        for header in ["ricemath_combustion.h", "ricemath_combustion_uncertain.h"] {
            for line in try readLines("capi/include/\(header)") {
                guard let range = line.range(of: "rm_combustion_[a-z0-9_]+\\(", options: .regularExpression),
                    line.hasPrefix("int32_t") || line.hasPrefix("const char")
                else { continue }
                names.append(String(line[range].dropLast()))
            }
        }
        return names
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "no function was found in the C headers")
        let sources = repoRoot.appendingPathComponent("swift/Sources/RiceMathCombustion")
        var wrapper = ""
        let files = try FileManager.default.contentsOfDirectory(atPath: sources.path)
        for file in files where file.hasSuffix(".swift") {
            wrapper += try String(contentsOf: sources.appendingPathComponent(file), encoding: .utf8)
        }
        var reasons: [String: String] = [:]
        for line in try readLines("swift/not-in-this-package.tsv") where !line.hasPrefix("#") {
            let f = line.components(separatedBy: "\t")
            if f.count == 2, !f[1].isEmpty { reasons[f[0]] = f[1] }
        }
        var missing: [String] = []
        for name in names where !wrapper.contains("\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing)")
    }
}
