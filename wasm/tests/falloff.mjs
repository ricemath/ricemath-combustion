// Given the rows of tests/data/falloff.tsv, the three falloff exports agree with the mpmath
// reference (relative 1e-13 for f64, 5e-5 for f32, the rule of spec/falloff.yaml) and reject bad input.
// Usage: node wasm/tests/falloff.mjs <combustion.wasm>. Node standard library only.
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { load } from '../js/combustion.js';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node falloff.mjs <combustion.wasm>');
  process.exit(1);
}
const m = await load(await WebAssembly.compile(await readFile(wasmPath)));
const table = await readFile(fileURLToPath(new URL('../../tests/data/falloff.tsv', import.meta.url)), 'utf8');

/** @type {string[]} */
const problems = [];
let rows = 0;
for (const line of table.split('\n')) {
  if (line === '' || line.startsWith('#') || line.startsWith('name\t')) continue;
  const c = line.split('\t');
  const [k0, kinf, mm, t] = c.slice(1, 5).map(Number);
  const p = c[5] === '-' ? [] : c[5].split(',').map(Number);
  const want = Number(c[6]);
  for (const [type, tol] of [['f64', 1e-13], ['f32', 5e-5]]) {
    const api = m[type];
    let got;
    if (c[0] === 'falloff_rate_lindemann') got = api.falloffRateLindemann(k0, kinf, mm);
    else if (c[0] === 'falloff_rate_troe') got = api.falloffRateTroe(k0, kinf, mm, t, p[0], p[1], p[2], p[3] ?? 0, p.length === 4);
    else got = api.falloffRateSri(k0, kinf, mm, t, p[0], p[1], p[2], p[3], p[4]);
    if (!(Math.abs(got - want) <= tol * Math.abs(want))) problems.push(`${type} ${line}: got ${got}`);
  }
  // The uncertain form with exact inputs gives the plain value and a gradient of the right length.
  if (c[0] !== 'falloff_rate_lindemann') {
    const ex = (v) => ({ value: v, stdDev: 0 });
    const u = c[0] === 'falloff_rate_troe'
      ? m.f64.falloffRateTroe(ex(k0), ex(kinf), ex(mm), ex(t), ex(p[0]), ex(p[1]), ex(p[2]), ex(p[3] ?? 0), p.length === 4)
      : m.f64.falloffRateSri(ex(k0), ex(kinf), ex(mm), ex(t), ex(p[0]), ex(p[1]), ex(p[2]), ex(p[3]), ex(p[4]));
    if (!(Math.abs(u.value - want) <= 1e-13 * Math.abs(want)) || u.stdDev !== 0 || u.gradient.length !== (c[0] === 'falloff_rate_troe' ? 8 : 9)) {
      problems.push(`uncertain ${line}: got ${JSON.stringify(u)}`);
    }
  }
  rows++;
}
if (rows < 10) problems.push(`only ${rows} rows`);
for (const bad of [() => m.f64.falloffRateLindemann(-1, 1, 1), () => m.f64.falloffRateTroe(1, 1, 1, 1000, 0.6, 100, 2000, 0, false) && m.f64.falloffRateSri(1, 1, 1, -5, 0.5, 100, 1000, 1, 0)]) {
  try {
    bad();
    problems.push('bad input did not throw');
  } catch (e) {
    if (!(e instanceof Error)) problems.push('not an Error');
  }
}
for (const bad of [() => m.f64.falloffRateTroe({ value: -1, stdDev: 0.1 }, 1, 1, 1000, 0.6, 100, 2000, 0, false), () => m.f64.falloffRateSri(1, 1, 1, { value: -5, stdDev: 1 }, 0.5, 100, 1000, 1, 0)]) {
  try {
    bad();
    problems.push('bad uncertain input did not throw');
  } catch (e) {
    if (!(e instanceof Error)) problems.push('not an Error');
  }
}
if (problems.length > 0) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log(`falloff: ${rows} rows agree`);
