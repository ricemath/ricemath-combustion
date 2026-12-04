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
