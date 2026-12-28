// DO NOT EDIT: this file is written by tools/gen_swift.py from the C headers.
// Change the generator, then run it again.
import CRiceMathCombustion

/// The kind of an error. The values are the kinds of the C library.

public enum ErrorKind: Int32, Sendable {
    case ok = 0
    case invalidInput = 1
    case outOfRange = 2
    case noSolution = 3
    case noConvergence = 4
    case singular = 5
    case nullPointer = 6
    case panic = 7
    case unknownError = 8
    case badStdDev = 9
    case badCorrelation = 10
    case unavailable = 11
}

public struct Options: Sendable {
    public var tol: Double
    public var maxIter: UInt32
    public init(tol: Double, maxIter: UInt32) {
        self.tol = tol
        self.maxIter = maxIter
    }
    init(_ c: RmCombustionOptions) {
        tol = c.tol
        maxIter = c.max_iter
    }
    var c: RmCombustionOptions {
        RmCombustionOptions(
            tol: tol, max_iter: maxIter
        )
    }
}

public struct OptionsFloat: Sendable {
    public var tol: Float
    public var maxIter: UInt32
    public init(tol: Float, maxIter: UInt32) {
        self.tol = tol
        self.maxIter = maxIter
    }
    init(_ c: RmCombustionOptions_f32) {
        tol = c.tol
        maxIter = c.max_iter
    }
    var c: RmCombustionOptions_f32 {
        RmCombustionOptions_f32(
            tol: tol, max_iter: maxIter
        )
    }
}

public struct Equilibrium: Sendable {
    public var t: Double
    public var nTotal: Double
    public var iterations: UInt32
    public init(t: Double, nTotal: Double, iterations: UInt32) {
        self.t = t
        self.nTotal = nTotal
        self.iterations = iterations
    }
    init(_ c: RmCombustionEquilibrium) {
        t = c.t
        nTotal = c.n_total
        iterations = c.iterations
    }
    var c: RmCombustionEquilibrium {
        RmCombustionEquilibrium(
            t: t, n_total: nTotal, iterations: iterations
        )
    }
}

public struct EquilibriumFloat: Sendable {
    public var t: Float
    public var nTotal: Float
    public var iterations: UInt32
    public init(t: Float, nTotal: Float, iterations: UInt32) {
        self.t = t
        self.nTotal = nTotal
        self.iterations = iterations
    }
    init(_ c: RmCombustionEquilibrium_f32) {
        t = c.t
        nTotal = c.n_total
        iterations = c.iterations
    }
    var c: RmCombustionEquilibrium_f32 {
        RmCombustionEquilibrium_f32(
            t: t, n_total: nTotal, iterations: iterations
        )
    }
}

public struct EquilibriumDerivatives: Sendable {
    public var equilibrium: Equilibrium
    public var cpR: Double
    public var cvR: Double
    public var dlnvDlnt: Double
    public var dlnvDlnp: Double
    public var gamma: Double
    public var gammaS: Double
    public init(equilibrium: Equilibrium, cpR: Double, cvR: Double, dlnvDlnt: Double, dlnvDlnp: Double, gamma: Double, gammaS: Double) {
        self.equilibrium = equilibrium
        self.cpR = cpR
        self.cvR = cvR
        self.dlnvDlnt = dlnvDlnt
        self.dlnvDlnp = dlnvDlnp
        self.gamma = gamma
        self.gammaS = gammaS
    }
    init(_ c: RmCombustionEquilibriumDerivatives) {
        equilibrium = Equilibrium(c.equilibrium)
        cpR = c.cp_r
        cvR = c.cv_r
        dlnvDlnt = c.dlnv_dlnt
        dlnvDlnp = c.dlnv_dlnp
        gamma = c.gamma
        gammaS = c.gamma_s
    }
    var c: RmCombustionEquilibriumDerivatives {
        RmCombustionEquilibriumDerivatives(
            equilibrium: equilibrium.c, cp_r: cpR, cv_r: cvR, dlnv_dlnt: dlnvDlnt, dlnv_dlnp: dlnvDlnp, gamma: gamma, gamma_s: gammaS
        )
    }
}

public struct EquilibriumDerivativesFloat: Sendable {
    public var equilibrium: EquilibriumFloat
    public var cpR: Float
    public var cvR: Float
    public var dlnvDlnt: Float
    public var dlnvDlnp: Float
    public var gamma: Float
    public var gammaS: Float
    public init(equilibrium: EquilibriumFloat, cpR: Float, cvR: Float, dlnvDlnt: Float, dlnvDlnp: Float, gamma: Float, gammaS: Float) {
        self.equilibrium = equilibrium
        self.cpR = cpR
        self.cvR = cvR
        self.dlnvDlnt = dlnvDlnt
        self.dlnvDlnp = dlnvDlnp
        self.gamma = gamma
        self.gammaS = gammaS
    }
    init(_ c: RmCombustionEquilibriumDerivatives_f32) {
        equilibrium = EquilibriumFloat(c.equilibrium)
        cpR = c.cp_r
        cvR = c.cv_r
        dlnvDlnt = c.dlnv_dlnt
        dlnvDlnp = c.dlnv_dlnp
        gamma = c.gamma
        gammaS = c.gamma_s
    }
    var c: RmCombustionEquilibriumDerivatives_f32 {
        RmCombustionEquilibriumDerivatives_f32(
            equilibrium: equilibrium.c, cp_r: cpR, cv_r: cvR, dlnv_dlnt: dlnvDlnt, dlnv_dlnp: dlnvDlnp, gamma: gamma, gamma_s: gammaS
        )
    }
}

public struct Detonation: Sendable {
    public var mach: Double
    public var pRatio: Double
    public var rhoRatio: Double
    public var tRatio: Double
    public init(mach: Double, pRatio: Double, rhoRatio: Double, tRatio: Double) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
    }
    init(_ c: RmCombustionDetonation) {
        mach = c.mach
        pRatio = c.p_ratio
        rhoRatio = c.rho_ratio
        tRatio = c.t_ratio
    }
    var c: RmCombustionDetonation {
        RmCombustionDetonation(
            mach: mach, p_ratio: pRatio, rho_ratio: rhoRatio, t_ratio: tRatio
        )
    }
}

public struct DetonationFloat: Sendable {
    public var mach: Float
    public var pRatio: Float
    public var rhoRatio: Float
    public var tRatio: Float
    public init(mach: Float, pRatio: Float, rhoRatio: Float, tRatio: Float) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
    }
    init(_ c: RmCombustionDetonation_f32) {
        mach = c.mach
        pRatio = c.p_ratio
        rhoRatio = c.rho_ratio
        tRatio = c.t_ratio
    }
    var c: RmCombustionDetonation_f32 {
        RmCombustionDetonation_f32(
            mach: mach, p_ratio: pRatio, rho_ratio: rhoRatio, t_ratio: tRatio
        )
    }
}

public struct Rocket: Sendable {
    public var tChamber: Double
    public var tThroat: Double
    public var ptPc: Double
    public var tExit: Double
    public var velocityExit: Double
    public var areaRatio: Double
    public var cstar: Double
    public var cf: Double
    public var ispVacuum: Double
    public init(tChamber: Double, tThroat: Double, ptPc: Double, tExit: Double, velocityExit: Double, areaRatio: Double, cstar: Double, cf: Double, ispVacuum: Double) {
        self.tChamber = tChamber
        self.tThroat = tThroat
        self.ptPc = ptPc
        self.tExit = tExit
        self.velocityExit = velocityExit
        self.areaRatio = areaRatio
        self.cstar = cstar
        self.cf = cf
        self.ispVacuum = ispVacuum
    }
    init(_ c: RmCombustionRocket) {
        tChamber = c.t_chamber
        tThroat = c.t_throat
        ptPc = c.pt_pc
        tExit = c.t_exit
        velocityExit = c.velocity_exit
        areaRatio = c.area_ratio
        cstar = c.cstar
        cf = c.cf
        ispVacuum = c.isp_vacuum
    }
    var c: RmCombustionRocket {
        RmCombustionRocket(
            t_chamber: tChamber, t_throat: tThroat, pt_pc: ptPc, t_exit: tExit, velocity_exit: velocityExit, area_ratio: areaRatio, cstar: cstar, cf: cf, isp_vacuum: ispVacuum
        )
    }
}

public struct RocketFloat: Sendable {
    public var tChamber: Float
    public var tThroat: Float
    public var ptPc: Float
    public var tExit: Float
    public var velocityExit: Float
    public var areaRatio: Float
    public var cstar: Float
    public var cf: Float
    public var ispVacuum: Float
    public init(tChamber: Float, tThroat: Float, ptPc: Float, tExit: Float, velocityExit: Float, areaRatio: Float, cstar: Float, cf: Float, ispVacuum: Float) {
        self.tChamber = tChamber
        self.tThroat = tThroat
        self.ptPc = ptPc
        self.tExit = tExit
        self.velocityExit = velocityExit
        self.areaRatio = areaRatio
        self.cstar = cstar
        self.cf = cf
        self.ispVacuum = ispVacuum
    }
    init(_ c: RmCombustionRocket_f32) {
        tChamber = c.t_chamber
        tThroat = c.t_throat
        ptPc = c.pt_pc
        tExit = c.t_exit
        velocityExit = c.velocity_exit
        areaRatio = c.area_ratio
        cstar = c.cstar
        cf = c.cf
        ispVacuum = c.isp_vacuum
    }
    var c: RmCombustionRocket_f32 {
        RmCombustionRocket_f32(
            t_chamber: tChamber, t_throat: tThroat, pt_pc: ptPc, t_exit: tExit, velocity_exit: velocityExit, area_ratio: areaRatio, cstar: cstar, cf: cf, isp_vacuum: ispVacuum
        )
    }
}

public struct Shock: Sendable {
    public var mach: Double
    public var pRatio: Double
    public var rhoRatio: Double
    public var tRatio: Double
    public var p0Ratio: Double
    public init(mach: Double, pRatio: Double, rhoRatio: Double, tRatio: Double, p0Ratio: Double) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
        self.p0Ratio = p0Ratio
    }
    init(_ c: RmCombustionShock) {
        mach = c.mach
        pRatio = c.p_ratio
        rhoRatio = c.rho_ratio
        tRatio = c.t_ratio
        p0Ratio = c.p0_ratio
    }
    var c: RmCombustionShock {
        RmCombustionShock(
            mach: mach, p_ratio: pRatio, rho_ratio: rhoRatio, t_ratio: tRatio, p0_ratio: p0Ratio
        )
    }
}

public struct ShockFloat: Sendable {
    public var mach: Float
    public var pRatio: Float
    public var rhoRatio: Float
    public var tRatio: Float
    public var p0Ratio: Float
    public init(mach: Float, pRatio: Float, rhoRatio: Float, tRatio: Float, p0Ratio: Float) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
        self.p0Ratio = p0Ratio
    }
    init(_ c: RmCombustionShock_f32) {
        mach = c.mach
        pRatio = c.p_ratio
        rhoRatio = c.rho_ratio
        tRatio = c.t_ratio
        p0Ratio = c.p0_ratio
    }
    var c: RmCombustionShock_f32 {
        RmCombustionShock_f32(
            mach: mach, p_ratio: pRatio, rho_ratio: rhoRatio, t_ratio: tRatio, p0_ratio: p0Ratio
        )
    }
}

public struct ReflectedShock: Sendable {
    public var mach: Double
    public var pRatio: Double
    public var rhoRatio: Double
    public var tRatio: Double
    public init(mach: Double, pRatio: Double, rhoRatio: Double, tRatio: Double) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
    }
    init(_ c: RmCombustionReflectedShock) {
        mach = c.mach
        pRatio = c.p_ratio
        rhoRatio = c.rho_ratio
        tRatio = c.t_ratio
    }
    var c: RmCombustionReflectedShock {
        RmCombustionReflectedShock(
            mach: mach, p_ratio: pRatio, rho_ratio: rhoRatio, t_ratio: tRatio
        )
    }
}

public struct ReflectedShockFloat: Sendable {
    public var mach: Float
    public var pRatio: Float
    public var rhoRatio: Float
    public var tRatio: Float
    public init(mach: Float, pRatio: Float, rhoRatio: Float, tRatio: Float) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
    }
    init(_ c: RmCombustionReflectedShock_f32) {
        mach = c.mach
        pRatio = c.p_ratio
        rhoRatio = c.rho_ratio
        tRatio = c.t_ratio
    }
    var c: RmCombustionReflectedShock_f32 {
        RmCombustionReflectedShock_f32(
            mach: mach, p_ratio: pRatio, rho_ratio: rhoRatio, t_ratio: tRatio
        )
    }
}

public struct CombustorState: Sendable {
    public var t: Double
    public var pRatio: Double
    public var velocity: Double
    public var nTotal: Double
    public init(t: Double, pRatio: Double, velocity: Double, nTotal: Double) {
        self.t = t
        self.pRatio = pRatio
        self.velocity = velocity
        self.nTotal = nTotal
    }
    init(_ c: RmCombustionCombustorState) {
        t = c.t
        pRatio = c.p_ratio
        velocity = c.velocity
        nTotal = c.n_total
    }
    var c: RmCombustionCombustorState {
        RmCombustionCombustorState(
            t: t, p_ratio: pRatio, velocity: velocity, n_total: nTotal
        )
    }
}

public struct CombustorStateFloat: Sendable {
    public var t: Float
    public var pRatio: Float
    public var velocity: Float
    public var nTotal: Float
    public init(t: Float, pRatio: Float, velocity: Float, nTotal: Float) {
        self.t = t
        self.pRatio = pRatio
        self.velocity = velocity
        self.nTotal = nTotal
    }
    init(_ c: RmCombustionCombustorState_f32) {
        t = c.t
        pRatio = c.p_ratio
        velocity = c.velocity
        nTotal = c.n_total
    }
    var c: RmCombustionCombustorState_f32 {
        RmCombustionCombustorState_f32(
            t: t, p_ratio: pRatio, velocity: velocity, n_total: nTotal
        )
    }
}

public struct FiniteAreaRocket: Sendable {
    public var injector: CombustorState
    public var combustor: CombustorState
    public var pInfRatio: Double
    public var rocket: Rocket
    public init(injector: CombustorState, combustor: CombustorState, pInfRatio: Double, rocket: Rocket) {
        self.injector = injector
        self.combustor = combustor
        self.pInfRatio = pInfRatio
        self.rocket = rocket
    }
    init(_ c: RmCombustionFiniteAreaRocket) {
        injector = CombustorState(c.injector)
        combustor = CombustorState(c.combustor)
        pInfRatio = c.p_inf_ratio
        rocket = Rocket(c.rocket)
    }
    var c: RmCombustionFiniteAreaRocket {
        RmCombustionFiniteAreaRocket(
            injector: injector.c, combustor: combustor.c, p_inf_ratio: pInfRatio, rocket: rocket.c
        )
    }
}

public struct FiniteAreaRocketFloat: Sendable {
    public var injector: CombustorStateFloat
    public var combustor: CombustorStateFloat
    public var pInfRatio: Float
    public var rocket: RocketFloat
    public init(injector: CombustorStateFloat, combustor: CombustorStateFloat, pInfRatio: Float, rocket: RocketFloat) {
        self.injector = injector
        self.combustor = combustor
        self.pInfRatio = pInfRatio
        self.rocket = rocket
    }
    init(_ c: RmCombustionFiniteAreaRocket_f32) {
        injector = CombustorStateFloat(c.injector)
        combustor = CombustorStateFloat(c.combustor)
        pInfRatio = c.p_inf_ratio
        rocket = RocketFloat(c.rocket)
    }
    var c: RmCombustionFiniteAreaRocket_f32 {
        RmCombustionFiniteAreaRocket_f32(
            injector: injector.c, combustor: combustor.c, p_inf_ratio: pInfRatio, rocket: rocket.c
        )
    }
}

public struct Measured: Sendable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ c: rm_measured) {
        value = c.value
        stdDev = c.std_dev
    }
    var c: rm_measured {
        rm_measured(
            value: value, std_dev: stdDev
        )
    }
}

public struct MeasuredFloat: Sendable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    init(_ c: rm_measured_f32) {
        value = c.value
        stdDev = c.std_dev
    }
    var c: rm_measured_f32 {
        rm_measured_f32(
            value: value, std_dev: stdDev
        )
    }
}

public struct MeasuredResult: Sendable {
    public var value: Double
    public var stdDev: Double
    public var note: Int32
    public init(value: Double, stdDev: Double, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
    var c: rm_measured_out {
        rm_measured_out(
            value: value, std_dev: stdDev, note: note
        )
    }
}

public struct MeasuredResultFloat: Sendable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32
    public init(value: Float, stdDev: Float, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
    var c: rm_measured_out_f32 {
        rm_measured_out_f32(
            value: value, std_dev: stdDev, note: note
        )
    }
}

public struct DetonationU: Sendable {
    public var mach: MeasuredResult
    public var pRatio: MeasuredResult
    public var rhoRatio: MeasuredResult
    public var tRatio: MeasuredResult
    public init(mach: MeasuredResult, pRatio: MeasuredResult, rhoRatio: MeasuredResult, tRatio: MeasuredResult) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
    }
    init(_ c: RmCombustionDetonationU) {
        mach = MeasuredResult(c.mach)
        pRatio = MeasuredResult(c.p_ratio)
        rhoRatio = MeasuredResult(c.rho_ratio)
        tRatio = MeasuredResult(c.t_ratio)
    }
    var c: RmCombustionDetonationU {
        RmCombustionDetonationU(
            mach: mach.c, p_ratio: pRatio.c, rho_ratio: rhoRatio.c, t_ratio: tRatio.c
        )
    }
}

public struct DetonationUFloat: Sendable {
    public var mach: MeasuredResultFloat
    public var pRatio: MeasuredResultFloat
    public var rhoRatio: MeasuredResultFloat
    public var tRatio: MeasuredResultFloat
    public init(mach: MeasuredResultFloat, pRatio: MeasuredResultFloat, rhoRatio: MeasuredResultFloat, tRatio: MeasuredResultFloat) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
    }
    init(_ c: RmCombustionDetonationU_f32) {
        mach = MeasuredResultFloat(c.mach)
        pRatio = MeasuredResultFloat(c.p_ratio)
        rhoRatio = MeasuredResultFloat(c.rho_ratio)
        tRatio = MeasuredResultFloat(c.t_ratio)
    }
    var c: RmCombustionDetonationU_f32 {
        RmCombustionDetonationU_f32(
            mach: mach.c, p_ratio: pRatio.c, rho_ratio: rhoRatio.c, t_ratio: tRatio.c
        )
    }
}

public struct ReflectedShockU: Sendable {
    public var mach: MeasuredResult
    public var pRatio: MeasuredResult
    public var rhoRatio: MeasuredResult
    public var tRatio: MeasuredResult
    public init(mach: MeasuredResult, pRatio: MeasuredResult, rhoRatio: MeasuredResult, tRatio: MeasuredResult) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
    }
    init(_ c: RmCombustionReflectedShockU) {
        mach = MeasuredResult(c.mach)
        pRatio = MeasuredResult(c.p_ratio)
        rhoRatio = MeasuredResult(c.rho_ratio)
        tRatio = MeasuredResult(c.t_ratio)
    }
    var c: RmCombustionReflectedShockU {
        RmCombustionReflectedShockU(
            mach: mach.c, p_ratio: pRatio.c, rho_ratio: rhoRatio.c, t_ratio: tRatio.c
        )
    }
}

public struct ReflectedShockUFloat: Sendable {
    public var mach: MeasuredResultFloat
    public var pRatio: MeasuredResultFloat
    public var rhoRatio: MeasuredResultFloat
    public var tRatio: MeasuredResultFloat
    public init(mach: MeasuredResultFloat, pRatio: MeasuredResultFloat, rhoRatio: MeasuredResultFloat, tRatio: MeasuredResultFloat) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
    }
    init(_ c: RmCombustionReflectedShockU_f32) {
        mach = MeasuredResultFloat(c.mach)
        pRatio = MeasuredResultFloat(c.p_ratio)
        rhoRatio = MeasuredResultFloat(c.rho_ratio)
        tRatio = MeasuredResultFloat(c.t_ratio)
    }
    var c: RmCombustionReflectedShockU_f32 {
        RmCombustionReflectedShockU_f32(
            mach: mach.c, p_ratio: pRatio.c, rho_ratio: rhoRatio.c, t_ratio: tRatio.c
        )
    }
}

public struct ShockU: Sendable {
    public var mach: MeasuredResult
    public var pRatio: MeasuredResult
    public var rhoRatio: MeasuredResult
    public var tRatio: MeasuredResult
    public var p0Ratio: MeasuredResult
    public init(mach: MeasuredResult, pRatio: MeasuredResult, rhoRatio: MeasuredResult, tRatio: MeasuredResult, p0Ratio: MeasuredResult) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
        self.p0Ratio = p0Ratio
    }
    init(_ c: RmCombustionShockU) {
        mach = MeasuredResult(c.mach)
        pRatio = MeasuredResult(c.p_ratio)
        rhoRatio = MeasuredResult(c.rho_ratio)
        tRatio = MeasuredResult(c.t_ratio)
        p0Ratio = MeasuredResult(c.p0_ratio)
    }
    var c: RmCombustionShockU {
        RmCombustionShockU(
            mach: mach.c, p_ratio: pRatio.c, rho_ratio: rhoRatio.c, t_ratio: tRatio.c, p0_ratio: p0Ratio.c
        )
    }
}

public struct ShockUFloat: Sendable {
    public var mach: MeasuredResultFloat
    public var pRatio: MeasuredResultFloat
    public var rhoRatio: MeasuredResultFloat
    public var tRatio: MeasuredResultFloat
    public var p0Ratio: MeasuredResultFloat
    public init(mach: MeasuredResultFloat, pRatio: MeasuredResultFloat, rhoRatio: MeasuredResultFloat, tRatio: MeasuredResultFloat, p0Ratio: MeasuredResultFloat) {
        self.mach = mach
        self.pRatio = pRatio
        self.rhoRatio = rhoRatio
        self.tRatio = tRatio
        self.p0Ratio = p0Ratio
    }
    init(_ c: RmCombustionShockU_f32) {
        mach = MeasuredResultFloat(c.mach)
        pRatio = MeasuredResultFloat(c.p_ratio)
        rhoRatio = MeasuredResultFloat(c.rho_ratio)
        tRatio = MeasuredResultFloat(c.t_ratio)
        p0Ratio = MeasuredResultFloat(c.p0_ratio)
    }
    var c: RmCombustionShockU_f32 {
        RmCombustionShockU_f32(
            mach: mach.c, p_ratio: pRatio.c, rho_ratio: rhoRatio.c, t_ratio: tRatio.c, p0_ratio: p0Ratio.c
        )
    }
}
