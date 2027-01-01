import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { CombustionError, load, STATUS } from "../../wasm/js/combustion.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  solve_dense,
  equilibrium_work_len,
  equilibrium_condensed_work_len,
  equilibrium_derivatives_work_len,
  equilibrium_ions_work_len,
  equilibrium_newton_work_len,
  equilibrium_tp,
  mixture_cp_r,
} from "../src/functions.ts";

const path = process.env.RICEMATH_COMBUSTION_WASM;
assert.ok(path, "RICEMATH_COMBUSTION_WASM must name the wasm module");
const wasm = await load(await readFile(path));
const coefficients = [3.5, 0, 0, 0, 0, 0, 10];
const species = { t_low: 200, t_mid: 1000, t_high: 6000, low: coefficients, high: coefficients };
const thermo = [[200, 1000, 6000, ...coefficients, ...coefficients]];

await test("Given no engine, when engine is read, then it throws", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
  setEngine(wasm);
  assert.equal(engine(), wasm);
});
await test("Given valid ranges, when dispatched, then all four results equal f64 bit for bit", (): void => {
  const dense = wasm.f64.solveDense(2, [2, 1, 1, 3], [8, 9]);
  assert.deepEqual(
    solve_dense(
      2,
      [
        [2, 1],
        [1, 3],
      ],
      [[8], [9]],
    ),
    [[...dense.a, ...dense.b]],
  );
  assert.equal(equilibrium_work_len(1, 1), wasm.f64.equilibriumWorkLen(1, 1));
  assert.equal(mixture_cp_r(thermo, [[3]], 1200), wasm.f64.mixtureCpR([species], [3], 1200));
  const options = { tol: 1e-8, max_iter: 200 };
  const work = Array<number>(8).fill(0);
  const result = wasm.f64.equilibriumTp(
    { thermo: [species], formula: [2], b: [2] },
    1500,
    1,
    options,
    [1],
    work,
  );
  assert.deepEqual(
    equilibrium_tp([[2], [...(thermo[0] ?? []), 2]], 1500, 1, [[1e-8, 200]], [[1]], [work]),
    [[result.t, result.n_total, result.iterations, ...result.n, ...result.work]],
  );
});
await test("Given invalid input, when called, then NUM names the input", (): void => {
  assert.throws((): unknown => mixture_cp_r(thermo, [[3]], -1), /#NUM!.*t/);
  for (const n of [NaN, Infinity, -1, 1.5, 2 ** 32]) {
    assert.throws((): unknown => solve_dense(n, [[1]], [[1]]), /#NUM!.*n/);
    assert.throws((): unknown => equilibrium_work_len(n, 1), /#NUM!.*elements/);
    assert.throws((): unknown => equilibrium_work_len(1, n), /#NUM!.*species/);
  }
  assert.throws((): unknown => mixture_cp_r(thermo, [[3]], 7000), /#NUM!.*t/);
  assert.throws((): unknown => solve_dense(1, [[0]], [[1]]), /#VALUE!/);
});
await test("Given an error factory, when mapped, then codes and diagnostics survive", (): void => {
  setErrorFactory(
    (code: string, message: string): Error => new Error(`mapped ${code}: ${message}`),
  );
  for (const status of [
    STATUS.INVALID_INPUT,
    STATUS.OUT_OF_RANGE,
    STATUS.NO_SOLUTION,
    STATUS.SINGULAR,
  ]) {
    const code = status <= STATUS.NO_SOLUTION ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new CombustionError(
            status,
            status === STATUS.INVALID_INPUT
              ? "invalid_input"
              : status === STATUS.OUT_OF_RANGE
                ? "out_of_range"
                : status === STATUS.NO_SOLUTION
                  ? "no_solution"
                  : "failure",
            "t",
            "reason",
          );
        }),
      new RegExp(`mapped ${code}.*t.*reason`),
    );
  }
  const error = new TypeError("unchanged");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw error;
      }),
    (caught: unknown): boolean => caught === error,
  );
});
await test("Given two elements, when ranges are flattened, then formula order and moles match", (): void => {
  const rows = [
    [2, 3, ...Array<number>(17).fill(0)],
    [...(thermo[0] ?? []), 2, 0],
    [...(thermo[0] ?? []), 0, 1],
  ];
  const work = Array<number>(16).fill(0);
  const result = wasm.f64.equilibriumTp(
    { thermo: [species, species], formula: [2, 0, 0, 1], b: [2, 3] },
    1500,
    1,
    { tol: 1e-8, max_iter: 200 },
    [1, 3],
    work,
  );
  assert.deepEqual(equilibrium_tp(rows, 1500, 1, [[1e-8, 200]], [[1, 3]], [work]), [
    [result.t, result.n_total, result.iterations, ...result.n, ...result.work],
  ]);
  assert.throws((): unknown => equilibrium_work_len(1.5, 2), /#NUM!.*elements/);
});

await test("Given solver dimensions, when workspace helpers run, then counts and invalid inputs match wasm", (): void => {
  const helpers = [
    [
      equilibrium_condensed_work_len,
      (e: number, s: number): number => wasm.f64.equilibriumWorkLen(e + s + 1, s) + 2 * s,
    ],
    [
      equilibrium_derivatives_work_len,
      (e: number, s: number): number => 2 * wasm.f64.equilibriumWorkLen(e, s) - 2 * s,
    ],
    [
      equilibrium_ions_work_len,
      (e: number, s: number): number => wasm.f64.equilibriumWorkLen(e + s + 1, s) + 2 * s,
    ],
    [
      equilibrium_newton_work_len,
      (e: number, s: number): number => wasm.f64.equilibriumWorkLen(e + 1, s),
    ],
  ] as const;
  for (const [helper, reference] of helpers) {
    assert.equal(helper(4294967295, 4294967295), 4294967295);
    for (const [elements, species] of [
      [0, 0],
      [1, 3],
      [2, 6],
      [10, 20],
    ]) {
      assert.equal(helper(elements ?? 0, species ?? 0), reference(elements ?? 0, species ?? 0));
    }
    for (const bad of [-1, 0.5, NaN, Infinity, 4294967296]) {
      assert.throws((): unknown => helper(bad, 3), /#NUM!.*elements/);
      assert.throws((): unknown => helper(1, bad), /#NUM!.*species/);
    }
  }
});
