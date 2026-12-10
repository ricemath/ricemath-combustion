// The npm page wasm/js/README.md: the first Node example runs and prints what its comments say,
// the sections are in order, every link is absolute https, no line names the old repository.
// Usage: node --test wasm/tests/readme.mjs  (needs target/wasm/combustion.wasm, or the path in
// RICEMATH_COMBUSTION_WASM). Node standard library only.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFile, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const readmeText = await readFile(join(root, 'wasm/js/README.md'), 'utf8');
const wasmPath = process.env.RICEMATH_COMBUSTION_WASM ?? join(root, 'target/wasm/combustion.wasm');

const sections = [
  '# @ricemath/combustion', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

/**
 * @param {string} text the README text
 * @returns {string[]} one message per problem; empty when the README is good
 */
const readmeProblems = (text) => {
  const problems = [];
  const lines = text.split('\n');
  let fence = false;
  const found = [];
  lines.forEach((line, i) => {
    if (line.startsWith('```')) fence = !fence;
    if (!fence && /^#{1,2} /.test(line)) found.push(line);
    if (line.includes('ricemath-combustion-rust')) problems.push(`line ${i + 1} names ricemath-combustion-rust`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith('https://')) problems.push(`line ${i + 1}: link ${m[1]} does not start with https://`);
    }
    for (const m of line.matchAll(/\b(?:http|ftp|file):\/\/[^\s)`'"]*/g)) {
      if (!m[0].startsWith('https://')) problems.push(`line ${i + 1}: link ${m[0]} does not start with https://`);
    }
  });
  if (found.join('|') !== sections.join('|')) problems.push(`sections are [${found.join(' | ')}], need [${sections.join(' | ')}]`);
  return problems;
};

/**
 * @param {string} text the README text
 * @returns {string} the first js block under "## Example (Node)"
 */
const nodeExample = (text) => {
  const after = text.split('\n## Example (Node)\n')[1] ?? '';
  const m = /```js\n([\s\S]*?)\n```/.exec(after);
  assert.ok(m, 'a js block under ## Example (Node)');
  return m[1];
};

test('the first Node example prints the output of its comments', async () => {
  const code = nodeExample(readmeText);
  const expected = code.split('\n').filter((l) => l.includes('console.log')).map((l) => l.slice(l.lastIndexOf(' // ') + 4));
  assert.ok(expected.length >= 3 && expected.every((e) => e.length > 0), 'each console.log line has an expected-output comment');
  const dir = await mkdtemp(join(tmpdir(), 'combustion-readme-'));
  try {
    await copyFile(join(root, 'wasm/js/combustion.js'), join(dir, 'combustion.js'));
    await copyFile(wasmPath, join(dir, 'combustion.wasm'));
    await writeFile(join(dir, 'example.mjs'), code.replace("'@ricemath/combustion'", "'./combustion.js'"));
    const out = execFileSync(process.execPath, [join(dir, 'example.mjs')], { cwd: dir, encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test('the sections are in order and every link starts with https://', () => {
  assert.deepEqual(readmeProblems(readmeText), []);
});

test('a line that names ricemath-combustion-rust fails and names the line', () => {
  const bad = `${readmeText}\nSee https://github.com/ricemath/ricemath-combustion-rust here.\n`;
  const problems = readmeProblems(bad);
  const n = bad.split('\n').findIndex((l) => l.includes('ricemath-combustion-rust')) + 1;
  assert.ok(problems.some((p) => p === `line ${n} names ricemath-combustion-rust`), problems.join('; '));
});

test('a link that is not https fails', () => {
  assert.ok(readmeProblems(`${readmeText}\n[x](docs/wasm.md)\n`).some((p) => p.includes('does not start with https://')));
});
