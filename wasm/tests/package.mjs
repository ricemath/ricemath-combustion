// The npm package @ricemath/combustion from a packed tarball: the manifest, the file list,
// load() with no argument and load(bytes). Usage: node --test wasm/tests/package.mjs
// Runs wasm/build-npm.sh, npm pack and an offline npm install. Node standard library only.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdir, mkdtemp, readFile, rm, stat } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const manifest = JSON.parse(await readFile(join(js, 'package.json'), 'utf8'));
const files = ['combustion.js', 'combustion.d.ts', 'combustion.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
/** @param {string} file @param {string[]} args @param {string} cwd */
const run = (file, args, cwd) => execFileSync(file, args, { cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });

const view = new DataView(new ArrayBuffer(8));
/** @param {number} value */
const bitsOf = (value) => {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
/** @param {string} hex */
const valueOf = (hex) => {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
};

test('package.json is a public package of the crate version', async () => {
  assert.equal('private' in manifest, false);
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(manifest.version, /^version = "([^"]+)"/m.exec(cargo)?.[1]);
  assert.equal(manifest.name, '@ricemath/combustion');
  assert.deepEqual([...manifest.files].sort(), [...files].sort());
  assert.deepEqual(manifest.publishConfig, { access: 'public' });
  assert.equal(manifest.repository.directory, 'wasm/js');
  assert.equal(manifest.engines.node, '>=22');
});

/** @param {string} cargo the root Cargo.toml text */
const cargoRepository = (cargo) => /^repository = "([^"]+)"/m.exec(cargo)?.[1];

/**
 * Lists the repository fields of a manifest that do not name the root Cargo.toml repository.
 * @param {any} m the parsed package.json
 * @param {string} repo the root Cargo.toml repository URL
 * @returns {string[]} one message per wrong field; empty when all match
 */
const repositoryProblems = (m, repo) => {
  const problems = [];
  if (m.repository?.url !== `git+${repo}.git`) problems.push(`repository.url must be "git+${repo}.git"`);
  if (typeof m.homepage !== 'string' || !m.homepage.startsWith(repo)) problems.push(`homepage must start with "${repo}"`);
  if (typeof m.bugs?.url !== 'string' || !m.bugs.url.startsWith(repo)) problems.push(`bugs.url must start with "${repo}"`);
  return problems;
};

test('package.json names the root Cargo.toml repository and has the page fields', async () => {
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargoRepository(cargo);
  assert.equal(repo, 'https://github.com/ricemath/ricemath-combustion');
  assert.deepEqual(repositoryProblems(manifest, repo), []);
  assert.equal(manifest.repository.directory, 'wasm/js');
  assert.equal(manifest.version, /^version = "([^"]+)"/m.exec(cargo)?.[1], 'version equals the root Cargo.toml version');
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.includes('webassembly') && manifest.keywords.includes('wasm'), 'keywords has webassembly and wasm');
});

test('a manifest with the old repository URL fails and names the field', () => {
  const repo = 'https://github.com/ricemath/ricemath-combustion';
  const old = { ...manifest, repository: { ...manifest.repository, url: 'git+https://github.com/ricemath/ricemath-combustion-rust.git' } };
  const problems = repositoryProblems(old, repo);
  assert.ok(problems.some((p) => p.startsWith('repository.url')), `names repository.url: ${problems.join('; ')}`);
});

test('the packed tarball loads with load() and load(bytes)', async () => {
  run('bash', [join(root, 'wasm/build-npm.sh')], root);
  for (const f of ['combustion.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok((await stat(join(js, f))).size > 0, `${f} is copied`);
    run('git', ['check-ignore', '-q', `wasm/js/${f}`], root); // throws when the file is not ignored
  }
  const temp = await mkdtemp(join(tmpdir(), 'combustion-npm-'));
  try {
    const packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', temp], js));
    const listed = packed[0].files.map((/** @type {{path: string}} */ f) => f.path).sort();
    assert.deepEqual(listed, [...files, 'package.json'].sort(), 'the tarball holds the "files" list only');
    const tarball = join(temp, packed[0].filename);
    const extract = join(temp, 'extract');
    await mkdir(extract);
    run('tar', ['-xzf', tarball, '-C', extract], temp);
    for (const f of listed) {
      const bytes = await readFile(join(extract, 'package', f));
      assert.equal(bytes.includes(Buffer.from('ricemath-combustion-rust')), false, `${f} does not name ricemath-combustion-rust`);
    }
    const app = join(temp, 'app');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', '--prefix', app, tarball], temp);
    const entry = join(app, 'node_modules/@ricemath/combustion/combustion.js');
    const { load } = await import(pathToFileURL(entry).href);

    const results = run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-combustion-wasm', '--example', 'fixture_results'], root);
    const line = results.split('\n').find((l) => l.startsWith('R\tf64\t') && l.split('\t')[6] === '0');
    assert.ok(line, 'a recorded f64 result with status 0');
    const [, , name, , argsText, resultsText] = line.split('\t');
    const args = argsText === '-' ? [] : argsText.split(',').map(valueOf);

    const packagedModule = await load();
    assert.equal(packagedModule.f64.call(name, args).map(bitsOf).join(','), resultsText);
    const given = await load(await readFile(join(app, 'node_modules/@ricemath/combustion/combustion.wasm')));
    assert.equal(given.f64.call(name, args).map(bitsOf).join(','), resultsText);
    assert.equal(given.version, packagedModule.version);
  } finally {
    await rm(temp, { recursive: true, force: true });
  }
});
