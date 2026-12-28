import RiceMathCombustion
import XCTest

final class ErrorTests: XCTestCase {
    func testInputErrorHasKindArgumentAndField() {
        XCTAssertThrowsError(try areaRatioFromMach(gamma: 0.5, mach: 2.0)) { error in
            guard let e = error as? CombustionError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.argument, 1)
            XCTAssertEqual(e.field, "gamma")
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try areaRatioFromMach(gamma: Float(0.5), mach: Float(2.0)))
    }

    func testBadStandardDeviation() {
        XCTAssertThrowsError(
            try areaRatioFromMach(gamma: Measured(value: 1.4, stdDev: -1), mach: .exact(2.0))
        ) { error in
            XCTAssertEqual((error as? CombustionError)?.kind, .badStdDev)
        }
    }

    func testResultWithStandardDeviation() throws {
        let r = try areaRatioFromMach(gamma: Measured(value: 1.4, stdDev: 0.01), mach: .exact(2.0))
        XCTAssertEqual(r.value, 1.6875000000000004, accuracy: 1e-12)
        XCTAssertGreaterThan(r.stdDev, 0)
        XCTAssertEqual(r.note, 0)
    }

    func testPropagateAndWrongLength() throws {
        let r = try areaRatioFromMachPropagate(
            value: [1.4, 2.0], stdDev: [0.01, 0], gradient: true)
        XCTAssertEqual(r.value.count, 1)
        XCTAssertEqual(r.gradient?.count, 2)
        XCTAssertThrowsError(try areaRatioFromMachPropagate(value: [1.4], stdDev: [0.01]))
    }

    func testCallbackAndVersion() throws {
        XCTAssertFalse(version().isEmpty)
        XCTAssertFalse(errorKindName(code: 1).isEmpty)
        XCTAssertEqual(errorKind(code: 1 + 256), 1)
    }
}
