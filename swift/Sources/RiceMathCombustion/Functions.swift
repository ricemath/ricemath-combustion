// DO NOT EDIT: this file is written by tools/gen_swift.py from the C headers.
// Change the generator, then run it again.
import CRiceMathCombustion

/// Returns equilibrium workspace length in float values.
public func equilibriumWorkLen(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_work_len(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns equilibrium workspace length in float values.
public func equilibriumWorkLenFloat(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_work_len_f32(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Mixture heat capacity divided by R.
public func mixtureCpR(thermo: [Thermo], n: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Double = 0
    let status = rm_combustion_mixture_cp_r(h_thermo.pointer, h_thermo.count, p_n, n.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Mixture heat capacity divided by R.
public func mixtureCpR(thermo: [ThermoFloat], n: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Float = 0
    let status = rm_combustion_mixture_cp_r_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Mixture enthalpy divided by R.
public func mixtureHR(thermo: [Thermo], n: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Double = 0
    let status = rm_combustion_mixture_h_r(h_thermo.pointer, h_thermo.count, p_n, n.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Mixture enthalpy divided by R.
public func mixtureHR(thermo: [ThermoFloat], n: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Float = 0
    let status = rm_combustion_mixture_h_r_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Mixture entropy divided by R.
public func mixtureSR(thermo: [Thermo], n: [Double], t: Double, pRatio: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Double = 0
    let status = rm_combustion_mixture_s_r(h_thermo.pointer, h_thermo.count, p_n, n.count, t, pRatio, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Mixture entropy divided by R.
public func mixtureSR(thermo: [ThermoFloat], n: [Float], t: Float, pRatio: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Float = 0
    let status = rm_combustion_mixture_s_r_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, t, pRatio, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Temperature at fixed mixture enthalpy.
public func temperatureFromEnthalpy(thermo: [Thermo], n: [Double], hR: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Double = 0
    let status = rm_combustion_temperature_from_enthalpy(h_thermo.pointer, h_thermo.count, p_n, n.count, hR, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Temperature at fixed mixture enthalpy.
public func temperatureFromEnthalpy(thermo: [ThermoFloat], n: [Float], hR: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Float = 0
    let status = rm_combustion_temperature_from_enthalpy_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, hR, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Temperature at fixed mixture entropy.
public func temperatureFromEntropy(thermo: [Thermo], n: [Double], sR: Double, pRatio: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Double = 0
    let status = rm_combustion_temperature_from_entropy(h_thermo.pointer, h_thermo.count, p_n, n.count, sR, pRatio, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Temperature at fixed mixture entropy.
public func temperatureFromEntropy(thermo: [ThermoFloat], n: [Float], sR: Float, pRatio: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Float = 0
    let status = rm_combustion_temperature_from_entropy_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, sR, pRatio, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Equilibrium at fixed temperature and pressure.
public func equilibriumTp(system: System, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium()
    let status = rm_combustion_equilibrium_tp(h_system.value, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Equilibrium(out)
}

/// Equilibrium at fixed temperature and pressure.
public func equilibriumTp(system: SystemFloat, t: Float, pRatio: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium_f32()
    let status = rm_combustion_equilibrium_tp_f32(h_system.value, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumFloat(out)
}

/// Equilibrium at fixed enthalpy and pressure.
public func equilibriumHp(system: System, hR: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium()
    let status = rm_combustion_equilibrium_hp(h_system.value, hR, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Equilibrium(out)
}

/// Equilibrium at fixed enthalpy and pressure.
public func equilibriumHp(system: SystemFloat, hR: Float, pRatio: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium_f32()
    let status = rm_combustion_equilibrium_hp_f32(h_system.value, hR, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumFloat(out)
}

/// Equilibrium at fixed entropy and pressure.
public func equilibriumSp(system: System, sR: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium()
    let status = rm_combustion_equilibrium_sp(h_system.value, sR, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Equilibrium(out)
}

/// Equilibrium at fixed entropy and pressure.
public func equilibriumSp(system: SystemFloat, sR: Float, pRatio: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium_f32()
    let status = rm_combustion_equilibrium_sp_f32(h_system.value, sR, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumFloat(out)
}

/// Returns combined Newton equilibrium workspace length in float values.
public func equilibriumNewtonWorkLen(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_newton_work_len(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns combined Newton equilibrium workspace length in float values.
public func equilibriumNewtonWorkLenFloat(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_newton_work_len_f32(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns equilibrium derivatives workspace length in float values.
public func equilibriumDerivativesWorkLen(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_derivatives_work_len(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns equilibrium derivatives workspace length in float values.
public func equilibriumDerivativesWorkLenFloat(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_derivatives_work_len_f32(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns condensed-species equilibrium workspace length in float values.
public func equilibriumCondensedWorkLen(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_condensed_work_len(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns condensed-species equilibrium workspace length in float values.
public func equilibriumCondensedWorkLenFloat(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_condensed_work_len_f32(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns ion equilibrium workspace length in float values.
public func equilibriumIonsWorkLen(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_ions_work_len(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns ion equilibrium workspace length in float values.
public func equilibriumIonsWorkLenFloat(elements: Int, species: Int) throws -> Int {
    var detail = RmCombustionErrorDetail()
    var out: Int = 0
    let status = rm_combustion_equilibrium_ions_work_len_f32(elements, species, &out, &detail)
    try check(status, detail)
    return out
}

/// Combined Newton equilibrium at fixed temperature and pressure.
public func equilibriumNewtonTp(system: System, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium()
    let status = rm_combustion_equilibrium_newton_tp(h_system.value, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Equilibrium(out)
}

/// Combined Newton equilibrium at fixed temperature and pressure.
public func equilibriumNewtonTp(system: SystemFloat, t: Float, pRatio: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium_f32()
    let status = rm_combustion_equilibrium_newton_tp_f32(h_system.value, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumFloat(out)
}

/// Combined Newton equilibrium at fixed enthalpy and pressure.
public func equilibriumNewtonHp(system: System, hR: Double, pRatio: Double, tStart: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium()
    let status = rm_combustion_equilibrium_newton_hp(h_system.value, hR, pRatio, tStart, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Equilibrium(out)
}

/// Combined Newton equilibrium at fixed enthalpy and pressure.
public func equilibriumNewtonHp(system: SystemFloat, hR: Float, pRatio: Float, tStart: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium_f32()
    let status = rm_combustion_equilibrium_newton_hp_f32(h_system.value, hR, pRatio, tStart, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumFloat(out)
}

/// Combined Newton equilibrium at fixed entropy and pressure.
public func equilibriumNewtonSp(system: System, sR: Double, pRatio: Double, tStart: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium()
    let status = rm_combustion_equilibrium_newton_sp(h_system.value, sR, pRatio, tStart, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Equilibrium(out)
}

/// Combined Newton equilibrium at fixed entropy and pressure.
public func equilibriumNewtonSp(system: SystemFloat, sR: Float, pRatio: Float, tStart: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium_f32()
    let status = rm_combustion_equilibrium_newton_sp_f32(h_system.value, sR, pRatio, tStart, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumFloat(out)
}

/// Equilibrium with heat capacity, gamma and the derivatives of the state.
public func equilibriumDerivatives(system: System, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> EquilibriumDerivatives {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibriumDerivatives()
    let status = rm_combustion_equilibrium_derivatives(h_system.value, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumDerivatives(out)
}

/// Equilibrium with heat capacity, gamma and the derivatives of the state.
public func equilibriumDerivatives(system: SystemFloat, t: Float, pRatio: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumDerivativesFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibriumDerivatives_f32()
    let status = rm_combustion_equilibrium_derivatives_f32(h_system.value, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumDerivativesFloat(out)
}

/// Equilibrium sound speed of a mixture.
public func equilibriumSoundSpeed(system: System, t: Double, pRatio: Double, molarMass: [Double], options: Options, n: inout [Double], work: inout [Double]) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out: Double = 0
    let status = rm_combustion_equilibrium_sound_speed(h_system.value, t, pRatio, p_molarMass, molarMass.count, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return out
}

/// Equilibrium sound speed of a mixture.
public func equilibriumSoundSpeed(system: SystemFloat, t: Float, pRatio: Float, molarMass: [Float], options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out: Float = 0
    let status = rm_combustion_equilibrium_sound_speed_f32(h_system.value, t, pRatio, p_molarMass, molarMass.count, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return out
}

/// Equilibrium with condensed species at fixed temperature and pressure.
public func equilibriumCondensedTp(system: System, gasSpecies: Int, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium()
    let status = rm_combustion_equilibrium_condensed_tp(h_system.value, gasSpecies, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Equilibrium(out)
}

/// Equilibrium with condensed species at fixed temperature and pressure.
public func equilibriumCondensedTp(system: SystemFloat, gasSpecies: Int, t: Float, pRatio: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium_f32()
    let status = rm_combustion_equilibrium_condensed_tp_f32(h_system.value, gasSpecies, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumFloat(out)
}

/// Equilibrium with ions at fixed temperature and pressure.
public func equilibriumIonsTp(system: System, charges: [Double], electron: Int, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_charges = cAlloc(charges)
    defer { p_charges.deallocate() }
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium()
    let status = rm_combustion_equilibrium_ions_tp(h_system.value, p_charges, charges.count, electron, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Equilibrium(out)
}

/// Equilibrium with ions at fixed temperature and pressure.
public func equilibriumIonsTp(system: SystemFloat, charges: [Float], electron: Int, t: Float, pRatio: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> EquilibriumFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_charges = cAlloc(charges)
    defer { p_charges.deallocate() }
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionEquilibrium_f32()
    let status = rm_combustion_equilibrium_ions_tp_f32(h_system.value, p_charges, charges.count, electron, t, pRatio, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return EquilibriumFloat(out)
}

/// Solves a dimensionless dense system in place; b receives the solution.
public func solveDense(n: Int, a: inout [Double], b: inout [Double]) throws {
    var detail = RmCombustionErrorDetail()
    let p_a = cAlloc(a)
    defer { p_a.deallocate() }
    let p_b = cAlloc(b)
    defer { p_b.deallocate() }
    let status = rm_combustion_solve_dense(n, p_a, a.count, p_b, b.count, &detail)
    a = cRead(p_a, a.count)
    b = cRead(p_b, b.count)
    try check(status, detail)
}

/// Solves a dimensionless dense system in place; b receives the solution.
public func solveDense(n: Int, a: inout [Float], b: inout [Float]) throws {
    var detail = RmCombustionErrorDetail()
    let p_a = cAlloc(a)
    defer { p_a.deallocate() }
    let p_b = cAlloc(b)
    defer { p_b.deallocate() }
    let status = rm_combustion_solve_dense_f32(n, p_a, a.count, p_b, b.count, &detail)
    a = cRead(p_a, a.count)
    b = cRead(p_b, b.count)
    try check(status, detail)
}

/// Mixture internal energy divided by R.
public func mixtureUR(thermo: [Thermo], n: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Double = 0
    let status = rm_combustion_mixture_u_r(h_thermo.pointer, h_thermo.count, p_n, n.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Mixture internal energy divided by R.
public func mixtureUR(thermo: [ThermoFloat], n: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Float = 0
    let status = rm_combustion_mixture_u_r_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Adiabatic flame temperature at constant pressure.
public func flameTemperatureHp(thermo: [Thermo], reactants: [Double], tReactants: Double, products: [Double]) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Double = 0
    let status = rm_combustion_flame_temperature_hp(h_thermo.pointer, h_thermo.count, p_reactants, reactants.count, tReactants, p_products, products.count, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Adiabatic flame temperature at constant pressure.
public func flameTemperatureHp(thermo: [ThermoFloat], reactants: [Float], tReactants: Float, products: [Float]) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Float = 0
    let status = rm_combustion_flame_temperature_hp_f32(h_thermo.pointer, h_thermo.count, p_reactants, reactants.count, tReactants, p_products, products.count, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Adiabatic flame temperature at constant volume.
public func flameTemperatureUv(thermo: [Thermo], reactants: [Double], tReactants: Double, products: [Double]) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Double = 0
    let status = rm_combustion_flame_temperature_uv(h_thermo.pointer, h_thermo.count, p_reactants, reactants.count, tReactants, p_products, products.count, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Adiabatic flame temperature at constant volume.
public func flameTemperatureUv(thermo: [ThermoFloat], reactants: [Float], tReactants: Float, products: [Float]) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Float = 0
    let status = rm_combustion_flame_temperature_uv_f32(h_thermo.pointer, h_thermo.count, p_reactants, reactants.count, tReactants, p_products, products.count, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Closed-vessel explosion pressure ratio.
public func explosionPressureRatio(reactants: [Double], tReactants: Double, products: [Double], tProducts: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Double = 0
    let status = rm_combustion_explosion_pressure_ratio(p_reactants, reactants.count, tReactants, p_products, products.count, tProducts, &out, &detail)
    try check(status, detail)
    return out
}

/// Closed-vessel explosion pressure ratio.
public func explosionPressureRatio(reactants: [Float], tReactants: Float, products: [Float], tProducts: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Float = 0
    let status = rm_combustion_explosion_pressure_ratio_f32(p_reactants, reactants.count, tReactants, p_products, products.count, tProducts, &out, &detail)
    try check(status, detail)
    return out
}

/// Flame temperature at constant pressure with heat loss.
public func flameTemperatureHpLoss(thermo: [Thermo], reactants: [Double], tReactants: Double, products: [Double], heatLossR: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Double = 0
    let status = rm_combustion_flame_temperature_hp_loss(h_thermo.pointer, h_thermo.count, p_reactants, reactants.count, tReactants, p_products, products.count, heatLossR, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Flame temperature at constant pressure with heat loss.
public func flameTemperatureHpLoss(thermo: [ThermoFloat], reactants: [Float], tReactants: Float, products: [Float], heatLossR: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Float = 0
    let status = rm_combustion_flame_temperature_hp_loss_f32(h_thermo.pointer, h_thermo.count, p_reactants, reactants.count, tReactants, p_products, products.count, heatLossR, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Reactant temperature for a given flame temperature.
public func preheatTemperatureHp(thermo: [Thermo], reactants: [Double], products: [Double], tFlame: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Double = 0
    let status = rm_combustion_preheat_temperature_hp(h_thermo.pointer, h_thermo.count, p_reactants, reactants.count, p_products, products.count, tFlame, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Reactant temperature for a given flame temperature.
public func preheatTemperatureHp(thermo: [ThermoFloat], reactants: [Float], products: [Float], tFlame: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_reactants = cAlloc(reactants)
    defer { p_reactants.deallocate() }
    let p_products = cAlloc(products)
    defer { p_products.deallocate() }
    var out: Float = 0
    let status = rm_combustion_preheat_temperature_hp_f32(h_thermo.pointer, h_thermo.count, p_reactants, reactants.count, p_products, products.count, tFlame, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Chapman-Jouguet detonation state.
public func cjDetonation(gamma: Double, qRt: Double) throws -> Detonation {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionDetonation()
    let status = rm_combustion_cj_detonation(gamma, qRt, &out, &detail)
    try check(status, detail)
    return Detonation(out)
}

/// Chapman-Jouguet detonation state.
public func cjDetonation(gamma: Float, qRt: Float) throws -> DetonationFloat {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionDetonation_f32()
    let status = rm_combustion_cj_detonation_f32(gamma, qRt, &out, &detail)
    try check(status, detail)
    return DetonationFloat(out)
}

/// Element totals of a species mixture; b receives the totals.
public func elementTotals(formula: [Double], n: [Double], b: inout [Double]) throws {
    var detail = RmCombustionErrorDetail()
    let p_formula = cAlloc(formula)
    defer { p_formula.deallocate() }
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_b = cAlloc(b)
    defer { p_b.deallocate() }
    let status = rm_combustion_element_totals(p_formula, formula.count, p_n, n.count, p_b, b.count, &detail)
    b = cRead(p_b, b.count)
    try check(status, detail)
}

/// Element totals of a species mixture; b receives the totals.
public func elementTotals(formula: [Float], n: [Float], b: inout [Float]) throws {
    var detail = RmCombustionErrorDetail()
    let p_formula = cAlloc(formula)
    defer { p_formula.deallocate() }
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_b = cAlloc(b)
    defer { p_b.deallocate() }
    let status = rm_combustion_element_totals_f32(p_formula, formula.count, p_n, n.count, p_b, b.count, &detail)
    b = cRead(p_b, b.count)
    try check(status, detail)
}

/// Stoichiometric fuel-to-oxidizer ratio.
public func stoichiometricRatio(valence: [Double], fuel: [Double], oxidizer: [Double]) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let p_valence = cAlloc(valence)
    defer { p_valence.deallocate() }
    let p_fuel = cAlloc(fuel)
    defer { p_fuel.deallocate() }
    let p_oxidizer = cAlloc(oxidizer)
    defer { p_oxidizer.deallocate() }
    var out: Double = 0
    let status = rm_combustion_stoichiometric_ratio(p_valence, valence.count, p_fuel, fuel.count, p_oxidizer, oxidizer.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Stoichiometric fuel-to-oxidizer ratio.
public func stoichiometricRatio(valence: [Float], fuel: [Float], oxidizer: [Float]) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let p_valence = cAlloc(valence)
    defer { p_valence.deallocate() }
    let p_fuel = cAlloc(fuel)
    defer { p_fuel.deallocate() }
    let p_oxidizer = cAlloc(oxidizer)
    defer { p_oxidizer.deallocate() }
    var out: Float = 0
    let status = rm_combustion_stoichiometric_ratio_f32(p_valence, valence.count, p_fuel, fuel.count, p_oxidizer, oxidizer.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Equivalence ratio of a fuel and oxidizer mixture.
public func equivalenceRatio(valence: [Double], fuel: [Double], oxidizer: [Double], ratio: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let p_valence = cAlloc(valence)
    defer { p_valence.deallocate() }
    let p_fuel = cAlloc(fuel)
    defer { p_fuel.deallocate() }
    let p_oxidizer = cAlloc(oxidizer)
    defer { p_oxidizer.deallocate() }
    var out: Double = 0
    let status = rm_combustion_equivalence_ratio(p_valence, valence.count, p_fuel, fuel.count, p_oxidizer, oxidizer.count, ratio, &out, &detail)
    try check(status, detail)
    return out
}

/// Equivalence ratio of a fuel and oxidizer mixture.
public func equivalenceRatio(valence: [Float], fuel: [Float], oxidizer: [Float], ratio: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let p_valence = cAlloc(valence)
    defer { p_valence.deallocate() }
    let p_fuel = cAlloc(fuel)
    defer { p_fuel.deallocate() }
    let p_oxidizer = cAlloc(oxidizer)
    defer { p_oxidizer.deallocate() }
    var out: Float = 0
    let status = rm_combustion_equivalence_ratio_f32(p_valence, valence.count, p_fuel, fuel.count, p_oxidizer, oxidizer.count, ratio, &out, &detail)
    try check(status, detail)
    return out
}

/// Reaction enthalpy divided by R.
public func reactionHR(thermo: [Thermo], nu: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Double = 0
    let status = rm_combustion_reaction_h_r(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Reaction enthalpy divided by R.
public func reactionHR(thermo: [ThermoFloat], nu: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Float = 0
    let status = rm_combustion_reaction_h_r_f32(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Natural logarithm of the equilibrium constant Kp.
public func reactionLnKp(thermo: [Thermo], nu: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Double = 0
    let status = rm_combustion_reaction_ln_kp(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Natural logarithm of the equilibrium constant Kp.
public func reactionLnKp(thermo: [ThermoFloat], nu: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Float = 0
    let status = rm_combustion_reaction_ln_kp_f32(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Reaction entropy divided by R.
public func reactionSR(thermo: [Thermo], nu: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Double = 0
    let status = rm_combustion_reaction_s_r(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Reaction entropy divided by R.
public func reactionSR(thermo: [ThermoFloat], nu: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Float = 0
    let status = rm_combustion_reaction_s_r_f32(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Reaction heat capacity divided by R.
public func reactionCpR(thermo: [Thermo], nu: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Double = 0
    let status = rm_combustion_reaction_cp_r(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Reaction heat capacity divided by R.
public func reactionCpR(thermo: [ThermoFloat], nu: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Float = 0
    let status = rm_combustion_reaction_cp_r_f32(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Natural logarithm of the concentration equilibrium constant Kc.
public func reactionLnKc(thermo: [Thermo], nu: [Double], t: Double, pRef: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Double = 0
    let status = rm_combustion_reaction_ln_kc(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, pRef, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Natural logarithm of the concentration equilibrium constant Kc.
public func reactionLnKc(thermo: [ThermoFloat], nu: [Float], t: Float, pRef: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Float = 0
    let status = rm_combustion_reaction_ln_kc_f32(h_thermo.pointer, h_thermo.count, p_nu, nu.count, t, pRef, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Modified Arrhenius forward rate constant.
public func arrheniusRate(a: Double, b: Double, eaR: Double, t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_arrhenius_rate(a, b, eaR, t, &out, &detail)
    try check(status, detail)
    return out
}

/// Modified Arrhenius forward rate constant.
public func arrheniusRate(a: Float, b: Float, eaR: Float, t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_arrhenius_rate_f32(a, b, eaR, t, &out, &detail)
    try check(status, detail)
    return out
}

/// Reverse rate constant from the forward constant and ln Kc.
public func reverseRateConstant(kf: Double, lnKc: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_reverse_rate_constant(kf, lnKc, &out, &detail)
    try check(status, detail)
    return out
}

/// Reverse rate constant from the forward constant and ln Kc.
public func reverseRateConstant(kf: Float, lnKc: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_reverse_rate_constant_f32(kf, lnKc, &out, &detail)
    try check(status, detail)
    return out
}

/// Net rate of progress of one reaction.
public func rateOfProgress(kf: Double, kr: Double, conc: [Double], nu: [Double]) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let p_conc = cAlloc(conc)
    defer { p_conc.deallocate() }
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Double = 0
    let status = rm_combustion_rate_of_progress(kf, kr, p_conc, conc.count, p_nu, nu.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Net rate of progress of one reaction.
public func rateOfProgress(kf: Float, kr: Float, conc: [Float], nu: [Float]) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let p_conc = cAlloc(conc)
    defer { p_conc.deallocate() }
    let p_nu = cAlloc(nu)
    defer { p_nu.deallocate() }
    var out: Float = 0
    let status = rm_combustion_rate_of_progress_f32(kf, kr, p_conc, conc.count, p_nu, nu.count, &out, &detail)
    try check(status, detail)
    return out
}

/// Closed-end reflected shock; ratios are region 3 over region 2.
public func reflectedShock(gamma: Double, mach: Double) throws -> ReflectedShock {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionReflectedShock()
    let status = rm_combustion_reflected_shock(gamma, mach, &out, &detail)
    try check(status, detail)
    return ReflectedShock(out)
}

/// Closed-end reflected shock; ratios are region 3 over region 2.
public func reflectedShock(gamma: Float, mach: Float) throws -> ReflectedShockFloat {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionReflectedShock_f32()
    let status = rm_combustion_reflected_shock_f32(gamma, mach, &out, &detail)
    try check(status, detail)
    return ReflectedShockFloat(out)
}

/// Equilibrium finite-area combustor and nozzle; default options.
public func rocketFiniteArea(system: System, molarMass: [Double], hR: Double, pinjRatio: Double, pinjPe: Double, acAt: Double, nInjector: inout [Double], nCombustor: inout [Double], nExit: inout [Double], work: inout [Double]) throws -> FiniteAreaRocket {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    let p_nInjector = cAlloc(nInjector)
    defer { p_nInjector.deallocate() }
    let p_nCombustor = cAlloc(nCombustor)
    defer { p_nCombustor.deallocate() }
    let p_nExit = cAlloc(nExit)
    defer { p_nExit.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionFiniteAreaRocket()
    let status = rm_combustion_rocket_finite_area(h_system.value, p_molarMass, molarMass.count, hR, pinjRatio, pinjPe, acAt, p_nInjector, nInjector.count, p_nCombustor, nCombustor.count, p_nExit, nExit.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    nInjector = cRead(p_nInjector, nInjector.count)
    nCombustor = cRead(p_nCombustor, nCombustor.count)
    nExit = cRead(p_nExit, nExit.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return FiniteAreaRocket(out)
}

/// Equilibrium finite-area combustor and nozzle; default options.
public func rocketFiniteArea(system: SystemFloat, molarMass: [Float], hR: Float, pinjRatio: Float, pinjPe: Float, acAt: Float, nInjector: inout [Float], nCombustor: inout [Float], nExit: inout [Float], work: inout [Float]) throws -> FiniteAreaRocketFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    let p_nInjector = cAlloc(nInjector)
    defer { p_nInjector.deallocate() }
    let p_nCombustor = cAlloc(nCombustor)
    defer { p_nCombustor.deallocate() }
    let p_nExit = cAlloc(nExit)
    defer { p_nExit.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionFiniteAreaRocket_f32()
    let status = rm_combustion_rocket_finite_area_f32(h_system.value, p_molarMass, molarMass.count, hR, pinjRatio, pinjPe, acAt, p_nInjector, nInjector.count, p_nCombustor, nCombustor.count, p_nExit, nExit.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    nInjector = cRead(p_nInjector, nInjector.count)
    nCombustor = cRead(p_nCombustor, nCombustor.count)
    nExit = cRead(p_nExit, nExit.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return FiniteAreaRocketFloat(out)
}

/// Equilibrium finite-area combustor and nozzle; caller options.
public func rocketFiniteAreaWithOptions(system: System, molarMass: [Double], hR: Double, pinjRatio: Double, pinjPe: Double, acAt: Double, options: Options, nInjector: inout [Double], nCombustor: inout [Double], nExit: inout [Double], work: inout [Double]) throws -> FiniteAreaRocket {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    let p_nInjector = cAlloc(nInjector)
    defer { p_nInjector.deallocate() }
    let p_nCombustor = cAlloc(nCombustor)
    defer { p_nCombustor.deallocate() }
    let p_nExit = cAlloc(nExit)
    defer { p_nExit.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionFiniteAreaRocket()
    let status = rm_combustion_rocket_finite_area_with_options(h_system.value, p_molarMass, molarMass.count, hR, pinjRatio, pinjPe, acAt, options.c, p_nInjector, nInjector.count, p_nCombustor, nCombustor.count, p_nExit, nExit.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    nInjector = cRead(p_nInjector, nInjector.count)
    nCombustor = cRead(p_nCombustor, nCombustor.count)
    nExit = cRead(p_nExit, nExit.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return FiniteAreaRocket(out)
}

/// Equilibrium finite-area combustor and nozzle; caller options.
public func rocketFiniteAreaWithOptions(system: SystemFloat, molarMass: [Float], hR: Float, pinjRatio: Float, pinjPe: Float, acAt: Float, options: OptionsFloat, nInjector: inout [Float], nCombustor: inout [Float], nExit: inout [Float], work: inout [Float]) throws -> FiniteAreaRocketFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    let p_nInjector = cAlloc(nInjector)
    defer { p_nInjector.deallocate() }
    let p_nCombustor = cAlloc(nCombustor)
    defer { p_nCombustor.deallocate() }
    let p_nExit = cAlloc(nExit)
    defer { p_nExit.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionFiniteAreaRocket_f32()
    let status = rm_combustion_rocket_finite_area_with_options_f32(h_system.value, p_molarMass, molarMass.count, hR, pinjRatio, pinjPe, acAt, options.c, p_nInjector, nInjector.count, p_nCombustor, nCombustor.count, p_nExit, nExit.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    nInjector = cRead(p_nInjector, nInjector.count)
    nCombustor = cRead(p_nCombustor, nCombustor.count)
    nExit = cRead(p_nExit, nExit.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return FiniteAreaRocketFloat(out)
}

/// Frozen specific-heat ratio of a mixture.
public func frozenGamma(thermo: [Thermo], n: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Double = 0
    let status = rm_combustion_frozen_gamma(h_thermo.pointer, h_thermo.count, p_n, n.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Frozen specific-heat ratio of a mixture.
public func frozenGamma(thermo: [ThermoFloat], n: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    var out: Float = 0
    let status = rm_combustion_frozen_gamma_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Frozen sound speed of a mixture.
public func frozenSoundSpeed(thermo: [Thermo], n: [Double], molarMass: [Double], t: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    var out: Double = 0
    let status = rm_combustion_frozen_sound_speed(h_thermo.pointer, h_thermo.count, p_n, n.count, p_molarMass, molarMass.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Frozen sound speed of a mixture.
public func frozenSoundSpeed(thermo: [ThermoFloat], n: [Float], molarMass: [Float], t: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    var out: Float = 0
    let status = rm_combustion_frozen_sound_speed_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, p_molarMass, molarMass.count, t, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return out
}

/// Frozen-composition rocket performance.
public func rocketFrozen(thermo: [Thermo], n: [Double], molarMass: [Double], tC: Double, pcPe: Double) throws -> Rocket {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermo(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    var out = RmCombustionRocket()
    let status = rm_combustion_rocket_frozen(h_thermo.pointer, h_thermo.count, p_n, n.count, p_molarMass, molarMass.count, tC, pcPe, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return Rocket(out)
}

/// Frozen-composition rocket performance.
public func rocketFrozen(thermo: [ThermoFloat], n: [Float], molarMass: [Float], tC: Float, pcPe: Float) throws -> RocketFloat {
    var detail = RmCombustionErrorDetail()
    let h_thermo = CThermoFloat(thermo)
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    var out = RmCombustionRocket_f32()
    let status = rm_combustion_rocket_frozen_f32(h_thermo.pointer, h_thermo.count, p_n, n.count, p_molarMass, molarMass.count, tC, pcPe, &out, &detail)
    withExtendedLifetime(h_thermo) {}
    try check(status, detail)
    return RocketFloat(out)
}

/// Characteristic velocity of a perfect gas.
public func characteristicVelocity(gamma: Double, rSpecific: Double, tC: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_characteristic_velocity(gamma, rSpecific, tC, &out, &detail)
    try check(status, detail)
    return out
}

/// Characteristic velocity of a perfect gas.
public func characteristicVelocity(gamma: Float, rSpecific: Float, tC: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_characteristic_velocity_f32(gamma, rSpecific, tC, &out, &detail)
    try check(status, detail)
    return out
}

/// Thrust coefficient of a perfect gas.
public func thrustCoefficient(gamma: Double, pePc: Double, paPc: Double, areaRatio: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_thrust_coefficient(gamma, pePc, paPc, areaRatio, &out, &detail)
    try check(status, detail)
    return out
}

/// Thrust coefficient of a perfect gas.
public func thrustCoefficient(gamma: Float, pePc: Float, paPc: Float, areaRatio: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_thrust_coefficient_f32(gamma, pePc, paPc, areaRatio, &out, &detail)
    try check(status, detail)
    return out
}

/// Exhaust velocity of a perfect gas.
public func exhaustVelocity(gamma: Double, rSpecific: Double, tC: Double, pePc: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_exhaust_velocity(gamma, rSpecific, tC, pePc, &out, &detail)
    try check(status, detail)
    return out
}

/// Exhaust velocity of a perfect gas.
public func exhaustVelocity(gamma: Float, rSpecific: Float, tC: Float, pePc: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_exhaust_velocity_f32(gamma, rSpecific, tC, pePc, &out, &detail)
    try check(status, detail)
    return out
}

/// Area ratio at a Mach number.
public func areaRatioFromMach(gamma: Double, mach: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_area_ratio_from_mach(gamma, mach, &out, &detail)
    try check(status, detail)
    return out
}

/// Area ratio at a Mach number.
public func areaRatioFromMach(gamma: Float, mach: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_area_ratio_from_mach_f32(gamma, mach, &out, &detail)
    try check(status, detail)
    return out
}

/// Pressure ratio at a Mach number.
public func pressureRatioFromMach(gamma: Double, mach: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_pressure_ratio_from_mach(gamma, mach, &out, &detail)
    try check(status, detail)
    return out
}

/// Pressure ratio at a Mach number.
public func pressureRatioFromMach(gamma: Float, mach: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_pressure_ratio_from_mach_f32(gamma, mach, &out, &detail)
    try check(status, detail)
    return out
}

/// Mach number at an area ratio; supersonic is 0 or 1.
public func machFromAreaRatio(gamma: Double, areaRatio: Double, supersonic: Bool) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_mach_from_area_ratio(gamma, areaRatio, supersonic ? 1 : 0, &out, &detail)
    try check(status, detail)
    return out
}

/// Mach number at an area ratio; supersonic is 0 or 1.
public func machFromAreaRatio(gamma: Float, areaRatio: Float, supersonic: Bool) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_mach_from_area_ratio_f32(gamma, areaRatio, supersonic ? 1 : 0, &out, &detail)
    try check(status, detail)
    return out
}

/// Normal-shock state across a shock.
public func normalShock(gamma: Double, mach: Double) throws -> Shock {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionShock()
    let status = rm_combustion_normal_shock(gamma, mach, &out, &detail)
    try check(status, detail)
    return Shock(out)
}

/// Normal-shock state across a shock.
public func normalShock(gamma: Float, mach: Float) throws -> ShockFloat {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionShock_f32()
    let status = rm_combustion_normal_shock_f32(gamma, mach, &out, &detail)
    try check(status, detail)
    return ShockFloat(out)
}

/// Upstream Mach number from the shock pressure ratio.
public func machFromShockPressureRatio(gamma: Double, p2P1: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_mach_from_shock_pressure_ratio(gamma, p2P1, &out, &detail)
    try check(status, detail)
    return out
}

/// Upstream Mach number from the shock pressure ratio.
public func machFromShockPressureRatio(gamma: Float, p2P1: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_mach_from_shock_pressure_ratio_f32(gamma, p2P1, &out, &detail)
    try check(status, detail)
    return out
}

/// Shifting-equilibrium rocket performance.
public func rocketShifting(system: System, molarMass: [Double], hR: Double, pcRatio: Double, pcPe: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Rocket {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystem(system)
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionRocket()
    let status = rm_combustion_rocket_shifting(h_system.value, p_molarMass, molarMass.count, hR, pcRatio, pcPe, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return Rocket(out)
}

/// Shifting-equilibrium rocket performance.
public func rocketShifting(system: SystemFloat, molarMass: [Float], hR: Float, pcRatio: Float, pcPe: Float, options: OptionsFloat, n: inout [Float], work: inout [Float]) throws -> RocketFloat {
    var detail = RmCombustionErrorDetail()
    let h_system = CSystemFloat(system)
    let p_molarMass = cAlloc(molarMass)
    defer { p_molarMass.deallocate() }
    let p_n = cAlloc(n)
    defer { p_n.deallocate() }
    let p_work = cAlloc(work)
    defer { p_work.deallocate() }
    var out = RmCombustionRocket_f32()
    let status = rm_combustion_rocket_shifting_f32(h_system.value, p_molarMass, molarMass.count, hR, pcRatio, pcPe, options.c, p_n, n.count, p_work, work.count, &out, &detail)
    withExtendedLifetime(h_system) {}
    n = cRead(p_n, n.count)
    work = cRead(p_work, work.count)
    try check(status, detail)
    return RocketFloat(out)
}

/// Lindemann falloff rate constant.
public func falloffRateLindemann(k0: Double, kinf: Double, m: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_falloff_rate_lindemann(k0, kinf, m, &out, &detail)
    try check(status, detail)
    return out
}

/// Lindemann falloff rate constant.
public func falloffRateLindemann(k0: Float, kinf: Float, m: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_falloff_rate_lindemann_f32(k0, kinf, m, &out, &detail)
    try check(status, detail)
    return out
}

/// Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1.
public func falloffRateTroe(k0: Double, kinf: Double, m: Double, t: Double, a: Double, t3: Double, t1: Double, t2: Double, hasT2: Bool) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_falloff_rate_troe(k0, kinf, m, t, a, t3, t1, t2, hasT2 ? 1 : 0, &out, &detail)
    try check(status, detail)
    return out
}

/// Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1.
public func falloffRateTroe(k0: Float, kinf: Float, m: Float, t: Float, a: Float, t3: Float, t1: Float, t2: Float, hasT2: Bool) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_falloff_rate_troe_f32(k0, kinf, m, t, a, t3, t1, t2, hasT2 ? 1 : 0, &out, &detail)
    try check(status, detail)
    return out
}

/// SRI falloff rate constant.
public func falloffRateSri(k0: Double, kinf: Double, m: Double, t: Double, a: Double, b: Double, c: Double, d: Double, e: Double) throws -> Double {
    var detail = RmCombustionErrorDetail()
    var out: Double = 0
    let status = rm_combustion_falloff_rate_sri(k0, kinf, m, t, a, b, c, d, e, &out, &detail)
    try check(status, detail)
    return out
}

/// SRI falloff rate constant.
public func falloffRateSri(k0: Float, kinf: Float, m: Float, t: Float, a: Float, b: Float, c: Float, d: Float, e: Float) throws -> Float {
    var detail = RmCombustionErrorDetail()
    var out: Float = 0
    let status = rm_combustion_falloff_rate_sri_f32(k0, kinf, m, t, a, b, c, d, e, &out, &detail)
    try check(status, detail)
    return out
}

/// Returns the low-byte error kind.
public func errorKind(code: Int32) -> Int32 {
    return rm_combustion_error_kind(code)
}

/// Returns a static nul-terminated error kind name.
public func errorKindName(code: Int32) -> String {
    return String(cString: rm_combustion_error_kind_name(code))
}

/// Returns the static nul-terminated core version.
public func version() -> String {
    return String(cString: rm_combustion_version())
}

/// Returns the static nul-terminated core version.
public func noteText(note: Int32) -> String {
    return String(cString: rm_combustion_note_text(note))
}

/// arrhenius_rate with numbers that have an uncertainty.
public func arrheniusRate(a: Measured, b: Measured, eaR: Measured, t: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_arrhenius_rate_u(a.c, b.c, eaR.c, t.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// arrhenius_rate: inputs (a, b, ea_r, t), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func arrheniusRatePropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 4, stdDev.count == 4,
        (corr?.count ?? 16) == 16 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 4) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_arrhenius_rate_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 4) })
}

/// arrhenius_rate_f32 with numbers that have an uncertainty.
public func arrheniusRate(a: MeasuredFloat, b: MeasuredFloat, eaR: MeasuredFloat, t: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_arrhenius_rate_f32_u(a.c, b.c, eaR.c, t.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// arrhenius_rate_f32: inputs (a, b, ea_r, t), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func arrheniusRatePropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 4, stdDev.count == 4,
        (corr?.count ?? 16) == 16 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 4) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_arrhenius_rate_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 4) })
}

/// reverse_rate_constant with numbers that have an uncertainty.
public func reverseRateConstant(kf: Measured, lnKc: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_reverse_rate_constant_u(kf.c, lnKc.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// reverse_rate_constant: inputs (kf, ln_kc), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func reverseRateConstantPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_reverse_rate_constant_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// reverse_rate_constant_f32 with numbers that have an uncertainty.
public func reverseRateConstant(kf: MeasuredFloat, lnKc: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_reverse_rate_constant_f32_u(kf.c, lnKc.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// reverse_rate_constant_f32: inputs (kf, ln_kc), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func reverseRateConstantPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_reverse_rate_constant_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// falloff_rate_lindemann with numbers that have an uncertainty.
public func falloffRateLindemann(k0: Measured, kinf: Measured, m: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_falloff_rate_lindemann_u(k0.c, kinf.c, m.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// falloff_rate_lindemann: inputs (k0, kinf, m), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func falloffRateLindemannPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 3, stdDev.count == 3,
        (corr?.count ?? 9) == 9 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 3) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_falloff_rate_lindemann_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 3) })
}

/// falloff_rate_lindemann_f32 with numbers that have an uncertainty.
public func falloffRateLindemann(k0: MeasuredFloat, kinf: MeasuredFloat, m: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_falloff_rate_lindemann_f32_u(k0.c, kinf.c, m.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// falloff_rate_lindemann_f32: inputs (k0, kinf, m), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func falloffRateLindemannPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 3, stdDev.count == 3,
        (corr?.count ?? 9) == 9 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 3) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_falloff_rate_lindemann_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 3) })
}

/// falloff_rate_troe with numbers that have an uncertainty.
public func falloffRateTroe(k0: Measured, kinf: Measured, m: Measured, t: Measured, a: Measured, t3: Measured, t1: Measured, t2: Measured, hasT2: Bool) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_falloff_rate_troe_u(k0.c, kinf.c, m.c, t.c, a.c, t3.c, t1.c, t2.c, hasT2 ? 1 : 0, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// falloff_rate_troe: inputs (k0, kinf, m, t, a, t3, t1, t2), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func falloffRateTroePropagate(value: [Double], stdDev: [Double], hasT2: Bool, corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 8, stdDev.count == 8,
        (corr?.count ?? 64) == 64 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 8) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_falloff_rate_troe_propagate(p_value, p_std, p_corr, hasT2 ? 1 : 0, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 8) })
}

/// falloff_rate_troe_f32 with numbers that have an uncertainty.
public func falloffRateTroe(k0: MeasuredFloat, kinf: MeasuredFloat, m: MeasuredFloat, t: MeasuredFloat, a: MeasuredFloat, t3: MeasuredFloat, t1: MeasuredFloat, t2: MeasuredFloat, hasT2: Bool) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_falloff_rate_troe_f32_u(k0.c, kinf.c, m.c, t.c, a.c, t3.c, t1.c, t2.c, hasT2 ? 1 : 0, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// falloff_rate_troe_f32: inputs (k0, kinf, m, t, a, t3, t1, t2), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func falloffRateTroePropagate(value: [Float], stdDev: [Float], hasT2: Bool, corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 8, stdDev.count == 8,
        (corr?.count ?? 64) == 64 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 8) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_falloff_rate_troe_f32_propagate(p_value, p_std, p_corr, hasT2 ? 1 : 0, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 8) })
}

/// falloff_rate_sri with numbers that have an uncertainty.
public func falloffRateSri(k0: Measured, kinf: Measured, m: Measured, t: Measured, a: Measured, b: Measured, c: Measured, d: Measured, e: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_falloff_rate_sri_u(k0.c, kinf.c, m.c, t.c, a.c, b.c, c.c, d.c, e.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// falloff_rate_sri: inputs (k0, kinf, m, t, a, b, c, d, e), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func falloffRateSriPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 9, stdDev.count == 9,
        (corr?.count ?? 81) == 81 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 9) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_falloff_rate_sri_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 9) })
}

/// falloff_rate_sri_f32 with numbers that have an uncertainty.
public func falloffRateSri(k0: MeasuredFloat, kinf: MeasuredFloat, m: MeasuredFloat, t: MeasuredFloat, a: MeasuredFloat, b: MeasuredFloat, c: MeasuredFloat, d: MeasuredFloat, e: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_falloff_rate_sri_f32_u(k0.c, kinf.c, m.c, t.c, a.c, b.c, c.c, d.c, e.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// falloff_rate_sri_f32: inputs (k0, kinf, m, t, a, b, c, d, e), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func falloffRateSriPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 9, stdDev.count == 9,
        (corr?.count ?? 81) == 81 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 9) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_falloff_rate_sri_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 9) })
}

/// characteristic_velocity with numbers that have an uncertainty.
public func characteristicVelocity(gamma: Measured, rSpecific: Measured, tC: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_characteristic_velocity_u(gamma.c, rSpecific.c, tC.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// characteristic_velocity: inputs (gamma, r_specific, t_c), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func characteristicVelocityPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 3, stdDev.count == 3,
        (corr?.count ?? 9) == 9 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 3) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_characteristic_velocity_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 3) })
}

/// characteristic_velocity_f32 with numbers that have an uncertainty.
public func characteristicVelocity(gamma: MeasuredFloat, rSpecific: MeasuredFloat, tC: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_characteristic_velocity_f32_u(gamma.c, rSpecific.c, tC.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// characteristic_velocity_f32: inputs (gamma, r_specific, t_c), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func characteristicVelocityPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 3, stdDev.count == 3,
        (corr?.count ?? 9) == 9 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 3) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_characteristic_velocity_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 3) })
}

/// thrust_coefficient with numbers that have an uncertainty.
public func thrustCoefficient(gamma: Measured, pePc: Measured, paPc: Measured, areaRatio: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_thrust_coefficient_u(gamma.c, pePc.c, paPc.c, areaRatio.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// thrust_coefficient: inputs (gamma, pe_pc, pa_pc, area_ratio), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func thrustCoefficientPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 4, stdDev.count == 4,
        (corr?.count ?? 16) == 16 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 4) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_thrust_coefficient_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 4) })
}

/// thrust_coefficient_f32 with numbers that have an uncertainty.
public func thrustCoefficient(gamma: MeasuredFloat, pePc: MeasuredFloat, paPc: MeasuredFloat, areaRatio: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_thrust_coefficient_f32_u(gamma.c, pePc.c, paPc.c, areaRatio.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// thrust_coefficient_f32: inputs (gamma, pe_pc, pa_pc, area_ratio), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func thrustCoefficientPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 4, stdDev.count == 4,
        (corr?.count ?? 16) == 16 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 4) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_thrust_coefficient_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 4) })
}

/// exhaust_velocity with numbers that have an uncertainty.
public func exhaustVelocity(gamma: Measured, rSpecific: Measured, tC: Measured, pePc: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_exhaust_velocity_u(gamma.c, rSpecific.c, tC.c, pePc.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// exhaust_velocity: inputs (gamma, r_specific, t_c, pe_pc), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func exhaustVelocityPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 4, stdDev.count == 4,
        (corr?.count ?? 16) == 16 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 4) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_exhaust_velocity_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 4) })
}

/// exhaust_velocity_f32 with numbers that have an uncertainty.
public func exhaustVelocity(gamma: MeasuredFloat, rSpecific: MeasuredFloat, tC: MeasuredFloat, pePc: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_exhaust_velocity_f32_u(gamma.c, rSpecific.c, tC.c, pePc.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// exhaust_velocity_f32: inputs (gamma, r_specific, t_c, pe_pc), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func exhaustVelocityPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 4, stdDev.count == 4,
        (corr?.count ?? 16) == 16 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 4) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_exhaust_velocity_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 4) })
}

/// area_ratio_from_mach with numbers that have an uncertainty.
public func areaRatioFromMach(gamma: Measured, mach: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_area_ratio_from_mach_u(gamma.c, mach.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// area_ratio_from_mach: inputs (gamma, mach), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func areaRatioFromMachPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_area_ratio_from_mach_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// area_ratio_from_mach_f32 with numbers that have an uncertainty.
public func areaRatioFromMach(gamma: MeasuredFloat, mach: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_area_ratio_from_mach_f32_u(gamma.c, mach.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// area_ratio_from_mach_f32: inputs (gamma, mach), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func areaRatioFromMachPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_area_ratio_from_mach_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// pressure_ratio_from_mach with numbers that have an uncertainty.
public func pressureRatioFromMach(gamma: Measured, mach: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_pressure_ratio_from_mach_u(gamma.c, mach.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// pressure_ratio_from_mach: inputs (gamma, mach), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func pressureRatioFromMachPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_pressure_ratio_from_mach_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// pressure_ratio_from_mach_f32 with numbers that have an uncertainty.
public func pressureRatioFromMach(gamma: MeasuredFloat, mach: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_pressure_ratio_from_mach_f32_u(gamma.c, mach.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// pressure_ratio_from_mach_f32: inputs (gamma, mach), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func pressureRatioFromMachPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_pressure_ratio_from_mach_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// mach_from_area_ratio with numbers that have an uncertainty.
public func machFromAreaRatio(gamma: Measured, areaRatio: Measured, supersonic: Bool) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_mach_from_area_ratio_u(gamma.c, areaRatio.c, supersonic ? 1 : 0, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// mach_from_area_ratio: inputs (gamma, area_ratio), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func machFromAreaRatioPropagate(value: [Double], stdDev: [Double], supersonic: Bool, corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_mach_from_area_ratio_propagate(p_value, p_std, p_corr, supersonic ? 1 : 0, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// mach_from_area_ratio_f32 with numbers that have an uncertainty.
public func machFromAreaRatio(gamma: MeasuredFloat, areaRatio: MeasuredFloat, supersonic: Bool) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_mach_from_area_ratio_f32_u(gamma.c, areaRatio.c, supersonic ? 1 : 0, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// mach_from_area_ratio_f32: inputs (gamma, area_ratio), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func machFromAreaRatioPropagate(value: [Float], stdDev: [Float], supersonic: Bool, corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_mach_from_area_ratio_f32_propagate(p_value, p_std, p_corr, supersonic ? 1 : 0, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// mach_from_shock_pressure_ratio with numbers that have an uncertainty.
public func machFromShockPressureRatio(gamma: Measured, p2P1: Measured) throws -> MeasuredResult {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out()
    let status = rm_combustion_mach_from_shock_pressure_ratio_u(gamma.c, p2P1.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

/// mach_from_shock_pressure_ratio: inputs (gamma, p2_p1), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func machFromShockPressureRatioPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_mach_from_shock_pressure_ratio_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// mach_from_shock_pressure_ratio_f32 with numbers that have an uncertainty.
public func machFromShockPressureRatio(gamma: MeasuredFloat, p2P1: MeasuredFloat) throws -> MeasuredResultFloat {
    var detail = RmCombustionErrorDetail()
    var out = rm_measured_out_f32()
    let status = rm_combustion_mach_from_shock_pressure_ratio_f32_u(gamma.c, p2P1.c, &out, &detail)
    try check(status, detail)
    return MeasuredResultFloat(out)
}

/// mach_from_shock_pressure_ratio_f32: inputs (gamma, p2_p1), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func machFromShockPressureRatioPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 1)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 1)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 2) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_mach_from_shock_pressure_ratio_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 1), stdDev: cRead(o_std, 1), note: cRead(o_note, 1),
        gradient: o_grad.map { cRead($0, 2) })
}

/// cj_detonation with numbers that have an uncertainty.
public func cjDetonation(gamma: Measured, qRt: Measured) throws -> DetonationU {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionDetonationU()
    let status = rm_combustion_cj_detonation_u(gamma.c, qRt.c, &out, &detail)
    try check(status, detail)
    return DetonationU(out)
}

/// cj_detonation: inputs (gamma, q_rt), 4 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func cjDetonationPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 4)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 4)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 4)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 8) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_cj_detonation_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 4), stdDev: cRead(o_std, 4), note: cRead(o_note, 4),
        gradient: o_grad.map { cRead($0, 8) })
}

/// cj_detonation_f32 with numbers that have an uncertainty.
public func cjDetonation(gamma: MeasuredFloat, qRt: MeasuredFloat) throws -> DetonationUFloat {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionDetonationU_f32()
    let status = rm_combustion_cj_detonation_f32_u(gamma.c, qRt.c, &out, &detail)
    try check(status, detail)
    return DetonationUFloat(out)
}

/// cj_detonation_f32: inputs (gamma, q_rt), 4 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func cjDetonationPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 4)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 4)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 4)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 8) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_cj_detonation_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 4), stdDev: cRead(o_std, 4), note: cRead(o_note, 4),
        gradient: o_grad.map { cRead($0, 8) })
}

/// reflected_shock with numbers that have an uncertainty.
public func reflectedShock(gamma: Measured, mach: Measured) throws -> ReflectedShockU {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionReflectedShockU()
    let status = rm_combustion_reflected_shock_u(gamma.c, mach.c, &out, &detail)
    try check(status, detail)
    return ReflectedShockU(out)
}

/// reflected_shock: inputs (gamma, mach), 4 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func reflectedShockPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 4)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 4)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 4)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 8) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_reflected_shock_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 4), stdDev: cRead(o_std, 4), note: cRead(o_note, 4),
        gradient: o_grad.map { cRead($0, 8) })
}

/// reflected_shock_f32 with numbers that have an uncertainty.
public func reflectedShock(gamma: MeasuredFloat, mach: MeasuredFloat) throws -> ReflectedShockUFloat {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionReflectedShockU_f32()
    let status = rm_combustion_reflected_shock_f32_u(gamma.c, mach.c, &out, &detail)
    try check(status, detail)
    return ReflectedShockUFloat(out)
}

/// reflected_shock_f32: inputs (gamma, mach), 4 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func reflectedShockPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 4)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 4)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 4)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 8) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_reflected_shock_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 4), stdDev: cRead(o_std, 4), note: cRead(o_note, 4),
        gradient: o_grad.map { cRead($0, 8) })
}

/// normal_shock with numbers that have an uncertainty.
public func normalShock(gamma: Measured, mach: Measured) throws -> ShockU {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionShockU()
    let status = rm_combustion_normal_shock_u(gamma.c, mach.c, &out, &detail)
    try check(status, detail)
    return ShockU(out)
}

/// normal_shock: inputs (gamma, mach), 5 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func normalShockPropagate(value: [Double], stdDev: [Double], corr: [Double]? = nil, gradient: Bool = false) throws -> Propagated {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Double>.allocate(capacity: 5)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Double>.allocate(capacity: 5)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 5)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Double>? = gradient ? .allocate(capacity: 10) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_normal_shock_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return Propagated(
        value: cRead(o_value, 5), stdDev: cRead(o_std, 5), note: cRead(o_note, 5),
        gradient: o_grad.map { cRead($0, 10) })
}

/// normal_shock_f32 with numbers that have an uncertainty.
public func normalShock(gamma: MeasuredFloat, mach: MeasuredFloat) throws -> ShockUFloat {
    var detail = RmCombustionErrorDetail()
    var out = RmCombustionShockU_f32()
    let status = rm_combustion_normal_shock_f32_u(gamma.c, mach.c, &out, &detail)
    try check(status, detail)
    return ShockUFloat(out)
}

/// normal_shock_f32: inputs (gamma, mach), 5 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL.
public func normalShockPropagate(value: [Float], stdDev: [Float], corr: [Float]? = nil, gradient: Bool = false) throws -> PropagatedFloat {
    guard value.count == 2, stdDev.count == 2,
        (corr?.count ?? 4) == 4 else {
        throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")
    }
    var detail = RmCombustionErrorDetail()
    let p_value = cAlloc(value); defer { p_value.deallocate() }
    let p_std = cAlloc(stdDev); defer { p_std.deallocate() }
    let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}
    let p_corr = p_corr_buffer
    let o_value = UnsafeMutablePointer<Float>.allocate(capacity: 5)
    defer { o_value.deallocate() }
    let o_std = UnsafeMutablePointer<Float>.allocate(capacity: 5)
    defer { o_std.deallocate() }
    let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: 5)
    defer { o_note.deallocate() }
    let o_grad: UnsafeMutablePointer<Float>? = gradient ? .allocate(capacity: 10) : nil
    defer { o_grad?.deallocate() }
    let status = rm_combustion_normal_shock_f32_propagate(p_value, p_std, p_corr, o_value, o_std, o_note, o_grad, &detail)
    try check(status, detail)
    return PropagatedFloat(
        value: cRead(o_value, 5), stdDev: cRead(o_std, 5), note: cRead(o_note, 5),
        gradient: o_grad.map { cRead($0, 10) })
}
