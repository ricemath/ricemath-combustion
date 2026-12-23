// Generated from capi/include/ricemath_combustion.h by a one-off script. Edit the header, not this file.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Combustion;

internal static unsafe partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumWorkLen(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_work_len_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumWorkLenF32(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mixture_cp_r")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixtureCpR(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mixture_cp_r_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixtureCpRF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mixture_h_r")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixtureHR(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mixture_h_r_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixtureHRF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mixture_s_r")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixtureSR(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double t, double pRatio, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mixture_s_r_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixtureSRF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float t, float pRatio, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_temperature_from_enthalpy")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TemperatureFromEnthalpy(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double hR, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_temperature_from_enthalpy_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TemperatureFromEnthalpyF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float hR, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_temperature_from_entropy")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TemperatureFromEntropy(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double sR, double pRatio, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_temperature_from_entropy_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TemperatureFromEntropyF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float sR, float pRatio, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_tp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumTp(NativeSystem system, double t, double pRatio, Options options, double* n, nuint nLen, double* work, nuint workLen, Equilibrium* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_tp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumTpF32(NativeSystemF32 system, float t, float pRatio, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_hp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumHp(NativeSystem system, double hR, double pRatio, Options options, double* n, nuint nLen, double* work, nuint workLen, Equilibrium* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_hp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumHpF32(NativeSystemF32 system, float hR, float pRatio, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_sp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumSp(NativeSystem system, double sR, double pRatio, Options options, double* n, nuint nLen, double* work, nuint workLen, Equilibrium* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_sp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumSpF32(NativeSystemF32 system, float sR, float pRatio, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_newton_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumNewtonWorkLen(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_newton_work_len_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumNewtonWorkLenF32(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_derivatives_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumDerivativesWorkLen(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_derivatives_work_len_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumDerivativesWorkLenF32(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_condensed_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumCondensedWorkLen(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_condensed_work_len_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumCondensedWorkLenF32(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_ions_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumIonsWorkLen(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_ions_work_len_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumIonsWorkLenF32(nuint elements, nuint species, nuint* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_newton_tp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumNewtonTp(NativeSystem system, double t, double pRatio, Options options, double* n, nuint nLen, double* work, nuint workLen, Equilibrium* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_newton_tp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumNewtonTpF32(NativeSystemF32 system, float t, float pRatio, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_newton_hp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumNewtonHp(NativeSystem system, double hR, double pRatio, double tStart, Options options, double* n, nuint nLen, double* work, nuint workLen, Equilibrium* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_newton_hp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumNewtonHpF32(NativeSystemF32 system, float hR, float pRatio, float tStart, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_newton_sp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumNewtonSp(NativeSystem system, double sR, double pRatio, double tStart, Options options, double* n, nuint nLen, double* work, nuint workLen, Equilibrium* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_newton_sp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumNewtonSpF32(NativeSystemF32 system, float sR, float pRatio, float tStart, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_derivatives")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumDerivatives(NativeSystem system, double t, double pRatio, Options options, double* n, nuint nLen, double* work, nuint workLen, EquilibriumDerivatives* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_derivatives_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumDerivativesF32(NativeSystemF32 system, float t, float pRatio, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumDerivativesF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_sound_speed")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumSoundSpeed(NativeSystem system, double t, double pRatio, double* molarMass, nuint molarMassLen, Options options, double* n, nuint nLen, double* work, nuint workLen, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_sound_speed_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumSoundSpeedF32(NativeSystemF32 system, float t, float pRatio, float* molarMass, nuint molarMassLen, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_condensed_tp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumCondensedTp(NativeSystem system, nuint gasSpecies, double t, double pRatio, Options options, double* n, nuint nLen, double* work, nuint workLen, Equilibrium* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_condensed_tp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumCondensedTpF32(NativeSystemF32 system, nuint gasSpecies, float t, float pRatio, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_ions_tp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumIonsTp(NativeSystem system, double* charges, nuint chargesLen, nuint electron, double t, double pRatio, Options options, double* n, nuint nLen, double* work, nuint workLen, Equilibrium* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equilibrium_ions_tp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquilibriumIonsTpF32(NativeSystemF32 system, float* charges, nuint chargesLen, nuint electron, float t, float pRatio, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, EquilibriumF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_solve_dense")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int SolveDense(nuint n, double* a, nuint aLen, double* b, nuint bLen, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_solve_dense_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int SolveDenseF32(nuint n, float* a, nuint aLen, float* b, nuint bLen, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mixture_u_r")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixtureUR(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mixture_u_r_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixtureURF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_flame_temperature_hp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FlameTemperatureHp(NativeThermo* thermo, nuint thermoLen, double* reactants, nuint reactantsLen, double tReactants, double* products, nuint productsLen, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_flame_temperature_hp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FlameTemperatureHpF32(NativeThermoF32* thermo, nuint thermoLen, float* reactants, nuint reactantsLen, float tReactants, float* products, nuint productsLen, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_flame_temperature_uv")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FlameTemperatureUv(NativeThermo* thermo, nuint thermoLen, double* reactants, nuint reactantsLen, double tReactants, double* products, nuint productsLen, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_flame_temperature_uv_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FlameTemperatureUvF32(NativeThermoF32* thermo, nuint thermoLen, float* reactants, nuint reactantsLen, float tReactants, float* products, nuint productsLen, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_explosion_pressure_ratio")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ExplosionPressureRatio(double* reactants, nuint reactantsLen, double tReactants, double* products, nuint productsLen, double tProducts, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_explosion_pressure_ratio_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ExplosionPressureRatioF32(float* reactants, nuint reactantsLen, float tReactants, float* products, nuint productsLen, float tProducts, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_flame_temperature_hp_loss")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FlameTemperatureHpLoss(NativeThermo* thermo, nuint thermoLen, double* reactants, nuint reactantsLen, double tReactants, double* products, nuint productsLen, double heatLossR, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_flame_temperature_hp_loss_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FlameTemperatureHpLossF32(NativeThermoF32* thermo, nuint thermoLen, float* reactants, nuint reactantsLen, float tReactants, float* products, nuint productsLen, float heatLossR, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_preheat_temperature_hp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int PreheatTemperatureHp(NativeThermo* thermo, nuint thermoLen, double* reactants, nuint reactantsLen, double* products, nuint productsLen, double tFlame, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_preheat_temperature_hp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int PreheatTemperatureHpF32(NativeThermoF32* thermo, nuint thermoLen, float* reactants, nuint reactantsLen, float* products, nuint productsLen, float tFlame, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_cj_detonation")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CjDetonation(double gamma, double qRt, Detonation* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_cj_detonation_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CjDetonationF32(float gamma, float qRt, DetonationF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_element_totals")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ElementTotals(double* formula, nuint formulaLen, double* n, nuint nLen, double* b, nuint bLen, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_element_totals_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ElementTotalsF32(float* formula, nuint formulaLen, float* n, nuint nLen, float* b, nuint bLen, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_stoichiometric_ratio")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int StoichiometricRatio(double* valence, nuint valenceLen, double* fuel, nuint fuelLen, double* oxidizer, nuint oxidizerLen, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_stoichiometric_ratio_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int StoichiometricRatioF32(float* valence, nuint valenceLen, float* fuel, nuint fuelLen, float* oxidizer, nuint oxidizerLen, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equivalence_ratio")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquivalenceRatio(double* valence, nuint valenceLen, double* fuel, nuint fuelLen, double* oxidizer, nuint oxidizerLen, double ratio, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_equivalence_ratio_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EquivalenceRatioF32(float* valence, nuint valenceLen, float* fuel, nuint fuelLen, float* oxidizer, nuint oxidizerLen, float ratio, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_h_r")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionHR(NativeThermo* thermo, nuint thermoLen, double* nu, nuint nuLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_h_r_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionHRF32(NativeThermoF32* thermo, nuint thermoLen, float* nu, nuint nuLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_ln_kp")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionLnKp(NativeThermo* thermo, nuint thermoLen, double* nu, nuint nuLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_ln_kp_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionLnKpF32(NativeThermoF32* thermo, nuint thermoLen, float* nu, nuint nuLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_s_r")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionSR(NativeThermo* thermo, nuint thermoLen, double* nu, nuint nuLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_s_r_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionSRF32(NativeThermoF32* thermo, nuint thermoLen, float* nu, nuint nuLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_cp_r")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionCpR(NativeThermo* thermo, nuint thermoLen, double* nu, nuint nuLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_cp_r_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionCpRF32(NativeThermoF32* thermo, nuint thermoLen, float* nu, nuint nuLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_ln_kc")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionLnKc(NativeThermo* thermo, nuint thermoLen, double* nu, nuint nuLen, double t, double pRef, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reaction_ln_kc_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReactionLnKcF32(NativeThermoF32* thermo, nuint thermoLen, float* nu, nuint nuLen, float t, float pRef, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_arrhenius_rate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ArrheniusRate(double a, double b, double eaR, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_arrhenius_rate_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ArrheniusRateF32(float a, float b, float eaR, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reverse_rate_constant")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReverseRateConstant(double kf, double lnKc, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reverse_rate_constant_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReverseRateConstantF32(float kf, float lnKc, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rate_of_progress")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RateOfProgress(double kf, double kr, double* conc, nuint concLen, double* nu, nuint nuLen, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rate_of_progress_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RateOfProgressF32(float kf, float kr, float* conc, nuint concLen, float* nu, nuint nuLen, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reflected_shock")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReflectedShock(double gamma, double mach, ReflectedShock* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_reflected_shock_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ReflectedShockF32(float gamma, float mach, ReflectedShockF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rocket_finite_area")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RocketFiniteArea(NativeSystem system, double* molarMass, nuint molarMassLen, double hR, double pinjRatio, double pinjPe, double acAt, double* nInjector, nuint nInjectorLen, double* nCombustor, nuint nCombustorLen, double* nExit, nuint nExitLen, double* work, nuint workLen, FiniteAreaRocket* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rocket_finite_area_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RocketFiniteAreaF32(NativeSystemF32 system, float* molarMass, nuint molarMassLen, float hR, float pinjRatio, float pinjPe, float acAt, float* nInjector, nuint nInjectorLen, float* nCombustor, nuint nCombustorLen, float* nExit, nuint nExitLen, float* work, nuint workLen, FiniteAreaRocketF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rocket_finite_area_with_options")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RocketFiniteAreaWithOptions(NativeSystem system, double* molarMass, nuint molarMassLen, double hR, double pinjRatio, double pinjPe, double acAt, Options options, double* nInjector, nuint nInjectorLen, double* nCombustor, nuint nCombustorLen, double* nExit, nuint nExitLen, double* work, nuint workLen, FiniteAreaRocket* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rocket_finite_area_with_options_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RocketFiniteAreaWithOptionsF32(NativeSystemF32 system, float* molarMass, nuint molarMassLen, float hR, float pinjRatio, float pinjPe, float acAt, OptionsF32 options, float* nInjector, nuint nInjectorLen, float* nCombustor, nuint nCombustorLen, float* nExit, nuint nExitLen, float* work, nuint workLen, FiniteAreaRocketF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_frozen_gamma")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FrozenGamma(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_frozen_gamma_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FrozenGammaF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_frozen_sound_speed")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FrozenSoundSpeed(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double* molarMass, nuint molarMassLen, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_frozen_sound_speed_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FrozenSoundSpeedF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float* molarMass, nuint molarMassLen, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rocket_frozen")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RocketFrozen(NativeThermo* thermo, nuint thermoLen, double* n, nuint nLen, double* molarMass, nuint molarMassLen, double tC, double pcPe, Rocket* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rocket_frozen_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RocketFrozenF32(NativeThermoF32* thermo, nuint thermoLen, float* n, nuint nLen, float* molarMass, nuint molarMassLen, float tC, float pcPe, RocketF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_characteristic_velocity")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CharacteristicVelocity(double gamma, double rSpecific, double tC, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_characteristic_velocity_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CharacteristicVelocityF32(float gamma, float rSpecific, float tC, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_thrust_coefficient")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ThrustCoefficient(double gamma, double pePc, double paPc, double areaRatio, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_thrust_coefficient_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ThrustCoefficientF32(float gamma, float pePc, float paPc, float areaRatio, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_exhaust_velocity")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ExhaustVelocity(double gamma, double rSpecific, double tC, double pePc, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_exhaust_velocity_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ExhaustVelocityF32(float gamma, float rSpecific, float tC, float pePc, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_area_ratio_from_mach")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int AreaRatioFromMach(double gamma, double mach, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_area_ratio_from_mach_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int AreaRatioFromMachF32(float gamma, float mach, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_pressure_ratio_from_mach")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int PressureRatioFromMach(double gamma, double mach, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_pressure_ratio_from_mach_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int PressureRatioFromMachF32(float gamma, float mach, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mach_from_area_ratio")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MachFromAreaRatio(double gamma, double areaRatio, int supersonic, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mach_from_area_ratio_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MachFromAreaRatioF32(float gamma, float areaRatio, int supersonic, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_normal_shock")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NormalShock(double gamma, double mach, Shock* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_normal_shock_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NormalShockF32(float gamma, float mach, ShockF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mach_from_shock_pressure_ratio")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MachFromShockPressureRatio(double gamma, double p2P1, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_mach_from_shock_pressure_ratio_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MachFromShockPressureRatioF32(float gamma, float p2P1, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rocket_shifting")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RocketShifting(NativeSystem system, double* molarMass, nuint molarMassLen, double hR, double pcRatio, double pcPe, Options options, double* n, nuint nLen, double* work, nuint workLen, Rocket* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_rocket_shifting_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RocketShiftingF32(NativeSystemF32 system, float* molarMass, nuint molarMassLen, float hR, float pcRatio, float pcPe, OptionsF32 options, float* n, nuint nLen, float* work, nuint workLen, RocketF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_falloff_rate_lindemann")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FalloffRateLindemann(double k0, double kinf, double m, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_falloff_rate_lindemann_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FalloffRateLindemannF32(float k0, float kinf, float m, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_falloff_rate_troe")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FalloffRateTroe(double k0, double kinf, double m, double t, double a, double t3, double t1, double t2, int hasT2, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_falloff_rate_troe_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FalloffRateTroeF32(float k0, float kinf, float m, float t, float a, float t3, float t1, float t2, int hasT2, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_falloff_rate_sri")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FalloffRateSri(double k0, double kinf, double m, double t, double a, double b, double c, double d, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_combustion_falloff_rate_sri_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int FalloffRateSriF32(float k0, float kinf, float m, float t, float a, float b, float c, float d, float e, float* @out, ErrorDetail* detail);

}
