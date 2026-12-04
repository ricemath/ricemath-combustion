/* C export, Excel identifier, signature shape, help with units. */
#ifndef RICEMATH_UDF_SHAPES
#define RICEMATH_UDF_SHAPES
#define DECL_s0 (double a0, double a1)
#define ARGS_s0 a0, a1
#define TYPES_s0 "QBB$"
#define DECL_s1 (XLOPER12 *a0, XLOPER12 *a1, double a2)
#define ARGS_s1 a0, a1, a2
#define TYPES_s1 "QQQB$"
#define DECL_s2 (XLOPER12 *a0, XLOPER12 *a1, double a2, double a3)
#define ARGS_s2 a0, a1, a2, a3
#define TYPES_s2 "QQQBB$"
#define DECL_s3 (XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4, XLOPER12 *a5)
#define ARGS_s3 a0, a1, a2, a3, a4, a5
#define TYPES_s3 "QQBBQQQ$"
#define DECL_s4 (double a0, XLOPER12 *a1, XLOPER12 *a2)
#define ARGS_s4 a0, a1, a2
#define TYPES_s4 "QBQQ$"
#define DECL_s5 (XLOPER12 *a0, XLOPER12 *a1, double a2, XLOPER12 *a3)
#define ARGS_s5 a0, a1, a2, a3
#define TYPES_s5 "QQQBQ$"
#define DECL_s6 (XLOPER12 *a0, double a1, XLOPER12 *a2, double a3)
#define ARGS_s6 a0, a1, a2, a3
#define TYPES_s6 "QQBQB$"
#define DECL_s7 (XLOPER12 *a0, XLOPER12 *a1, double a2, XLOPER12 *a3, double a4)
#define ARGS_s7 a0, a1, a2, a3, a4
#define TYPES_s7 "QQQBQB$"
#define DECL_s8 (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3)
#define ARGS_s8 a0, a1, a2, a3
#define TYPES_s8 "QQQQB$"
#define DECL_s9 (double a0, double a1)
#define ARGS_s9 a0, a1
#define TYPES_s9 "QBB$"
#define DECL_s10 (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2)
#define ARGS_s10 a0, a1, a2
#define TYPES_s10 "QQQQ$"
#define DECL_s11 (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2)
#define ARGS_s11 a0, a1, a2
#define TYPES_s11 "QQQQ$"
#define DECL_s12 (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3)
#define ARGS_s12 a0, a1, a2, a3
#define TYPES_s12 "QQQQB$"
#define DECL_s13 (double a0, double a1, double a2, double a3)
#define ARGS_s13 a0, a1, a2, a3
#define TYPES_s13 "QBBBB$"
#define DECL_s14 (double a0, double a1)
#define ARGS_s14 a0, a1
#define TYPES_s14 "QBB$"
#define DECL_s15 (double a0, double a1, XLOPER12 *a2, XLOPER12 *a3)
#define ARGS_s15 a0, a1, a2, a3
#define TYPES_s15 "QBBQQ$"
#define DECL_s16 (XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3, double a4)
#define ARGS_s16 a0, a1, a2, a3, a4
#define TYPES_s16 "QQQQBB$"
#define DECL_s17 (double a0, double a1, double a2)
#define ARGS_s17 a0, a1, a2
#define TYPES_s17 "QBBB$"
#define DECL_s18 (double a0, double a1, double a2)
#define ARGS_s18 a0, a1, a2
#define TYPES_s18 "QBBB$"
#define DECL_s19 (double a0, double a1)
#define ARGS_s19 a0, a1
#define TYPES_s19 "QBB$"
#define DECL_s20 (XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, XLOPER12 *a5, XLOPER12 *a6, XLOPER12 *a7)
#define ARGS_s20 a0, a1, a2, a3, a4, a5, a6, a7
#define TYPES_s20 "QQQBBBQQQ$"
#endif
UDF(equilibrium_work_len, EQUILIBRIUM_WORK_LEN, s0, "Workspace count (dimensionless).")
UDF(mixture_cp_r, MIXTURE_CP_R, s1, "Heat capacity/R (mol).")
UDF(mixture_h_r, MIXTURE_H_R, s1, "Enthalpy/R (mol K).")
UDF(mixture_s_r, MIXTURE_S_R, s2, "Entropy/R (mol).")
UDF(temperature_from_enthalpy, TEMPERATURE_FROM_ENTHALPY, s1, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(temperature_from_entropy, TEMPERATURE_FROM_ENTROPY, s2, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(equilibrium_tp, EQUILIBRIUM_TP, s3, "Equilibrium t (K), total (mol), iterations, moles, workspace; pressure ratio dimensionless.")
UDF(equilibrium_hp, EQUILIBRIUM_HP, s3, "Equilibrium t (K), total (mol), iterations, moles, workspace; pressure ratio dimensionless.")
UDF(equilibrium_sp, EQUILIBRIUM_SP, s3, "Equilibrium t (K), total (mol), iterations, moles, workspace; pressure ratio dimensionless.")
UDF(solve_dense, SOLVE_DENSE, s4, "Dense linear solve (dimensionless); eliminated matrix then solution.")
UDF(mixture_u_r, MIXTURE_U_R, s1, "Internal energy/R (mol).")
UDF(flame_temperature_hp, FLAME_TEMPERATURE_HP, s5, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(flame_temperature_uv, FLAME_TEMPERATURE_UV, s5, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(explosion_pressure_ratio, EXPLOSION_PRESSURE_RATIO, s6, "explosion pressure ratio; dimensionless inputs and ratios.")
UDF(flame_temperature_hp_loss, FLAME_TEMPERATURE_HP_LOSS, s7, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(preheat_temperature_hp, PREHEAT_TEMPERATURE_HP, s8, "Temperature (K); heat quantities/R (mol K), entropy/R (mol), pressure ratios dimensionless.")
UDF(cj_detonation, CJ_DETONATION, s9, "cj detonation; dimensionless inputs and ratios.")
UDF(element_totals, ELEMENT_TOTALS, s10, "Element totals (mol).")
UDF(stoichiometric_ratio, STOICHIOMETRIC_RATIO, s11, "Stoichiometric mole ratio.")
UDF(equivalence_ratio, EQUIVALENCE_RATIO, s12, "Equivalence ratio (dimensionless).")
UDF(reaction_h_r, REACTION_H_R, s1, "Reaction enthalpy/R (K).")
UDF(reaction_ln_kp, REACTION_LN_KP, s1, "ln Kp (dimensionless).")
UDF(reaction_s_r, REACTION_S_R, s1, "Reaction entropy/R (dimensionless).")
UDF(reaction_cp_r, REACTION_CP_R, s1, "Reaction heat capacity/R (dimensionless).")
UDF(reaction_ln_kc, REACTION_LN_KC, s2, "ln Kc; reference pressure (Pa).")
UDF(arrhenius_rate, ARRHENIUS_RATE, s13, "Rate constant; activation energy/R (K), temperature (K).")
UDF(reverse_rate_constant, REVERSE_RATE_CONSTANT, s14, "Reverse rate constant; ln Kc dimensionless.")
UDF(rate_of_progress, RATE_OF_PROGRESS, s15, "Reaction rate; concentration in caller units.")
UDF(frozen_gamma, FROZEN_GAMMA, s1, "Specific heat ratio (dimensionless).")
UDF(frozen_sound_speed, FROZEN_SOUND_SPEED, s8, "Sound speed (m/s); molar masses (kg/mol).")
UDF(rocket_frozen, ROCKET_FROZEN, s16, "Frozen rocket performance; temperatures (K), speeds (m/s), mass (kg/mol).")
UDF(characteristic_velocity, CHARACTERISTIC_VELOCITY, s17, "Velocity (m/s); specific gas constant (J/(kg K)), temperature (K), pressure ratio dimensionless.")
UDF(thrust_coefficient, THRUST_COEFFICIENT, s13, "thrust coefficient; dimensionless inputs and ratios.")
UDF(exhaust_velocity, EXHAUST_VELOCITY, s13, "Velocity (m/s); specific gas constant (J/(kg K)), temperature (K), pressure ratio dimensionless.")
UDF(area_ratio_from_mach, AREA_RATIO_FROM_MACH, s14, "area ratio from mach; dimensionless inputs and ratios.")
UDF(pressure_ratio_from_mach, PRESSURE_RATIO_FROM_MACH, s14, "pressure ratio from mach; dimensionless inputs and ratios.")
UDF(mach_from_area_ratio, MACH_FROM_AREA_RATIO, s18, "mach from area ratio; dimensionless inputs and ratios.")
UDF(normal_shock, NORMAL_SHOCK, s19, "normal shock; dimensionless inputs and ratios.")
UDF(mach_from_shock_pressure_ratio, MACH_FROM_SHOCK_PRESSURE_RATIO, s14, "mach from shock pressure ratio; dimensionless inputs and ratios.")
UDF(rocket_shifting, ROCKET_SHIFTING, s20, "Equilibrium rocket performance; temperatures (K), speeds (m/s), mass (kg/mol).")
