// DO NOT EDIT: this file is written by tools/gen_swift.py from the C headers.
// Change the generator, then run it again.
import CRiceMathCombustion

/// The quantities that a species function gives, for the first argument of the function.
public enum Quantity {
    /// Heat capacity at constant pressure divided by R.
    public static let cpR: Int32 = 0
    /// Enthalpy divided by R T.
    public static let hRT: Int32 = 1
    /// Entropy divided by R.
    public static let sR: Int32 = 2
    /// Gibbs energy divided by R T.
    public static let gRT: Int32 = 3
}

/// An error of the library: the kind, the position of the input at fault and the text.
public struct CombustionError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C library.
    public let code: Int32
    /// The position of the input at fault, counted from 1; 0 when no input is at fault.
    public let argument: Int
    /// The name of the input at fault.
    public let field: String
    /// The reason in words.
    public let reason: String
    /// The expected count, when the library gives it.
    public let expected: UInt64?
    /// The count that was found, when the library gives it.
    public let found: UInt64?
    /// The index of the item at fault, when the library gives it.
    public let index: UInt64?
    /// The expected value, when the library gives it.
    public let expectedValue: Double?
    /// The value that was found, when the library gives it.
    public let foundValue: Double?

    init(code: Int32, detail: RmCombustionErrorDetail) {
        self.code = code
        kind = ErrorKind(rawValue: code & 0xFF) ?? .unknownError
        argument = Int(code >> 8)
        field = cText(detail.field)
        reason = cText(detail.reason)
        expected = detail.set & 1 != 0 ? detail.expected : nil
        found = detail.set & 2 != 0 ? detail.found : nil
        index = detail.set & 4 != 0 ? detail.index : nil
        expectedValue = detail.set & 8 != 0 ? detail.expected_value : nil
        foundValue = detail.set & 16 != 0 ? detail.found_value : nil
    }

    init(kind: ErrorKind, field: String, reason: String) {
        self.kind = kind
        code = kind.rawValue
        argument = 0
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    public var description: String {
        "\(kind): \(field): \(reason)"
    }
}

func cText<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
}

func check(_ status: Int32, _ detail: RmCombustionErrorDetail) throws {
    if status != 0 {
        throw CombustionError(code: status, detail: detail)
    }
}

func cAlloc<E>(_ values: [E]) -> UnsafeMutablePointer<E> {
    let pointer = UnsafeMutablePointer<E>.allocate(capacity: max(values.count, 1))
    values.withUnsafeBufferPointer { buffer in
        if let base = buffer.baseAddress {
            pointer.initialize(from: base, count: values.count)
        }
    }
    return pointer
}

func cRead<E>(_ pointer: UnsafeMutablePointer<E>, _ count: Int) -> [E] {
    Array(UnsafeBufferPointer(start: pointer, count: count))
}

/// The result of a `Propagate` call.
public struct Propagated: Sendable {
    /// The value of each output.
    public let value: [Double]
    /// The standard deviation of each output.
    public let stdDev: [Double]
    /// The note of each output; 0 means nothing to report.
    public let note: [Int32]
    /// The partial derivatives, outputs by inputs, row by row; nil when not asked for.
    public let gradient: [Double]?
}

/// The result of a `Propagate` call in `Float`.
public struct PropagatedFloat: Sendable {
    /// The value of each output.
    public let value: [Float]
    /// The standard deviation of each output.
    public let stdDev: [Float]
    /// The note of each output; 0 means nothing to report.
    public let note: [Int32]
    /// The partial derivatives, outputs by inputs, row by row; nil when not asked for.
    public let gradient: [Float]?
}

extension MeasuredResult {
    /// The kind of the note: 0 nothing, 1 near a limit, 2 not available.
    public var noteKind: Int { Int(note & 0xFF) }
    /// The position of the input that the note names, counted from 0; nil when there is none.
    public var noteInput: Int? { note >> 8 == 0 ? nil : Int(note >> 8) - 1 }
}

extension MeasuredResultFloat {
    /// The kind of the note: 0 nothing, 1 near a limit, 2 not available.
    public var noteKind: Int { Int(note & 0xFF) }
    /// The position of the input that the note names, counted from 0; nil when there is none.
    public var noteInput: Int? { note >> 8 == 0 ? nil : Int(note >> 8) - 1 }
}

extension Measured {
    /// An input with no uncertainty.
    public static func exact(_ value: Double) -> Measured { Measured(value: value, stdDev: 0) }
}

extension MeasuredFloat {
    /// An input with no uncertainty.
    public static func exact(_ value: Float) -> MeasuredFloat {
        MeasuredFloat(value: value, stdDev: 0)
    }
}

final class ThermoBox: @unchecked Sendable {
    let eval: @Sendable (Int32, Double) -> Double
    init(_ eval: @escaping @Sendable (Int32, Double) -> Double) { self.eval = eval }
}

/// A species: the range of temperature in K and a function that gives one quantity.
public struct Thermo: Sendable {
    /// The lowest temperature in K.
    public var tLow: Double
    /// The highest temperature in K.
    public var tHigh: Double
    /// The function: the quantity (see `Quantity`) and the temperature in K give the value.
    public var eval: @Sendable (Int32, Double) -> Double

    public init(tLow: Double, tHigh: Double, eval: @escaping @Sendable (Int32, Double) -> Double) {
        self.tLow = tLow
        self.tHigh = tHigh
        self.eval = eval
    }
}

/// A set of species, with the formula matrix and the element totals.
public struct System: Sendable {
    /// The species.
    public var thermo: [Thermo]
    /// The formula matrix, element by element, row by row.
    public var formula: [Double]
    /// The moles of each element.
    public var b: [Double]

    public init(thermo: [Thermo], formula: [Double], b: [Double]) {
        self.thermo = thermo
        self.formula = formula
        self.b = b
    }
}

final class CThermo {
    let pointer: UnsafeMutablePointer<RmCombustionThermo>
    let count: Int
    private let boxes: [Unmanaged<ThermoBox>]

    init(_ list: [Thermo]) {
        let p = UnsafeMutablePointer<RmCombustionThermo>.allocate(capacity: max(list.count, 1))
        var held: [Unmanaged<ThermoBox>] = []
        for (i, item) in list.enumerated() {
            let box = Unmanaged.passRetained(ThermoBox(item.eval))
            held.append(box)
            (p + i).initialize(to: RmCombustionThermo(
                ctx: box.toOpaque(), t_low: item.tLow, t_high: item.tHigh,
                eval: { context, quantity, t in
                    guard let context else { return .nan }
                    return Unmanaged<ThermoBox>.fromOpaque(context).takeUnretainedValue()
                        .eval(quantity, t)
                }))
        }
        pointer = p
        boxes = held
        count = list.count
    }

    deinit {
        for box in boxes { box.release() }
        pointer.deallocate()
    }
}

final class CSystem {
    let thermo: CThermo
    let formula: UnsafeMutablePointer<Double>
    let b: UnsafeMutablePointer<Double>
    let value: RmCombustionSystem

    init(_ system: System) {
        let h = CThermo(system.thermo)
        let f = cAlloc(system.formula)
        let e = cAlloc(system.b)
        thermo = h
        formula = f
        b = e
        value = RmCombustionSystem(
            thermo: UnsafePointer(h.pointer), thermo_len: h.count,
            formula: UnsafePointer(f), formula_len: system.formula.count,
            b: UnsafePointer(e), b_len: system.b.count)
    }

    deinit {
        formula.deallocate()
        b.deallocate()
    }
}

final class ThermoBoxFloat: @unchecked Sendable {
    let eval: @Sendable (Int32, Float) -> Float
    init(_ eval: @escaping @Sendable (Int32, Float) -> Float) { self.eval = eval }
}

/// A species: the range of temperature in K and a function that gives one quantity.
public struct ThermoFloat: Sendable {
    /// The lowest temperature in K.
    public var tLow: Float
    /// The highest temperature in K.
    public var tHigh: Float
    /// The function: the quantity (see `Quantity`) and the temperature in K give the value.
    public var eval: @Sendable (Int32, Float) -> Float

    public init(tLow: Float, tHigh: Float, eval: @escaping @Sendable (Int32, Float) -> Float) {
        self.tLow = tLow
        self.tHigh = tHigh
        self.eval = eval
    }
}

/// A set of species, with the formula matrix and the element totals.
public struct SystemFloat: Sendable {
    /// The species.
    public var thermo: [ThermoFloat]
    /// The formula matrix, element by element, row by row.
    public var formula: [Float]
    /// The moles of each element.
    public var b: [Float]

    public init(thermo: [ThermoFloat], formula: [Float], b: [Float]) {
        self.thermo = thermo
        self.formula = formula
        self.b = b
    }
}

final class CThermoFloat {
    let pointer: UnsafeMutablePointer<RmCombustionThermo_f32>
    let count: Int
    private let boxes: [Unmanaged<ThermoBoxFloat>]

    init(_ list: [ThermoFloat]) {
        let p = UnsafeMutablePointer<RmCombustionThermo_f32>.allocate(capacity: max(list.count, 1))
        var held: [Unmanaged<ThermoBoxFloat>] = []
        for (i, item) in list.enumerated() {
            let box = Unmanaged.passRetained(ThermoBoxFloat(item.eval))
            held.append(box)
            (p + i).initialize(to: RmCombustionThermo_f32(
                ctx: box.toOpaque(), t_low: item.tLow, t_high: item.tHigh,
                eval: { context, quantity, t in
                    guard let context else { return .nan }
                    return Unmanaged<ThermoBoxFloat>.fromOpaque(context).takeUnretainedValue()
                        .eval(quantity, t)
                }))
        }
        pointer = p
        boxes = held
        count = list.count
    }

    deinit {
        for box in boxes { box.release() }
        pointer.deallocate()
    }
}

final class CSystemFloat {
    let thermo: CThermoFloat
    let formula: UnsafeMutablePointer<Float>
    let b: UnsafeMutablePointer<Float>
    let value: RmCombustionSystem_f32

    init(_ system: SystemFloat) {
        let h = CThermoFloat(system.thermo)
        let f = cAlloc(system.formula)
        let e = cAlloc(system.b)
        thermo = h
        formula = f
        b = e
        value = RmCombustionSystem_f32(
            thermo: UnsafePointer(h.pointer), thermo_len: h.count,
            formula: UnsafePointer(f), formula_len: system.formula.count,
            b: UnsafePointer(e), b_len: system.b.count)
    }

    deinit {
        formula.deallocate()
        b.deallocate()
    }
}
