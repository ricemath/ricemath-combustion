// Replays every `R` line of the native example through the module and compares the bits.
// Usage: node replay.mjs <combustion.wasm> <fixture_results.tsv>. Node standard library only.
import { readFile } from 'node:fs/promises';
import { load } from '../js/combustion.js';

const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) {
  console.error('usage: node replay.mjs <combustion.wasm> <fixture_results.tsv>');
  process.exit(1);
}

const view = new DataView(new ArrayBuffer(8));
/** @param {number} value @returns {string} the 16 hex digits of the bits */
const bitsOf = (value) => {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
/** @param {string} hex @returns {number} */
const valueOf = (hex) => {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
};
/** @param {string} field @returns {number[]} */
const slots = (field) => (field === '-' ? [] : field.split(',').map(valueOf));

const bytes = await readFile(wasmPath);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${imports.map((i) => `${i.module}.${i.name}`).join(', ')}`);
  process.exit(1);
}
const m = await load(module);

const diffs = [];
let rows = 0;
let end = -1;
const seen = new Set();
for (const line of (await readFile(tsvPath, 'utf8')).split('\n')) {
  if (line === '') continue;
  if (line.startsWith('END ')) {
    end = Number(line.slice(4));
    continue;
  }
  const [tag, type, name, label, argsText, resultsText, status, detail] = line.split('\t');
  if (tag !== 'R' || detail === undefined) {
    diffs.push(`bad line: ${line.slice(0, 80)}`);
    continue;
  }
  rows++;
  seen.add(name);
  const at = `${type} ${name} ${label}`;
  let gotStatus = '0';
  let gotDetail = '-';
  /** @type {readonly number[]} */
  let got = [];
  try {
    got = m[/** @type {'f64' | 'f32'} */ (type)].call(name, slots(argsText));
  } catch (e) {
    const error = /** @type {{status?: number, input?: string}} */ (e);
    if (typeof error.status !== 'number') throw e;
    gotStatus = String(error.status & 255);
    gotDetail = error.input || '-';
  }
  if (gotStatus !== status) diffs.push(`${at}: status ${gotStatus}, native ${status}`);
  if (gotDetail !== detail) diffs.push(`${at}: detail ${gotDetail}, native ${detail}`);
  const want = resultsText === '-' ? [] : resultsText.split(',');
  const have = got.map(bitsOf);
  if (have.join(',') !== want.join(',')) diffs.push(`${at}: bits ${have.join(',') || '-'}, native ${resultsText}`);
}
if (end !== rows) diffs.push(`count ${rows} differs from END ${end}`);
// The falloff functions are replayed against their own fixture by falloff.mjs.
// These have no native result line; wasm/tests/errors.mjs checks their invalid inputs.
const elsewhere = new Set(['equilibrium_condensed_tp', 'equilibrium_ions_tp', 'equilibrium_sound_speed', 'rocket_finite_area', 'rocket_finite_area_with_options']);
for (const name of m.functionNames) if (!seen.has(name) && !name.startsWith('falloff_') && !elsewhere.has(name)) diffs.push(`function ${name} has no line`);

// Three named members against `call`.
const coefficients = [3.5, 0, 0, 0, 0, 0, 10];
const species = { t_low: 200, t_mid: 1000, t_high: 6000, low: coefficients, high: coefficients };
const record = [1, 200, 1000, 6000, ...coefficients, ...coefficients];
/** @param {string} what @param {readonly number[]} a @param {readonly number[]} b */
const same = (what, a, b) => {
  if (a.map(bitsOf).join() !== b.map(bitsOf).join()) diffs.push(`member ${what}: ${a} differs from call ${b}`);
};
same('f64.arrheniusRate', [m.f64.arrheniusRate(2.5, -2, 7000, 300)], m.f64.call('arrhenius_rate', [2.5, -2, 7000, 300]));
same('f64.cjDetonation', Object.values(m.f64.cjDetonation(1.4, 2)), m.f64.call('cj_detonation', [1.4, 2]));
same('f32.mixtureCpR', [m.f32.mixtureCpR([species], [1], 1500)], m.f32.call('mixture_cp_r', [...record, 1, 1, 1500]));

if (diffs.length > 0) {
  for (const d of diffs.slice(0, 20)) console.error(d);
  console.error(`wasm replay: ${diffs.length} differences (first ${Math.min(20, diffs.length)} shown)`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
