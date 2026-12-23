// Given invalid input, the five functions without a native result line throw CombustionError.
// Usage: node wasm/tests/errors.mjs <combustion.wasm>. Node standard library only.
import { readFile } from 'node:fs/promises';
import { CombustionError, load } from '../js/combustion.js';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node errors.mjs <combustion.wasm>');
  process.exit(1);
}
const m = await load(await WebAssembly.compile(await readFile(wasmPath)));
const coefficients = [3.5, 0, 0, 0, 0, 0, 10];
const species = { t_low: 200, t_mid: 1000, t_high: 6000, low: coefficients, high: coefficients };
const system = { thermo: [species, species], formula: [1, 1], b: [1] };
const options = { tol: 1e-10, max_iter: 50 };
const input = { h_r: Number.NaN, pinj_ratio: 10, pinj_pe: 2, ac_at: 3 };
const zeros = (n) => new Array(n).fill(0);
const cases = {
  equilibriumCondensedTp: (api) => api.equilibriumCondensedTp(system, 0, 1000, 1, options, [0, 0], zeros(64)),
  equilibriumIonsTp: (api) => api.equilibriumIonsTp(system, [0, 0], 7, 1000, 1, options, [0, 0], zeros(64)),
  equilibriumSoundSpeed: (api) => api.equilibriumSoundSpeed(system, Number.NaN, 1, [0.03, 0.03], options, [0, 0], zeros(64)),
  rocketFiniteArea: (api) => api.rocketFiniteArea(system, [0.03, 0.03], input, [0, 0], [0, 0], [0, 0], zeros(256)),
  rocketFiniteAreaWithOptions: (api) =>
    api.rocketFiniteAreaWithOptions(system, [0.03, 0.03], input, options, [0, 0], [0, 0], [0, 0], zeros(256)),
};
const problems = [];
for (const type of ['f64', 'f32']) {
  for (const [name, run] of Object.entries(cases)) {
    try {
      run(m[type]);
      problems.push(`${type} ${name}: no error`);
    } catch (e) {
      if (!(e instanceof CombustionError)) problems.push(`${type} ${name}: ${String(e)}`);
    }
  }
}
if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log('errors: 10 invalid inputs rejected');
