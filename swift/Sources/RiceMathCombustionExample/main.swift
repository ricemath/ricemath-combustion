import RiceMathCombustion

let ratio = try areaRatioFromMach(gamma: 1.4, mach: 2.0)
print("nozzle area ratio at Mach 2: \(ratio)")
let measured = try areaRatioFromMach(gamma: Measured(value: 1.4, stdDev: 0.01), mach: .exact(2.0))
print("with a standard deviation: \(measured.value) +/- \(measured.stdDev)")
do {
    _ = try areaRatioFromMach(gamma: 0.5, mach: 2.0)
} catch let error as CombustionError {
    print("kind: \(error.kind)")
    print("argument: \(error.argument)")
    print("field: \(error.field)")
    print("reason: \(error.reason)")
}
