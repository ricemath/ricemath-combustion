// Coverage comes from the shared table; calls use its examples and the existing JS page.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, CombustionError } from '../js/combustion.js';

const wasmPath = process.argv[2] ?? process.env.RICEMATH_COMBUSTION_WASM ??
  'target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm';
const m = await load(await readFile(wasmPath));
const table = (await readFile('docs/number-forms.tsv', 'utf8')).trim().split('\n');
const keys = table.shift().split('\t');
const rows = table.map(line => Object.fromEntries(line.split('\t').map((v, i) => [keys[i], v])));
const source = await readFile(new URL('../js/combustion.js', import.meta.url), 'utf8');
const bindings = new Map([...source.split('const rocket')[0].matchAll(/\['(\w+)', '(\w+)',/g)].map(x => [x[2], x[1]]));
const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const setup = /Each example runs after these lines:\n\n```js\n([\s\S]*?)\n```/.exec(page)[1]
  .replace(/^import .*;\n/m, '').replace('const m = await load();', '');

// Capture each documented call with its normal setup, without duplicating species data.
function pageArgs(member) {
  const section = page.split(`\n### \`${member}\`\n`)[1]?.split('\n### ')[0];
  const block = /- \*\*Example:\*\*[\s\S]*?```js\n([\s\S]*?)\n\s*```/.exec(section ?? '')?.[1];
  assert.ok(block, `documented call for ${member}`);
  let args;
  const api = new Proxy({ ...m.f64 }, { get(target, key) {
    if (key === member) return (...values) => { args = values; return target[key](...values); };
    return target[key];
  } });
  // The code is repository-owned documentation, not caller input.
  new Function('m', 'console', setup + block)({ ...m, f64: api }, { log() {} });
  assert.ok(args, `example invokes ${member}`);
  return args;
}

// Preserve the exact decimal text of the table when constructing bigint ratios.
function decimal(text) {
  const [mantissa, exponent = '0'] = text.toLowerCase().split('e');
  const digits = mantissa.replace('.', '');
  const scale = (mantissa.split('.')[1]?.length ?? 0) - Number(exponent);
  return scale >= 0 ? { num: BigInt(digits), den: 10n ** BigInt(scale) } :
    { num: BigInt(digits) * 10n ** BigInt(-scale), den: 1n };
}
function example(row, exact) {
  let text = row.example.replace(/_f(?:32|64)/g, '').replaceAll('&', '');
  if (row.function === 'falloff_rate_troe') text = text.replaceAll('[', '').replaceAll(']', '').replace('None', '0, false');
  if (row.function === 'falloff_rate_sri') text = text.replaceAll('[', '').replaceAll(']', '');
  if (exact) text = text.replace(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi, v => `decimal('${v}')`);
  return new Function('decimal', `return [${text}];`)(decimal);
}

test('Given the form table, every available form exists or has a technical exclusion', () => {
  let forms = 0;
  for (const row of rows) {
    const member = bindings.get(row.function);
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      if (row[column] === '-') {
        if (member) assert.equal(m.f64[member + suffix], undefined);
        continue;
      }
      if (!member) {
        assert.ok(page.includes(`\`${row.function}\``), `page explains ${row.function}`);
        assert.ok(page.includes('batch ABI'), 'a technical exclusion reason');
        continue;
      }
      for (const precision of ['f64', 'f32']) assert.equal(typeof m[precision][member + suffix], 'function', member + suffix);
      forms++;
    }
  }
  assert.equal(forms, 71);
});

for (const row of rows.filter(r => bindings.has(r.function))) {
  const member = bindings.get(row.function);
  if (row.f32 !== '-') test(`Given ${row.function}, its F32 form agrees with native binary32`, () => {
    // Solver examples use an f64 tolerance; use the native f32 default for binary32.
    const args = (row.example ? example(row, false) : pageArgs(member)).map(v =>
      v && typeof v === 'object' && 'tol' in v ? { ...v, tol: Math.sqrt(2 ** -23) } : v);
    for (const precision of ['f64', 'f32']) assert.deepEqual(m[precision][member + 'F32'](...args), m.f32[member](...args));
  });
  if (row.ratio !== '-') test(`Given ${row.function}, its Ratio form agrees with the table example`, () => {
    const plain = example(row, false), ratios = example(row, true);
    for (const precision of ['f64', 'f32']) assert.deepEqual(m[precision][member + 'Ratio'](...ratios), m.f64[member](...plain));
    const invalid = structuredClone(ratios);
    const realIndex = invalid.findIndex(v => v && typeof v === 'object');
    if (Array.isArray(invalid[realIndex])) invalid[realIndex][0] = 9007199254740993n;
    else invalid[realIndex] = 9007199254740993n;
    assert.throws(() => m.f64[member + 'Ratio'](...invalid), CombustionError);
    // Mix an integer with ratios; the selected examples have an integral last real input.
    const index = ratios.findIndex(v => v && typeof v === 'object' && 'num' in v && v.num % v.den === 0n);
    if (index >= 0) {
      const mixed = [...ratios]; mixed[index] = mixed[index].num / mixed[index].den;
      assert.deepEqual(m.f64[member + 'Ratio'](...mixed), m.f64[member](...plain));
    }
  });
}

test('Given unsafe integers, invalid ratios and overflowing f32, calls fail before losing input bits', () => {
  const f = m.f64.reverseRateConstantRatio;
  for (const value of [9007199254740993n, (1n << 63n), -(1n << 63n) - 1n,
    { num: 1n, den: 0n }, { num: 1n, den: 9007199254740993n },
    { num: 1n << 63n, den: 2n }, { num: 1, den: 2n }, 2, null]) {
    assert.throws(() => f(value, 0n), CombustionError);
  }
  assert.equal(f({ num: 9007199254740993n, den: 9007199254740993n }, 0n), 1);
  assert.throws(() => f(-(1n << 63n), 0n), /kf/);
  assert.equal(f(1n << 53n, 0n), 2 ** 53);
  assert.equal(f({ num: -2n, den: -2n }, 0n), 1);
  assert.throws(() => m.f64.arrheniusRateF32(2 ** 128, 0, 0, 300), CombustionError);
  assert.throws(() => m.f64.stoichiometricRatioRatio([9007199254740993n], [1n], [1n]), CombustionError);
});
