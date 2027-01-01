import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools =
  "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier maturin R Rscript gfortran fpm cobc javac java jar javadoc dotnet gprbuild gprls gnatprove gnatmake gnatcheck gnatformat qemu-aarch64 aarch64-linux-gnu-gcc kotlinc php swift swiftc podchecker make bash sh git dirname readlink nice find sort grep sed awk diff cmp cat cp mv mkdir mktemp tar gzip basename uname env cut head tail wc tee touch ar rustc ld as rm rmdir".split(" ");
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu", "aarch64-unknown-linux-gnu"];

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
  missingTools = [],
  missingTarget,
  rustupFails,
  missingModule,
  missingComponent,
  missingJs,
  missingPython,
  missingR,
  missingAunit,
  missingFfi,
  cacheHome,
  gnatcheckInGateBin,
} = {}) {
  let result;
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "tools"));
    copyFileSync(new URL("../../tools/gate.sh", import.meta.url), join(root, "tools/gate.sh"));
    const js = join(root, "js");
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== missingJs) mkdirSync(join(js, "node_modules", name), { recursive: true });
    }
    for (const tool of tools) {
      if (tool === missingTool || missingTools.includes(tool)) continue;
      let body = "exit 0";
      if (tool === "cargo")
        body = `if [[ "$2" == --version ]]; then
  [[ "$1" != '${missingComponent}' ]]; exit $?
fi
printf 'cache: %s\\n' "$XDG_CACHE_HOME"
printf 'checkout: %s\\n' "$PWD"
echo 'unexpected cargo invocation' >&2
exit 73`;
      if (tool === "git") body = '[[ "$1" != grep ]]';
      if (tool === "rustup")
        body = rustupFails
          ? "exit 9"
          : `printf '%s\\n' ${targets.filter((item) => item !== missingTarget).join(" ")}`;
      if (tool === "perl") body = `[[ "$1" != '-M${missingModule}' ]]`;
      if (tool === "python3")
        body = `[[ "$1" != -c || "$2" != 'import ${missingPython}' ]]`;
      if (tool === "Rscript") body = `[[ "$2" != 'library(${missingR})' ]]`;
      if (tool === "gprls") body = `[[ "$*" == '-P aunit.gpr' ]] &&
  [[ ":$GPR_PROJECT_PATH:" == *:/usr/share/gpr:* ]] &&
  [[ '${missingAunit}' != true ]]`;
      if (tool === "php" && missingFfi) body = "exit 1";
      if (["dirname", "mktemp", "mkdir", "cat", "cp", "rm"].includes(tool)) {
        symlinkSync(`/usr/bin/${tool}`, join(bin, tool));
        continue;
      }
      const toolBin = tool === "gnatcheck" && gnatcheckInGateBin
        ? join(root, ".local/opt/gnatcheck/gate-bin") : bin;
      mkdirSync(toolBin, { recursive: true });
      writeFileSync(join(toolBin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(toolBin, tool), 0o755);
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
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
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

test("Given several missing programs, when the gate starts, then it reports all before any step", () => {
  const result = runGate({ missingTools: ["cargo", "node", "perl"] });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  for (const name of ["cargo", "node", "perl"])
    assert.ok(result.stderr.includes(`MISSING TOOL: ${name}\n`), result.stderr);
  assert.doesNotMatch(result.stdout, /== /);
});

for (const tool of tools)
  test(`missing tool ${tool}`, () => {
    failsEarly({ missingTool: tool }, tool);
  });
for (const target of targets)
  test(`missing target ${target}`, () => {
    failsEarly(
      { missingTarget: target },
      `Rust target ${target}`,
    );
  });
test("rustup failure", () => failsEarly({ rustupFails: true }, "rustup target list --installed"));
for (const name of ["FFI::Platypus", "Test2::V0"])
  test(`missing Perl module ${name}`, () => {
    failsEarly({ missingModule: name }, `Perl module ${name}`);
  });
for (const name of ["pytest", "setuptools", "wheel", "pip", "venv", "yaml"])
  test(`missing Python module ${name}`, () => {
    failsEarly({ missingPython: name }, `Python module ${name}`);
  });
for (const name of ["testthat", "codetools"])
  test(`missing R package ${name}`, () => {
    failsEarly({ missingR: name }, `R package ${name}`);
  });
test("missing AUnit", () => failsEarly({ missingAunit: true }, "AUnit"));
test("missing PHP FFI", () => failsEarly({ missingFfi: true }, "PHP extension ffi"));
for (const [command, component] of [
  ["fmt", "rustfmt"],
  ["clippy", "clippy"],
])
  test(`missing ${component}`, () => {
    failsEarly({ missingComponent: command }, `Rust component ${command}`);
  });
for (const name of ["@types/node", "typescript-eslint"])
  test(`missing Office.js package ${name}`, () => {
    failsEarly({ missingJs: name }, `Office.js package ${name}`);
  });

test("complete prerequisites reach the build", () => {
  const result = runGate();
  assert.equal(result.status, 73);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

test("Given gnatcheck in its gate folder, when prerequisites run, then it is found", () => {
  const result = runGate({ gnatcheckInGateBin: true });
  assert.equal(result.status, 73, result.stderr);
});
for (const name of ["maturin", "build"])
  test(`Given no Python ${name} module, when prerequisites run, then the executable route remains available`, () => {
    const result = runGate({ missingPython: name });
    assert.equal(result.status, 73, result.stderr);
  });

test("prerequisite lists match the gate", () => {
  const toolMatch = gate.match(/^require_tools ([\s\S]*?)\n\n/m);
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

test("Given the gate scripts, when inspected, then no missing tool is skipped", () => {
  for (const path of ["../../tools/gate.sh", "../../tools/lint.sh", "../../kotlin/gate.sh", "../../php/gate.sh", "../../swift/gate.sh", "../../vb/gate.sh"])
    assert.doesNotMatch(readFileSync(new URL(path, import.meta.url), "utf8"), /SKIPPED/);
});

for (const [folder, tool] of [["kotlin", "kotlinc"], ["php", "php"], ["swift", "swift"], ["vb", "dotnet"]])
  test(`Given missing ${tool}, when the ${folder} gate runs alone, then it fails`, () => {
    sandbox((root) => {
      mkdirSync(join(root, folder));
      mkdirSync(join(root, "bin"));
      for (const name of ["dirname", "readlink"])
        symlinkSync(`/usr/bin/${name}`, join(root, "bin", name));
      copyFileSync(new URL(`../../${folder}/gate.sh`, import.meta.url), join(root, folder, "gate.sh"));
      const result = spawnSync("/bin/bash", [`${folder}/gate.sh`], {
        cwd: root,
        encoding: "utf8",
        timeout: 5000,
        env: { HOME: root, PATH: join(root, "bin") },
      });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.equal(result.stderr, `MISSING TOOL: ${tool}\n`);
    });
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
    const lint = readFileSync(new URL("../../tools/lint.sh", import.meta.url), "utf8");
    const start = lint.indexOf(`step "Go: staticcheck and golangci-lint"`);
    assert.notEqual(start, -1);
    const end = lint.indexOf("\nLINT_GO", start + 1);
    const result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${lint.slice(start, end)}`], {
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
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  const commands = [...workflow.matchAll(/- run: (.+)/g)].map((match) => match[1]);
  assert.deepEqual(commands, [
    'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ]);
  assert.equal(checkPins(workflow).status, 0);
  assert.equal([...workflow.matchAll(/uses:/g)].length, 1);
});

test("CI gate job runs in the shared gate image by its sha256 digest", () => {
  // Given the gate workflow, when checked, then the job uses the image by digest, not by tag.
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(
    workflow,
    /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c$/m,
  );
  assert.doesNotMatch(workflow, /ricemath-gate:(?!@)/);
  assert.doesNotMatch(workflow, /ricemath-gate@sha256:(?!5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c$)/m);
});

test("CI checkout keeps full history for the gate", () => {
  // Given the gate workflow, when checked, then the checkout uses fetch-depth 0.
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^ {6}- uses: actions\/checkout@[0-9a-f]{40} # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0$/m);
});

test("CI marks the workspace as a safe git directory", () => {
  // Given the gate workflow, when checked, then the safe.directory line is present before the gate.
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
});

test("CI setup installs no tool and fetches only this repository's crates", () => {
  // Given the gate setup, when checked, then it runs no installer and fetches each tracked lock file.
  const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
  const syntax = spawnSync("/bin/bash", ["-n"], { input: setup, encoding: "utf8", timeout: 5000 });
  assert.equal(syntax.status, 0, syntax.stderr);
  for (const installer of [
    /\bapt(-get)?\b/, /\bnpm install\b/, /\bpip3? install\b/, /\brustup\b/, /\bgo install\b/, /\bsudo\b/,
  ])
    assert.doesNotMatch(setup, installer);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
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
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m);
  assert.match(workflow, /^permissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(workflow, /secrets\.|pull_request|schedule/);
  const split = workflow.indexOf("\n  publish-crate:\n");
  const check = workflow.slice(workflow.indexOf("\n  check:\n"), split);
  const publish = workflow.slice(split + 1);
  assert.ok(split > 0 && check.length > 0);
  assert.doesNotMatch(check, /gate\.sh|id-token/);
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /id-token: write/);
  assert.match(workflow, /LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-combustion/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@/);
  assert.match(publish, /run: cargo publish --locked/);
  assert.match(publish, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  for (const line of workflow.split("\n").filter((line) => /uses:/.test(line)))
    assert.match(line, /@[0-9a-f]{40} # \S/);
  assert.equal(checkPins(workflow).status, 0);
}

test("release workflow publishes with the trusted publisher from a version tag only", () => {
  // Given the release workflow, when checked, then it has no stored token and publishes from a tag.
  checkReleaseWorkflow(readFileSync(new URL("./release.yml", import.meta.url), "utf8"));
});

for (const [name, change] of [
  ["a stored token", (w) => w.replace("${{ steps.auth.outputs.token }}", "${{ secrets.CARGO_REGISTRY_TOKEN }}")],
  ["the full gate in the check job", (w) => w.replace("      - run: cargo fetch --locked\n", "      - run: nice -n 10 tools/gate.sh\n")],
])
  test(`release workflow rejects ${name}`, () => {
    // Given a release workflow with a changed step, when checked, then the check rejects it.
    const workflow = readFileSync(new URL("./release.yml", import.meta.url), "utf8");
    const changed = change(workflow);
    assert.notEqual(changed, workflow);
    assert.throws(() => checkReleaseWorkflow(changed), assert.AssertionError);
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
  // The C archives add Windows on ARM64 and processor-level builds; the jar uses the 5 baseline runners.
  const targets = [...c.matchAll(/- target: (\S+)\n\s+os: (\S+)\n(?:\s+\w+: \S+\n)*?\s+level: baseline/g)].filter(
    ([, target]) => target !== "aarch64-pc-windows-msvc",
  );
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
