import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync, statSync } from "node:fs";
import test from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf('step "Ada: build with warnings as errors"');
const end = gate.indexOf('step "C library: header is generated"', start);
assert.ok(start >= 0 && end > start);
const block = gate.slice(start, end);

function run(missing = "", fails = "") {
  // Shell functions model tool availability without altering the host PATH.
  const script = `set -euo pipefail
step() { :; }
command() { [[ "$2" != '${missing}' ]]; }
nice() { shift 2; "$@"; }
gprbuild() { [[ '${fails}' != gprbuild ]]; }
gnatformat() { [[ '${fails}' != gnatformat ]]; }
gnatcheck() { [[ '${fails}' != gnatcheck ]]; }
gnatprove() { [[ '${fails}' != gnatprove ]]; }
test_runner() { [[ '${fails}' != AUnit ]]; }
gprls() { [[ '${missing}' != AUnit ]]; }
${block.replace('"$ADA_BUILD_ROOT/bin/run_tests"', "test_runner")}
`;
  return spawnSync("/bin/bash", ["-c", script], {
    encoding: "utf8",
    timeout: 5000,
  });
}

test("Given no gprbuild, when Ada steps run, then all five steps skip", () => {
  const result = run("gprbuild");
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(
    result.stdout.trim().split("\n"),
    Array(5).fill("SKIPPED: gprbuild"),
  );
});

for (const tool of ["gnatformat", "gnatcheck", "gnatprove", "AUnit"]) {
  test(`Given no ${tool}, when Ada steps run, then only that step skips`, () => {
    const result = run(tool);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout, `SKIPPED: ${tool}\n`);
  });
}

for (const tool of [
  "gprbuild",
  "gnatformat",
  "gnatcheck",
  "gnatprove",
  "AUnit",
]) {
  test(`Given failing ${tool}, when Ada steps run, then the gate fails`, () => {
    assert.equal(run("", tool).status, 1);
  });
}

test("Given all tools, when Ada steps run, then no step skips", () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, "");
});

function snapshot(folder) {
  return readdirSync(folder)
    .sort()
    .flatMap((name) => {
      const path = `${folder}/${name}`;
      return statSync(path).isDirectory()
        ? snapshot(path)
        : [[path, readFileSync(path).toString("base64")]];
    });
}

test("Given Ada sources, when real Ada gate steps run, then ada stays clean", () => {
  const before = snapshot("ada");
  const result = spawnSync(
    "/bin/bash",
    ["-c", `set -euo pipefail\nstep() { :; }\n${block}`],
    {
      encoding: "utf8",
      timeout: 55000,
    },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(snapshot("ada"), before);
});
