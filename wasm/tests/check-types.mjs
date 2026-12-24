// Checks that wasm/js/combustion.d.ts names what combustion.js exports.
// Usage: node check-types.mjs <combustion.wasm>. Node standard library only.
import { readFile } from 'node:fs/promises';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node check-types.mjs <combustion.wasm>');
  process.exit(1);
}
const js = new URL('../js/combustion.js', import.meta.url);
const dts = new URL('../js/combustion.d.ts', import.meta.url);
const pkg = new URL('../js/package.json', import.meta.url);
const errors = [];
/** @param {string} what @param {Iterable<string>} a @param {Iterable<string>} b */
const equal = (what, a, b) => {
  const left = [...a].sort();
  const right = [...b].sort();
  if (left.join() !== right.join()) {
    errors.push(`${what}: [${left}] differs from [${right}]`);
  }
};

const source = await readFile(js, 'utf8');
if (/^\s*export\s*\{/m.test(source) || /^\s*export\s+default\b/m.test(source)) {
  errors.push('combustion.js uses `export {` or `export default`');
}
const declared = [...source.matchAll(/^export\s+(?:async\s+)?(?:function|class|const|let|var)\s+(\w+)/gm)].map((x) => x[1]);
const loaded = Object.keys(await import(js.href));
equal('value exports of combustion.js and the module namespace', declared, loaded);

const text = await readFile(dts, 'utf8');
const typed = [...text.matchAll(/^export\s+declare\s+(?:async\s+)?(?:function|class|const|let|var)\s+(\w+)/gm)].map((x) => x[1]);
equal('value declarations of combustion.d.ts and the exports', typed, loaded);

const body = /^export interface Functions \{\n([\s\S]*?)\n\}/m.exec(text);
const members = body ? [...new Set([...body[1].matchAll(/^\s*(\w+)\s*[(:<]/gm)].map((x) => x[1]))] : []; // overloads repeat a name
const { load } = await import(js.href);
const m = await load(await readFile(wasmPath));
equal('members of the interface Functions and Object.keys(f64)', members, Object.keys(m.f64));
equal('Object.keys(f32) and Object.keys(f64)', Object.keys(m.f32), Object.keys(m.f64));

const manifest = JSON.parse(await readFile(pkg, 'utf8'));
if ('private' in manifest) errors.push('package.json has "private"; the npm package is public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (key in manifest) errors.push(`package.json has ${key}`);
}

if (errors.length > 0) {
  for (const e of errors) console.error(e);
  console.error(`types check: ${errors.length} errors`);
  process.exit(1);
}
console.log(`types check: ${loaded.length} value exports and ${members.length} functions named in combustion.d.ts`);
