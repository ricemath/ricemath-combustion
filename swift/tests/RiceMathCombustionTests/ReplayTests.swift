import Foundation
import RiceMathCombustion
import XCTest

final class ReplayTests: XCTestCase {
    func call(_ fn: String, _ input: [String: String], _ index: String,
              _ all: [String: Species]) throws -> Double? {
        func d(_ k: String) -> Double { Double(input[k]!)! }
        func thermo() -> [Thermo] { input["species"]!.split(separator: ",").map { all[String($0)]!.thermo } }
        switch fn {
        case "area_ratio_from_mach": return try areaRatioFromMach(gamma: d("gamma"), mach: d("mach"))
        case "pressure_ratio_from_mach":
            return try pressureRatioFromMach(gamma: d("gamma"), mach: d("mach"))
        case "mach_from_area_ratio":
            return try machFromAreaRatio(gamma: d("gamma"), areaRatio: d("area_ratio"), supersonic: d("supersonic") != 0)
        case "characteristic_velocity":
            return try characteristicVelocity(gamma: d("gamma"), rSpecific: d("r_specific"), tC: d("t_c"))
        case "exhaust_velocity":
            return try exhaustVelocity(gamma: d("gamma"), rSpecific: d("r_specific"), tC: d("t_c"), pePc: d("pe_pc"))
        case "thrust_coefficient":
            return try thrustCoefficient(gamma: d("gamma"), pePc: d("pe_pc"), paPc: d("pa_pc"), areaRatio: d("area_ratio"))
        case "equivalence_ratio":
            return try equivalenceRatio(
                valence: numbers(input["valence"]!), fuel: numbers(input["fuel"]!),
                oxidizer: numbers(input["oxidizer"]!), ratio: d("ratio"))
        case "stoichiometric_ratio":
            return try stoichiometricRatio(
                valence: numbers(input["valence"]!), fuel: numbers(input["fuel"]!),
                oxidizer: numbers(input["oxidizer"]!))
        case "equilibrium_work_len":
            return Double(try equilibriumWorkLen(elements: Int(d("n_elements")), species: Int(d("n_species"))))
        case "mixture_cp_r": return try mixtureCpR(thermo: thermo(), n: numbers(input["n"]!), t: d("t"))
        case "mixture_h_r": return try mixtureHR(thermo: thermo(), n: numbers(input["n"]!), t: d("t"))
        case "mixture_u_r": return try mixtureUR(thermo: thermo(), n: numbers(input["n"]!), t: d("t"))
        case "mixture_s_r":
            return try mixtureSR(thermo: thermo(), n: numbers(input["n"]!), t: d("t"), pRatio: d("p_ratio"))
        case "frozen_gamma": return try frozenGamma(thermo: thermo(), n: numbers(input["n"]!), t: d("t"))
        case "solve_dense":
            var a = numbers(input["a"]!)
            var b = numbers(input["b"]!)
            try solveDense(n: b.count, a: &a, b: &b)
            return b[Int(index.dropFirst(2))!]
        case "element_totals":
            let elements = input["elements"]!.split(separator: ",").map(String.init)
            let names = input["species"]!.split(separator: ",").map(String.init)
            var formula: [Double] = []
            for e in elements { for s in names { formula.append(all[s]!.formula[e] ?? 0) } }
            var b = [Double](repeating: 0, count: elements.count)
            try elementTotals(formula: formula, n: numbers(input["n"]!), b: &b)
            for (i, e) in elements.enumerated() where index == "b:\(e)" { return b[i] }
            throw TestFailure(description: "index \(index)")
        default: return nil
        }
    }

    func testCasesReplayAtTheJavaTolerance() throws {
        let all = try loadSpecies()
        var counts: [String: Int] = [:]
        var bad: [String] = []
        for line in try readLines("tests/fixtures/cases.tsv") {
            if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
            let f = line.components(separatedBy: "\t")
            if f[2] != "-" || f[5] != "-" { continue }
            var input: [String: String] = [:]
            for kv in f[3].split(separator: ";") {
                let i = kv.firstIndex(of: "=")!
                input[String(kv[..<i])] = String(kv[kv.index(after: i)...])
            }
            guard let got = try call(f[0], input, f[4], all) else { continue }
            let want = Double(f[6])!
            let unit = f[8] == "eps" ? Double.ulpOfOne : 1.0
            let limit = Double(f[10])! * unit * Double(f[9])!
            counts[f[0], default: 0] += 1
            if !(abs(got - want) <= limit) { bad.append("\(f[0]) \(f[3]) got \(got) want \(want)") }
        }
        print("replayed \(counts.sorted { $0.key < $1.key })")
        print("no replay in this test (the data needs a system solve or a table): equilibrium_*, rocket_*, flame_*, reaction_*")
        XCTAssertGreaterThanOrEqual(counts.count, 14)
        XCTAssertTrue(bad.isEmpty, "rows differ: \(bad)")
    }

    func testReflectedShockInDoubleAndFloat() throws {
        for single in [false, true] {
            let eps = single ? Double(Float.ulpOfOne) : Double.ulpOfOne
            let file = single ? "tests/data/reflected_shock_f32.tsv" : "tests/data/reflected_shock.tsv"
            var rows = 0
            for line in try readLines(file) {
                if ["#", "name", "function", "case"].contains(where: line.hasPrefix) { continue }
                let c = line.components(separatedBy: "\t")
                let g = Double(c[1])!, m = Double(c[2])!
                let values: [Double]
                if single {
                    let r = try reflectedShock(gamma: Float(g), mach: Float(m))
                    values = [r.mach, r.pRatio, r.rhoRatio, r.tRatio].map(Double.init)
                } else {
                    let r = try reflectedShock(gamma: g, mach: m)
                    values = [r.mach, r.pRatio, r.rhoRatio, r.tRatio]
                }
                let oracle = numbers(c[3]), scale = numbers(c[4])
                for i in 0..<4 {
                    XCTAssertLessThanOrEqual(abs(values[i] - oracle[i]), 32 * eps * scale[i], line)
                }
                rows += 1
            }
            XCTAssertGreaterThan(rows, 0)
        }
        XCTAssertThrowsError(try reflectedShock(gamma: 1.4, mach: 0.0))
        XCTAssertThrowsError(try reflectedShock(gamma: Float(1.4), mach: Float(0.0)))
    }
}
