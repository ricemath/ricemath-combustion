import { call, engine, integer } from "./engine.ts";
import type { Species, System } from "../../wasm/js/combustion.js";
type Range = number[][];
function species(rows: Range): Species[] {
  return rows.map((row): Species => ({
    t_low: row[0] ?? NaN,
    t_mid: row[1] ?? NaN,
    t_high: row[2] ?? NaN,
    low: row.slice(3, 10),
    high: row.slice(10, 17),
  }));
}
function systemRange(rows: Range): System {
  const data = rows.slice(1);
  const elements = Math.max(0, (data[0]?.length ?? 17) - 17);
  return {
    thermo: species(data),
    b: (rows[0] ?? []).slice(0, elements),
    formula: Array.from({ length: elements }, (_, i): number[] =>
      data.map((row): number => row[17 + i] ?? NaN),
    ).flat(),
  };
}
/**
 * Solve a dense square linear system.
 * @customfunction SOLVE_DENSE
 * @param n Matrix order, integer 1..4294967295, no unit.
 * @param a Finite n by n matrix, no unit; read row by row.
 * @param b Finite right side of length n, no unit; read row by row.
 * @returns One row: eliminated a (row by row), then solution b, no unit.
 */
export function solve_dense(n: number, a: Range, b: Range): Range {
  return call(() => {
    const result = engine().f64.solveDense(integer(n, "n"), a.flat(), b.flat());
    return [[...result.a, ...result.b]];
  });
}
/**
 * Count floating workspace values for equilibrium.
 * @customfunction EQUILIBRIUM_WORK_LEN
 * @param elements Element count, integer 0..4294967295, no unit.
 * @param species Species count, integer 0..4294967295, no unit.
 * @returns Workspace length in floating values, no unit.
 */
export function equilibrium_work_len(elements: number, species: number): number {
  return call(() =>
    engine().f64.equilibriumWorkLen(integer(elements, "elements"), integer(species, "species")),
  );
}
/**
 * Compute gas-phase equilibrium at fixed temperature and pressure.
 * @customfunction EQUILIBRIUM_TP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param t Temperature in K, finite, positive, within every species range.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; positive finite starts are warm; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values in wrapper field order.
 */
export function equilibrium_tp(
  system: Range,
  t: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() => {
    const opts = options.flat();
    const result = engine().f64.equilibriumTp(
      systemRange(system),
      t,
      p_ratio,
      { tol: opts[0] ?? NaN, max_iter: integer(opts[1] ?? NaN, "max_iter") },
      n.flat(),
      work.flat(),
    );
    return [[result.t, result.n_total, result.iterations, ...result.n, ...result.work]];
  });
}
/**
 * Compute mixture heat capacity divided by the gas constant.
 * @customfunction MIXTURE_CP_R
 * @param thermo One row per NASA7 species: t_low, t_mid, t_high (K), low[7], high[7] coefficients; ordered positive bounds.
 * @param n Moles, one finite nonnegative value per species, positive sum; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns Cp/R in mol when n is in mol.
 */
export function mixture_cp_r(thermo: Range, n: Range, t: number): number {
  return call(() => engine().f64.mixtureCpR(species(thermo), n.flat(), t));
}
/** Compute mixture enthalpy divided by R.
 * @customfunction MIXTURE_H_R
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Moles, one finite nonnegative entry per species, positive sum; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns H/R in mol K.
 */
export function mixture_h_r(thermo: Range, n: Range, t: number): number {
  return call(() => engine().f64.mixtureHR(species(thermo), n.flat(), t));
}
/** Compute mixture entropy including mixing, divided by R.
 * @customfunction MIXTURE_S_R
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Moles, one finite nonnegative entry per species, positive sum; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @param p_ratio Pressure divided by reference pressure, finite and positive, no unit.
 * @returns S/R in mol.
 */
export function mixture_s_r(thermo: Range, n: Range, t: number, p_ratio: number): number {
  return call(() => engine().f64.mixtureSR(species(thermo), n.flat(), t, p_ratio));
}
/** Find the temperature at a fixed mixture enthalpy.
 * @customfunction TEMPERATURE_FROM_ENTHALPY
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Moles, one finite nonnegative entry per species, positive sum; read row by row.
 * @param h_r Finite enthalpy H/R in mol K, reachable in the common species range.
 * @returns Temperature in K within the common species range.
 */
export function temperature_from_enthalpy(thermo: Range, n: Range, h_r: number): number {
  return call(() => engine().f64.temperatureFromEnthalpy(species(thermo), n.flat(), h_r));
}
/** Find the temperature at a fixed mixture entropy.
 * @customfunction TEMPERATURE_FROM_ENTROPY
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Moles, one finite nonnegative entry per species, positive sum; read row by row.
 * @param s_r Finite entropy S/R in mol, reachable in the common species range.
 * @param p_ratio Pressure divided by reference pressure, finite and positive, no unit.
 * @returns Temperature in K within the common species range.
 */
export function temperature_from_entropy(
  thermo: Range,
  n: Range,
  s_r: number,
  p_ratio: number,
): number {
  return call(() => engine().f64.temperatureFromEntropy(species(thermo), n.flat(), s_r, p_ratio));
}
/** Compute mixture internal energy divided by R.
 * @customfunction MIXTURE_U_R
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Moles, one finite nonnegative entry per species, positive sum; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns U/R in mol K.
 */
export function mixture_u_r(thermo: Range, n: Range, t: number): number {
  return call(() => engine().f64.mixtureUR(species(thermo), n.flat(), t));
}
/** Find the constant-pressure flame temperature for fixed products.
 * @customfunction FLAME_TEMPERATURE_HP
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param reactants Reactant moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param t_reactants Reactant temperature in K, finite, positive, within the common species range.
 * @param products Product moles in species order, finite and nonnegative, positive sum; read row by row.
 * @returns Temperature in K within the common species range.
 */
export function flame_temperature_hp(
  thermo: Range,
  reactants: Range,
  t_reactants: number,
  products: Range,
): number {
  return call(() =>
    engine().f64.flameTemperatureHp(
      species(thermo),
      reactants.flat(),
      t_reactants,
      products.flat(),
    ),
  );
}
/** Find the constant-volume flame temperature for fixed products.
 * @customfunction FLAME_TEMPERATURE_UV
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param reactants Reactant moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param t_reactants Reactant temperature in K, finite, positive, within the common species range.
 * @param products Product moles in species order, finite and nonnegative, positive sum; read row by row.
 * @returns Temperature in K within the common species range.
 */
export function flame_temperature_uv(
  thermo: Range,
  reactants: Range,
  t_reactants: number,
  products: Range,
): number {
  return call(() =>
    engine().f64.flameTemperatureUv(
      species(thermo),
      reactants.flat(),
      t_reactants,
      products.flat(),
    ),
  );
}
/** Compute the closed-vessel pressure rise.
 * @customfunction EXPLOSION_PRESSURE_RATIO
 * @param reactants Reactant moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param t_reactants Reactant temperature in K, finite and positive.
 * @param products Product moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param t_products Product temperature in K, finite and positive.
 * @returns Product pressure divided by reactant pressure, no unit.
 */
export function explosion_pressure_ratio(
  reactants: Range,
  t_reactants: number,
  products: Range,
  t_products: number,
): number {
  return call(() =>
    engine().f64.explosionPressureRatio(reactants.flat(), t_reactants, products.flat(), t_products),
  );
}
/** Find the constant-pressure flame temperature with heat loss.
 * @customfunction FLAME_TEMPERATURE_HP_LOSS
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param reactants Reactant moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param t_reactants Reactant temperature in K, finite, positive, within the common species range.
 * @param products Product moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param heat_loss_r Finite heat removed divided by R in mol K; negative adds heat.
 * @returns Temperature in K within the common species range.
 */
export function flame_temperature_hp_loss(
  thermo: Range,
  reactants: Range,
  t_reactants: number,
  products: Range,
  heat_loss_r: number,
): number {
  return call(() =>
    engine().f64.flameTemperatureHpLoss(
      species(thermo),
      reactants.flat(),
      t_reactants,
      products.flat(),
      heat_loss_r,
    ),
  );
}
/** Find the reactant preheat temperature for a given flame temperature.
 * @customfunction PREHEAT_TEMPERATURE_HP
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param reactants Reactant moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param products Product moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param t_flame Flame temperature in K, finite, positive, within every species range.
 * @returns Temperature in K within the common species range.
 */
export function preheat_temperature_hp(
  thermo: Range,
  reactants: Range,
  products: Range,
  t_flame: number,
): number {
  return call(() =>
    engine().f64.preheatTemperatureHp(species(thermo), reactants.flat(), products.flat(), t_flame),
  );
}
/** Compute the Chapman-Jouguet detonation ratios.
 * @customfunction CJ_DETONATION
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param q_rt Heat release q/(R_specific T1), finite and nonnegative, no unit.
 * @returns One row: mach, p_ratio, rho_ratio, t_ratio, all dimensionless.
 */
export function cj_detonation(gamma: number, q_rt: number): Range {
  return call(() => {
    const result = engine().f64.cjDetonation(gamma, q_rt);
    return [[result.mach, result.p_ratio, result.rho_ratio, result.t_ratio]];
  });
}
/** Compute element totals from species amounts.
 * @customfunction ELEMENT_TOTALS
 * @param formula Finite element counts, one row per element and column per species, no unit.
 * @param n Finite nonnegative species moles, one per formula column; read row by row.
 * @param b Nonempty element totals workspace in mol of atoms; read row by row.
 * @returns Element totals in mol of atoms as a column.
 */
export function element_totals(formula: Range, n: Range, b: Range): Range {
  return call(() => {
    const result = engine().f64.elementTotals(formula.flat(), n.flat(), b.flat());
    return result.b.map((value): number[] => [value]);
  });
}
/** Compute the stoichiometric oxidizer-to-fuel ratio.
 * @customfunction STOICHIOMETRIC_RATIO
 * @param valence Finite signed valences, one per element, no unit; read row by row.
 * @param fuel Finite atoms per fuel unit, one per valence, positive valence sum; read row by row.
 * @param oxidizer Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row.
 * @returns Oxidizer units per fuel unit on the supplied basis.
 */
export function stoichiometric_ratio(valence: Range, fuel: Range, oxidizer: Range): number {
  return call(() => engine().f64.stoichiometricRatio(valence.flat(), fuel.flat(), oxidizer.flat()));
}
/** Compute the equivalence ratio of the supplied mixture.
 * @customfunction EQUIVALENCE_RATIO
 * @param valence Finite signed valences, one per element, no unit; read row by row.
 * @param fuel Finite atoms per fuel unit, one per valence, positive valence sum; read row by row.
 * @param oxidizer Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row.
 * @param ratio Oxidizer units per fuel unit, same mole or mass basis, finite and positive.
 * @returns Equivalence ratio, no unit.
 */
export function equivalence_ratio(
  valence: Range,
  fuel: Range,
  oxidizer: Range,
  ratio: number,
): number {
  return call(() =>
    engine().f64.equivalenceRatio(valence.flat(), fuel.flat(), oxidizer.flat(), ratio),
  );
}
/** Compute reaction enthalpy divided by R.
 * @customfunction REACTION_H_R
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param nu Finite signed reaction coefficients, one per species, negative for reactants; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns Reaction enthalpy divided by R in K.
 */
export function reaction_h_r(thermo: Range, nu: Range, t: number): number {
  return call(() => engine().f64.reactionHR(species(thermo), nu.flat(), t));
}
/** Compute the natural logarithm of the pressure equilibrium constant.
 * @customfunction REACTION_LN_KP
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param nu Finite signed reaction coefficients, one per species, negative for reactants; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns ln Kp for pressures relative to reference pressure, no unit.
 */
export function reaction_ln_kp(thermo: Range, nu: Range, t: number): number {
  return call(() => engine().f64.reactionLnKp(species(thermo), nu.flat(), t));
}
/** Compute gas-phase equilibrium at fixed enthalpy and pressure.
 * @customfunction EQUILIBRIUM_HP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param h_r Finite enthalpy H/R in mol K, in the moles of system element totals.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; positive finite starts are warm; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values in wrapper field order.
 */
export function equilibrium_hp(
  system: Range,
  h_r: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return equilibrium("equilibriumHp", system, h_r, p_ratio, options, n, work);
}
/** Compute gas-phase equilibrium at fixed entropy and pressure.
 * @customfunction EQUILIBRIUM_SP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param s_r Finite entropy S/R in mol, in the moles of system element totals.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; positive finite starts are warm; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values in wrapper field order.
 */
export function equilibrium_sp(
  system: Range,
  s_r: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return equilibrium("equilibriumSp", system, s_r, p_ratio, options, n, work);
}
function equilibrium(
  member: "equilibriumHp" | "equilibriumSp",
  system: Range,
  target: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() => {
    const opts = options.flat();
    const result = engine().f64[member](
      systemRange(system),
      target,
      p_ratio,
      { tol: opts[0] ?? NaN, max_iter: integer(opts[1] ?? NaN, "max_iter") },
      n.flat(),
      work.flat(),
    );
    return [[result.t, result.n_total, result.iterations, ...result.n, ...result.work]];
  });
}
