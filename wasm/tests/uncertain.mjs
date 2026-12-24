// Given plain and measured calls, the uncertain call agrees with tests/data/uncertain_reference.tsv.
// Usage: node wasm/tests/uncertain.mjs <combustion.wasm>. Node standard library only.
import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { CombustionError, load } from '../js/combustion.js';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node uncertain.mjs <combustion.wasm>');
  process.exit(1);
}
const m = await load(await WebAssembly.compile(await readFile(wasmPath)));
const camel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const names = { cj_detonation: 'mach p_ratio rho_ratio t_ratio', normal_shock: 'mach p_ratio rho_ratio t_ratio p0_ratio',
  reflected_shock: 'mach p_ratio rho_ratio t_ratio' };
const close = (a, b, scale) => Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(b), scale);
const rows = (await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8')).trim().split('\n');
assert.ok(rows.length >= 40);
for (const line of rows) {
  const [name, , flag, inputs, k, value, grad] = line.split('\t');
  const x = inputs.split(',').map(Number), want = grad.split(',').map(Number);
  const scale = 1e-3 * Math.max(...want.map(Math.abs));
  const f = m.f64[camel(name)];
  const withFlag = (list) => (flag === '-' ? list : [...list, flag === 'supersonic']);
  const r = f(...withFlag(x.map((v) => ({ value: v, stdDev: 0 }))));
  const key = names[name] ? names[name].split(' ')[Number(k)] : undefined;
  const out = key ? r[key] : r;
  assert.ok(close(out.value, Number(value), 0), `${name} value`);
  assert.equal(out.stdDev, 0, `${name} std_dev of exact inputs`);
  out.gradient.forEach((g, i) => assert.ok(close(g, want[i], scale), `${name} gradient ${i}`));
  const plain = f(...withFlag(x));
  const plainValue = key ? plain[key] : plain;
  assert.equal(Object.is(out.value, plainValue), true, `${name} value has the bits of the plain result`);
}
// A plain call has no new fields.
assert.equal(typeof m.f64.arrheniusRate(1e10, 0.5, 8000, 1000), 'number');
// A measured input gives a std_dev that follows the gradient; independent inputs.
const a = m.f64.arrheniusRate(1e10, 0.5, 8000, { value: 1000, stdDev: 10 });
assert.ok(close(a.stdDev, Math.abs(a.gradient[3]) * 10, 0));
// A std_dev that is negative, infinite or NaN gives an error that names std_dev.
for (const bad of [-1, Infinity, NaN]) {
  assert.throws(() => m.f64.reverseRateConstant({ value: 2, stdDev: bad }, 1),
    (e) => e instanceof CombustionError && /std_dev/.test(e.message));
}
// An Uncertain object of the RiceMath uncertain library would lose its correlations.
class Uncertain { constructor() { this.value = 1; this.stdDev = 0.1; } }
assert.throws(() => m.f64.reverseRateConstant(new Uncertain(), 1), /correlations/);
// Near a limit: the full result and a warning that names the input; never silent.
const seen = [], warn = console.warn;
console.warn = (text) => seen.push(text);
const w = m.f64.reverseRateConstant({ value: 2, stdDev: 1.5 }, 1);
console.warn = warn;
assert.deepEqual(w.warnings, ['near_limit: kf']);
assert.equal(seen.length, 1);
assert.ok(Number.isFinite(w.value) && Number.isFinite(w.stdDev));
// A nominal value out of range is an error, as in the plain call.
assert.throws(() => m.f64.reverseRateConstant({ value: -2, stdDev: 0.1 }, 1), CombustionError);
console.log(`uncertain: ${rows.length} rows ok`);
