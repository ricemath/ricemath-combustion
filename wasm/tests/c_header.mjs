// Given the two C headers, when wasm/js/combustion.js is read, then each C function has a
// JavaScript function (or an uncertain form) or a reason below. Usage: node wasm/tests/c_header.mjs
import { readFileSync } from 'node:fs';

const root = new URL('../../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8');

/** C names (no prefix, no f32) that JavaScript does not offer, each with its reason. */
const exceptions = new Map([
  ['error_kind', 'JavaScript throws CombustionError with the kind inside'],
  ['error_kind_name', 'JavaScript throws CombustionError with the kind inside'],
  ['note_text', 'C text buffer helper; CombustionError carries its own text'],
  ['equilibrium_newton_work_len', 'the page gives the formula; a caller passes a work array that is long enough'],
  ['equilibrium_derivatives_work_len', 'the page gives the formula; a caller passes a work array that is long enough'],
  ['equilibrium_condensed_work_len', 'the page gives the formula; a caller passes a work array that is long enough'],
  ['equilibrium_ions_work_len', 'the page gives the formula; a caller passes a work array that is long enough'],
]);

/**
 * @param {string} source text of wasm/js/combustion.js
 * @param {string[]} headers texts of the C headers
 * @param {Map<string, string>} reasons
 * @returns {string[]} one line for each problem
 */
export function problems(source, headers, reasons) {
  const set = /const uncertain = new Set\(\[([\s\S]*?)\]\)/.exec(source);
  const uncertain = new Set([...(set?.[1] ?? '').matchAll(/'([a-z0-9_]+)'/g)].map((m) => m[1]));
  const out = [];
  const seen = new Set();
  for (const text of headers) {
    for (const m of text.matchAll(/rm_combustion_([a-z0-9_]+)\(/g)) {
      const name = m[1].replaceAll('_f32', '');
      // The number forms of this language come with their own task.
      const base = name.replace(/_(ratio|i64)$/, '');
      if (base !== name && source.includes(`'${base}'`)) continue;
      if (seen.has(name)) continue;
      seen.add(name);
      const form = /^(.*)_(u|propagate)$/.exec(name);
      const has = form ? uncertain.has(form[1]) : source.includes(`'${name}'`);
      if (!has && !reasons.has(name)) out.push(`${name}: in the C header, not in JavaScript, and no reason`);
      if (has && reasons.has(name)) out.push(`${name}: JavaScript has it, so remove its reason`);
    }
  }
  if (seen.size < 80) out.push(`read only ${seen.size} C names`);
  return out;
}

// Self-test: a copy of the module without one function must fail and name it.
const header = 'int rm_combustion_falloff_rate_sri(void);\nint rm_combustion_falloff_rate_sri_u(void);\n'
  + Array.from({ length: 100 }, (_, i) => `int rm_combustion_f${i}(void);`).join('\n');
const fake = `${Array.from({ length: 100 }, (_, i) => `'f${i}'`).join(',')}\nconst uncertain = new Set([])`;
const missing = problems(fake, [header], new Map());
if (missing.length !== 2 || !missing.every((line) => line.startsWith('falloff_rate_sri'))) throw new Error(`self-test: ${missing}`);

const found = problems(
  read('wasm/js/combustion.js'),
  [read('capi/include/ricemath_combustion.h'), read('capi/include/ricemath_combustion_uncertain.h')],
  exceptions,
);
if (found.length > 0) throw new Error(found.join('\n'));
console.log('wasm C header coverage PASS');
