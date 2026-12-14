import { strict as assert } from 'node:assert';
import { mkdtempSync, writeFileSync, readdirSync, readFileSync, chmodSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { test } from 'node:test';

function snapshot(path) {
  const hash = createHash('sha256');
  for (const entry of readdirSync(path, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name))) {
    const name = join(path, entry.name);
    hash.update(name);
    hash.update(entry.isDirectory() ? snapshot(name) : readFileSync(name));
  }
  return hash.digest('hex');
}

if (process.argv[2] === 'snapshot') {
  console.log(snapshot('ada'));
} else {
  const gate = readFileSync('tools/gate.sh', 'utf8');
  const section = gate.split('# BEGIN ADA GATE\n')[1]?.split('# END ADA GATE')[0];
  assert.ok(section, 'the gate contains every Ada step');
  // Given missing tools, when the Ada gate runs, then each step reports a skip.
  test('missing gprbuild skips all five Ada steps', () => {
    const folder = mkdtempSync(join(tmpdir(), 'ada-gate-'));
    const result = spawnSync('/bin/bash', ['-c', `step() { :; }; ${section}`], {
      env: { PATH: folder }, encoding: 'utf8', timeout: 1000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.trim().split('\n'), [
      'SKIPPED: gprbuild', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
      'SKIPPED: gnatprove', 'SKIPPED: AUnit',
    ]);
  });
  // Given a builder, when optional tools are absent, then the build still runs.
  test('available gprbuild builds while missing analysis tools skip', () => {
    const folder = mkdtempSync(join(tmpdir(), 'ada-gate-'));
    const builder = join(folder, 'gprbuild');
    writeFileSync(builder, '#!/bin/sh\ncase "$*" in *-q*) exit 1;; esac\nprintf "BUILT\\n"\n');
    chmodSync(builder, 0o755);
    const result = spawnSync('/bin/bash', ['-c', `step() { :; }; ${section}`], {
      env: { PATH: folder, PWD: process.cwd() }, encoding: 'utf8', timeout: 1000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.trim().split('\n'), [
      'BUILT', 'SKIPPED: gnatformat', 'SKIPPED: gnatcheck',
      'SKIPPED: gnatprove', 'SKIPPED: AUnit',
    ]);
  });
}
