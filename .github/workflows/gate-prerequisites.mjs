import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools =
  "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier maturin R Rscript gfortran fpm".split(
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
  cacheHome,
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
printf 'cache: %s\\n' "$XDG_CACHE_HOME"
printf 'checkout: %s\\n' "$PWD"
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
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: js, ...(cacheHome === undefined ? {} : { XDG_CACHE_HOME: cacheHome }) },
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

test("given no cache override when the gate builds then caches use the checkout", () => {
  const result = runGate();
  assert.equal(result.status, 73, result.stderr);
  const checkout = /^checkout: (.+)$/m.exec(result.stdout)?.[1];
  assert.ok(checkout, result.stdout);
  assert.ok(result.stdout.includes(`cache: ${join(checkout, "target", "cache")}\n`), result.stdout);
});

test("given an explicit cache directory when the gate builds then it is preserved", () => {
  const cacheHome = join(tmpdir(), "explicit-gate-cache");
  const result = runGate({ cacheHome });
  assert.equal(result.status, 73, result.stderr);
  assert.ok(result.stdout.includes(`cache: ${cacheHome}\n`), result.stdout);
});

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
      /SKIPPED: (no C files|no JavaScript files|excel\/tools\/addin\.mjs is not present|excel\/manifest\.xml is not present|Rust target \S+ is not installed|qemu-aarch64, aarch64-linux-gnu-gcc or the Rust target)/,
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
    "libffi-platypus-perl", "octave-dev", "libperl-critic-perl", "libtest2-suite-perl",
    "octave", "perltidy", "wine", "wine64", "typescript@5.9.3", "ruff==0.17.6",
    "pytest==9.2.0", "miss_hit==0.9.44", "maturin==1.9.6", "setuptools==80.9.0", "wheel==0.45.1", "gofumpt@v0.8.0", "goimports@v0.31.0",
    "staticcheck@v0.8.2", "golangci-lint@v2.15.0", "eslint@", "prettier@", "@types/node@",
    "typescript-eslint@",
  ]) assert.ok(setup.includes(dependency), dependency);
  assert.match(setup, /^cargo fetch --locked$/m);
  for (const match of gate.matchAll(/--manifest-path ([^\s]+)/g))
    assert.ok(setup.includes(`cargo fetch --locked --manifest-path ${match[1]}`), match[1]);
});

const packageStep = 'step "crates.io package: file list and size"';
let repositoryList;

function packageList() {
  if (repositoryList === undefined) {
    const result = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], {
      cwd: new URL("../..", import.meta.url),
      encoding: "utf8",
      timeout: 60000,
    });
    assert.equal(result.status, 0, result.stderr);
    repositoryList = result.stdout;
  }
  return repositoryList;
}

function checkPackage(list, status = 0) {
  let result;
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    writeFileSync(join(root, "list.txt"), list);
    writeFileSync(join(bin, "cargo"), `#!/bin/sh\ncat "${join(root, "list.txt")}"\nexit ${status}\n`);
    chmodSync(join(bin, "cargo"), 0o755);
    const start = gate.indexOf(packageStep);
    assert.notEqual(start, -1, "package step exists");
    const end = gate.indexOf("\nstep ", start + 1);
    result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  });
  assert.equal(result.error, undefined);
  return result;
}

test("crates.io package step passes the file list of this repository", () => {
  const result = checkPackage(packageList());
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test("crates.io package step rejects an extra path and names it", () => {
  const result = checkPackage(`${packageList()}tools/oracle/gen_fixtures.py\n`);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /path is not allowed in the package: tools\/oracle\/gen_fixtures\.py/);
});

test("crates.io package step rejects a list without LICENSE-MIT", () => {
  const list = packageList().split("\n").filter((line) => line !== "LICENSE-MIT").join("\n");
  const result = checkPackage(list);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /required file is not in the package: LICENSE-MIT/);
});

test("crates.io package step fails when cargo fails", () => {
  const result = checkPackage(packageList(), 1);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\npermissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(workflow, /id-token|crates-io-auth-action/);
  assert.equal([...workflow.matchAll(/secrets\./g)].length, 1);
  assert.doesNotMatch(workflow, /pull_request|workflow_dispatch|schedule/);
  const split = workflow.indexOf("\n  publish-crate:\n");
  const check = workflow.slice(workflow.indexOf("\n  check:\n"), split);
  const publish = workflow.slice(split + 1).split(/\n {2}[^ \n]/)[0];
  assert.ok(split > 0 && check.length > 0);
  assert.match(publish, /needs: check/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /index\.crates\.io\/ri\/ce\/ricemath-combustion/);
  const publishSteps = publish.split(/\n {6}- /).slice(1);
  const cargoSteps = publishSteps.filter((step) => /(?:^|\n {8})run: cargo publish --locked(?:\n|$)/.test(step));
  assert.equal(cargoSteps.length, 1);
  assert.match(cargoSteps[0], /^if: steps\.exists\.outputs\.found == 'false'\n/);
  assert.match(
    cargoSteps[0],
    /\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ secrets\.CARGO_REGISTRY_TOKEN \}\}(?:\n|$)/,
  );
  assert.match(check, /bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(check, /nice -n 10 tools\/gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo publish --dry-run --locked/);
  const ci = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  for (const line of ci.split("\n").filter((line) => /uses:/.test(line))) assert.ok(check.includes(line), line);
  for (const line of workflow.split("\n").filter((line) => /uses:/.test(line)))
    assert.match(line, /@[0-9a-f]{40} # \S/);
  assert.equal(checkPins(workflow).status, 0);
}

test("release workflow publishes with the organization token from a version tag only", () => {
  // Given the release workflow, when checked, then only the guarded publish step uses the secret.
  checkReleaseWorkflow(readFileSync(new URL("./release.yml", import.meta.url), "utf8"));
});

for (const location of ["job", "second step"])
  test(`release workflow rejects the token at ${location} level`, () => {
    // Given a misplaced token, when checked, then the release workflow is rejected.
    const workflow = readFileSync(new URL("./release.yml", import.meta.url), "utf8");
    const tokenEnv = "        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n";
    assert.ok(workflow.includes(tokenEnv));
    const withoutToken = workflow.replace(tokenEnv, "");
    const misplaced = location === "job"
      ? withoutToken.replace("    environment: crates-io\n", "    environment: crates-io\n" + tokenEnv.replace(/^ {4}/gm, ""))
      : withoutToken + "      - run: echo misplaced token\n" + tokenEnv;
    assert.equal([...misplaced.matchAll(/secrets\./g)].length, 1);
    assert.throws(() => checkReleaseWorkflow(misplaced), assert.AssertionError);
  });

function checkMavenWorkflow(text) {
  assert.match(text, /^on:\n {2}push:\n {4}tags: \['v\*'\]\n {2}workflow_dispatch:/m);
  const publish = text.split("\n  publish:\n")[1];
  assert.ok(publish, "publish job exists");
  assert.match(publish, /^ {4}if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {4}needs: replay$/m);
  assert.match(publish, /^ {4}environment: maven-central$/m);
  assert.match(publish, /version already exists on Maven Central/);
  assert.match(publish, /Maven Central secrets are not set/);
  assert.match(publish, /MAVEN_CENTRAL_USERNAME/);
  assert.match(publish, /MAVEN_CENTRAL_PASSWORD/);
  assert.match(publish, /MAVEN_GPG_PRIVATE_KEY/);
  assert.match(publish, /MAVEN_GPG_PASSPHRASE/);
  assert.match(publish, /mvn .* -Pcentral deploy/);
  assert.equal(checkPins(text).status, 0);
  const uses = text.split("\n").filter((line) => /^\s*(?:-\s*)?uses:/.test(line));
  assert.ok(uses.length > 0);
  for (const line of uses) {
    assert.doesNotMatch(line, /uses: ricemath\//);
    assert.doesNotMatch(line, /\.github\/workflows\//);
  }
  const c = readFileSync(new URL("./c-release.yml", import.meta.url), "utf8");
  const targets = [...c.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)];
  assert.equal(targets.length, 5);
  for (const [, target, runner] of targets) {
    assert.match(text, new RegExp(`target: ${target}\\n\\s+os: ${runner}`));
  }
  assert.match(text, /needs: native/);
  assert.match(text, /needs: package/);
  assert.match(text, /merge-multiple: true/);
  assert.match(text, /-Djava.library.path= .*ReplayTest/);
}

test("Given Maven workflow, when checked, then tags alone publish the tested multi-platform jar", () => {
  checkMavenWorkflow(readFileSync(new URL("./maven.yml", import.meta.url), "utf8"));
});

test("Given unsafe Maven workflow mutations, when checked, then each is rejected", () => {
  const text = readFileSync(new URL("./maven.yml", import.meta.url), "utf8");
  for (const [before, after] of [
    ["github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')", "true"],
    ["environment: maven-central", "environment: other"],
    ["needs: replay", "needs: package"],
    ["3d3c42e5aac5ba805825da76410c181273ba90b1", "v7"],
    ["actions/checkout@", "ricemath/checkout@"],
    ["aarch64-apple-darwin", "missing-target"],
    ["Maven Central secrets are not set", "missing"],
  ]) {
    assert.ok(text.includes(before));
    assert.throws(() => checkMavenWorkflow(text.replace(before, after)));
  }
});

test("Given missing Central secrets, when the publish preflight runs, then it fails with a clear diagnostic", () => {
  const text = readFileSync(new URL("./maven.yml", import.meta.url), "utf8");
  const block = text.split("      - name: Require publication secrets\n")[1].split("      - uses:")[0];
  const script = block.split("        run: |\n")[1].split("\n").map((line) => line.slice(10)).join("\n");
  const result = spawnSync("bash", ["-eu", "-c", script], {
    encoding: "utf8",
    timeout: 1000,
    env: {
      PATH: process.env.PATH,
      MAVEN_CENTRAL_USERNAME: "",
      MAVEN_CENTRAL_PASSWORD: "",
      MAVEN_GPG_PRIVATE_KEY: "",
      MAVEN_GPG_PASSPHRASE: "",
    },
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /Maven Central secrets are not set/);
  assert.match(result.stderr, /maven-central/);
});

test("Given a Central lookup, when publication checks the version, then only 404 permits upload", () => {
  const text = readFileSync(new URL("./maven.yml", import.meta.url), "utf8");
  const block = text.split("      - name: Skip a version already on Maven Central\n")[1].split("      - name:")[0];
  const script = block.split("        run: |\n")[1].split("\n").map((line) => line.slice(10)).join("\n");
  const python = script.split("python3 - <<'PY'\n")[1].split("\nPY")[0];
  sandbox((root) => {
    mkdirSync(join(root, "java"));
    const pom = readFileSync(new URL("../../java/pom.xml", import.meta.url), "utf8");
    writeFileSync(join(root, "java/pom.xml"), pom);
    const version = pom.match(/<version>([^<]+)<\/version>/)[1];
    for (const status of [200, 404, 500]) {
      const mock = `import urllib.request, urllib.error
class Response:
    status = 200
    def __enter__(self): return self
    def __exit__(self, *args): pass
def lookup(url, timeout):
    assert timeout == 30
    if ${status} != 200:
        raise urllib.error.HTTPError(url, ${status}, 'test response', {}, None)
    return Response()
urllib.request.urlopen = lookup
`;
      const output = join(root, `output-${status}`);
      const result = spawnSync("python3", ["-I", "-c", mock + python], {
        cwd: root,
        encoding: "utf8",
        timeout: 1000,
        env: { PATH: process.env.PATH, GITHUB_OUTPUT: output, GITHUB_REF_NAME: `v${version}` },
      });
      assert.equal(result.status, status === 500 ? 1 : 0, result.stderr);
      if (status !== 500) {
        assert.equal(readFileSync(output, "utf8"), `exists=${status === 200}\n`);
      }
      if (status === 200) assert.match(result.stdout, /version already exists on Maven Central/);
    }
  });
});
