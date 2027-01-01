/* C export, Excel identifier, signature shape, help with units. */
#ifndef RICEMATH_UDF_SHAPES
#define RICEMATH_UDF_SHAPES
#define DECL_version_text (void)
#define ARGS_version_text 0
#define TYPES_version_text "Q$"
#define DECL_counts (double a0, double a1)
#define ARGS_counts a0, a1
#define TYPES_counts "QBB$"
#define DECL_thermo_scalar (XLOPER12 *a0, XLOPER12 *a1, double a2)
#define ARGS_thermo_scalar a0, a1, a2
#define TYPES_thermo_scalar "QQQB$"
#define DECL_thermo_two_scalars (XLOPER12 *a0, XLOPER12 *a1, double a2, double a3)
#define ARGS_thermo_two_scalars a0, a1, a2, a3
#define TYPES_thermo_two_scalars "QQQBB$"
#define DECL_equilibrium_state (XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4, XLOPER12 *a5)
#define ARGS_equilibrium_state a0, a1, a2, a3, a4, a5
#define TYPES_equilibrium_state "QQBBQQQ$"
#define DECL_linear_solve (double a0, XLOPER12 *a1, XLOPER12 *a2)
#define ARGS_linear_solve a0, a1, a2
#define TYPES_linear_solve "QBQQ$"
#define DECL_flame (XLOPER12 *a0, XLOPER12 *a1, double a2, XLOPER12 *a3)
#define ARGS_flame a0, a1, a2, a3
#define TYPES_flame "QQQBQ$"
#define DECL_pressure (XLOPER12 *a0, double a1, XLOPER12 *a2, double a3)
#define ARGS_pressure a0, a1, a2, a3
#define TYPES_pressure "QQBQB$"
#define DECL_flame_loss (XLOPER12 *a0, XLOPER12 *a1, double a2, XLOPER12 *a3, double a4)
#define ARGS_flame_loss a0, a1, a2, a3, a4
#define TYPES_flame_loss "QQQBQB$"
#define DECL_thermo_two_slices (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3)
#define ARGS_thermo_two_slices a0, a1, a2, a3
#define TYPES_thermo_two_slices "QQQQB$"
#define DECL_detonation (double a0, double a1)
#define ARGS_detonation a0, a1
#define TYPES_detonation "QBB$"
#define DECL_totals (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2)
#define ARGS_totals a0, a1, a2
#define TYPES_totals "QQQQ$"
#define DECL_three_slices (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2)
#define ARGS_three_slices a0, a1, a2
#define TYPES_three_slices "QQQQ$"
#define DECL_ratio (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3)
#define ARGS_ratio a0, a1, a2, a3
#define TYPES_ratio "QQQQB$"
#define DECL_four_scalars (double a0, double a1, double a2, double a3)
#define ARGS_four_scalars a0, a1, a2, a3
#define TYPES_four_scalars "QBBBB$"
#define DECL_two_scalars (double a0, double a1)
#define ARGS_two_scalars a0, a1
#define TYPES_two_scalars "QBB$"
#define DECL_progress (double a0, double a1, XLOPER12 *a2, XLOPER12 *a3)
#define ARGS_progress a0, a1, a2, a3
#define TYPES_progress "QBBQQ$"
#define DECL_frozen_rocket (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3, double a4)
#define ARGS_frozen_rocket a0, a1, a2, a3, a4
#define TYPES_frozen_rocket "QQQQBB$"
#define DECL_three_scalars (double a0, double a1, double a2)
#define ARGS_three_scalars a0, a1, a2
#define TYPES_three_scalars "QBBB$"
#define DECL_mach_branch (double a0, double a1, double a2)
#define ARGS_mach_branch a0, a1, a2
#define TYPES_mach_branch "QBBB$"
#define DECL_shock (double a0, double a1)
#define ARGS_shock a0, a1
#define TYPES_shock "QBB$"
#define DECL_shifting_rocket (XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, XLOPER12 *a5, XLOPER12 *a6, XLOPER12 *a7)
#define ARGS_shifting_rocket a0, a1, a2, a3, a4, a5, a6, a7
#define TYPES_shifting_rocket "QQQBBBQQQ$"
#define DECL_troe (double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8)
#define ARGS_troe a0, a1, a2, a3, a4, a5, a6, a7, a8
#define TYPES_troe "QBBBBBBBBB$"
#define DECL_sri (double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8)
#define ARGS_sri a0, a1, a2, a3, a4, a5, a6, a7, a8
#define TYPES_sri "QBBBBBBBBB$"
#define DECL_equilibrium_start (XLOPER12 *a0, double a1, double a2, double a3, XLOPER12 *a4, XLOPER12 *a5, XLOPER12 *a6)
#define ARGS_equilibrium_start a0, a1, a2, a3, a4, a5, a6
#define TYPES_equilibrium_start "QQBBBQQQ$"
#define DECL_equilibrium_derivatives_shape (XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4, XLOPER12 *a5)
#define ARGS_equilibrium_derivatives_shape a0, a1, a2, a3, a4, a5
#define TYPES_equilibrium_derivatives_shape "QQBBQQQ$"
#define DECL_sound_speed_shape (XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4, XLOPER12 *a5, XLOPER12 *a6)
#define ARGS_sound_speed_shape a0, a1, a2, a3, a4, a5, a6
#define TYPES_sound_speed_shape "QQBBQQQQ$"
#define DECL_condensed_shape (XLOPER12 *a0, double a1, double a2, double a3, XLOPER12 *a4, XLOPER12 *a5, XLOPER12 *a6)
#define ARGS_condensed_shape a0, a1, a2, a3, a4, a5, a6
#define TYPES_condensed_shape "QQBBBQQQ$"
#define DECL_ions_shape (XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, XLOPER12 *a5, XLOPER12 *a6, XLOPER12 *a7)
#define ARGS_ions_shape a0, a1, a2, a3, a4, a5, a6, a7
#define TYPES_ions_shape "QQQBBBQQQ$"
#define DECL_reflected (double a0, double a1)
#define ARGS_reflected a0, a1
#define TYPES_reflected "QBB$"
#define DECL_finite_area (XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5, XLOPER12 *a6, XLOPER12 *a7, XLOPER12 *a8, XLOPER12 *a9)
#define ARGS_finite_area a0, a1, a2, a3, a4, a5, a6, a7, a8, a9
#define TYPES_finite_area "QQQBBBBQQQQ$"
#define DECL_finite_area_options (XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5, XLOPER12 *a6, XLOPER12 *a7, XLOPER12 *a8, XLOPER12 *a9, XLOPER12 *a10)
#define ARGS_finite_area_options a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10
#define TYPES_finite_area_options "QQQBBBBQQQQQ$"
#define DECL_measured2 (double a0, double a1, double a2, double a3)
#define ARGS_measured2 a0, a1, a2, a3
#define TYPES_measured2 "QBBBB$"
#define DECL_measured3 (double a0, double a1, double a2, double a3, double a4, double a5)
#define ARGS_measured3 a0, a1, a2, a3, a4, a5
#define TYPES_measured3 "QBBBBBB$"
#define DECL_measured4 (double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7)
#define ARGS_measured4 a0, a1, a2, a3, a4, a5, a6, a7
#define TYPES_measured4 "QBBBBBBBB$"
#define DECL_measured_branch (double a0, double a1, double a2, double a3, double a4)
#define ARGS_measured_branch a0, a1, a2, a3, a4
#define TYPES_measured_branch "QBBBBB$"
#define DECL_measured_detonation (double a0, double a1, double a2, double a3)
#define ARGS_measured_detonation a0, a1, a2, a3
#define TYPES_measured_detonation "QBBBB$"
#define DECL_measured_reflected (double a0, double a1, double a2, double a3)
#define ARGS_measured_reflected a0, a1, a2, a3
#define TYPES_measured_reflected "QBBBB$"
#define DECL_measured_shock (double a0, double a1, double a2, double a3)
#define ARGS_measured_shock a0, a1, a2, a3
#define TYPES_measured_shock "QBBBB$"
#endif
UDF(falloff_rate_lindemann, FALLOFF_RATE_LINDEMANN, three_scalars, "Lindemann falloff rate constant, in the units of kinf.")
UDF(falloff_rate_troe, FALLOFF_RATE_TROE, troe, "Troe falloff rate constant, in the units of kinf; temperature (K); has_t2 is 0 or 1.")
UDF(falloff_rate_sri, FALLOFF_RATE_SRI, sri, "SRI falloff rate constant, in the units of kinf; temperature (K).")
UDF(equilibrium_work_len, EQUILIBRIUM_WORK_LEN, counts, "Workspace count (dimensionless).")
UDF(mixture_cp_r, MIXTURE_CP_R, thermo_scalar, "Heat capacity/R (mol).")
UDF(mixture_h_r, MIXTURE_H_R, thermo_scalar, "Enthalpy/R (mol K).")
UDF(mixture_s_r, MIXTURE_S_R, thermo_two_scalars, "Entropy/R (mol).")
UDF(temperature_from_enthalpy, TEMPERATURE_FROM_ENTHALPY, thermo_scalar, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(temperature_from_entropy, TEMPERATURE_FROM_ENTROPY, thermo_two_scalars, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(equilibrium_tp, EQUILIBRIUM_TP, equilibrium_state, "Equilibrium t (K), total (mol), iterations, moles, workspace; pressure ratio dimensionless.")
UDF(equilibrium_hp, EQUILIBRIUM_HP, equilibrium_state, "Equilibrium t (K), total (mol), iterations, moles, workspace; pressure ratio dimensionless.")
UDF(equilibrium_sp, EQUILIBRIUM_SP, equilibrium_state, "Equilibrium t (K), total (mol), iterations, moles, workspace; pressure ratio dimensionless.")
UDF(solve_dense, SOLVE_DENSE, linear_solve, "Dense linear solve (dimensionless); eliminated matrix then solution.")
UDF(mixture_u_r, MIXTURE_U_R, thermo_scalar, "Internal energy/R (mol).")
UDF(flame_temperature_hp, FLAME_TEMPERATURE_HP, flame, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(flame_temperature_uv, FLAME_TEMPERATURE_UV, flame, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(explosion_pressure_ratio, EXPLOSION_PRESSURE_RATIO, pressure, "explosion pressure ratio; dimensionless inputs and ratios.")
UDF(flame_temperature_hp_loss, FLAME_TEMPERATURE_HP_LOSS, flame_loss, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(preheat_temperature_hp, PREHEAT_TEMPERATURE_HP, thermo_two_slices, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(cj_detonation, CJ_DETONATION, detonation, "cj detonation; dimensionless inputs and ratios.")
UDF(element_totals, ELEMENT_TOTALS, totals, "Element totals (mol).")
UDF(stoichiometric_ratio, STOICHIOMETRIC_RATIO, three_slices, "Stoichiometric mole ratio.")
UDF(equivalence_ratio, EQUIVALENCE_RATIO, ratio, "Equivalence ratio (dimensionless).")
UDF(reaction_h_r, REACTION_H_R, thermo_scalar, "Reaction enthalpy/R (K).")
UDF(reaction_ln_kp, REACTION_LN_KP, thermo_scalar, "ln Kp (dimensionless).")
UDF(reaction_s_r, REACTION_S_R, thermo_scalar, "Reaction entropy/R (dimensionless).")
UDF(reaction_cp_r, REACTION_CP_R, thermo_scalar, "Reaction heat capacity/R (dimensionless).")
UDF(reaction_ln_kc, REACTION_LN_KC, thermo_two_scalars, "ln Kc; reference pressure (Pa).")
UDF(arrhenius_rate, ARRHENIUS_RATE, four_scalars, "Rate constant; activation energy/R (K), temperature (K).")
UDF(reverse_rate_constant, REVERSE_RATE_CONSTANT, two_scalars, "Reverse rate constant; ln Kc dimensionless.")
UDF(rate_of_progress, RATE_OF_PROGRESS, progress, "Reaction rate; concentration in caller units.")
UDF(frozen_gamma, FROZEN_GAMMA, thermo_scalar, "Specific heat ratio (dimensionless).")
UDF(frozen_sound_speed, FROZEN_SOUND_SPEED, thermo_two_slices, "Sound speed (m/s); molar masses (kg/mol).")
UDF(rocket_frozen, ROCKET_FROZEN, frozen_rocket, "Frozen rocket performance; temperatures (K), speeds (m/s), mass (kg/mol).")
UDF(characteristic_velocity, CHARACTERISTIC_VELOCITY, three_scalars, "Velocity (m/s); specific gas constant (J/(kg K)), temperature (K), pressure ratio dimensionless.")
UDF(thrust_coefficient, THRUST_COEFFICIENT, four_scalars, "thrust coefficient; dimensionless inputs and ratios.")
UDF(exhaust_velocity, EXHAUST_VELOCITY, four_scalars, "Velocity (m/s); specific gas constant (J/(kg K)), temperature (K), pressure ratio dimensionless.")
UDF(area_ratio_from_mach, AREA_RATIO_FROM_MACH, two_scalars, "area ratio from mach; dimensionless inputs and ratios.")
UDF(pressure_ratio_from_mach, PRESSURE_RATIO_FROM_MACH, two_scalars, "pressure ratio from mach; dimensionless inputs and ratios.")
UDF(mach_from_area_ratio, MACH_FROM_AREA_RATIO, mach_branch, "mach from area ratio; dimensionless inputs and ratios.")
UDF(normal_shock, NORMAL_SHOCK, shock, "normal shock; dimensionless inputs and ratios.")
UDF(mach_from_shock_pressure_ratio, MACH_FROM_SHOCK_PRESSURE_RATIO, two_scalars, "mach from shock pressure ratio; dimensionless inputs and ratios.")
UDF(rocket_shifting, ROCKET_SHIFTING, shifting_rocket, "Equilibrium rocket performance; temperatures (K), speeds (m/s), mass (kg/mol).")
UDF(equilibrium_newton_tp, EQUILIBRIUM_NEWTON_TP, equilibrium_state, "Newton equilibrium t (K), total (mol), iterations, moles, workspace; pressure ratio dimensionless.")
UDF(equilibrium_newton_hp, EQUILIBRIUM_NEWTON_HP, equilibrium_start, "Newton equilibrium at H/R (mol K); start t (K); result t (K), total (mol), iterations, moles, workspace.")
UDF(equilibrium_newton_sp, EQUILIBRIUM_NEWTON_SP, equilibrium_start, "Newton equilibrium at S/R (mol); start t (K); result t (K), total (mol), iterations, moles, workspace.")
UDF(equilibrium_derivatives, EQUILIBRIUM_DERIVATIVES, equilibrium_derivatives_shape, "Equilibrium t (K), total (mol), iterations, cp/R, cv/R, log derivatives, gammas, moles, workspace.")
UDF(equilibrium_sound_speed, EQUILIBRIUM_SOUND_SPEED, sound_speed_shape, "Equilibrium sound speed (m/s); molar masses (kg/mol).")
UDF(equilibrium_condensed_tp, EQUILIBRIUM_CONDENSED_TP, condensed_shape, "Equilibrium with condensed species; gas species count, t (K), pressure ratio dimensionless.")
UDF(equilibrium_ions_tp, EQUILIBRIUM_IONS_TP, ions_shape, "Equilibrium with ions; charges (elementary), electron index, t (K), pressure ratio dimensionless.")
UDF(reflected_shock, REFLECTED_SHOCK, reflected, "Reflected shock mach and ratios; dimensionless inputs and ratios.")
UDF(rocket_finite_area, ROCKET_FINITE_AREA, finite_area, "Finite-area rocket; H/R (mol K), pressure ratios and area ratio dimensionless, moles, workspace.")
UDF(rocket_finite_area_with_options, ROCKET_FINITE_AREA_WITH_OPTIONS, finite_area_options, "Finite-area rocket with options; H/R (mol K), pressure ratios and area ratio dimensionless.")
UDF(arrhenius_rate_u, ARRHENIUS_RATE_U, measured4, "Rate constant with std_dev; activation energy/R (K), temperature (K); one row: value, std_dev, note.")
UDF(reverse_rate_constant_u, REVERSE_RATE_CONSTANT_U, measured2, "Reverse rate constant with std_dev; ln Kc dimensionless; one row: value, std_dev, note.")
UDF(falloff_rate_lindemann_u, FALLOFF_RATE_LINDEMANN_U, measured3, "Lindemann falloff rate constant with std_dev, in the units of kinf; one row: value, std_dev, note.")
UDF(characteristic_velocity_u, CHARACTERISTIC_VELOCITY_U, measured3, "Velocity (m/s) with std_dev; specific gas constant (J/(kg K)), temperature (K); one row: value, std_dev, note.")
UDF(thrust_coefficient_u, THRUST_COEFFICIENT_U, measured4, "Thrust coefficient with std_dev; dimensionless; one row: value, std_dev, note.")
UDF(exhaust_velocity_u, EXHAUST_VELOCITY_U, measured4, "Velocity (m/s) with std_dev; specific gas constant (J/(kg K)), temperature (K); one row: value, std_dev, note.")
UDF(area_ratio_from_mach_u, AREA_RATIO_FROM_MACH_U, measured2, "Area ratio with std_dev; dimensionless; one row: value, std_dev, note.")
UDF(pressure_ratio_from_mach_u, PRESSURE_RATIO_FROM_MACH_U, measured2, "Pressure ratio with std_dev; dimensionless; one row: value, std_dev, note.")
UDF(mach_from_area_ratio_u, MACH_FROM_AREA_RATIO_U, measured_branch, "Mach number with std_dev; supersonic flag is 0 or 1 (no std_dev); one row: value, std_dev, note.")
UDF(mach_from_shock_pressure_ratio_u, MACH_FROM_SHOCK_PRESSURE_RATIO_U, measured2, "Mach number with std_dev; dimensionless; one row: value, std_dev, note.")
UDF(cj_detonation_u, CJ_DETONATION_U, measured_detonation, "Detonation mach and ratios with std_dev; dimensionless; one row for each output: value, std_dev, note.")
UDF(reflected_shock_u, REFLECTED_SHOCK_U, measured_reflected, "Reflected shock mach and ratios with std_dev; dimensionless; one row for each output: value, std_dev, note.")
UDF(normal_shock_u, NORMAL_SHOCK_U, measured_shock, "Normal shock mach and ratios with std_dev; dimensionless; one row for each output: value, std_dev, note.")

UDF(equilibrium_condensed_work_len, EQUILIBRIUM_CONDENSED_WORK_LEN, counts, "Condensed workspace count (dimensionless).")
UDF(equilibrium_derivatives_work_len, EQUILIBRIUM_DERIVATIVES_WORK_LEN, counts, "Derivatives workspace count (dimensionless).")
UDF(equilibrium_ions_work_len, EQUILIBRIUM_IONS_WORK_LEN, counts, "Ions workspace count (dimensionless).")
UDF(equilibrium_newton_work_len, EQUILIBRIUM_NEWTON_WORK_LEN, counts, "Newton workspace count (dimensionless).")
UDF(version, VERSION, version_text, "Core library version text.")
