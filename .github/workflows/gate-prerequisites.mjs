import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools =
  "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier".split(
    " ",
  );
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

function sandbox(run) {
  const root = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  try {
    run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function runGate({
  missingTool,
  missingTarget,
  rustupFails,
  missingModule,
  missingComponent,
  missingJs,
  missingPytest,
} = {}) {
  let result;
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "tools"));
    copyFileSync(new URL("../../tools/gate.sh", import.meta.url), join(root, "tools/gate.sh"));
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    const js = join(root, "js");
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== missingJs) mkdirSync(join(js, "node_modules", name), { recursive: true });
    }
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = "exit 0";
      if (tool === "cargo")
        body = `if [[ "$2" == --version ]]; then
  [[ "$1" != '${missingComponent}' ]]; exit $?
fi
echo 'unexpected cargo invocation' >&2
exit 73`;
      if (tool === "rustup")
        body = rustupFails
          ? "exit 9"
          : `printf '%s\\n' ${targets.filter((item) => item !== missingTarget).join(" ")}`;
      if (tool === "perl") body = `[[ "$1" != '-M${missingModule}' ]]`;
      if (tool === "python3" && missingPytest)
        body = `if [[ "$1" == -c && "$2" == 'import pytest' ]]; then exit 1; fi
exit 0`;
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    result = spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: js },
    });
  });
  return result;
}

function failsEarly(options, message) {
  const result = runGate(options);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools)
  test(`missing tool ${tool}`, () => {
    failsEarly({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
for (const target of targets)
  test(`missing target ${target}`, () => {
    failsEarly(
      { missingTarget: target },
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
test("rustup failure", () => failsEarly({ rustupFails: true }, "cannot list installed Rust targets"));
for (const name of ["FFI::Platypus", "Test2::V0"])
  test(`missing Perl module ${name}`, () => {
    failsEarly({ missingModule: name }, `required Perl module ${name} is missing`);
  });
test("missing Python module pytest", () => {
  failsEarly({ missingPytest: true }, "required Python module pytest is missing");
});
for (const [command, component] of [
  ["fmt", "rustfmt"],
  ["clippy", "clippy"],
])
  test(`missing ${component}`, () => {
    failsEarly({ missingComponent: command }, `required Rust component ${component} is not installed`);
  });
for (const name of ["@types/node", "typescript-eslint"])
  test(`missing Office.js package ${name}`, () => {
    failsEarly({ missingJs: name }, `required Office.js package ${name} is missing`);
  });

test("complete prerequisites reach the build", () => {
  const result = runGate();
  assert.equal(result.status, 73);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

test("prerequisite lists match the gate", () => {
  const toolMatch = gate.match(/for tool in([\s\S]*?);\s*do/);
  assert.ok(toolMatch);
  assert.deepEqual(toolMatch[1].replace(/\\/g, " ").split(/\s+/).filter(Boolean), tools);
  const targetMatch = gate.match(/for target in([\s\S]*?);\s*do/);
  assert.ok(targetMatch);
  assert.deepEqual(targetMatch[1].replace(/\\/g, " ").split(/\s+/).filter(Boolean), targets);
});

function checkPins(lines) {
  let result;
  sandbox((root) => {
    if (lines !== null) {
      mkdirSync(join(root, ".github/workflows"), { recursive: true });
      writeFileSync(join(root, ".github/workflows/test.yml"), lines);
    }
    const start = gate.indexOf('step "workflow actions are pinned by full commit hash"');
    assert.notEqual(start, -1);
    const end = gate.indexOf("\nstep ", start + 1);
    const block = gate.slice(start, end === -1 ? undefined : end);
    result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${block}`], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env: { ...process.env, PATH: `${resolve(process.execPath, "..")}:${process.env.PATH}` },
    });
  });
  return result;
}
for (const [name, lines, status] of [
  ["unpinned action", "      - uses: actions/checkout@v4\n", 1],
  ["pinned action", "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n", 0],
  ["pinned action subpath", "        uses: owner/repo/path@11bd71901bbe5b1630ceea73d27597364c9af683 # v1\n", 0],
  ["short hash", "      - uses: actions/checkout@11bd719 # v4.2.2\n", 1],
  ["missing tag comment", "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683\n", 1],
  ["no workflows", null, 0],
])
  test(name, () => assert.equal(checkPins(lines).status, status, checkPins(lines).stderr));

test("only repository-file skips remain", () => {
  for (const line of gate.split("\n").filter((line) => line.includes("SKIPPED:"))) {
    assert.match(
      line,
      /SKIPPED: (no C files|no JavaScript files|excel\/tools\/addin\.mjs is not present|excel\/manifest\.xml is not present)/,
    );
  }
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|xll_ready/);
});

test("Go lint serializes competing runners", () => {
  sandbox((root) => {
    mkdirSync(join(root, "go"));
    const bin = join(root, "bin");
    mkdirSync(bin);
    for (const [name, body] of [
      ["staticcheck", "[[ $* == ./... ]]"],
      ["golangci-lint", "[[ $* == \"run --allow-serial-runners --concurrency 2 ./...\" ]]"],
    ]) {
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, name), 0o755);
    }
    const start = gate.indexOf(`step "Go: staticcheck and golangci-lint"`);
    assert.notEqual(start, -1);
    const end = gate.indexOf("\nstep ", start + 1);
    const result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env: { HOME: root, PATH: bin },
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
});

const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"';
const citation = readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8");

function checkRelease(edit = () => {}) {
  let result;
  sandbox((root) => {
    copyFileSync(new URL("../../CITATION.cff", import.meta.url), join(root, "CITATION.cff"));
    copyFileSync(new URL("../../.zenodo.json", import.meta.url), join(root, ".zenodo.json"));
    edit(root);
    const start = gate.indexOf(releaseStep);
    assert.notEqual(start, -1, "release validation step exists");
    const end = gate.indexOf("\nstep ", start + 1);
    result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
    });
  });
  assert.equal(result.error, undefined);
  return result;
}

test("release files pass with blank owner fields", () => {
  const result = checkRelease();
  assert.equal(result.status, 0, result.stderr);
});

for (const field of ["orcid", "doi", "date-released"])
  test(`CITATION.cff rejects filled ${field}`, () => {
    const result = checkRelease((root) => {
      writeFileSync(join(root, "CITATION.cff"), `${citation}\n${field}: "assigned"\n`);
    });
    assert.equal(result.status, 1, result.stderr);
  });

for (const [name, edit] of [
  ["doi", (data) => { data.doi = "assigned"; }],
  ["publication_date", (data) => { data.publication_date = "assigned"; }],
  ["creator orcid", (data) => { data.creators[0].orcid = "assigned"; }],
  ["second creator orcid", (data) => { data.creators.push({ name: "Additional", orcid: "assigned" }); }],
  ["title mismatch", (data) => { data.title = "other"; }],
  ["license mismatch", (data) => { data.license = "other"; }],
])
  test(`.zenodo.json rejects ${name}`, () => {
    const result = checkRelease((root) => {
      const path = join(root, ".zenodo.json");
      const data = JSON.parse(readFileSync(path, "utf8"));
      edit(data);
      writeFileSync(path, JSON.stringify(data));
    });
    assert.equal(result.status, 1, result.stderr);
  });

test("CITATION.cff accepts explicitly empty owner fields", () => {
  const result = checkRelease((root) => {
    writeFileSync(join(root, "CITATION.cff"), `${citation}\norcid: ""\ndoi: ""\ndate-released: ""\n`);
  });
  assert.equal(result.status, 0, result.stderr);
});

test("CI runs setup, prerequisite tests and the gate on push and pull request", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /toolchain: 1\.100\.1/);
  assert.match(workflow, /components: clippy, rustfmt/);
  assert.match(workflow, /node-version: 22/);
  assert.match(workflow, /go-version: ['"]1\.26\.11['"]/);
  assert.match(workflow, /cache: false/);
  const commands = [...workflow.matchAll(/- run: (.+)/g)].map((match) => match[1]);
  assert.deepEqual(commands, [
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ]);
  assert.equal(checkPins(workflow).status, 0);
  assert.equal([...workflow.matchAll(/uses:/g)].length, 4);
});

for (const [name, before, after] of [
  ["cff-version", "cff-version: 1.2.0", "cff-version: 1.1.0"],
  ["title", 'title: "ricemath-combustion"', 'title: "other"'],
  ["license", 'license: "MIT OR Apache-2.0"', 'license: "other"'],
])
  test(`CITATION.cff rejects incorrect ${name}`, () => {
    const result = checkRelease((root) => {
      writeFileSync(join(root, "CITATION.cff"), citation.replace(before, after));
    });
    assert.equal(result.status, 1, result.stderr);
  });

test(".zenodo.json rejects invalid JSON", () => {
  const result = checkRelease((root) => writeFileSync(join(root, ".zenodo.json"), "{"));
  assert.equal(result.status, 1, result.stderr);
});

test("CI setup has valid shell syntax and installs every prerequisite", () => {
  const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
  const syntax = spawnSync("/bin/bash", ["-n"], { input: setup, encoding: "utf8", timeout: 5000 });
  assert.equal(syntax.status, 0, syntax.stderr);
  for (const target of targets) assert.ok(setup.includes(target), target);
  for (const dependency of [
    "binutils", "build-essential", "clang-tidy", "cppcheck", "gcc-mingw-w64-x86-64",
    "libffi-platypus-perl", "liboctave-dev", "libperl-critic-perl", "libtest2-suite-perl",
    "octave", "perltidy", "wine", "wine64", "typescript@5.9.3", "ruff==0.17.6",
    "pytest==9.2.0", "miss_hit==0.9.44", "gofumpt@v0.8.0", "goimports@v0.31.0",
    "staticcheck@v0.8.2", "golangci-lint@v2.15.0", "eslint@", "prettier@", "@types/node@",
    "typescript-eslint@",
  ]) assert.ok(setup.includes(dependency), dependency);
  assert.match(setup, /^cargo fetch --locked$/m);
  for (const match of gate.matchAll(/--manifest-path ([^\s]+)/g))
    assert.ok(setup.includes(`cargo fetch --locked --manifest-path ${match[1]}`), match[1]);
});
