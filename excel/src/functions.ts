import { call, cellError, engine, integer } from "./engine.ts";
import type { FiniteAreaRocket, Species, System } from "../../wasm/js/combustion.js";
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
 * Count floating workspace values for condensed equilibrium.
 * @customfunction EQUILIBRIUM_CONDENSED_WORK_LEN
 * @param elements Element count, integer 0..4294967295, no unit.
 * @param species Species count, integer 0..4294967295, no unit.
 * @returns Workspace length in floating values, no unit.
 */
export function equilibrium_condensed_work_len(elements: number, species: number): number {
  return call(() => {
    const e = integer(elements, "elements");
    const s = integer(species, "species");
    return Math.min(4294967295, (e + s + 2) * (e + s + 3) + 4 * s);
  });
}
/**
 * Count floating workspace values for derivatives equilibrium.
 * @customfunction EQUILIBRIUM_DERIVATIVES_WORK_LEN
 * @param elements Element count, integer 0..4294967295, no unit.
 * @param species Species count, integer 0..4294967295, no unit.
 * @returns Workspace length in floating values, no unit.
 */
export function equilibrium_derivatives_work_len(elements: number, species: number): number {
  return call(() => {
    const e = integer(elements, "elements");
    const s = integer(species, "species");
    return Math.min(4294967295, 2 * (e + 1) * (e + 1) + 2 * (e + 1) + 2 * s);
  });
}
/**
 * Count floating workspace values for ions equilibrium.
 * @customfunction EQUILIBRIUM_IONS_WORK_LEN
 * @param elements Element count, integer 0..4294967295, no unit.
 * @param species Species count, integer 0..4294967295, no unit.
 * @returns Workspace length in floating values, no unit.
 */
export function equilibrium_ions_work_len(elements: number, species: number): number {
  return call(() => {
    const e = integer(elements, "elements");
    const s = integer(species, "species");
    return Math.min(4294967295, (e + s + 2) * (e + s + 3) + 4 * s);
  });
}
/**
 * Count floating workspace values for newton equilibrium.
 * @customfunction EQUILIBRIUM_NEWTON_WORK_LEN
 * @param elements Element count, integer 0..4294967295, no unit.
 * @param species Species count, integer 0..4294967295, no unit.
 * @returns Workspace length in floating values, no unit.
 */
export function equilibrium_newton_work_len(elements: number, species: number): number {
  return call(() => {
    const e = integer(elements, "elements");
    const s = integer(species, "species");
    return Math.min(4294967295, (e + 2) * (e + 3) + 2 * s);
  });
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
  return equilibrium("equilibriumTp", [system, t, p_ratio, options, n, work]);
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
 * @returns H/R in mol K. */
export function mixture_h_r(thermo: Range, n: Range, t: number): number {
  return call(() => engine().f64.mixtureHR(species(thermo), n.flat(), t));
}
/** Compute mixture entropy including mixing, divided by R.
 * @customfunction MIXTURE_S_R
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Moles, one finite nonnegative entry per species, positive sum; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @param p_ratio Pressure divided by reference pressure, finite and positive, no unit.
 * @returns S/R in mol. */
export function mixture_s_r(thermo: Range, n: Range, t: number, p_ratio: number): number {
  return call(() => engine().f64.mixtureSR(species(thermo), n.flat(), t, p_ratio));
}
/** Find the temperature at a fixed mixture enthalpy.
 * @customfunction TEMPERATURE_FROM_ENTHALPY
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Moles, one finite nonnegative entry per species, positive sum; read row by row.
 * @param h_r Finite enthalpy H/R in mol K, reachable in the common species range.
 * @returns Temperature in K within the common species range. */
export function temperature_from_enthalpy(thermo: Range, n: Range, h_r: number): number {
  return call(() => engine().f64.temperatureFromEnthalpy(species(thermo), n.flat(), h_r));
}
/** Find the temperature at a fixed mixture entropy.
 * @customfunction TEMPERATURE_FROM_ENTROPY
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Moles, one finite nonnegative entry per species, positive sum; read row by row.
 * @param s_r Finite entropy S/R in mol, reachable in the common species range.
 * @param p_ratio Pressure divided by reference pressure, finite and positive, no unit.
 * @returns Temperature in K within the common species range. */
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
 * @returns U/R in mol K. */
export function mixture_u_r(thermo: Range, n: Range, t: number): number {
  return call(() => engine().f64.mixtureUR(species(thermo), n.flat(), t));
}
/** Find the constant-pressure flame temperature for fixed products.
 * @customfunction FLAME_TEMPERATURE_HP
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param reactants Reactant moles in species order, finite and nonnegative, positive sum; read row by row.
 * @param t_reactants Reactant temperature in K, finite, positive, within the common species range.
 * @param products Product moles in species order, finite and nonnegative, positive sum; read row by row.
 * @returns Temperature in K within the common species range. */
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
 * @returns Temperature in K within the common species range. */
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
 * @returns Product pressure divided by reactant pressure, no unit. */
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
 * @returns Temperature in K within the common species range. */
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
 * @returns Temperature in K within the common species range. */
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
 * @returns One row: mach, p_ratio, rho_ratio, t_ratio, all dimensionless. */
export function cj_detonation(gamma: number, q_rt: number): Range {
  return call(() => [Object.values(engine().f64.cjDetonation(gamma, q_rt))]);
}
/** Compute element totals from species amounts.
 * @customfunction ELEMENT_TOTALS
 * @param formula Finite element counts, one row per element and column per species, no unit.
 * @param n Finite nonnegative species moles, one per formula column; read row by row.
 * @param b Nonempty element totals workspace in mol of atoms; read row by row.
 * @returns Element totals in mol of atoms as a column. */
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
 * @returns Oxidizer units per fuel unit on the supplied basis. */
export function stoichiometric_ratio(valence: Range, fuel: Range, oxidizer: Range): number {
  return call(() => engine().f64.stoichiometricRatio(valence.flat(), fuel.flat(), oxidizer.flat()));
}
/** Compute the equivalence ratio of the supplied mixture.
 * @customfunction EQUIVALENCE_RATIO
 * @param valence Finite signed valences, one per element, no unit; read row by row.
 * @param fuel Finite atoms per fuel unit, one per valence, positive valence sum; read row by row.
 * @param oxidizer Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row.
 * @param ratio Oxidizer units per fuel unit, same mole or mass basis, finite and positive.
 * @returns Equivalence ratio, no unit. */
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
 * @returns Reaction enthalpy divided by R in K. */
export function reaction_h_r(thermo: Range, nu: Range, t: number): number {
  return call(() => engine().f64.reactionHR(species(thermo), nu.flat(), t));
}
/** Compute the natural logarithm of the pressure equilibrium constant.
 * @customfunction REACTION_LN_KP
 * @param thermo NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].
 * @param nu Finite signed reaction coefficients, one per species, negative for reactants; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns ln Kp for pressures relative to reference pressure, no unit. */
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
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values in wrapper field order. */
export function equilibrium_hp(
  system: Range,
  h_r: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return equilibrium("equilibriumHp", [system, h_r, p_ratio, options, n, work]);
}
/** Compute gas-phase equilibrium at fixed entropy and pressure.
 * @customfunction EQUILIBRIUM_SP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param s_r Finite entropy S/R in mol, in the moles of system element totals.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; positive finite starts are warm; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values in wrapper field order. */
export function equilibrium_sp(
  system: Range,
  s_r: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return equilibrium("equilibriumSp", [system, s_r, p_ratio, options, n, work]);
}
function equilibrium(
  member: "equilibriumTp" | "equilibriumHp" | "equilibriumSp",
  [system, target, p_ratio, options, n, work]: Parameters<typeof equilibrium_tp>,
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

/** Compute reaction entropy divided by R.
 * @customfunction REACTION_S_R
 * @param thermo NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].
 * @param nu Finite signed coefficients, one per species; negative for reactants; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns Reaction entropy/R, no unit for dimensionless stoichiometric coefficients. */
export function reaction_s_r(thermo: Range, nu: Range, t: number): number {
  return call(() => engine().f64.reactionSR(species(thermo), nu.flat(), t));
}

/** Compute reaction heat capacity divided by R.
 * @customfunction REACTION_CP_R
 * @param thermo NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].
 * @param nu Finite signed coefficients, one per species; negative for reactants; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns Reaction heat capacity/R, no unit for dimensionless stoichiometric coefficients. */
export function reaction_cp_r(thermo: Range, nu: Range, t: number): number {
  return call(() => engine().f64.reactionCpR(species(thermo), nu.flat(), t));
}

/** Compute the natural logarithm of the concentration equilibrium constant.
 * @customfunction REACTION_LN_KC
 * @param thermo NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].
 * @param nu Finite signed coefficients, one per species; negative for reactants; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @param p_ref Finite positive species reference pressure in Pa.
 * @returns Natural logarithm of Kc expressed in (mol/m³)^sum(nu). */
export function reaction_ln_kc(thermo: Range, nu: Range, t: number, p_ref: number): number {
  return call(() => engine().f64.reactionLnKc(species(thermo), nu.flat(), t, p_ref));
}

/** Compute the Arrhenius rate constant.
 * @customfunction ARRHENIUS_RATE
 * @param a Finite positive prefactor; rate units divided by K^b.
 * @param b Finite temperature exponent, no unit.
 * @param ea_r Finite activation energy divided by R in K.
 * @param t Finite positive temperature in K.
 * @returns Rate constant in the units set by a and b. */
export function arrhenius_rate(a: number, b: number, ea_r: number, t: number): number {
  return call(() => engine().f64.arrheniusRate(a, b, ea_r, t));
}

/** Compute the Lindemann falloff rate constant.
 * @customfunction FALLOFF_RATE_LINDEMANN
 * @param k0 Low-pressure limit rate constant, finite, nonnegative.
 * @param kinf High-pressure limit rate constant, finite, positive.
 * @param m Third-body concentration in units consistent with k0 and kinf, finite, nonnegative.
 * @returns Rate constant in the units of kinf. */
export function falloff_rate_lindemann(k0: number, kinf: number, m: number): number {
  return call(() => engine().f64.falloffRateLindemann(k0, kinf, m));
}

/** Compute the Troe falloff rate constant.
 * @customfunction FALLOFF_RATE_TROE
 * @param k0 Low-pressure limit rate constant, finite, nonnegative.
 * @param kinf High-pressure limit rate constant, finite, positive.
 * @param m Third-body concentration in units consistent with k0 and kinf, finite, nonnegative.
 * @param t Finite positive temperature in K.
 * @param a Troe parameter a, no unit.
 * @param t3 Troe parameter T***, in K.
 * @param t1 Troe parameter T*, in K.
 * @param t2 Troe parameter T**, in K; read only when has_t2 is TRUE.
 * @param has_t2 TRUE to use the t2 term.
 * @returns Rate constant in the units of kinf. */
export function falloff_rate_troe(
  k0: number,
  kinf: number,
  m: number,
  t: number,
  a: number,
  t3: number,
  t1: number,
  t2: number,
  has_t2: boolean,
): number {
  return call(() => engine().f64.falloffRateTroe(k0, kinf, m, t, a, t3, t1, t2, has_t2));
}

/** Compute the SRI falloff rate constant.
 * @customfunction FALLOFF_RATE_SRI
 * @param k0 Low-pressure limit rate constant, finite, nonnegative.
 * @param kinf High-pressure limit rate constant, finite, positive.
 * @param m Third-body concentration in units consistent with k0 and kinf, finite, nonnegative.
 * @param t Finite positive temperature in K.
 * @param a SRI parameter a, no unit.
 * @param b SRI parameter b, in K.
 * @param c SRI parameter c, in K.
 * @param d SRI parameter d, no unit.
 * @param e SRI parameter e, no unit.
 * @returns Rate constant in the units of kinf. */
export function falloff_rate_sri(
  k0: number,
  kinf: number,
  m: number,
  t: number,
  a: number,
  b: number,
  c: number,
  d: number,
  e: number,
): number {
  return call(() => engine().f64.falloffRateSri(k0, kinf, m, t, a, b, c, d, e));
}

/** Compute the reverse rate constant from ln Kc.
 * @customfunction REVERSE_RATE_CONSTANT
 * @param kf Finite nonnegative forward rate constant, reaction-dependent units.
 * @param ln_kc Finite logarithm of Kc in concentration units, no unit.
 * @returns Reverse rate constant in forward rate units divided by Kc units. */
export function reverse_rate_constant(kf: number, ln_kc: number): number {
  return call(() => engine().f64.reverseRateConstant(kf, ln_kc));
}

/** Compute forward minus reverse mass-action rate.
 * @customfunction RATE_OF_PROGRESS
 * @param kf Finite nonnegative forward constant, units consistent with conc and nu.
 * @param kr Finite nonnegative reverse constant, units consistent with conc and nu.
 * @param conc Finite nonnegative concentrations in a consistent concentration unit; read row by row.
 * @param nu Finite signed coefficients, one per concentration, negative for reactants; read row by row.
 * @returns Net rate in concentration per time for consistently dimensioned constants. */
export function rate_of_progress(kf: number, kr: number, conc: Range, nu: Range): number {
  return call(() => engine().f64.rateOfProgress(kf, kr, conc.flat(), nu.flat()));
}

/** Compute the frozen heat capacity ratio.
 * @customfunction FROZEN_GAMMA
 * @param thermo NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Finite nonnegative moles, one per species, positive finite sum; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns Heat capacity ratio, no unit. */
export function frozen_gamma(thermo: Range, n: Range, t: number): number {
  return call(() => engine().f64.frozenGamma(species(thermo), n.flat(), t));
}

/** Compute the frozen speed of sound.
 * @customfunction FROZEN_SOUND_SPEED
 * @param thermo NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Finite nonnegative moles, one per species, positive finite sum; read row by row.
 * @param molar_mass Finite positive molar masses in kg/mol, one per species; read row by row.
 * @param t Temperature in K, finite, positive, within every species range.
 * @returns Speed of sound in m/s. */
export function frozen_sound_speed(thermo: Range, n: Range, molar_mass: Range, t: number): number {
  return call(() => engine().f64.frozenSoundSpeed(species(thermo), n.flat(), molar_mass.flat(), t));
}

/** Compute ideal rocket performance with frozen composition.
 * @customfunction ROCKET_FROZEN
 * @param thermo NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].
 * @param n Finite nonnegative moles, one per species, positive finite sum; read row by row.
 * @param molar_mass Finite positive molar masses in kg/mol, one per species; read row by row.
 * @param t_c Finite positive chamber temperature in K. Within every species range.
 * @param pc_pe Finite chamber/exit pressure ratio greater than 1, exit below throat, no unit.
 * @returns One row: t_chamber, t_throat (K), pt_pc, t_exit (K), velocity_exit (m/s), area_ratio, cstar (m/s), cf, isp_vacuum (m/s); ratios have no unit. */
export function rocket_frozen(
  thermo: Range,
  n: Range,
  molar_mass: Range,
  t_c: number,
  pc_pe: number,
): Range {
  return call(() => [
    Object.values(
      engine().f64.rocketFrozen(species(thermo), n.flat(), molar_mass.flat(), t_c, pc_pe),
    ),
  ]);
}

/** Compute constant-gamma characteristic velocity.
 * @customfunction CHARACTERISTIC_VELOCITY
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param r_specific Finite positive specific gas constant in J/(kg K).
 * @param t_c Finite positive chamber temperature in K.
 * @returns Characteristic velocity in m/s. */
export function characteristic_velocity(gamma: number, r_specific: number, t_c: number): number {
  return call(() => engine().f64.characteristicVelocity(gamma, r_specific, t_c));
}

/** Compute constant-gamma thrust coefficient.
 * @customfunction THRUST_COEFFICIENT
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param pe_pc Exit/chamber pressure ratio in (0, 1], finite, no unit.
 * @param ambient_pc Finite nonnegative ambient/chamber pressure ratio, no unit.
 * @param area_ratio Finite exit/throat area ratio at least 1, no unit.
 * @returns Thrust coefficient, no unit. */
export function thrust_coefficient(
  gamma: number,
  pe_pc: number,
  ambient_pc: number,
  area_ratio: number,
): number {
  return call(() => engine().f64.thrustCoefficient(gamma, pe_pc, ambient_pc, area_ratio));
}

/** Compute constant-gamma exhaust velocity.
 * @customfunction EXHAUST_VELOCITY
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param r_specific Finite positive specific gas constant in J/(kg K).
 * @param t_c Finite positive chamber temperature in K.
 * @param pe_pc Exit/chamber pressure ratio in (0, 1], finite, no unit.
 * @returns Exhaust velocity in m/s. */
export function exhaust_velocity(
  gamma: number,
  r_specific: number,
  t_c: number,
  pe_pc: number,
): number {
  return call(() => engine().f64.exhaustVelocity(gamma, r_specific, t_c, pe_pc));
}

/** Compute the isentropic area ratio.
 * @customfunction AREA_RATIO_FROM_MACH
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param mach Finite Mach number greater than 0, no unit.
 * @returns Area divided by throat area, no unit. */
export function area_ratio_from_mach(gamma: number, mach: number): number {
  return call(() => engine().f64.areaRatioFromMach(gamma, mach));
}

/** Compute the isentropic pressure ratio.
 * @customfunction PRESSURE_RATIO_FROM_MACH
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param mach Finite Mach number greater than 0, no unit.
 * @returns Static/stagnation pressure ratio, no unit. */
export function pressure_ratio_from_mach(gamma: number, mach: number): number {
  return call(() => engine().f64.pressureRatioFromMach(gamma, mach));
}

/** Compute normal shock ratios.
 * @customfunction NORMAL_SHOCK
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param mach Finite Mach number at least 1, no unit.
 * @returns One row: mach, p_ratio, rho_ratio, t_ratio, p0_ratio, all dimensionless. */
export function normal_shock(gamma: number, mach: number): Range {
  return call(() => [Object.values(engine().f64.normalShock(gamma, mach))]);
}

/** Find the Mach number at an isentropic area ratio.
 * @customfunction MACH_FROM_AREA_RATIO
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param area_ratio Finite area/throat area ratio at least 1, no unit.
 * @param supersonic TRUE selects the supersonic branch; FALSE selects subsonic, no unit.
 * @returns Mach number, no unit. */
export function mach_from_area_ratio(
  gamma: number,
  area_ratio: number,
  supersonic: boolean,
): number {
  return call(() => engine().f64.machFromAreaRatio(gamma, area_ratio, supersonic));
}

/** Find the upstream Mach number from shock pressure rise.
 * @customfunction MACH_FROM_SHOCK_PRESSURE_RATIO
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param p2_p1 Finite downstream/upstream pressure ratio at least 1, no unit.
 * @returns Upstream Mach number, no unit. */
export function mach_from_shock_pressure_ratio(gamma: number, p2_p1: number): number {
  return call(() => engine().f64.machFromShockPressureRatio(gamma, p2_p1));
}

/** Compute ideal rocket performance with shifting equilibrium.
 * @customfunction ROCKET_SHIFTING
 * @param system First row: element totals (mol), padded; species rows: NASA7's 17 fields then finite element counts; nonempty species and totals.
 * @param molar_mass Finite positive molar masses in kg/mol, one per species; read row by row.
 * @param h_r Finite reactant enthalpy H/R in mol K, reachable in the common species range.
 * @param pc_ratio Finite positive chamber/reference pressure ratio, no unit.
 * @param pc_pe Finite chamber/exit pressure ratio greater than 1, exit below throat, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles workspace, one per species; positive finite starts are warm; read row by row.
 * @param work Workspace of at least equilibrium_work_len values; read row by row.
 * @returns One row: t_chamber, t_throat (K), pt_pc, t_exit (K), velocity_exit (m/s), area_ratio, cstar (m/s), cf, isp_vacuum (m/s), then n (mol), work; ratios have no unit. */
export function rocket_shifting(
  system: Range,
  molar_mass: Range,
  h_r: number,
  pc_ratio: number,
  pc_pe: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() => {
    const opts = options.flat();
    const {
      n: moles,
      work: workspace,
      ...rocket
    } = engine().f64.rocketShifting(
      systemRange(system),
      molar_mass.flat(),
      h_r,
      pc_ratio,
      pc_pe,
      { tol: opts[0] ?? NaN, max_iter: integer(opts[1] ?? NaN, "max_iter") },
      n.flat(),
      work.flat(),
    );
    return [[...Object.values(rocket), ...moles, ...workspace]];
  });
}

function optionsOf(options: Range): { tol: number; max_iter: number } {
  const opts = options.flat();
  return { tol: opts[0] ?? NaN, max_iter: integer(opts[1] ?? NaN, "max_iter") };
}
function equilibriumRow(result: {
  t: number;
  n_total: number;
  iterations: number;
  n: readonly number[];
  work: readonly number[];
}): Range {
  return [[result.t, result.n_total, result.iterations, ...result.n, ...result.work]];
}
function finiteInput(input: Range): {
  h_r: number;
  pinj_ratio: number;
  pinj_pe: number;
  ac_at: number;
} {
  const v = input.flat();
  return {
    h_r: v[0] ?? NaN,
    pinj_ratio: v[1] ?? NaN,
    pinj_pe: v[2] ?? NaN,
    ac_at: v[3] ?? NaN,
  };
}
function finiteAreaRow(result: FiniteAreaRocket): Range {
  const { n_injector, n_combustor, n_exit, work, ...head } = result;
  return [[...Object.values(head), ...n_injector, ...n_combustor, ...n_exit, ...work]];
}

/** Compute equilibrium at fixed temperature and pressure with condensed species.
 * @customfunction EQUILIBRIUM_CONDENSED_TP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param gas_species Count of gas species, which come first in system; integer, no unit.
 * @param t Temperature in K, finite and positive.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values. */
export function equilibrium_condensed_tp(
  system: Range,
  gas_species: number,
  t: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() =>
    equilibriumRow(
      engine().f64.equilibriumCondensedTp(
        systemRange(system),
        integer(gas_species, "gas_species"),
        t,
        p_ratio,
        optionsOf(options),
        n.flat(),
        work.flat(),
      ),
    ),
  );
}

/** Compute equilibrium at fixed temperature and pressure with ions.
 * @customfunction EQUILIBRIUM_IONS_TP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param charges Charge of each species, finite, one per species; read row by row.
 * @param electron Index of the electron species, integer from 0, no unit.
 * @param t Temperature in K, finite and positive.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values. */
export function equilibrium_ions_tp(
  system: Range,
  charges: Range,
  electron: number,
  t: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() =>
    equilibriumRow(
      engine().f64.equilibriumIonsTp(
        systemRange(system),
        charges.flat(),
        integer(electron, "electron"),
        t,
        p_ratio,
        optionsOf(options),
        n.flat(),
        work.flat(),
      ),
    ),
  );
}

/** Compute equilibrium at fixed temperature and pressure with the Newton method.
 * @customfunction EQUILIBRIUM_NEWTON_TP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param t Temperature in K, finite and positive.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values. */
export function equilibrium_newton_tp(
  system: Range,
  t: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() =>
    equilibriumRow(
      engine().f64.equilibriumNewtonTp(
        systemRange(system),
        t,
        p_ratio,
        optionsOf(options),
        n.flat(),
        work.flat(),
      ),
    ),
  );
}

/** Compute equilibrium at fixed enthalpy and pressure with the Newton method.
 * @customfunction EQUILIBRIUM_NEWTON_HP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param h_r Finite enthalpy H/R in mol K, in the moles of system element totals.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param t_start Start temperature in K, finite and positive.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values. */
export function equilibrium_newton_hp(
  system: Range,
  h_r: number,
  p_ratio: number,
  t_start: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() =>
    equilibriumRow(
      engine().f64.equilibriumNewtonHp(
        systemRange(system),
        h_r,
        p_ratio,
        t_start,
        optionsOf(options),
        n.flat(),
        work.flat(),
      ),
    ),
  );
}

/** Compute equilibrium at fixed entropy and pressure with the Newton method.
 * @customfunction EQUILIBRIUM_NEWTON_SP
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param s_r Finite entropy S/R in mol, in the moles of system element totals.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param t_start Start temperature in K, finite and positive.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, then n (mol) and work values. */
export function equilibrium_newton_sp(
  system: Range,
  s_r: number,
  p_ratio: number,
  t_start: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() =>
    equilibriumRow(
      engine().f64.equilibriumNewtonSp(
        systemRange(system),
        s_r,
        p_ratio,
        t_start,
        optionsOf(options),
        n.flat(),
        work.flat(),
      ),
    ),
  );
}

/** Compute equilibrium and its derivatives at fixed temperature and pressure.
 * @customfunction EQUILIBRIUM_DERIVATIVES
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param t Temperature in K, finite and positive.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: t (K), n_total (mol), iterations, cp_r, cv_r, dlnv_dlnt, dlnv_dlnp, gamma, gamma_s (no unit), then n (mol) and work values. */
export function equilibrium_derivatives(
  system: Range,
  t: number,
  p_ratio: number,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() => {
    const {
      n: moles,
      work: workspace,
      ...head
    } = engine().f64.equilibriumDerivatives(
      systemRange(system),
      t,
      p_ratio,
      optionsOf(options),
      n.flat(),
      work.flat(),
    );
    return [[...Object.values(head), ...moles, ...workspace]];
  });
}

/** Compute the equilibrium sound speed at fixed temperature and pressure.
 * @customfunction EQUILIBRIUM_SOUND_SPEED
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param t Temperature in K, finite and positive.
 * @param p_ratio Pressure divided by data pressure, finite and positive, no unit.
 * @param molar_mass Molar mass of each species in kg/mol, finite and positive; read row by row.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n Moles, one per species; read row by row.
 * @param work Workspace, at least equilibrium_work_len values; read row by row.
 * @returns One row: sound_speed (m/s), then n (mol) and work values. */
export function equilibrium_sound_speed(
  system: Range,
  t: number,
  p_ratio: number,
  molar_mass: Range,
  options: Range,
  n: Range,
  work: Range,
): Range {
  return call(() => {
    const result = engine().f64.equilibriumSoundSpeed(
      systemRange(system),
      t,
      p_ratio,
      molar_mass.flat(),
      optionsOf(options),
      n.flat(),
      work.flat(),
    );
    return [[result.sound_speed, ...result.n, ...result.work]];
  });
}

/** Compute reflected normal shock ratios.
 * @customfunction REFLECTED_SHOCK
 * @param gamma Finite heat capacity ratio greater than 1, no unit.
 * @param mach Finite Mach number at least 1, no unit.
 * @returns One row: mach, p_ratio, rho_ratio, t_ratio, all dimensionless. */
export function reflected_shock(gamma: number, mach: number): Range {
  return call(() => [Object.values(engine().f64.reflectedShock(gamma, mach))]);
}

/** Compute rocket performance with a finite-area combustor.
 * @customfunction ROCKET_FINITE_AREA
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param molar_mass Molar mass of each species in kg/mol, finite and positive; read row by row.
 * @param input One row: h_r (mol K), pinj_ratio, pinj_pe, ac_at; finite, no unit except h_r.
 * @param n_injector Moles at the injector, one per species; read row by row.
 * @param n_combustor Moles at the combustor, one per species; read row by row.
 * @param n_exit Moles at the exit, one per species; read row by row.
 * @param work Workspace of at least equilibrium_work_len values; read row by row.
 * @returns One row: rocket values, injector and combustor values, p_inf_ratio, then n_injector, n_combustor, n_exit and work values. */
export function rocket_finite_area(
  system: Range,
  molar_mass: Range,
  input: Range,
  n_injector: Range,
  n_combustor: Range,
  n_exit: Range,
  work: Range,
): Range {
  return call(() =>
    finiteAreaRow(
      engine().f64.rocketFiniteArea(
        systemRange(system),
        molar_mass.flat(),
        finiteInput(input),
        n_injector.flat(),
        n_combustor.flat(),
        n_exit.flat(),
        work.flat(),
      ),
    ),
  );
}

/** Compute rocket performance with a finite-area combustor and solver options.
 * @customfunction ROCKET_FINITE_AREA_WITH_OPTIONS
 * @param system First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.
 * @param molar_mass Molar mass of each species in kg/mol, finite and positive; read row by row.
 * @param input One row: h_r (mol K), pinj_ratio, pinj_pe, ac_at; finite, no unit except h_r.
 * @param options One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.
 * @param n_injector Moles at the injector, one per species; read row by row.
 * @param n_combustor Moles at the combustor, one per species; read row by row.
 * @param n_exit Moles at the exit, one per species; read row by row.
 * @param work Workspace of at least equilibrium_work_len values; read row by row.
 * @returns One row: rocket values, injector and combustor values, p_inf_ratio, then n_injector, n_combustor, n_exit and work values. */
export function rocket_finite_area_with_options(
  system: Range,
  molar_mass: Range,
  input: Range,
  options: Range,
  n_injector: Range,
  n_combustor: Range,
  n_exit: Range,
  work: Range,
): Range {
  return call(() =>
    finiteAreaRow(
      engine().f64.rocketFiniteAreaWithOptions(
        systemRange(system),
        molar_mass.flat(),
        finiteInput(input),
        optionsOf(options),
        n_injector.flat(),
        n_combustor.flat(),
        n_exit.flat(),
        work.flat(),
      ),
    ),
  );
}

/* Functions with the suffix _U: numbers with a standard deviation. */
type Cell = number | string | Error;
interface Measured {
  value: number;
  stdDev: number;
}
/** An empty standard deviation cell counts as 0; any other value goes to the library to check. */
function sd(x: number | null | undefined | string): number {
  return typeof x === "number" ? x : 0;
}
function meas(value: number, std_dev: number | null | undefined | string): Measured {
  return { value, stdDev: sd(std_dev) };
}
/** One row for each output: value, std_dev, note. An unavailable output has #N/A and its reason. */
function rows(name: string, result: unknown, keys: readonly string[]): Range {
  const r = result as { warnings: readonly string[]; unavailable: Record<string, string> };
  const note = r.warnings.join("; ");
  const table = (keys.length ? keys : [name]).map((key): Cell[] => {
    const out = (keys.length ? (r as unknown as Record<string, unknown>)[key] : r) as {
      value: number | null;
      stdDev: number | null;
    };
    if (out.value === null || out.stdDev === null) {
      const why = r.unavailable[key] ?? "unavailable";
      return [cellError("#N/A", why), cellError("#N/A", why), why];
    }
    return [out.value, out.stdDev, note];
  });
  return table as unknown as Range;
}
/** Compute the Arrhenius rate constant with a standard deviation for each input.
 * @customfunction ARRHENIUS_RATE_U
 * @param a Finite positive prefactor; rate units divided by K^b.
 * @param b Finite temperature exponent, no unit.
 * @param ea_r Finite activation energy divided by R in K.
 * @param t Finite positive temperature in K.
 * @param s_a Standard deviation of a, same unit as a; empty counts as 0, finite and nonnegative.
 * @param s_b Standard deviation of b, same unit as b; empty counts as 0, finite and nonnegative.
 * @param s_ea_r Standard deviation of ea_r, same unit as ea_r; empty counts as 0, finite and nonnegative.
 * @param s_t Standard deviation of t, same unit as t; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function arrhenius_rate_u(
  a: number,
  b: number,
  ea_r: number,
  t: number,
  s_a: number,
  s_b: number,
  s_ea_r: number,
  s_t: number,
): Range {
  return call(() =>
    rows(
      "arrhenius_rate",
      engine().f64.arrheniusRate(meas(a, s_a), meas(b, s_b), meas(ea_r, s_ea_r), meas(t, s_t)),
      [],
    ),
  );
}
/** Compute the reverse rate constant with a standard deviation for each input.
 * @customfunction REVERSE_RATE_CONSTANT_U
 * @param kf Finite nonnegative forward rate constant.
 * @param ln_kc Finite natural log of the concentration equilibrium constant, no unit.
 * @param s_kf Standard deviation of kf, same unit as kf; empty counts as 0, finite and nonnegative.
 * @param s_ln_kc Standard deviation of ln_kc, same unit as ln_kc; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function reverse_rate_constant_u(
  kf: number,
  ln_kc: number,
  s_kf: number,
  s_ln_kc: number,
): Range {
  return call(() =>
    rows(
      "reverse_rate_constant",
      engine().f64.reverseRateConstant(meas(kf, s_kf), meas(ln_kc, s_ln_kc)),
      [],
    ),
  );
}
/** Compute the Lindemann falloff rate constant with a standard deviation for each input.
 * @customfunction FALLOFF_RATE_LINDEMANN_U
 * @param k0 Low-pressure limit rate constant, finite, nonnegative.
 * @param kinf High-pressure limit rate constant, finite, positive.
 * @param m Third-body concentration in units consistent with k0 and kinf, finite, nonnegative.
 * @param s_k0 Standard deviation of k0, same unit as k0; empty counts as 0, finite and nonnegative.
 * @param s_kinf Standard deviation of kinf, same unit as kinf; empty counts as 0, finite and nonnegative.
 * @param s_m Standard deviation of m, same unit as m; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function falloff_rate_lindemann_u(
  k0: number,
  kinf: number,
  m: number,
  s_k0: number,
  s_kinf: number,
  s_m: number,
): Range {
  return call(() =>
    rows(
      "falloff_rate_lindemann",
      engine().f64.falloffRateLindemann(meas(k0, s_k0), meas(kinf, s_kinf), meas(m, s_m)),
      [],
    ),
  );
}
/** Compute the characteristic velocity c* with a standard deviation for each input.
 * @customfunction CHARACTERISTIC_VELOCITY_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param r_specific Specific gas constant in J/(kg K), finite and positive.
 * @param t_c Chamber temperature in K, finite and positive.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_r_specific Standard deviation of r_specific, same unit as r_specific; empty counts as 0, finite and nonnegative.
 * @param s_t_c Standard deviation of t_c, same unit as t_c; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function characteristic_velocity_u(
  gamma: number,
  r_specific: number,
  t_c: number,
  s_gamma: number,
  s_r_specific: number,
  s_t_c: number,
): Range {
  return call(() =>
    rows(
      "characteristic_velocity",
      engine().f64.characteristicVelocity(
        meas(gamma, s_gamma),
        meas(r_specific, s_r_specific),
        meas(t_c, s_t_c),
      ),
      [],
    ),
  );
}
/** Compute the thrust coefficient with a standard deviation for each input.
 * @customfunction THRUST_COEFFICIENT_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param pe_pc Exit pressure divided by chamber pressure, in (0, 1], no unit.
 * @param ambient_pc Ambient pressure divided by chamber pressure, finite and nonnegative, no unit.
 * @param area_ratio Exit area divided by throat area, finite and at least 1, no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_pe_pc Standard deviation of pe_pc, same unit as pe_pc; empty counts as 0, finite and nonnegative.
 * @param s_ambient_pc Standard deviation of ambient_pc, same unit as ambient_pc; empty counts as 0, finite and nonnegative.
 * @param s_area_ratio Standard deviation of area_ratio, same unit as area_ratio; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function thrust_coefficient_u(
  gamma: number,
  pe_pc: number,
  ambient_pc: number,
  area_ratio: number,
  s_gamma: number,
  s_pe_pc: number,
  s_ambient_pc: number,
  s_area_ratio: number,
): Range {
  return call(() =>
    rows(
      "thrust_coefficient",
      engine().f64.thrustCoefficient(
        meas(gamma, s_gamma),
        meas(pe_pc, s_pe_pc),
        meas(ambient_pc, s_ambient_pc),
        meas(area_ratio, s_area_ratio),
      ),
      [],
    ),
  );
}
/** Compute the exhaust velocity with a standard deviation for each input.
 * @customfunction EXHAUST_VELOCITY_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param r_specific Specific gas constant in J/(kg K), finite and positive.
 * @param t_c Chamber temperature in K, finite and positive.
 * @param pe_pc Exit pressure divided by chamber pressure, in (0, 1], no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_r_specific Standard deviation of r_specific, same unit as r_specific; empty counts as 0, finite and nonnegative.
 * @param s_t_c Standard deviation of t_c, same unit as t_c; empty counts as 0, finite and nonnegative.
 * @param s_pe_pc Standard deviation of pe_pc, same unit as pe_pc; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function exhaust_velocity_u(
  gamma: number,
  r_specific: number,
  t_c: number,
  pe_pc: number,
  s_gamma: number,
  s_r_specific: number,
  s_t_c: number,
  s_pe_pc: number,
): Range {
  return call(() =>
    rows(
      "exhaust_velocity",
      engine().f64.exhaustVelocity(
        meas(gamma, s_gamma),
        meas(r_specific, s_r_specific),
        meas(t_c, s_t_c),
        meas(pe_pc, s_pe_pc),
      ),
      [],
    ),
  );
}
/** Compute the isentropic area ratio with a standard deviation for each input.
 * @customfunction AREA_RATIO_FROM_MACH_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param mach Mach number, finite and positive, no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_mach Standard deviation of mach, same unit as mach; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function area_ratio_from_mach_u(
  gamma: number,
  mach: number,
  s_gamma: number,
  s_mach: number,
): Range {
  return call(() =>
    rows(
      "area_ratio_from_mach",
      engine().f64.areaRatioFromMach(meas(gamma, s_gamma), meas(mach, s_mach)),
      [],
    ),
  );
}
/** Compute the isentropic pressure ratio with a standard deviation for each input.
 * @customfunction PRESSURE_RATIO_FROM_MACH_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param mach Mach number, finite and positive, no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_mach Standard deviation of mach, same unit as mach; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function pressure_ratio_from_mach_u(
  gamma: number,
  mach: number,
  s_gamma: number,
  s_mach: number,
): Range {
  return call(() =>
    rows(
      "pressure_ratio_from_mach",
      engine().f64.pressureRatioFromMach(meas(gamma, s_gamma), meas(mach, s_mach)),
      [],
    ),
  );
}
/** Compute the Mach number at an area ratio with a standard deviation for each input.
 * @customfunction MACH_FROM_AREA_RATIO_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param area_ratio Area divided by throat area, finite and at least 1, no unit.
 * @param supersonic TRUE selects the supersonic branch; FALSE selects subsonic, no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_area_ratio Standard deviation of area_ratio, same unit as area_ratio; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function mach_from_area_ratio_u(
  gamma: number,
  area_ratio: number,
  supersonic: boolean,
  s_gamma: number,
  s_area_ratio: number,
): Range {
  return call(() =>
    rows(
      "mach_from_area_ratio",
      engine().f64.machFromAreaRatio(
        meas(gamma, s_gamma),
        meas(area_ratio, s_area_ratio),
        Boolean(supersonic as boolean | number),
      ),
      [],
    ),
  );
}
/** Compute the Mach number of a shock with a given pressure ratio with a standard deviation for each input.
 * @customfunction MACH_FROM_SHOCK_PRESSURE_RATIO_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param p2_p1 Pressure ratio across the shock, finite and at least 1, no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_p2_p1 Standard deviation of p2_p1, same unit as p2_p1; empty counts as 0, finite and nonnegative.
 * @returns 1 row of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function mach_from_shock_pressure_ratio_u(
  gamma: number,
  p2_p1: number,
  s_gamma: number,
  s_p2_p1: number,
): Range {
  return call(() =>
    rows(
      "mach_from_shock_pressure_ratio",
      engine().f64.machFromShockPressureRatio(meas(gamma, s_gamma), meas(p2_p1, s_p2_p1)),
      [],
    ),
  );
}
/** Compute the Chapman-Jouguet detonation ratios with a standard deviation for each input.
 * @customfunction CJ_DETONATION_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param q_rt Heat release q/(R_specific T1), finite and nonnegative, no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_q_rt Standard deviation of q_rt, same unit as q_rt; empty counts as 0, finite and nonnegative.
 * @returns 4 rows of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function cj_detonation_u(
  gamma: number,
  q_rt: number,
  s_gamma: number,
  s_q_rt: number,
): Range {
  return call(() =>
    rows("cj_detonation", engine().f64.cjDetonation(meas(gamma, s_gamma), meas(q_rt, s_q_rt)), [
      "mach",
      "p_ratio",
      "rho_ratio",
      "t_ratio",
    ]),
  );
}
/** Compute the reflected shock ratios with a standard deviation for each input.
 * @customfunction REFLECTED_SHOCK_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param mach Incident shock Mach number, finite and at least 1, no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_mach Standard deviation of mach, same unit as mach; empty counts as 0, finite and nonnegative.
 * @returns 4 rows of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function reflected_shock_u(
  gamma: number,
  mach: number,
  s_gamma: number,
  s_mach: number,
): Range {
  return call(() =>
    rows("reflected_shock", engine().f64.reflectedShock(meas(gamma, s_gamma), meas(mach, s_mach)), [
      "mach",
      "p_ratio",
      "rho_ratio",
      "t_ratio",
    ]),
  );
}
/** Compute the normal shock ratios with a standard deviation for each input.
 * @customfunction NORMAL_SHOCK_U
 * @param gamma Heat capacity ratio, finite and greater than 1, no unit.
 * @param mach Upstream Mach number, finite and at least 1, no unit.
 * @param s_gamma Standard deviation of gamma, same unit as gamma; empty counts as 0, finite and nonnegative.
 * @param s_mach Standard deviation of mach, same unit as mach; empty counts as 0, finite and nonnegative.
 * @returns 5 rows of: value, std_dev, note. The note is empty, or a near_limit warning, or the reason for #N/A. */
export function normal_shock_u(
  gamma: number,
  mach: number,
  s_gamma: number,
  s_mach: number,
): Range {
  return call(() =>
    rows("normal_shock", engine().f64.normalShock(meas(gamma, s_gamma), meas(mach, s_mach)), [
      "mach",
      "p_ratio",
      "rho_ratio",
      "t_ratio",
      "p0_ratio",
    ]),
  );
}
