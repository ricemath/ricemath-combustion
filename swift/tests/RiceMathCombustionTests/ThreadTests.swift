import Foundation
import RiceMathCombustion
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() throws {
        let want = try areaRatioFromMach(gamma: 1.4, mach: 2.0)
        let group = DispatchGroup()
        let lock = NSLock()
        nonisolated(unsafe) var results: [Double] = []
        nonisolated(unsafe) var failures = 0
        for _ in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for _ in 0..<1000 {
                    let v = try? areaRatioFromMach(gamma: 1.4, mach: 2.0)
                    lock.lock()
                    if let v { results.append(v) } else { failures += 1 }
                    lock.unlock()
                }
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(failures, 0)
        XCTAssertEqual(results.count, 4000)
        XCTAssertTrue(results.allSatisfy { $0 == want })
    }
}
