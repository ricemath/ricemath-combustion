import { load } from '../js/combustion.js';
import { readFileSync } from 'node:fs';
const m = await load(readFileSync('target/wasm/combustion.wasm'));
const toy = (h) => ({ t_low: 200, t_mid: 1000, t_high: 6000, low: [3.5, 0, 0, 0, 0, h, 1], high: [3.5, 0, 0, 0, 0, h, 1] });
const system = { thermo: [toy(0), toy(-10000)], formula: [1, 1], b: [1] };
const options = { tol: 1e-10, max_iter: 200 };
const W = 'new Array(64).fill(0)';
const FA = '{ h_r: 0, pinj_ratio: 100, pinj_pe: 50, ac_at: 10 }';
const calls = {
  equilibriumCondensedTp: `m.f64.equilibriumCondensedTp(system, 1, 1000, 1, options, [0, 0], ${W})`,
  equilibriumDerivatives: `m.f64.equilibriumDerivatives(system, 1000, 1, options, [0, 0], ${W})`,
  equilibriumIonsTp: `m.f64.equilibriumIonsTp(system, [0, 0], 0, 1000, 1, options, [0, 0], ${W})`,
  equilibriumNewtonTp: `m.f64.equilibriumNewtonTp(system, 1000, 1, options, [0, 0], ${W})`,
  equilibriumNewtonHp: `m.f64.equilibriumNewtonHp(system, 0, 1, 2000, options, [0, 0], ${W})`,
  equilibriumNewtonSp: `m.f64.equilibriumNewtonSp(system, 20, 1, 2000, options, [0, 0], ${W})`,
  equilibriumSoundSpeed: `m.f64.equilibriumSoundSpeed(system, 1000, 1, [0.028, 0.03], options, [0, 0], ${W})`,
  reflectedShock: 'm.f64.reflectedShock(1.4, 2)',
  rocketFiniteArea: `m.f64.rocketFiniteArea(system, [0.028, 0.03], ${FA}, [0, 0], [0, 0], [0, 0], new Array(256).fill(0))`,
  rocketFiniteAreaWithOptions: `m.f64.rocketFiniteAreaWithOptions(system, [0.028, 0.03], ${FA}, options, [0, 0], [0, 0], [0, 0], new Array(256).fill(0))`,
};
for (const [k, c] of Object.entries(calls)) {
  try {
    const r = eval(c);
    console.log(k, JSON.stringify(r).slice(0, 200));
  } catch (e) {
    console.log(k, 'ERR', e.code, e.input);
  }
}
