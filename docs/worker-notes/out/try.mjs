import { load } from '../../../wasm/js/combustion.js';
import { readFileSync } from 'node:fs';
const m = await load(readFileSync('target/wasm/combustion.wasm'));
const toy = (h) => ({ t_low: 200, t_mid: 1000, t_high: 6000, low: [3.5, 0, 0, 0, 0, h, 1], high: [3.5, 0, 0, 0, 0, h, 1] });
const options = { tol: 1e-10, max_iter: 200 };
const t = (f) => { try { console.log(JSON.stringify(f()).slice(0, 160)); } catch (e) { console.log('ERR', e.code, e.input, e.reason); } };
const sc = { thermo: [toy(0), toy(0), toy(-1000)], formula: [1, 0, 1, 0, 1, 0], b: [1, 1] };
t(() => m.f64.equilibriumCondensedTp(sc, 2, 1000, 1, options, [0, 0, 0], new Array(128).fill(0)));
const si = { thermo: [toy(0), toy(5000), toy(5000)], formula: [1, 1, 0], b: [1] };
t(() => m.f64.equilibriumIonsTp(si, [0, 1, -1], 2, 1000, 1, options, [0, 0, 0], new Array(128).fill(0)));
const system = { thermo: [toy(0), toy(-10000)], formula: [1, 1], b: [1] };
for (const [pr, pe, ac] of [[100, 50, 10], [100, 50, 3], [100, 10, 5], [100, 20, 2], [100, 50, 1.5]]) {
  t(() => m.f64.rocketFiniteArea(system, [0.03, 0.03], { h_r: 0, pinj_ratio: pr, pinj_pe: pe, ac_at: ac }, [0, 0], [0, 0], [0, 0], new Array(256).fill(0)));
}
