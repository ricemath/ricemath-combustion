# Language coverage

The C headers list the callable functions. The table below explains names that differ in a binding, including generic functions and overloads. Functions still to be added are listed by language in [the gap list](../tools/language_gaps/); the checker rejects new gaps and obsolete entries. The gap list includes 22 absent plain-function bindings across the languages, covering six distinct C names. Precision and uncertainty variants remain in that list unless an existing equivalent was verified. Run `python3 -I tools/check_language_functions.py --write` after implementing a listed function to remove its gap.

| language | function | reason |
|---|---|---|
| ada | `area_ratio_from_mach_f32` | the name is Area_Ratio_From_Mach; instantiate its generic package with Float. |
| ada | `area_ratio_from_mach_u` | the name is Ricemath_Combustion_Uncertain.Area_Ratio_From_Mach; Measured inputs and results use Long_Float. |
| ada | `arrhenius_rate_f32` | the name is Arrhenius_Rate; instantiate its generic package with Float. |
| ada | `arrhenius_rate_u` | the name is Ricemath_Combustion_Uncertain.Arrhenius_Rate; Measured inputs and results use Long_Float. |
| ada | `characteristic_velocity_f32` | the name is Characteristic_Velocity; instantiate its generic package with Float. |
| ada | `characteristic_velocity_u` | the name is Ricemath_Combustion_Uncertain.Characteristic_Velocity; Measured inputs and results use Long_Float. |
| ada | `cj_detonation_f32` | the name is CJ_Detonation; instantiate its generic package with Float. |
| ada | `cj_detonation_u` | the name is Ricemath_Combustion_Uncertain.Cj_Detonation; Measured inputs and results use Long_Float. |
| ada | `element_totals_f32` | the name is Element_Totals; instantiate its generic package with Float. |
| ada | `equilibrium_condensed_tp_f32` | the name is Equilibrium_Condensed_TP; instantiate its generic package with Float. |
| ada | `equilibrium_condensed_work_len_f32` | the name is Equilibrium_Condensed_Work_Len; instantiate its generic package with Float. |
| ada | `equilibrium_derivatives_f32` | the name is Equilibrium_Derivatives; instantiate its generic package with Float. |
| ada | `equilibrium_derivatives_work_len_f32` | the name is Equilibrium_Derivatives_Work_Len; instantiate its generic package with Float. |
| ada | `equilibrium_hp_f32` | the name is Equilibrium_HP; instantiate its generic package with Float. |
| ada | `equilibrium_newton_hp_f32` | the name is Equilibrium_Newton_HP; instantiate its generic package with Float. |
| ada | `equilibrium_newton_sp_f32` | the name is Equilibrium_Newton_SP; instantiate its generic package with Float. |
| ada | `equilibrium_newton_tp_f32` | the name is Equilibrium_Newton_TP; instantiate its generic package with Float. |
| ada | `equilibrium_newton_work_len_f32` | the name is Equilibrium_Newton_Work_Len; instantiate its generic package with Float. |
| ada | `equilibrium_sound_speed_f32` | the name is Equilibrium_Sound_Speed; instantiate its generic package with Float. |
| ada | `equilibrium_sp_f32` | the name is Equilibrium_SP; instantiate its generic package with Float. |
| ada | `equilibrium_tp_f32` | the name is Equilibrium_TP; instantiate its generic package with Float. |
| ada | `equilibrium_work_len_f32` | the name is Equilibrium_Work_Len; instantiate its generic package with Float. |
| ada | `equivalence_ratio_f32` | the name is Equivalence_Ratio; instantiate its generic package with Float. |
| ada | `exhaust_velocity_f32` | the name is Exhaust_Velocity; instantiate its generic package with Float. |
| ada | `exhaust_velocity_u` | the name is Ricemath_Combustion_Uncertain.Exhaust_Velocity; Measured inputs and results use Long_Float. |
| ada | `explosion_pressure_ratio_f32` | the name is Explosion_Pressure_Ratio; instantiate its generic package with Float. |
| ada | `falloff_rate_lindemann_f32` | the name is Falloff_Rate_Lindemann; instantiate its generic package with Float. |
| ada | `falloff_rate_lindemann_u` | the name is Ricemath_Combustion_Uncertain.Falloff_Rate_Lindemann; Measured inputs and results use Long_Float. |
| ada | `falloff_rate_sri_f32` | the name is Falloff_Rate_Sri; instantiate its generic package with Float. |
| ada | `falloff_rate_sri_u` | the name is Ricemath_Combustion_Uncertain.Falloff_Rate_Sri; Measured inputs and results use Long_Float. |
| ada | `falloff_rate_troe_f32` | the name is Falloff_Rate_Troe; instantiate its generic package with Float. |
| ada | `falloff_rate_troe_u` | the name is Ricemath_Combustion_Uncertain.Falloff_Rate_Troe; Measured inputs and results use Long_Float. |
| ada | `flame_temperature_hp_f32` | the name is Flame_Temperature_HP; instantiate its generic package with Float. |
| ada | `flame_temperature_hp_loss_f32` | the name is Flame_Temperature_HP_Loss; instantiate its generic package with Float. |
| ada | `flame_temperature_uv_f32` | the name is Flame_Temperature_UV; instantiate its generic package with Float. |
| ada | `frozen_gamma_f32` | the name is Frozen_Gamma; instantiate its generic package with Float. |
| ada | `frozen_sound_speed_f32` | the name is Frozen_Sound_Speed; instantiate its generic package with Float. |
| ada | `mach_from_area_ratio_f32` | the name is Mach_From_Area_Ratio; instantiate its generic package with Float. |
| ada | `mach_from_area_ratio_u` | the name is Ricemath_Combustion_Uncertain.Mach_From_Area_Ratio; Measured inputs and results use Long_Float. |
| ada | `mach_from_shock_pressure_ratio_f32` | the name is Mach_From_Shock_Pressure_Ratio; instantiate its generic package with Float. |
| ada | `mach_from_shock_pressure_ratio_u` | the name is Ricemath_Combustion_Uncertain.Mach_From_Shock_Pressure_Ratio; Measured inputs and results use Long_Float. |
| ada | `mixture_cp_r_f32` | the name is Mixture_Cp_R; instantiate its generic package with Float. |
| ada | `mixture_h_r_f32` | the name is Mixture_H_R; instantiate its generic package with Float. |
| ada | `mixture_s_r_f32` | the name is Mixture_S_R; instantiate its generic package with Float. |
| ada | `mixture_u_r_f32` | the name is Mixture_U_R; instantiate its generic package with Float. |
| ada | `normal_shock_f32` | the name is Normal_Shock; instantiate its generic package with Float. |
| ada | `normal_shock_u` | the name is Ricemath_Combustion_Uncertain.Normal_Shock; Measured inputs and results use Long_Float. |
| ada | `preheat_temperature_hp_f32` | the name is Preheat_Temperature_HP; instantiate its generic package with Float. |
| ada | `pressure_ratio_from_mach_f32` | the name is Pressure_Ratio_From_Mach; instantiate its generic package with Float. |
| ada | `pressure_ratio_from_mach_u` | the name is Ricemath_Combustion_Uncertain.Pressure_Ratio_From_Mach; Measured inputs and results use Long_Float. |
| ada | `rate_of_progress_f32` | the name is Rate_Of_Progress; instantiate its generic package with Float. |
| ada | `reaction_cp_r_f32` | the name is Reaction_Cp_R; instantiate its generic package with Float. |
| ada | `reaction_h_r_f32` | the name is Reaction_H_R; instantiate its generic package with Float. |
| ada | `reaction_ln_kc_f32` | the name is Reaction_Ln_Kc; instantiate its generic package with Float. |
| ada | `reaction_ln_kp_f32` | the name is Reaction_Ln_Kp; instantiate its generic package with Float. |
| ada | `reaction_s_r_f32` | the name is Reaction_S_R; instantiate its generic package with Float. |
| ada | `reflected_shock_u` | the name is Ricemath_Combustion_Uncertain.Reflected_Shock; Measured inputs and results use Long_Float. |
| ada | `reverse_rate_constant_f32` | the name is Reverse_Rate_Constant; instantiate its generic package with Float. |
| ada | `reverse_rate_constant_u` | the name is Ricemath_Combustion_Uncertain.Reverse_Rate_Constant; Measured inputs and results use Long_Float. |
| ada | `rocket_finite_area_f32` | the name is Rocket_Finite_Area; instantiate its generic package with Float. |
| ada | `rocket_finite_area_with_options_f32` | the name is Rocket_Finite_Area_With_Options; instantiate its generic package with Float. |
| ada | `rocket_frozen_f32` | the name is Rocket_Frozen; instantiate its generic package with Float. |
| ada | `rocket_shifting_f32` | the name is Rocket_Shifting; instantiate its generic package with Float. |
| ada | `solve_dense_f32` | the name is Solve_Dense; instantiate its generic package with Float. |
| ada | `stoichiometric_ratio_f32` | the name is Stoichiometric_Ratio; instantiate its generic package with Float. |
| ada | `temperature_from_enthalpy_f32` | the name is Temperature_From_Enthalpy; instantiate its generic package with Float. |
| ada | `temperature_from_entropy_f32` | the name is Temperature_From_Entropy; instantiate its generic package with Float. |
| ada | `thrust_coefficient_f32` | the name is Thrust_Coefficient; instantiate its generic package with Float. |
| ada | `thrust_coefficient_u` | the name is Ricemath_Combustion_Uncertain.Thrust_Coefficient; Measured inputs and results use Long_Float. |
| csharp | `area_ratio_from_mach_u` | the name is AreaRatioFromMach; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `arrhenius_rate_u` | the name is ArrheniusRate; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `characteristic_velocity_u` | the name is CharacteristicVelocity; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `cj_detonation_u` | the name is CjDetonation; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `exhaust_velocity_u` | the name is ExhaustVelocity; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `falloff_rate_lindemann_u` | the name is FalloffRateLindemann; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `mach_from_area_ratio_u` | the name is MachFromAreaRatio; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `mach_from_shock_pressure_ratio_u` | the name is MachFromShockPressureRatio; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `normal_shock_u` | the name is NormalShock; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `pressure_ratio_from_mach_u` | the name is PressureRatioFromMach; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `reverse_rate_constant_u` | the name is ReverseRateConstant; the Measured overload returns uncertainty at binary64 precision. |
| csharp | `thrust_coefficient_u` | the name is ThrustCoefficient; the Measured overload returns uncertainty at binary64 precision. |
| fortran | `area_ratio_from_mach_u` | the name is rm_combustion_area_ratio_from_mach; the generic interface selects measured arguments in binary64. |
| fortran | `arrhenius_rate_u` | the name is rm_combustion_arrhenius_rate; the generic interface selects measured arguments in binary64. |
| fortran | `characteristic_velocity_u` | the name is rm_combustion_characteristic_velocity; the generic interface selects measured arguments in binary64. |
| fortran | `cj_detonation_u` | the name is rm_combustion_cj_detonation; the generic interface selects measured arguments in binary64. |
| fortran | `exhaust_velocity_u` | the name is rm_combustion_exhaust_velocity; the generic interface selects measured arguments in binary64. |
| fortran | `falloff_rate_lindemann_u` | the name is rm_combustion_falloff_rate_lindemann; the generic interface selects measured arguments in binary64. |
| fortran | `falloff_rate_sri_u` | the name is rm_combustion_falloff_rate_sri; the generic interface selects measured arguments in binary64. |
| fortran | `falloff_rate_troe_u` | the name is rm_combustion_falloff_rate_troe; the generic interface selects measured arguments in binary64. |
| fortran | `mach_from_area_ratio_u` | the name is rm_combustion_mach_from_area_ratio; the generic interface selects measured arguments in binary64. |
| fortran | `mach_from_shock_pressure_ratio_u` | the name is rm_combustion_mach_from_shock_pressure_ratio; the generic interface selects measured arguments in binary64. |
| fortran | `normal_shock_u` | the name is rm_combustion_normal_shock; the generic interface selects measured arguments in binary64. |
| fortran | `pressure_ratio_from_mach_u` | the name is rm_combustion_pressure_ratio_from_mach; the generic interface selects measured arguments in binary64. |
| fortran | `reflected_shock_u` | the name is rm_combustion_reflected_shock; the generic interface selects measured arguments in binary64. |
| fortran | `reverse_rate_constant_u` | the name is rm_combustion_reverse_rate_constant; the generic interface selects measured arguments in binary64. |
| fortran | `thrust_coefficient_u` | the name is rm_combustion_thrust_coefficient; the generic interface selects measured arguments in binary64. |
| go | `area_ratio_from_mach_f32` | the name is AreaRatioFromMach[float32]; the generic function selects binary32. |
| go | `area_ratio_from_mach_f32_propagate` | the name is AreaRatioFromMachPropagate[float32]; the generic function selects binary32. |
| go | `area_ratio_from_mach_f32_u` | the name is AreaRatioFromMachU[float32]; the generic function selects binary32. |
| go | `arrhenius_rate_f32` | the name is ArrheniusRate[float32]; the generic function selects binary32. |
| go | `arrhenius_rate_f32_propagate` | the name is ArrheniusRatePropagate[float32]; the generic function selects binary32. |
| go | `arrhenius_rate_f32_u` | the name is ArrheniusRateU[float32]; the generic function selects binary32. |
| go | `characteristic_velocity_f32` | the name is CharacteristicVelocity[float32]; the generic function selects binary32. |
| go | `characteristic_velocity_f32_propagate` | the name is CharacteristicVelocityPropagate[float32]; the generic function selects binary32. |
| go | `characteristic_velocity_f32_u` | the name is CharacteristicVelocityU[float32]; the generic function selects binary32. |
| go | `cj_detonation_f32` | the name is CjDetonation[float32]; the generic function selects binary32. |
| go | `cj_detonation_f32_propagate` | the name is CjDetonationPropagate[float32]; the generic function selects binary32. |
| go | `cj_detonation_f32_u` | the name is CjDetonationU[float32]; the generic function selects binary32. |
| go | `element_totals_f32` | the name is ElementTotals[float32]; the generic function selects binary32. |
| go | `equilibrium_condensed_tp_f32` | the name is EquilibriumCondensedTp[float32]; the generic function selects binary32. |
| go | `equilibrium_condensed_work_len_f32` | the name is EquilibriumCondensedWorkLen; the element count is independent of floating precision. |
| go | `equilibrium_derivatives_f32` | the name is EquilibriumDerivatives[float32]; the generic function selects binary32. |
| go | `equilibrium_derivatives_work_len_f32` | the name is EquilibriumDerivativesWorkLen; the element count is independent of floating precision. |
| go | `equilibrium_hp_f32` | the name is EquilibriumHp[float32]; the generic function selects binary32. |
| go | `equilibrium_ions_tp_f32` | the name is EquilibriumIonsTp[float32]; the generic function selects binary32. |
| go | `equilibrium_ions_work_len_f32` | the name is EquilibriumIonsWorkLen; the element count is independent of floating precision. |
| go | `equilibrium_newton_hp_f32` | the name is EquilibriumNewtonHp[float32]; the generic function selects binary32. |
| go | `equilibrium_newton_sp_f32` | the name is EquilibriumNewtonSp[float32]; the generic function selects binary32. |
| go | `equilibrium_newton_tp_f32` | the name is EquilibriumNewtonTp[float32]; the generic function selects binary32. |
| go | `equilibrium_newton_work_len_f32` | the name is EquilibriumNewtonWorkLen; the element count is independent of floating precision. |
| go | `equilibrium_sound_speed_f32` | the name is EquilibriumSoundSpeed[float32]; the generic function selects binary32. |
| go | `equilibrium_sp_f32` | the name is EquilibriumSp[float32]; the generic function selects binary32. |
| go | `equilibrium_tp_f32` | the name is EquilibriumTp[float32]; the generic function selects binary32. |
| go | `equilibrium_work_len_f32` | the name is EquilibriumWorkLen; the element count is independent of floating precision. |
| go | `equivalence_ratio_f32` | the name is EquivalenceRatio[float32]; the generic function selects binary32. |
| go | `exhaust_velocity_f32` | the name is ExhaustVelocity[float32]; the generic function selects binary32. |
| go | `exhaust_velocity_f32_propagate` | the name is ExhaustVelocityPropagate[float32]; the generic function selects binary32. |
| go | `exhaust_velocity_f32_u` | the name is ExhaustVelocityU[float32]; the generic function selects binary32. |
| go | `explosion_pressure_ratio_f32` | the name is ExplosionPressureRatio[float32]; the generic function selects binary32. |
| go | `falloff_rate_lindemann_f32` | the name is FalloffRateLindemann[float32]; the generic function selects binary32. |
| go | `falloff_rate_lindemann_f32_propagate` | the name is FalloffRateLindemannPropagate[float32]; the generic function selects binary32. |
| go | `falloff_rate_lindemann_f32_u` | the name is FalloffRateLindemannU[float32]; the generic function selects binary32. |
| go | `falloff_rate_sri_f32` | the name is FalloffRateSri[float32]; the generic function selects binary32. |
| go | `falloff_rate_sri_f32_propagate` | the name is FalloffRateSriPropagate[float32]; the generic function selects binary32. |
| go | `falloff_rate_sri_f32_u` | the name is FalloffRateSriU[float32]; the generic function selects binary32. |
| go | `falloff_rate_troe_f32` | the name is FalloffRateTroe[float32]; the generic function selects binary32. |
| go | `falloff_rate_troe_f32_propagate` | the name is FalloffRateTroePropagate[float32]; the generic function selects binary32. |
| go | `falloff_rate_troe_f32_u` | the name is FalloffRateTroeU[float32]; the generic function selects binary32. |
| go | `flame_temperature_hp_f32` | the name is FlameTemperatureHp[float32]; the generic function selects binary32. |
| go | `flame_temperature_hp_loss_f32` | the name is FlameTemperatureHpLoss[float32]; the generic function selects binary32. |
| go | `flame_temperature_uv_f32` | the name is FlameTemperatureUv[float32]; the generic function selects binary32. |
| go | `frozen_gamma_f32` | the name is FrozenGamma[float32]; the generic function selects binary32. |
| go | `frozen_sound_speed_f32` | the name is FrozenSoundSpeed[float32]; the generic function selects binary32. |
| go | `mach_from_area_ratio_f32` | the name is MachFromAreaRatio[float32]; the generic function selects binary32. |
| go | `mach_from_area_ratio_f32_propagate` | the name is MachFromAreaRatioPropagate[float32]; the generic function selects binary32. |
| go | `mach_from_area_ratio_f32_u` | the name is MachFromAreaRatioU[float32]; the generic function selects binary32. |
| go | `mach_from_shock_pressure_ratio_f32` | the name is MachFromShockPressureRatio[float32]; the generic function selects binary32. |
| go | `mach_from_shock_pressure_ratio_f32_propagate` | the name is MachFromShockPressureRatioPropagate[float32]; the generic function selects binary32. |
| go | `mach_from_shock_pressure_ratio_f32_u` | the name is MachFromShockPressureRatioU[float32]; the generic function selects binary32. |
| go | `mixture_cp_r_f32` | the name is MixtureCpR[float32]; the generic function selects binary32. |
| go | `mixture_h_r_f32` | the name is MixtureHR[float32]; the generic function selects binary32. |
| go | `mixture_s_r_f32` | the name is MixtureSR[float32]; the generic function selects binary32. |
| go | `mixture_u_r_f32` | the name is MixtureUR[float32]; the generic function selects binary32. |
| go | `normal_shock_f32` | the name is NormalShock[float32]; the generic function selects binary32. |
| go | `normal_shock_f32_propagate` | the name is NormalShockPropagate[float32]; the generic function selects binary32. |
| go | `normal_shock_f32_u` | the name is NormalShockU[float32]; the generic function selects binary32. |
| go | `preheat_temperature_hp_f32` | the name is PreheatTemperatureHp[float32]; the generic function selects binary32. |
| go | `pressure_ratio_from_mach_f32` | the name is PressureRatioFromMach[float32]; the generic function selects binary32. |
| go | `pressure_ratio_from_mach_f32_propagate` | the name is PressureRatioFromMachPropagate[float32]; the generic function selects binary32. |
| go | `pressure_ratio_from_mach_f32_u` | the name is PressureRatioFromMachU[float32]; the generic function selects binary32. |
| go | `rate_of_progress_f32` | the name is RateOfProgress[float32]; the generic function selects binary32. |
| go | `reaction_cp_r_f32` | the name is ReactionCpR[float32]; the generic function selects binary32. |
| go | `reaction_h_r_f32` | the name is ReactionHR[float32]; the generic function selects binary32. |
| go | `reaction_ln_kc_f32` | the name is ReactionLnKc[float32]; the generic function selects binary32. |
| go | `reaction_ln_kp_f32` | the name is ReactionLnKp[float32]; the generic function selects binary32. |
| go | `reaction_s_r_f32` | the name is ReactionSR[float32]; the generic function selects binary32. |
| go | `reflected_shock_f32` | the name is ReflectedShock[float32]; the generic function selects binary32. |
| go | `reverse_rate_constant_f32` | the name is ReverseRateConstant[float32]; the generic function selects binary32. |
| go | `reverse_rate_constant_f32_propagate` | the name is ReverseRateConstantPropagate[float32]; the generic function selects binary32. |
| go | `reverse_rate_constant_f32_u` | the name is ReverseRateConstantU[float32]; the generic function selects binary32. |
| go | `rocket_finite_area_f32` | the name is RocketFiniteArea[float32]; the generic function selects binary32. |
| go | `rocket_finite_area_with_options_f32` | the name is RocketFiniteAreaWithOptions[float32]; the generic function selects binary32. |
| go | `rocket_frozen_f32` | the name is RocketFrozen[float32]; the generic function selects binary32. |
| go | `rocket_shifting_f32` | the name is RocketShifting[float32]; the generic function selects binary32. |
| go | `solve_dense_f32` | the name is SolveDense[float32]; the generic function selects binary32. |
| go | `stoichiometric_ratio_f32` | the name is StoichiometricRatio[float32]; the generic function selects binary32. |
| go | `temperature_from_enthalpy_f32` | the name is TemperatureFromEnthalpy[float32]; the generic function selects binary32. |
| go | `temperature_from_entropy_f32` | the name is TemperatureFromEntropy[float32]; the generic function selects binary32. |
| go | `thrust_coefficient_f32` | the name is ThrustCoefficient[float32]; the generic function selects binary32. |
| go | `thrust_coefficient_f32_propagate` | the name is ThrustCoefficientPropagate[float32]; the generic function selects binary32. |
| go | `thrust_coefficient_f32_u` | the name is ThrustCoefficientU[float32]; the generic function selects binary32. |
| java | `area_ratio_from_mach_u` | the name is areaRatioFromMach; the Measured overload returns uncertainty at binary64 precision. |
| java | `arrhenius_rate_u` | the name is arrheniusRate; the Measured overload returns uncertainty at binary64 precision. |
| java | `characteristic_velocity_u` | the name is characteristicVelocity; the Measured overload returns uncertainty at binary64 precision. |
| java | `cj_detonation_u` | the name is cjDetonation; the Measured overload returns uncertainty at binary64 precision. |
| java | `exhaust_velocity_u` | the name is exhaustVelocity; the Measured overload returns uncertainty at binary64 precision. |
| java | `falloff_rate_lindemann_u` | the name is falloffRateLindemann; the Measured overload returns uncertainty at binary64 precision. |
| java | `mach_from_area_ratio_u` | the name is machFromAreaRatio; the Measured overload returns uncertainty at binary64 precision. |
| java | `mach_from_shock_pressure_ratio_u` | the name is machFromShockPressureRatio; the Measured overload returns uncertainty at binary64 precision. |
| java | `normal_shock_u` | the name is normalShock; the Measured overload returns uncertainty at binary64 precision. |
| java | `pressure_ratio_from_mach_u` | the name is pressureRatioFromMach; the Measured overload returns uncertainty at binary64 precision. |
| java | `reverse_rate_constant_u` | the name is reverseRateConstant; the Measured overload returns uncertainty at binary64 precision. |
| java | `rocket_finite_area_f32` | the name is rocketFiniteArea; the float overload selects binary32. |
| java | `rocket_finite_area_with_options_f32` | the name is rocketFiniteAreaWithOptions; the float overload selects binary32. |
| java | `thrust_coefficient_u` | the name is thrustCoefficient; the Measured overload returns uncertainty at binary64 precision. |
| matlab | `area_ratio_from_mach_f32` | the name is ricemath.combustion.area_ratio_from_mach; single inputs select the binary32 MEX call. |
| matlab | `arrhenius_rate_f32` | the name is ricemath.combustion.arrhenius_rate; single inputs select the binary32 MEX call. |
| matlab | `characteristic_velocity_f32` | the name is ricemath.combustion.characteristic_velocity; single inputs select the binary32 MEX call. |
| matlab | `cj_detonation_f32` | the name is ricemath.combustion.cj_detonation; single inputs select the binary32 MEX call. |
| matlab | `element_totals_f32` | the name is ricemath.combustion.element_totals; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_condensed_tp_f32` | the name is ricemath.combustion.equilibrium_condensed_tp; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_condensed_work_len_f32` | the name is ricemath.combustion.equilibrium_condensed_work_len; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_derivatives_f32` | the name is ricemath.combustion.equilibrium_derivatives; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_derivatives_work_len_f32` | the name is ricemath.combustion.equilibrium_derivatives_work_len; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_hp_f32` | the name is ricemath.combustion.equilibrium_hp; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_ions_tp_f32` | the name is ricemath.combustion.equilibrium_ions_tp; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_ions_work_len_f32` | the name is ricemath.combustion.equilibrium_ions_work_len; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_newton_hp_f32` | the name is ricemath.combustion.equilibrium_newton_hp; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_newton_sp_f32` | the name is ricemath.combustion.equilibrium_newton_sp; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_newton_tp_f32` | the name is ricemath.combustion.equilibrium_newton_tp; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_newton_work_len_f32` | the name is ricemath.combustion.equilibrium_newton_work_len; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_sound_speed_f32` | the name is ricemath.combustion.equilibrium_sound_speed; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_sp_f32` | the name is ricemath.combustion.equilibrium_sp; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_tp_f32` | the name is ricemath.combustion.equilibrium_tp; single inputs select the binary32 MEX call. |
| matlab | `equilibrium_work_len_f32` | the name is ricemath.combustion.equilibrium_work_len; single inputs select the binary32 MEX call. |
| matlab | `equivalence_ratio_f32` | the name is ricemath.combustion.equivalence_ratio; single inputs select the binary32 MEX call. |
| matlab | `exhaust_velocity_f32` | the name is ricemath.combustion.exhaust_velocity; single inputs select the binary32 MEX call. |
| matlab | `explosion_pressure_ratio_f32` | the name is ricemath.combustion.explosion_pressure_ratio; single inputs select the binary32 MEX call. |
| matlab | `falloff_rate_lindemann_f32` | the name is ricemath.combustion.falloff_rate_lindemann; single inputs select the binary32 MEX call. |
| matlab | `falloff_rate_sri_f32` | the name is ricemath.combustion.falloff_rate_sri; single inputs select the binary32 MEX call. |
| matlab | `falloff_rate_troe_f32` | the name is ricemath.combustion.falloff_rate_troe; single inputs select the binary32 MEX call. |
| matlab | `flame_temperature_hp_f32` | the name is ricemath.combustion.flame_temperature_hp; single inputs select the binary32 MEX call. |
| matlab | `flame_temperature_hp_loss_f32` | the name is ricemath.combustion.flame_temperature_hp_loss; single inputs select the binary32 MEX call. |
| matlab | `flame_temperature_uv_f32` | the name is ricemath.combustion.flame_temperature_uv; single inputs select the binary32 MEX call. |
| matlab | `frozen_gamma_f32` | the name is ricemath.combustion.frozen_gamma; single inputs select the binary32 MEX call. |
| matlab | `frozen_sound_speed_f32` | the name is ricemath.combustion.frozen_sound_speed; single inputs select the binary32 MEX call. |
| matlab | `mach_from_area_ratio_f32` | the name is ricemath.combustion.mach_from_area_ratio; single inputs select the binary32 MEX call. |
| matlab | `mach_from_shock_pressure_ratio_f32` | the name is ricemath.combustion.mach_from_shock_pressure_ratio; single inputs select the binary32 MEX call. |
| matlab | `mixture_cp_r_f32` | the name is ricemath.combustion.mixture_cp_r; single inputs select the binary32 MEX call. |
| matlab | `mixture_h_r_f32` | the name is ricemath.combustion.mixture_h_r; single inputs select the binary32 MEX call. |
| matlab | `mixture_s_r_f32` | the name is ricemath.combustion.mixture_s_r; single inputs select the binary32 MEX call. |
| matlab | `mixture_u_r_f32` | the name is ricemath.combustion.mixture_u_r; single inputs select the binary32 MEX call. |
| matlab | `normal_shock_f32` | the name is ricemath.combustion.normal_shock; single inputs select the binary32 MEX call. |
| matlab | `preheat_temperature_hp_f32` | the name is ricemath.combustion.preheat_temperature_hp; single inputs select the binary32 MEX call. |
| matlab | `pressure_ratio_from_mach_f32` | the name is ricemath.combustion.pressure_ratio_from_mach; single inputs select the binary32 MEX call. |
| matlab | `rate_of_progress_f32` | the name is ricemath.combustion.rate_of_progress; single inputs select the binary32 MEX call. |
| matlab | `reaction_cp_r_f32` | the name is ricemath.combustion.reaction_cp_r; single inputs select the binary32 MEX call. |
| matlab | `reaction_h_r_f32` | the name is ricemath.combustion.reaction_h_r; single inputs select the binary32 MEX call. |
| matlab | `reaction_ln_kc_f32` | the name is ricemath.combustion.reaction_ln_kc; single inputs select the binary32 MEX call. |
| matlab | `reaction_ln_kp_f32` | the name is ricemath.combustion.reaction_ln_kp; single inputs select the binary32 MEX call. |
| matlab | `reaction_s_r_f32` | the name is ricemath.combustion.reaction_s_r; single inputs select the binary32 MEX call. |
| matlab | `reflected_shock_f32` | the name is ricemath.combustion.reflected_shock; single inputs select the binary32 MEX call. |
| matlab | `reverse_rate_constant_f32` | the name is ricemath.combustion.reverse_rate_constant; single inputs select the binary32 MEX call. |
| matlab | `rocket_finite_area_f32` | the name is ricemath.combustion.rocket_finite_area; single inputs select the binary32 MEX call. |
| matlab | `rocket_finite_area_with_options_f32` | the name is ricemath.combustion.rocket_finite_area_with_options; single inputs select the binary32 MEX call. |
| matlab | `rocket_frozen_f32` | the name is ricemath.combustion.rocket_frozen; single inputs select the binary32 MEX call. |
| matlab | `rocket_shifting_f32` | the name is ricemath.combustion.rocket_shifting; single inputs select the binary32 MEX call. |
| matlab | `solve_dense_f32` | the name is ricemath.combustion.solve_dense; single inputs select the binary32 MEX call. |
| matlab | `stoichiometric_ratio_f32` | the name is ricemath.combustion.stoichiometric_ratio; single inputs select the binary32 MEX call. |
| matlab | `temperature_from_enthalpy_f32` | the name is ricemath.combustion.temperature_from_enthalpy; single inputs select the binary32 MEX call. |
| matlab | `temperature_from_entropy_f32` | the name is ricemath.combustion.temperature_from_entropy; single inputs select the binary32 MEX call. |
| matlab | `thrust_coefficient_f32` | the name is ricemath.combustion.thrust_coefficient; single inputs select the binary32 MEX call. |
| perl | `area_ratio_from_mach_f32_u` | the name is area_ratio_from_mach_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `area_ratio_from_mach_u` | the name is area_ratio_from_mach; value/std_dev hashes select the measured call. |
| perl | `arrhenius_rate_f32_u` | the name is arrhenius_rate_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `arrhenius_rate_u` | the name is arrhenius_rate; value/std_dev hashes select the measured call. |
| perl | `characteristic_velocity_f32_u` | the name is characteristic_velocity_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `characteristic_velocity_u` | the name is characteristic_velocity; value/std_dev hashes select the measured call. |
| perl | `cj_detonation_f32_u` | the name is cj_detonation_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `cj_detonation_u` | the name is cj_detonation; value/std_dev hashes select the measured call. |
| perl | `exhaust_velocity_f32_u` | the name is exhaust_velocity_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `exhaust_velocity_u` | the name is exhaust_velocity; value/std_dev hashes select the measured call. |
| perl | `falloff_rate_lindemann_f32` | the name is falloff_rate_lindemann_f32; Combustion::Falloff builds the export name at load time. |
| perl | `falloff_rate_lindemann_f32_u` | the name is falloff_rate_lindemann_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `falloff_rate_lindemann_u` | the name is falloff_rate_lindemann; value/std_dev hashes select the measured call. |
| perl | `falloff_rate_sri_f32` | the name is falloff_rate_sri_f32; Combustion::Falloff builds the export name at load time. |
| perl | `falloff_rate_troe_f32` | the name is falloff_rate_troe_f32; Combustion::Falloff builds the export name at load time. |
| perl | `mach_from_area_ratio_f32_u` | the name is mach_from_area_ratio_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `mach_from_area_ratio_u` | the name is mach_from_area_ratio; value/std_dev hashes select the measured call. |
| perl | `mach_from_shock_pressure_ratio_f32_u` | the name is mach_from_shock_pressure_ratio_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `mach_from_shock_pressure_ratio_u` | the name is mach_from_shock_pressure_ratio; value/std_dev hashes select the measured call. |
| perl | `normal_shock_f32_u` | the name is normal_shock_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `normal_shock_u` | the name is normal_shock; value/std_dev hashes select the measured call. |
| perl | `pressure_ratio_from_mach_f32_u` | the name is pressure_ratio_from_mach_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `pressure_ratio_from_mach_u` | the name is pressure_ratio_from_mach; value/std_dev hashes select the measured call. |
| perl | `reverse_rate_constant_f32_u` | the name is reverse_rate_constant_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `reverse_rate_constant_u` | the name is reverse_rate_constant; value/std_dev hashes select the measured call. |
| perl | `thrust_coefficient_f32_u` | the name is thrust_coefficient_f32; value/std_dev hashes select the binary32 measured call. |
| perl | `thrust_coefficient_u` | the name is thrust_coefficient; value/std_dev hashes select the measured call. |
| r | `area_ratio_from_mach_f32_u` | the name is area_ratio_from_mach; uncertain S3 inputs with single = TRUE select binary32. |
| r | `area_ratio_from_mach_u` | the name is area_ratio_from_mach; uncertain S3 inputs select the measured call. |
| r | `arrhenius_rate_f32_u` | the name is arrhenius_rate; uncertain S3 inputs with single = TRUE select binary32. |
| r | `arrhenius_rate_u` | the name is arrhenius_rate; uncertain S3 inputs select the measured call. |
| r | `characteristic_velocity_f32_u` | the name is characteristic_velocity; uncertain S3 inputs with single = TRUE select binary32. |
| r | `characteristic_velocity_u` | the name is characteristic_velocity; uncertain S3 inputs select the measured call. |
| r | `cj_detonation_f32_u` | the name is cj_detonation; uncertain S3 inputs with single = TRUE select binary32. |
| r | `cj_detonation_u` | the name is cj_detonation; uncertain S3 inputs select the measured call. |
| r | `exhaust_velocity_f32_u` | the name is exhaust_velocity; uncertain S3 inputs with single = TRUE select binary32. |
| r | `exhaust_velocity_u` | the name is exhaust_velocity; uncertain S3 inputs select the measured call. |
| r | `falloff_rate_lindemann_f32_u` | the name is falloff_rate_lindemann; uncertain S3 inputs with single = TRUE select binary32. |
| r | `falloff_rate_lindemann_u` | the name is falloff_rate_lindemann; uncertain S3 inputs select the measured call. |
| r | `mach_from_area_ratio_f32_u` | the name is mach_from_area_ratio; uncertain S3 inputs with single = TRUE select binary32. |
| r | `mach_from_area_ratio_u` | the name is mach_from_area_ratio; uncertain S3 inputs select the measured call. |
| r | `mach_from_shock_pressure_ratio_f32_u` | the name is mach_from_shock_pressure_ratio; uncertain S3 inputs with single = TRUE select binary32. |
| r | `mach_from_shock_pressure_ratio_u` | the name is mach_from_shock_pressure_ratio; uncertain S3 inputs select the measured call. |
| r | `normal_shock_f32_u` | the name is normal_shock; uncertain S3 inputs with single = TRUE select binary32. |
| r | `normal_shock_u` | the name is normal_shock; uncertain S3 inputs select the measured call. |
| r | `pressure_ratio_from_mach_f32_u` | the name is pressure_ratio_from_mach; uncertain S3 inputs with single = TRUE select binary32. |
| r | `pressure_ratio_from_mach_u` | the name is pressure_ratio_from_mach; uncertain S3 inputs select the measured call. |
| r | `reverse_rate_constant_f32_u` | the name is reverse_rate_constant; uncertain S3 inputs with single = TRUE select binary32. |
| r | `reverse_rate_constant_u` | the name is reverse_rate_constant; uncertain S3 inputs select the measured call. |
| r | `thrust_coefficient_f32_u` | the name is thrust_coefficient; uncertain S3 inputs with single = TRUE select binary32. |
| r | `thrust_coefficient_u` | the name is thrust_coefficient; uncertain S3 inputs select the measured call. |
| wasm | `area_ratio_from_mach_f32` | the name is f32.areaRatioFromMach; the f32 API object selects binary32. |
| wasm | `area_ratio_from_mach_f32_u` | the name is f32.areaRatioFromMach; pass value/stdDev records to select the measured call. |
| wasm | `area_ratio_from_mach_u` | the name is f64.areaRatioFromMach; pass value/stdDev records to select the measured call. |
| wasm | `arrhenius_rate_f32_u` | the name is f32.cj_detonation; pass value/stdDev records to select the measured call. |
| wasm | `arrhenius_rate_u` | the name is f64.cj_detonation; pass value/stdDev records to select the measured call. |
| wasm | `characteristic_velocity_f32` | the name is f32.characteristicVelocity; the f32 API object selects binary32. |
| wasm | `characteristic_velocity_f32_u` | the name is f32.characteristicVelocity; pass value/stdDev records to select the measured call. |
| wasm | `characteristic_velocity_u` | the name is f64.characteristicVelocity; pass value/stdDev records to select the measured call. |
| wasm | `cj_detonation_f32` | the name is f32.cjDetonation; the f32 API object selects binary32. |
| wasm | `cj_detonation_f32_u` | the name is f32.cjDetonation; pass value/stdDev records to select the measured call. |
| wasm | `cj_detonation_u` | the name is f64.cjDetonation; pass value/stdDev records to select the measured call. |
| wasm | `element_totals_f32` | the name is f32.elementTotals; the f32 API object selects binary32. |
| wasm | `equilibrium_condensed_tp_f32` | the name is f32.equilibriumCondensedTp; the f32 API object selects binary32. |
| wasm | `equilibrium_derivatives_f32` | the name is f32.equilibriumDerivatives; the f32 API object selects binary32. |
| wasm | `equilibrium_hp_f32` | the name is f32.equilibriumHp; the f32 API object selects binary32. |
| wasm | `equilibrium_ions_tp_f32` | the name is f32.equilibriumIonsTp; the f32 API object selects binary32. |
| wasm | `equilibrium_newton_hp_f32` | the name is f32.equilibriumNewtonHp; the f32 API object selects binary32. |
| wasm | `equilibrium_newton_sp_f32` | the name is f32.equilibriumNewtonSp; the f32 API object selects binary32. |
| wasm | `equilibrium_newton_tp_f32` | the name is f32.equilibriumNewtonTp; the f32 API object selects binary32. |
| wasm | `equilibrium_sound_speed_f32` | the name is f32.equilibriumSoundSpeed; the f32 API object selects binary32. |
| wasm | `equilibrium_sp_f32` | the name is f32.equilibriumSp; the f32 API object selects binary32. |
| wasm | `equilibrium_tp_f32` | the name is f32.equilibriumTp; the f32 API object selects binary32. |
| wasm | `equilibrium_work_len_f32` | the name is f32.equilibriumWorkLen; the f32 API object selects binary32. |
| wasm | `equivalence_ratio_f32` | the name is f32.equivalenceRatio; the f32 API object selects binary32. |
| wasm | `exhaust_velocity_f32` | the name is f32.exhaustVelocity; the f32 API object selects binary32. |
| wasm | `exhaust_velocity_f32_u` | the name is f32.exhaustVelocity; pass value/stdDev records to select the measured call. |
| wasm | `exhaust_velocity_u` | the name is f64.exhaustVelocity; pass value/stdDev records to select the measured call. |
| wasm | `explosion_pressure_ratio_f32` | the name is f32.explosionPressureRatio; the f32 API object selects binary32. |
| wasm | `falloff_rate_lindemann_f32` | the name is f32.falloffRateLindemann; the f32 API object selects binary32. |
| wasm | `falloff_rate_lindemann_f32_u` | the name is f32.falloffRateLindemann; pass value/stdDev records to select the measured call. |
| wasm | `falloff_rate_lindemann_u` | the name is f64.falloffRateLindemann; pass value/stdDev records to select the measured call. |
| wasm | `falloff_rate_sri_f32` | the name is f32.falloffRateSri; the f32 API object selects binary32. |
| wasm | `falloff_rate_sri_f32_u` | the name is f32.falloffRateSri; pass value/stdDev records to select the measured call. |
| wasm | `falloff_rate_sri_u` | the name is f64.falloffRateSri; pass value/stdDev records to select the measured call. |
| wasm | `falloff_rate_troe_f32` | the name is f32.falloffRateTroe; the f32 API object selects binary32. |
| wasm | `falloff_rate_troe_f32_u` | the name is f32.falloffRateTroe; pass value/stdDev records to select the measured call. |
| wasm | `falloff_rate_troe_u` | the name is f64.falloffRateTroe; pass value/stdDev records to select the measured call. |
| wasm | `flame_temperature_hp_f32` | the name is f32.flameTemperatureHp; the f32 API object selects binary32. |
| wasm | `flame_temperature_hp_loss_f32` | the name is f32.flameTemperatureHpLoss; the f32 API object selects binary32. |
| wasm | `flame_temperature_uv_f32` | the name is f32.flameTemperatureUv; the f32 API object selects binary32. |
| wasm | `frozen_gamma_f32` | the name is f32.frozenGamma; the f32 API object selects binary32. |
| wasm | `frozen_sound_speed_f32` | the name is f32.frozenSoundSpeed; the f32 API object selects binary32. |
| wasm | `mach_from_area_ratio_f32` | the name is f32.machFromAreaRatio; the f32 API object selects binary32. |
| wasm | `mach_from_area_ratio_f32_u` | the name is f32.machFromAreaRatio; pass value/stdDev records to select the measured call. |
| wasm | `mach_from_area_ratio_u` | the name is f64.machFromAreaRatio; pass value/stdDev records to select the measured call. |
| wasm | `mach_from_shock_pressure_ratio_f32` | the name is f32.machFromShockPressureRatio; the f32 API object selects binary32. |
| wasm | `mach_from_shock_pressure_ratio_f32_u` | the name is f32.machFromShockPressureRatio; pass value/stdDev records to select the measured call. |
| wasm | `mach_from_shock_pressure_ratio_u` | the name is f64.machFromShockPressureRatio; pass value/stdDev records to select the measured call. |
| wasm | `mixture_cp_r_f32` | the name is f32.mixtureCpR; the f32 API object selects binary32. |
| wasm | `mixture_h_r_f32` | the name is f32.mixtureHR; the f32 API object selects binary32. |
| wasm | `mixture_s_r_f32` | the name is f32.mixtureSR; the f32 API object selects binary32. |
| wasm | `mixture_u_r_f32` | the name is f32.mixtureUR; the f32 API object selects binary32. |
| wasm | `normal_shock_f32` | the name is f32.normalShock; the f32 API object selects binary32. |
| wasm | `normal_shock_f32_u` | the name is f32.normalShock; pass value/stdDev records to select the measured call. |
| wasm | `normal_shock_u` | the name is f64.normalShock; pass value/stdDev records to select the measured call. |
| wasm | `preheat_temperature_hp_f32` | the name is f32.preheatTemperatureHp; the f32 API object selects binary32. |
| wasm | `pressure_ratio_from_mach_f32` | the name is f32.pressureRatioFromMach; the f32 API object selects binary32. |
| wasm | `pressure_ratio_from_mach_f32_u` | the name is f32.pressureRatioFromMach; pass value/stdDev records to select the measured call. |
| wasm | `pressure_ratio_from_mach_u` | the name is f64.pressureRatioFromMach; pass value/stdDev records to select the measured call. |
| wasm | `rate_of_progress_f32` | the name is f32.rateOfProgress; the f32 API object selects binary32. |
| wasm | `reaction_cp_r_f32` | the name is f32.reactionCpR; the f32 API object selects binary32. |
| wasm | `reaction_h_r_f32` | the name is f32.reactionHR; the f32 API object selects binary32. |
| wasm | `reaction_ln_kc_f32` | the name is f32.reactionLnKc; the f32 API object selects binary32. |
| wasm | `reaction_ln_kp_f32` | the name is f32.reactionLnKp; the f32 API object selects binary32. |
| wasm | `reaction_s_r_f32` | the name is f32.reactionSR; the f32 API object selects binary32. |
| wasm | `reflected_shock_f32` | the name is f32.reflectedShock; the f32 API object selects binary32. |
| wasm | `reflected_shock_f32_u` | the name is f32.reflectedShock; pass value/stdDev records to select the measured call. |
| wasm | `reflected_shock_u` | the name is f64.reflectedShock; pass value/stdDev records to select the measured call. |
| wasm | `reverse_rate_constant_f32` | the name is f32.reverseRateConstant; the f32 API object selects binary32. |
| wasm | `reverse_rate_constant_f32_u` | the name is f32.reverseRateConstant; pass value/stdDev records to select the measured call. |
| wasm | `reverse_rate_constant_u` | the name is f64.reverseRateConstant; pass value/stdDev records to select the measured call. |
| wasm | `rocket_finite_area_f32` | the name is f32.rocketFiniteArea; the f32 API object selects binary32. |
| wasm | `rocket_finite_area_with_options_f32` | the name is f32.rocketFiniteAreaWithOptions; the f32 API object selects binary32. |
| wasm | `rocket_frozen_f32` | the name is f32.rocketFrozen; the f32 API object selects binary32. |
| wasm | `rocket_shifting_f32` | the name is f32.rocketShifting; the f32 API object selects binary32. |
| wasm | `solve_dense_f32` | the name is f32.solveDense; the f32 API object selects binary32. |
| wasm | `stoichiometric_ratio_f32` | the name is f32.stoichiometricRatio; the f32 API object selects binary32. |
| wasm | `temperature_from_enthalpy_f32` | the name is f32.temperatureFromEnthalpy; the f32 API object selects binary32. |
| wasm | `temperature_from_entropy_f32` | the name is f32.temperatureFromEntropy; the f32 API object selects binary32. |
| wasm | `thrust_coefficient_f32` | the name is f32.thrustCoefficient; the f32 API object selects binary32. |
| wasm | `thrust_coefficient_f32_u` | the name is f32.thrustCoefficient; pass value/stdDev records to select the measured call. |
| wasm | `thrust_coefficient_u` | the name is f64.thrustCoefficient; pass value/stdDev records to select the measured call. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base
does not have the file, `git rm` it), then run the same command. Never join both sides:
this brings back lines of finished functions.

C `_ratio` and `_i64` number forms are deferred to each language task when
the plain function exists in that language. The checker still reports an absent
plain function or an orphan form as an error. In language tables these forms
have the same absent mark as other unavailable bindings; see
[the C number-form table](c-number-forms.tsv) for the complete C list.
