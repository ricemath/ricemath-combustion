import Foundation
import RiceMathCombustion

/// The root of the repository, found from the path of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

struct TestFailure: Error, CustomStringConvertible {
    let description: String
}

func readLines(_ relative: String) throws -> [String] {
    let url = repoRoot.appendingPathComponent(relative)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        throw TestFailure(description: "cannot read \(relative)")
    }
    return text.split(separator: "\n", omittingEmptySubsequences: true).map(String.init)
}

func numbers(_ text: String) -> [Double] {
    text.split(separator: ",").map { Double($0)! }
}

/// A synthetic species of the fixture file: NASA 7 coefficients in two halves.
struct Species {
    let name: String
    let low: [Double]
    let high: [Double]
    let t: [Double]
    let formula: [String: Double]

    func value(_ quantity: Int32, _ t: Double) -> Double {
        let a = t < self.t[1] ? low : high
        let cp = a[0] + t * (a[1] + t * (a[2] + t * (a[3] + t * a[4])))
        let h = a[0] + t * (a[1] / 2 + t * (a[2] / 3 + t * (a[3] / 4 + t * a[4] / 5))) + a[5] / t
        let s = a[0] * log(t) + t * (a[1] + t * (a[2] / 2 + t * (a[3] / 3 + t * a[4] / 4))) + a[6]
        switch quantity {
        case 0: return cp
        case 1: return h
        case 2: return s
        default: return h - s
        }
    }

    var thermo: Thermo {
        let copy = self
        return Thermo(tLow: t[0], tHigh: t[2]) { q, temperature in copy.value(q, temperature) }
    }
}

func loadSpecies() throws -> [String: Species] {
    var out: [String: Species] = [:]
    for line in try readLines("tests/fixtures/species.tsv") {
        if line.hasPrefix("#") || line.hasPrefix("name\t") { continue }
        let f = line.components(separatedBy: "\t")
        if f[1] != "nasa7" { continue }
        let halves = f[5].components(separatedBy: "|")
        var formula: [String: Double] = [:]
        for part in f[2].split(separator: ",") {
            let kv = part.split(separator: ":")
            formula[String(kv[0])] = Double(kv[1])!
        }
        out[f[0]] = Species(
            name: f[0], low: numbers(halves[0]), high: numbers(halves[1]),
            t: numbers(f[4]), formula: formula)
    }
    return out
}
