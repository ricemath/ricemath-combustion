// The npm page wasm/js/README.md: the first Node example runs and prints what its comments say,
// the sections are in order, every link is absolute https, no line names the old repository.
// Usage: node --test wasm/tests/readme.mjs  (needs target/wasm/combustion.wasm, or the path in
// RICEMATH_COMBUSTION_WASM). Node standard library only.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { copyFile, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const readmeText = await readFile(join(root, 'wasm/js/README.md'), 'utf8');
const wasmPath = process.env.RICEMATH_COMBUSTION_WASM ?? join(root, 'target/wasm/combustion.wasm');

const sections = [
  '# @ricemath/combustion, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Numbers with an uncertainty', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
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
      if (!m[1].startsWith('https://') && !m[1].startsWith('#')) problems.push(`line ${i + 1}: link ${m[1]} does not start with https://`);
    }
    for (const m of line.matchAll(/\b(?:http|ftp|file):\/\/[^\s)`'"]*/g)) {
      if (!m[0].startsWith('https://')) problems.push(`line ${i + 1}: link ${m[0]} does not start with https://`);
    }
  });
  if (found.join('|') !== sections.join('|')) problems.push(`sections are [${found.join(' | ')}], need [${sections.join(' | ')}]`);
  return problems;
};

/**
 * @param {string} text the page text
 * @returns {{code: string, expected: string, complete: boolean}[]} each js block that a text block follows
 */
const examples = (text) => {
  const found = [];
  const re = /^( *)```js\n((?:(?!^ *```)[\s\S])*?)\n\1```\n\n\1```text\n([\s\S]*?)\n\1```/gm;
  for (const m of text.matchAll(re)) {
    const strip = (block) => block.split('\n').map((l) => l.slice(m[1].length)).join('\n');
    const code = strip(m[2]);
    found.push({ code, expected: strip(m[3]), complete: code.includes("from '@ricemath/combustion'") });
  }
  return found;
};

test('each example of the page prints the block that follows it', async () => {
  const prelude = /Each example runs after these lines:\n\n```js\n([\s\S]*?)\n```/.exec(readmeText)?.[1];
  assert.ok(prelude, 'the shared setup block');
  const all = examples(readmeText);
  assert.ok(all.length >= 43, `at least 43 examples (40 functions, 3 quick starts), found ${all.length}`);
  const dir = await mkdtemp(join(tmpdir(), 'combustion-readme-'));
  try {
    await copyFile(join(root, 'wasm/js/combustion.js'), join(dir, 'combustion.js'));
    await copyFile(wasmPath, join(dir, 'combustion.wasm'));
    for (const [i, ex] of all.entries()) {
      await writeFile(join(dir, `example${i}.mjs`), `${ex.complete ? '' : `${prelude}\n`}${ex.code}`.replace("'@ricemath/combustion'", "'./combustion.js'"));
      const out = execFileSync(process.execPath, [join(dir, `example${i}.mjs`)], { cwd: dir, encoding: 'utf8' });
      assert.equal(out.trimEnd(), ex.expected, `example ${i}: ${ex.code}`);
    }
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test('each public function has a section with the parts of the plan', () => {
  const body = readmeText.split('\n## Technical notes')[0];
  const dts = readFileSync(join(root, 'wasm/js/combustion.d.ts'), 'utf8');
  const methods = [...dts.split('export interface Functions {')[1].split('\n}')[0].matchAll(/^ {2}(\w+)\(/gm)].map((m) => m[1]);
  for (const name of methods.filter((n) => n !== 'call' && !(/(F32|Ratio)$/.test(n) && methods.includes(n.replace(/(F32|Ratio)$/, ''))))) {
    const part = body.split(`\n### \`${name}\`\n`)[1]?.split('\n### ')[0].split('\n## ')[0];
    assert.ok(part, `a section for ${name}`);
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(part.includes(`- **${label}:**`), `${name} has ${label}`);
    }
  }
});

test('the page has the Languages line, the footer and no banned text', () => {
  assert.ok(readmeText.includes('**Languages:** [Rust]('));
  assert.ok(readmeText.includes('<!-- user-page -->'));
  assert.ok(readmeText.includes('https://justanyone.com'));
  assert.ok(readmeText.includes('Copyright (c) 2026 Kevin J. Rice'));
  const body = readmeText.split('\n## Technical notes')[0];
  for (const word of ['factory-progress', 'PLAN.md', 'mutants', 'fixture', 'not yet published']) assert.ok(!body.includes(word), word);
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
