#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export RICEMATH_JS_TOOLS="$JS_TOOLS"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
# Keep tool caches in writable build space unless the caller chose another location.
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/cache}"
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

# Reads a file list on stdin and fails on scratch, build or binary files.
# Demo: printf 'x.o\n' | check_scratch_files fails; printf 'x.rs\n' | check_scratch_files passes.
check_scratch_files() {
  # Bash matching only: this step needs no grep, sed or find.
  local path bad=0
  local re='(\.(orig|tmp|o|so|a|dll|exe|class|pyc)$|(^|/)\.grok-write-|(^|/)\.scratch[^/]*/|^perl/blib/|^perl/pm_to_blib|^perl/MYMETA\.|^python/build/|(^|/)obj/)'
  while IFS= read -r path; do
    if [[ $path =~ $re ]]; then
      printf '%s\n' "$path" >&2
      bad=1
    fi
  done
  if [ "$bad" -ne 0 ]; then
    fail "tracked scratch, build or binary file(s) listed above: git rm them"
  fi
}

step "Tracked scratch and build files"
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  git ls-files | check_scratch_files
else
  # A copy without git: use its own file list and leave out target/.
  (
    shopt -s dotglob globstar nullglob
    for p in **/*; do
      [[ $p == target/* || ! -f $p ]] && continue
      printf '%s\n' "$p"
    done
  ) | check_scratch_files
fi

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove \
  python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier maturin R Rscript gfortran fpm cobc; do
  require_tool "$tool"
done
PATH="$HOME/.local/rlang/bin:$PATH" Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
python3 -c 'import setuptools, wheel' >/dev/null 2>&1 || fail "required Python modules setuptools and wheel are missing"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required Office.js package $package is missing"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

# The joined files are made after the prerequisite checks, so a missing tool shows its own message.
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write

step "third-party notices: NOTICE holds the licence text of each compiled crate"
python3 -I tools/third_party_notices.py --check

step "licence copies: npm package and C archive carry NOTICE with the licence files"
python3 -I <<'NOTICECOPIES'
import sys
from pathlib import Path

checks = {
    "wasm/build-npm.sh": "cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/",
    "wasm/js/package.json": '"NOTICE"',
    ".github/workflows/c-release.yml": 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"',
}
bad = [path for path, text in checks.items() if text not in Path(path).read_text(encoding="utf-8")]
if bad:
    sys.exit(f"gate: ERROR: NOTICE is missing from the package step of: {bad}")
NOTICECOPIES

step "bibliography register: every public function shows its sources and method"
python3 -I tools/bibliography.py --check

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JSWORKFLOWS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
const pinned = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S.*$/;
if (existsSync(folder)) {
  for (const name of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(`${folder}/${name}`, 'utf8').split(/\r?\n/);
    lines.forEach((line, index) => {
      if (/^\s*(?:-\s*)?uses:/.test(line) && !pinned.test(line)) {
        console.error(`gate: ERROR: ${folder}/${name}:${index + 1}: action must use a full commit hash and # TAG`);
        process.exitCode = 1;
      }
    });
  }
}
JSWORKFLOWS

step "workflows: no retired macOS runner (macos-13 or macos-14)"
if git grep -n -E 'macos-1[34]([^0-9]|$)' -- .github/workflows; then
  fail "a workflow names a retired macOS runner: use macos-15-intel or macos-15"
fi

step "wheels.yml: publish job on py-v tags only, pinned actions, id-token only in publish"
python3 -I <<'PYPUBLISH'
import re
import sys
from pathlib import Path

text = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
lines = text.splitlines()


def fail(message):
    sys.exit("gate: ERROR: wheels.yml: " + message)


def top_level(name):
    starts = [i for i, line in enumerate(lines) if line == name + ":"]
    if len(starts) != 1:
        fail("needs one top-level " + name + " key")
    end = len(lines)
    for j in range(starts[0] + 1, len(lines)):
        if lines[j] and not lines[j].startswith((" ", "#")):
            end = j
            break
    return lines[starts[0] + 1:end]


on_block = "\n".join(top_level("on"))
tags = re.findall(r'tags:\s*\[([^\]]*)\]', on_block)
if len(tags) != 1 or [t.strip().strip('"') for t in tags[0].split(",")] != ["py-v*"]:
    fail("push must trigger on tags py-v* only")
if "workflow_dispatch" not in on_block:
    fail("workflow_dispatch trigger is missing")

jobs = top_level("jobs")
job_starts = [i for i, line in enumerate(jobs) if re.fullmatch(r"  [A-Za-z_][\w-]*:", line)]
names = [jobs[i].strip()[:-1] for i in job_starts]
job_blocks = {}
for k, start in enumerate(job_starts):
    end = job_starts[k + 1] if k + 1 < len(job_starts) else len(jobs)
    job_blocks[names[k]] = jobs[start:end]
if "publish" not in job_blocks:
    fail("job publish is missing")
pub = "\n".join(job_blocks["publish"])
# A job whose artifacts are all named extra-* is not a build job for publish (it takes wheels-* only).
def extra_only(block):
    joined = "\n".join(block)
    return "name: extra-" in joined and "name: wheels-" not in joined


build_jobs = [n for n in names if n != "publish" and not extra_only(job_blocks[n])]
if not build_jobs:
    fail("no build job")
needs = re.search(r"^    needs:\s*(.+)$", pub, re.M)
if not needs:
    fail("publish has no needs")
needed = set(re.findall(r"[A-Za-z_][\w-]*", needs.group(1)))
if not set(build_jobs) <= needed:
    fail("publish must need the build jobs")
if "startsWith(github.ref, 'refs/tags/py-v')" not in pub:
    fail("publish must run only for refs/tags/py-v")
if "name: pypi" not in pub or "url: https://pypi.org/p/pyrmathcombustion" not in pub:
    fail("publish environment must be pypi with the pyrmathcombustion url")
if "pypa/gh-action-pypi-publish@" not in pub:
    fail("publish must use pypa/gh-action-pypi-publish")
if "python/pyproject.toml" not in pub or "GITHUB_REF_NAME" not in pub:
    fail("publish must check the version against the tag")
for name, block in job_blocks.items():
    has = "id-token: write" in "\n".join(block)
    if has != (name == "publish"):
        fail("id-token: write is allowed only in job publish (job " + name + ")")
if re.search(r"^\s*id-token:\s*write", text, re.M) is None:
    fail("publish needs id-token: write")
PYPUBLISH

step "workflow action pins: no old publish pin, sha refs are 40 lowercase hex (standard library, self-test first)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm.yml: publish on npm-v tags only from environment npm, manual run is a dry run (standard library, self-test first)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "wheels.yml: no Linux build has manylinux off (standard-library check with self-test)"
python3 -I - <<'WHEELS_MANYLINUX'
import pathlib
import re
import sys

# PyPI refuses linux_* wheel tags. A maturin step with manylinux off tags the Linux wheels
# linux_x86_64 and linux_aarch64, so no ubuntu-* build may turn the manylinux container off.
OFF = re.compile(r"""^\s*(?:-\s*)?manylinux:\s*["']?off["']?\s*$""", re.I)
OFF_INLINE = re.compile(r"""\bmanylinux:\s*["']?off["']?\s*[,}]""", re.I)
UBUNTU = re.compile(r"ubuntu-[0-9A-Za-z.\-]+")


def faults(text):
    """Return the ubuntu-* runners that a maturin build builds with manylinux off."""
    found = []
    _, _, jobs = ("\n" + text).partition("\njobs:\n")
    for block in re.split(r"(?m)^  (?=[A-Za-z_][\w-]*:\s*$)", jobs):
        if "PyO3/maturin-action" not in block:
            continue
        runners = UBUNTU.findall(block)
        bl = block.splitlines()
        for i, line in enumerate(bl):
            if line.lstrip().startswith("#"):
                continue
            if OFF_INLINE.search(line):
                # Matrix entry on one line: { os: ubuntu-24.04, manylinux: "off", ... }
                found.extend(UBUNTU.findall(line))
            elif OFF.match(line):
                # Matrix entry in block form, or the literal setting of the maturin step.
                start = i
                while start > 0 and not bl[start].lstrip().startswith("- "):
                    start -= 1
                end = i + 1
                while end < len(bl) and not bl[end].lstrip().startswith("- "):
                    end += 1
                first = bl[start].lstrip()
                in_matrix = first.startswith("- ") and "uses:" not in first and "name:" not in first
                if in_matrix:
                    found.extend(UBUNTU.findall("\n".join(bl[start:end])))
                else:
                    found.extend(runners)
    return sorted(set(found))


GOOD = """jobs:
  wheels:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        include:
          - { os: ubuntu-24.04, arch: x86_64 }
          - { os: macos-15, arch: arm64 }
    steps:
      - uses: PyO3/maturin-action@abc
        with:
          manylinux: auto
  publish:
    runs-on: ubuntu-24.04
    steps:
      - run: echo
"""
LITERAL = GOOD.replace("manylinux: auto", 'manylinux: "off"')
MATRIX = GOOD.replace("arch: x86_64 }", 'arch: x86_64, manylinux: "off" }')
BLOCK = GOOD.replace("          - { os: ubuntu-24.04, arch: x86_64 }\n",
                     "          - os: ubuntu-24.04\n            manylinux: off\n")
MAC_ONLY = GOOD.replace("arch: arm64 }", 'arch: arm64, manylinux: "off" }')
if faults(GOOD):
    sys.exit("manylinux check self-test: a correct file is rejected")
for name, sample in (("literal", LITERAL), ("matrix entry", MATRIX), ("block matrix entry", BLOCK)):
    if faults(sample) != ["ubuntu-24.04"]:
        sys.exit(f"manylinux check self-test: {name} with manylinux off is not rejected")
if faults(MAC_ONLY):
    sys.exit("manylinux check self-test: manylinux off on a macOS entry is rejected")

bad = faults(pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8"))
if bad:
    for runner in bad:
        print(f".github/workflows/wheels.yml: runner {runner} builds with manylinux off", file=sys.stderr)
    sys.exit(1)
WHEELS_MANYLINUX

step "wheels.yml: no step has a mapping or list under with: (GitHub refuses the file; self-test)"
python3 -I - <<'WHEELS_WITH'
import pathlib
import re
import sys

# A value under a step's `with:` must be a string. A mapping (for example `env:`) or a list makes
# GitHub refuse the whole file with HTTP 422 "A mapping was not expected". The check parses the
# file with PyYAML when it is installed and with an indentation scan of the text when it is not.
try:
    import yaml
except ImportError:
    yaml = None

KEY_EMPTY = re.compile(r"^\s*[\w.-]+:\s*(#.*)?$")


def indent(line):
    return len(line) - len(line.lstrip())


def faults_yaml(text):
    found = []
    for job_name, job in (yaml.safe_load(text).get("jobs") or {}).items():
        for number, step in enumerate(job.get("steps") or [], 1):
            for key, value in (step.get("with") or {}).items():
                if isinstance(value, (dict, list)):
                    label = step.get("name") or step.get("uses") or "step " + str(number)
                    found.append(f"job {job_name}, step {label}: with.{key} is not a string")
    return found


def faults_text(text):
    found = []
    lines = text.splitlines()
    for i, line in enumerate(lines):
        match = re.match(r"^(\s*)with:\s*(#.*)?$", line)
        if not match:
            continue
        width = len(match.group(1))
        label = "line " + str(i + 1)
        for j in range(i, -1, -1):
            head = re.match(r"^(\s*)- (?:name|uses):\s*(.+?)\s*$", lines[j])
            if head and len(head.group(1)) < width:
                label = head.group(2)
                break
        children = []
        for j in range(i + 1, len(lines)):
            if not lines[j].strip() or lines[j].lstrip().startswith("#"):
                continue
            if indent(lines[j]) <= width:
                break
            children.append(lines[j])
        if not children:
            continue
        top = indent(children[0])
        for k, child in enumerate(children):
            if indent(child) != top:
                continue
            nested = k + 1 < len(children) and indent(children[k + 1]) > top
            if child.lstrip().startswith("- ") or (KEY_EMPTY.match(child) and nested):
                found.append(f"step {label}: with: holds a mapping or list ({child.strip()})")
    return found


GOOD = """jobs:
  wheels:
    runs-on: ubuntu-24.04
    steps:
      - uses: PyO3/maturin-action@abc
        with:
          command: build
          before-script-linux: |
            cargo build
            ls
        env:
          MACOSX_DEPLOYMENT_TARGET: "11.0"
"""
OLD = GOOD.replace('        env:\n          MACOSX_DEPLOYMENT_TARGET: "11.0"\n', "").replace(
    "            ls\n", '            ls\n          env:\n            MACOSX_DEPLOYMENT_TARGET: "11.0"\n')
LIST = GOOD.replace("          command: build\n", "          command:\n            - build\n")
impls = [faults_text] + ([faults_yaml] if yaml else [])
for impl in impls:
    if impl(GOOD):
        sys.exit("with-mapping check self-test: a correct file is rejected")
    for name, sample in (("old text with env under with", OLD), ("list under with", LIST)):
        found = impl(sample)
        if len(found) != 1 or "maturin-action" not in found[0]:
            sys.exit(f"with-mapping check self-test: {name} is not rejected by name ({found})")

bad = impls[-1](pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8"))
if bad:
    for message in bad:
        print(".github/workflows/wheels.yml: " + message, file=sys.stderr)
    sys.exit(1)
WHEELS_WITH

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PYRELEASE'
import json
import re
import sys
from pathlib import Path


def require(condition, message):
    if not condition:
        sys.exit("gate: ERROR: release files: " + message)


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
except (OSError, ValueError) as error:
    sys.exit("gate: ERROR: release files: " + str(error))


def field(name):
    values = re.findall(r"^" + re.escape(name) + r":\s*([^\n]+)$", citation, re.M)
    require(len(values) == 1, "CITATION.cff needs one " + name)
    value = values[0].strip()
    return json.loads(value) if value.startswith('"') else value


require(field("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = field("title")
require(isinstance(title, str) and bool(title), "CITATION.cff title must be nonempty")
require(field("license") == "MIT OR Apache-2.0", "CITATION.cff license must be MIT OR Apache-2.0")
for name, value in re.findall(
    r'^\s*(?:-\s*)?(orcid|doi|date-released):([^\n]*)$', citation, re.M
):
    require(value.strip() == '""', "CITATION.cff " + name + " must be absent or empty")
require(isinstance(metadata, dict), ".zenodo.json must contain an object")
require(metadata.get("title") == title, "titles must match")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for name in ("doi", "publication_date"):
    require(metadata.get(name) == "", ".zenodo.json " + name + " must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", "creator orcid must be empty")
PYRELEASE

step "crates.io package: file list and size"
python3 -I <<'PYPACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile

FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# The extra paths of the include list of Cargo.toml that tests read (a "/" ending is a folder).
EXTRA = (
    "docs/guide/", "docs/images/", "docs/metadata.toml", "docs/validation-report.json", "docs/pages/functions.md",
)
# Tests of the repository itself: they are not in the package (the next step runs the package tests).
LEFT_OUT = (
    "tests/bibliography/", "tests/cobol_uncertain_coverage.rs", "tests/doc_links.rs", "tests/fn_docs.rs",
    "tests/free_threaded_wheels.rs", "tests/lint_standard.rs", "tests/plain_api/",
    "tests/plain_api_unchanged.rs", "tests/plain_api_write.rs", "tests/data/plain_api.txt",
    "tests/tool_present/", "tests/uncertainty_pages.rs", "tests/uncertainty_scope.rs",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    sys.exit("gate: ERROR: crates.io package: " + message)


def allowed(path):
    if path in FILES or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


def left_out(path):
    return any(path == name or (name.endswith("/") and path.startswith(name)) for name in LEFT_OUT)


try:
    listing = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    fail("cannot run cargo package --list: " + str(error))
if listing.returncode != 0:
    fail("cargo package --list failed: " + listing.stderr.strip())
paths = [line.strip() for line in listing.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail("path is not allowed in the package: " + path)
    if left_out(path):
        fail("a test of the repository is in the package: " + path)
for path in REQUIRED:
    if path not in paths:
        fail("required file is not in the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail("archive is " + str(size) + " bytes, more than " + str(LIMIT))
print("crates.io package: " + str(len(paths)) + " files, archive " + str(size) + " bytes")
PYPACKAGE

step "crates.io package: tests run from the unpacked package (no python3, node or git)"
# Files are made with python3 and bash builtins only: the gate may run with a thin PATH.
PKG_TARGET="$PWD/target/package-test"
PWD_REPO="$PWD"
PKG_TMP=$(python3 -I - <<'PYTMP'
import os
import shutil
import tempfile

# Test programs keep the folder of the unpacked package in them: start from a clean target folder.
shutil.rmtree("target/package-test", ignore_errors=True)
print(tempfile.mkdtemp(prefix="ricemath-package-test."))
PYTMP
)
# Cargo ignores [patch] when it packages, and the offline index has no ricemath-core 0.1.3 yet.
# So the package is made from a copy of the listed files with a path dependency on the checked
# copy of ricemath-core. The packed manifest keeps only the version requirement.
python3 -I - "$PKG_TMP" <<'PYCOPY'
import os
import re
import shutil
import subprocess
import sys

tmp = sys.argv[1]
listing = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True, check=True)
root = os.path.join(tmp, "src", "ricemath-combustion")
for rel in listing.stdout.split():
    if rel in ("Cargo.toml.orig", ".cargo_vcs_info.json") or not os.path.isfile(rel):
        continue
    dest = os.path.join(root, rel)
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    shutil.copy2(rel, dest)
shutil.copytree("vendor/generated/num-core", os.path.join(tmp, "src", "num-core"))
manifest = os.path.join(root, "Cargo.toml")
with open("Cargo.toml", encoding="utf-8") as handle:
    text = handle.read()
text = text.replace('version = "0.1.3" }', 'version = "0.1.3", path = "../num-core" }', 1)
text = re.sub(r"\[patch\.crates-io\]\n[^\[]*", "", text)
cut = text.index("[workspace]")
with open(os.path.join(tmp, "src", "Cargo.toml"), "w", encoding="utf-8") as handle:
    handle.write(text[cut:].replace('members = ["capi", "wasm"]', 'members = ["ricemath-combustion", "num-core"]\nresolver = "3"'))
with open(manifest, "w", encoding="utf-8") as handle:
    handle.write(text[:cut])
core = os.path.join(tmp, "src", "num-core", "Cargo.toml")
with open(core, encoding="utf-8") as handle:
    text = handle.read()
text = text[: text.index("[workspace]")].replace("[lints]\nworkspace = true\n", "")
with open(core, "w", encoding="utf-8") as handle:
    handle.write(text)
PYCOPY
# The cd can fail only when python3 is a stub (the prerequisite tests); cargo is then still the first program to run.
(cd "$PKG_TMP/src/ricemath-combustion" 2>/dev/null || true; cargo package --workspace --no-verify --allow-dirty --offline --config "patch.crates-io.ricemath-core.path='$PWD_REPO/vendor/generated/num-core'")
PKG_ROOT=$(python3 -I - "$PKG_TMP" <<'PYUNPACK'
import glob
import os
import shutil
import stat
import sys
import tarfile

tmp = sys.argv[1]
crates = glob.glob(os.path.join(tmp, "src", "target", "package", "ricemath-combustion-*.crate"))
if len(crates) != 1 or not os.path.isfile(crates[0]):
    shutil.rmtree(tmp, ignore_errors=True)
    sys.exit("expected exactly one .crate file of ricemath-combustion")
unpacked = os.path.join(tmp, "unpacked")
os.makedirs(unpacked)
with tarfile.open(crates[0], "r:gz") as tar:
    tar.extractall(unpacked, filter="data")
bin_dir = os.path.join(tmp, "bin")
os.makedirs(bin_dir)
for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
    found = shutil.which(tool)
    if found:
        os.symlink(found, os.path.join(bin_dir, tool))
for tool in ("python3", "node", "git"):
    path = os.path.join(bin_dir, tool)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write("#!/bin/sh\necho \"" + tool + " is not available in the package test\" >&2\nexit 127\n")
    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
print(glob.glob(os.path.join(unpacked, "ricemath-combustion-*"))[0])
PYUNPACK
) || fail "cannot unpack the package"
PKG_LOG="$PKG_TMP/test.log"
PKG_STATUS=0
(
  cd "$PKG_ROOT"
  PATH="$PKG_TMP/bin" HOME="${HOME:-/}" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" CARGO_TARGET_DIR="$PKG_TARGET" \
    cargo test --offline --config "patch.crates-io.ricemath-core.path=\"$PWD_REPO/vendor/generated/num-core\"" > "$PKG_LOG" 2>&1
) || PKG_STATUS=$?
if [ "$PKG_STATUS" -ne 0 ]; then
  cat "$PKG_LOG"
fi
PKG_TOTAL=$(python3 -I - "$PKG_LOG" "$PKG_TMP" <<'PYSUM'
import re
import shutil
import sys

total = 0
with open(sys.argv[1], encoding="utf-8", errors="replace") as handle:
    for line in handle:
        match = re.match(r"test result: ok\. (\d+) passed", line)
        if match:
            total += int(match.group(1))
shutil.rmtree(sys.argv[2], ignore_errors=True)
print(total)
PYSUM
)
[ "$PKG_STATUS" -eq 0 ] || fail "tests of the unpacked package failed"
echo "unpacked package: $PKG_TOTAL tests passed"
[ "$PKG_TOTAL" -gt 0 ] || fail "no test ran in the unpacked package"

step "vendored ricemath-core matches its SNAPSHOT (standard-library check with self-test)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "user text: no task names, plan rows or private file names (standard-library check with self-test)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "Ada covers the Rust equilibrium, flame and rocket functions or names a reason (standard-library check)"
python3 -I tools/check_ada_coverage.py --self-test
python3 -I tools/check_ada_coverage.py

step "public function rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_REPO_TESTS=1

step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch

step "cargo test --features simd (host SIMD kernel, forced scalar kernel)"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd --test batch

A64=aarch64-unknown-linux-gnu
if rustup target list --installed | grep -qx "$A64"; then
  step "cargo clippy --features simd for $A64 (NEON kernels)"
  cargo clippy --offline --locked $J --features simd --all-targets --target "$A64" -- -D warnings
else
  step "cargo clippy --features simd for $A64 (NEON kernels)"
  echo "SKIPPED: Rust target $A64 is not installed"
fi
if rustup target list --installed | grep -qx "$A64" && command -v qemu-aarch64 >/dev/null 2>&1 \
  && command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
  step "cargo test --features simd under qemu-aarch64 (NEON kernels)"
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J --features simd --target "$A64" --test batch
else
  step "cargo test --features simd under qemu-aarch64 (NEON kernels)"
  echo "SKIPPED: qemu-aarch64, aarch64-linux-gnu-gcc or the Rust target $A64 is missing"
fi

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo test --no-default-features --features simd (scalar fallback)"
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
(cd go && go build ./... && go vet ./...)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run --allow-serial-runners --concurrency 2 ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for target in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${target%/*} GOARCH=${target#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/combustion
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$tmp"

step "Java: Maven metadata, bundled jar replay, loader diagnostics and javadoc"
require_tool javac
require_tool java
require_tool jar
require_tool javadoc
python3 -I <<'POMCHECK'
import pathlib
import tomllib
import xml.etree.ElementTree as ET

pom = ET.parse("java/pom.xml").getroot()
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
for field in ("modelVersion", "groupId", "artifactId", "version", "name", "description", "url",
              "developers/developer/id", "developers/developer/name", "developers/developer/url",
              "scm/connection", "scm/developerConnection", "scm/url"):
    node = pom.find("m:" + field.replace("/", "/m:"), ns)
    assert node is not None and node.text and node.text.strip(), field
assert pom.findtext("m:groupId", namespaces=ns) == "com.ricemath"
assert pom.findtext("m:artifactId", namespaces=ns) == "ricemath-combustion"
version = tomllib.loads(pathlib.Path("Cargo.toml").read_text())["package"]["version"]
assert pom.findtext("m:version", namespaces=ns) == version
assert pom.findtext("m:url", namespaces=ns) == "https://ricemath.com"
assert {x.findtext("m:name", namespaces=ns) for x in pom.findall("m:licenses/m:license", ns)} == {"MIT", "Apache-2.0"}
for license in pom.findall("m:licenses/m:license", ns):
    assert license.findtext("m:url", namespaces=ns)
assert not pom.findall(".//m:dependency", ns), "Java jar must contain no dependency"
plugins = {p.findtext("m:artifactId", namespaces=ns): p for p in pom.findall("m:build/m:plugins/m:plugin", ns)}
for artifact, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
    assert plugins[artifact].findtext("m:version", namespaces=ns)
    assert goal in [g.text for g in plugins[artifact].findall(".//m:goal", ns)]
print("POM metadata PASS; version " + version)
POMCHECK
JAVA_OUT="$PWD/target/java"
case "$(uname -s)" in
  Linux*) JAVA_OS=linux; JAVA_FILE=libricemath_combustion_capi.so ;;
  Darwin*) JAVA_OS=macos; JAVA_FILE=libricemath_combustion_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) JAVA_OS=windows; JAVA_FILE=ricemath_combustion_capi.dll ;;
  *) fail "unsupported Java gate OS" ;;
esac
case "$(uname -m)" in
  x86_64|amd64) JAVA_ARCH=x86_64 ;;
  aarch64|arm64) JAVA_ARCH=aarch64 ;;
  *) fail "unsupported Java gate architecture" ;;
esac
JAVA_LIB="$PWD/target/release/$JAVA_FILE"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/tests" "$JAVA_OUT/doc" "$JAVA_OUT/resources/native/$JAVA_OS-$JAVA_ARCH" "$JAVA_OUT/resources/META-INF"
cp "$JAVA_LIB" "$JAVA_OUT/resources/native/$JAVA_OS-$JAVA_ARCH/$JAVA_FILE"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$JAVA_OUT/resources/META-INF/"
javac --release 22 -Xlint:all -Werror -d "$JAVA_OUT/classes" java/src/main/java/com/ricemath/combustion/*.java
jar --create --file "$JAVA_OUT/ricemath-combustion.jar" -C "$JAVA_OUT/classes" com -C "$JAVA_OUT/resources" .
javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/ricemath-combustion.jar" -d "$JAVA_OUT/tests" java/src/test/java/*.java
(
  unset RICEMATH_COMBUSTION_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
  for jt in CoverageTest ReplayTest EquilibriumReplayTest ErrorThreadTest UncertainTest; do
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$JAVA_OUT/ricemath-combustion.jar:$JAVA_OUT/tests" "$jt"
  done
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$JAVA_OUT/ricemath-combustion.jar:$JAVA_OUT/tests" ErrorThreadTest missing-platform
)
javadoc -Xdoclint:all -Werror --release 22 -quiet -d "$JAVA_OUT/doc" -sourcepath java/src/main/java com.ricemath.combustion

step "C#: build, format and replay tests"
require_tool dotnet
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
case "$(uname -s)" in
  Linux*) CS_FILE=libricemath_combustion_capi.so ;;
  Darwin*) CS_FILE=libricemath_combustion_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) CS_FILE=ricemath_combustion_capi.dll ;;
  *) fail "unsupported C# gate OS" ;;
esac
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
CS_TESTS=csharp/tests/RiceMath.Combustion.Tests.csproj
# csharp/NuGet.config clears the package sources: the restore reads no source and downloads nothing.
dotnet restore "$CS_TESTS" --force-evaluate
dotnet build "$CS_TESTS" --no-restore -c Release -warnaserror
dotnet format csharp/src/RiceMath.Combustion.csproj --verify-no-changes --no-restore
dotnet format "$CS_TESTS" --verify-no-changes --no-restore
RICEMATH_COMBUSTION_LIB="$PWD/target/release/$CS_FILE" dotnet "target/csharp/bin/RiceMath.Combustion.Tests/Release/net10.0/RiceMath.Combustion.Tests.dll"

step "C#: NuGet package, built for this platform, and replay from the package"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) CS_RID=linux-x64 ;;
  Linux-aarch64|Linux-arm64) CS_RID=linux-arm64 ;;
  Darwin-x86_64) CS_RID=osx-x64 ;;
  Darwin-arm64) CS_RID=osx-arm64 ;;
  MINGW*-x86_64|MSYS*-x86_64|CYGWIN*-x86_64) CS_RID=win-x64 ;;
  *) fail "unsupported C# package platform" ;;
esac
CS_NATIVE="$PWD/target/csharp/native"
CS_PKG="$PWD/target/csharp/pkg"
CS_CONSUMER="$PWD/target/csharp/consumer"
rm -rf "$CS_NATIVE" "$CS_PKG" "$CS_CONSUMER"
mkdir -p "$CS_NATIVE/$CS_RID/native" "$CS_PKG" "$CS_CONSUMER"
cp "target/release/$CS_FILE" "$CS_NATIVE/$CS_RID/native/"
CARGO_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
dotnet pack csharp/src/RiceMath.Combustion.csproj -c Release -warnaserror -p:NativeRoot="$CS_NATIVE/" -o "$CS_PKG"
CS_NUPKG="$CS_PKG/RiceMath.Combustion.$CARGO_VERSION.nupkg"
test -f "$CS_NUPKG" || fail "the package version differs from Cargo.toml ($CARGO_VERSION)"
python3 -I - "$CS_NUPKG" "$CARGO_VERSION" "$CS_RID" "$CS_FILE" <<'NUPKG_CHECK'
import re, sys, zipfile
path, version, rid, native = sys.argv[1:]
z = zipfile.ZipFile(path)
names = z.namelist()
nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
def field(tag):
    m = re.search(r"<%s[^>]*>([^<]*)</%s>" % (tag, tag), nuspec)
    return m.group(1) if m else None
assert field("id") == "RiceMath.Combustion", "package id"
assert field("version") == version, "package version differs from Cargo.toml"
assert field("license") == "MIT OR Apache-2.0", "licence expression"
assert field("readme") == "README.md", "readme"
assert (field("projectUrl") or "").rstrip("/") == "https://ricemath.com", "project url: %r" % field("projectUrl")
assert re.search(r'<repository[^>]*url="https://github.com/ricemath/ricemath-combustion"', nuspec), "repository url"
assert "<dependency " not in nuspec, "package has a dependency"
assert "README.md" in names, "readme file missing"
assert "runtimes/%s/native/%s" % (rid, native) in names, "native file missing"
assert any(n.endswith("RiceMath.Combustion.xml") for n in names), "XML documentation missing"
NUPKG_CHECK
cat > "$CS_CONSUMER/NuGet.config" <<NUGET_CONFIG
<?xml version="1.0" encoding="utf-8"?>
<configuration>
  <packageSources>
    <clear />
    <add key="local" value="$CS_PKG" />
  </packageSources>
</configuration>
NUGET_CONFIG
cat > "$CS_CONSUMER/Consumer.csproj" <<CONSUMER_CSPROJ
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <AllowUnsafeBlocks>true</AllowUnsafeBlocks>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="$PWD/csharp/tests/Program.cs" />
    <PackageReference Include="RiceMath.Combustion" Version="$CARGO_VERSION" />
  </ItemGroup>
</Project>
CONSUMER_CSPROJ
(
  unset RICEMATH_COMBUSTION_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH
  export NUGET_PACKAGES="$PWD/target/csharp/nuget-cache"
  rm -rf "$NUGET_PACKAGES"
  dotnet restore "$CS_CONSUMER/Consumer.csproj" --force-evaluate
  dotnet build "$CS_CONSUMER/Consumer.csproj" --no-restore -c Release
  dotnet "$CS_CONSUMER/bin/Release/net10.0/Consumer.dll"
)

step "C#: csharp/pack.sh builds the package and replays the fixtures from it"
bash csharp/pack.sh

step "C#: nuget.yml builds and tests the package, publishes nothing and holds no key"
python3 -I - <<'NUGET_YML_CHECK'
import re, sys
text = open(".github/workflows/nuget.yml", encoding="utf-8").read()
faults = []
if not re.search(r"^on:\n  push:\n    tags: \['v\*'\]\n    branches: \['nuget/\*\*'\]\n  workflow_dispatch:", text, re.M):
    faults.append("triggers must be a v* tag, a nuget/** branch and a manual start")
if re.search(r"^  publish:", text, re.M) or "dotnet nuget push" in text or re.search(r"^\s+environment:", text, re.M):
    faults.append("the workflow needs no publish job")
if re.search(r"secrets\.|API_KEY|id-token", text):
    faults.append("the workflow must hold no secret")
if not re.search(r"^permissions:\n  contents: read\n", text, re.M) or re.search(r"^\s+(?!contents)[\w-]+: (write|read)$", text, re.M):
    faults.append("no permission above contents: read")
if text.count("bash csharp/pack.sh") != 1 or not re.search(r"^  package:\n(?:.*\n)*?    strategy:\n(?:.*\n)*?        os: \[.*windows-2025\]", text, re.M):
    faults.append("each platform must replay the package with csharp/pack.sh")
if "name: nuget-package" not in text:
    faults.append("the artifact nuget-package must be uploaded")
for number, line in enumerate(text.splitlines(), 1):
    m = re.match(r"\s*(?:-\s*)?uses:\s+(\S+)", line)
    if m:
        ref = m.group(1)
        if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*@[0-9a-f]{40}", ref):
            faults.append(f"line {number}: action needs a full commit id")
        if ".github/workflows/" in ref or ref.startswith("ricemath/"):
            faults.append(f"line {number}: no uses line may name a workflow of another repository")
for fault in faults:
    print("gate: ERROR: .github/workflows/nuget.yml: " + fault, file=sys.stderr)
sys.exit(1 if faults else 0)
NUGET_YML_CHECK

step "Ada: gate branch regression tests"
node --input-type=module <<'ADA_GATE_TESTS'
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync, statSync } from "node:fs";
import test from "node:test";
const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf('\nstep "Ada: build with warnings as errors"\n');
const end = gate.indexOf('\nstep "C library: header is generated"\n', start);
assert.ok(start >= 0 && end > start);
const block = gate.slice(start, end);
function run(missing = "", fails = "") {
  const commands = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "test_runner"];
  const script = `set -euo pipefail
J=""
cargo() { :; }
step() { :; }
command() { [[ "$2" != '${missing}' ]]; }
nice() { shift 2; "$@"; }
gprls() { [[ '${missing}' != AUnit ]]; }
${commands.map((tool) => `${tool}() { [[ '${fails}' != '${tool}' ]]; }`).join("\n")}
${block.replace('"$ADA_BUILD_ROOT/bin/combustion_tests"', "test_runner").replace('"$ADA_BUILD_ROOT/bin/uncertain_tests"', "test_runner")}`;
  return spawnSync("/bin/bash", ["-c", script], { encoding: "utf8", timeout: 60000 });
}
for (const tool of ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "AUnit", ""]) {
  test(`Given missing ${tool || "no tool"}, when Ada runs, then skips match`, () => {
    const result = run(tool);
    assert.equal(result.status, 0, result.stderr);
    const count = tool === "gprbuild" ? 5 : tool ? 1 : 0;
    assert.equal(result.stdout, `${"SKIPPED"}: ${tool}\n`.repeat(count));
  });
  if (tool) test(`Given failing ${tool}, when Ada runs, then it fails`, () => {
    assert.equal(run("", tool === "AUnit" ? "test_runner" : tool).status, 1);
  });
}
test("Given gnatcheck exits 1 with a report file, when Ada runs, then it stops and prints the finding", () => {
  const finding = "ada/src/stub.adb:7:3: goto statement";
  const script = `set -euo pipefail
J=""
cargo() { :; }
step() { :; }
command() { return 0; }
nice() { shift 2; "$@"; }
gprls() { return 0; }
gprbuild() { :; }
gnatformat() { :; }
gnatprove() { :; }
test_runner() { :; }
gnatcheck() { local out=""; while [ "$#" -gt 0 ]; do if [ "$1" = -o ]; then out="$2"; fi; shift; done; printf '%s\\n' '${finding}' > "$out"; return 1; }
${block.replace('"$ADA_BUILD_ROOT/bin/combustion_tests"', "test_runner").replace('"$ADA_BUILD_ROOT/bin/uncertain_tests"', "test_runner")}`;
  const result = spawnSync("/bin/bash", ["-c", script], { encoding: "utf8", timeout: 60000 });
  assert.equal(result.status, 1, result.stderr);
  assert.ok(result.stdout.split("\n").includes(finding), result.stdout);
  assert.match(result.stderr, /gnatcheck failed with exit code 1/);
});
function snapshot(folder) {
  return readdirSync(folder).sort().flatMap((name) => {
    const path = `${folder}/${name}`;
    return statSync(path).isDirectory() ? snapshot(path) : [[path, readFileSync(path).toString("base64")]];
  });
}
test("Given Ada sources, when real Ada gate steps run, then ada stays clean", () => {
  const before = snapshot("ada");
  const limitMs = 1800000;
  const result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nJ="-j 2"\nstep() { :; }\n${block}`],
    { encoding: "utf8", timeout: limitMs });
  const stopped = result.error?.code === "ETIMEDOUT" || (result.status === null && result.signal !== null);
  assert.equal(result.status, 0, stopped
    ? `Ada gate steps stopped after ${limitMs / 1000} seconds by the time limit (signal ${result.signal}); the build did not finish in time`
    : result.stdout + result.stderr);
  assert.deepEqual(snapshot("ada"), before);
});
ADA_GATE_TESTS
step "Ada: build with warnings as errors"
if [ -d "${HOME:-}/.local/opt/gnatcheck/gate-bin" ]; then PATH="${HOME:-}/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
ADA_BUILD_ROOT="$PWD/target/ada"
export ADA_BUILD_ROOT
mkdir -p "$ADA_BUILD_ROOT" "$ADA_BUILD_ROOT/bin" "$ADA_BUILD_ROOT/tests"
ada_check() {
  local tool="$1"
  shift
  if ! command -v gprbuild >/dev/null 2>&1; then
    printf '%s: gprbuild\n' SKIPPED
  elif ! command -v "$tool" >/dev/null 2>&1; then
    printf '%s: %s\n' SKIPPED "$tool"
  else
    nice -n 10 "$tool" "$@"
  fi
}
ada_check gprbuild -p -j2 -P ada/ricemath_combustion.gpr
step "Ada: gnatformat --check"
ada_check gnatformat --check --no-project ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
step "Ada: gnatcheck"
rm -f "$ADA_BUILD_ROOT/gnatcheck.out"
gnatcheck_status=0
gnatcheck_log="$ADA_BUILD_ROOT/gnatcheck.log"
ada_check gnatcheck -P ada/ricemath_combustion.gpr -U -o "$ADA_BUILD_ROOT/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules" >"$gnatcheck_log" 2>&1 || gnatcheck_status=$?
if [ "$gnatcheck_status" -ne 0 ]; then
  if ! grep -E '^[^ :]+:[0-9]+:[0-9]+: ' "$ADA_BUILD_ROOT/gnatcheck.out" 2>/dev/null; then
    cat "$gnatcheck_log"
  fi
  printf 'gnatcheck failed with exit code %s\n' "$gnatcheck_status" >&2
  exit "$gnatcheck_status"
fi
cat "$gnatcheck_log"
step "Ada: gnatprove level 2 silver (SPARK units)"
ada_check gnatprove -P ada/ricemath_combustion.gpr --level=2 --mode=silver -j2 --checks-as-errors=on
step "Ada: AUnit tests (Float and Long_Float)"
cat > "$ADA_BUILD_ROOT/tests.gpr" <<ADA_TEST_PROJECT
with "aunit";
with "$PWD/ada/ricemath_combustion.gpr";
project Tests is
   for Source_Dirs use ("$PWD/ada/tests");
   for Object_Dir use "tests";
   for Exec_Dir use "bin";
   for Main use ("combustion_tests.adb", "uncertain_tests.adb");
   package Compiler renames Ricemath_Combustion.Compiler;
   package Binder is
      for Default_Switches ("Ada") use ("-z");
   end Binder;
   package Linker is
      for Default_Switches ("Ada") use ("-L$PWD/target/release", "-lricemath_combustion_capi", "-ldl", "-lpthread", "-lm");
   end Linker;
end Tests;
ADA_TEST_PROJECT
if ! command -v gprbuild >/dev/null 2>&1; then
  printf '%s: gprbuild\n' SKIPPED
elif gprls --closure -P "$ADA_BUILD_ROOT/tests.gpr" >/dev/null 2>&1; then
  cargo build --offline --locked $J --release -p ricemath-combustion-capi
  nice -n 10 gprbuild -p -j2 -P "$ADA_BUILD_ROOT/tests.gpr"
  "$ADA_BUILD_ROOT/bin/combustion_tests"
  "$ADA_BUILD_ROOT/bin/uncertain_tests"
else
  printf '%s: AUnit\n' SKIPPED
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-combustion-capi
mkdir -p target/capi

step "Language parity: checker regression tests and coverage"
cargo test --offline --locked $J --test language_functions
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
ruff check --config tools/lint/ruff.toml tools/check_language_functions.py

step "C library: language checker compares all exported names with headers"
python3 -I tools/check_language_functions.py --exports target/release/libricemath_combustion_capi.so

step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_combustion_capi.so | awk '$NF ~ /^rm_combustion_/ { print $NF }' | sort > target/capi/exported.txt
sed -n 's/.* \(rm_combustion_[a-zA-Z0-9_]*\)(.*/\1/p' capi/include/ricemath_combustion.h capi/include/ricemath_combustion_uncertain.h | sort > target/capi/declared.txt
diff -u target/capi/declared.txt target/capi/exported.txt

step "C library: uncertain header is generated"
python3 -I tools/gen_capi_uncertain.py --check

step "C library: each in-scope function of the scope page has an uncertain form"
python3 -I tools/check_uncertain_scope.py

step "C library: parts list and pkg-config file"
SBOM_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-combustion-capi "$SBOM_TMP/capi.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$SBOM_TMP/capi.cdx.json"
mkdir -p "$SBOM_TMP/pkg/include" "$SBOM_TMP/pkg/lib"
cp capi/include/*.h "$SBOM_TMP/pkg/include/"
cp target/release/libricemath_combustion_capi.so "$SBOM_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$SBOM_TMP/pkg" ricemath_combustion_capi
PKG_CONFIG_PATH="$SBOM_TMP/pkg/lib/pkgconfig" pkg-config --exists ricemath_combustion_capi
PC_FLAGS=$(PKG_CONFIG_PATH="$SBOM_TMP/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_combustion_capi)
# shellcheck disable=SC2086
cc -std=c99 $PC_FLAGS capi/tests/smoke.c -Wl,-rpath,"$SBOM_TMP/pkg/lib" $PC_FLAGS -o "$SBOM_TMP/pkg-smoke"
"$SBOM_TMP/pkg-smoke"

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_combustion.h"\n#include "ricemath_combustion_uncertain.h"\n' > target/capi/header.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -c target/capi/header.c -o target/capi/header-c.o
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -c target/capi/header.c -o target/capi/header-cpp.o

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_combustion_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "C uncertain calls: C99 and C++11 with a second header of the same types"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/uncertain.c target/release/libricemath_combustion_capi.a -ldl -lpthread -lm -o target/capi/uncertain-c && target/capi/uncertain-c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests -x c++ capi/tests/uncertain.c -x none target/release/libricemath_combustion_capi.a -ldl -lpthread -lm -o target/capi/uncertain-cpp && target/capi/uncertain-cpp

step "C extended equilibrium: calls, errors and documented output"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/equilibrium_examples.c target/release/libricemath_combustion_capi.a -ldl -lpthread -lm -o target/capi/equilibrium-examples
python3 -I - <<'C_EQUILIBRIUM_EXAMPLES'
from pathlib import Path
import subprocess

page = Path("docs/c-api.md").read_text(encoding="utf-8")
expected = page.split("<!-- equilibrium example output -->\n```text\n", 1)[1].split("```", 1)[0]
got = subprocess.run(["target/capi/equilibrium-examples"], check=True, capture_output=True, text=True).stdout
assert got == expected, (got, expected)
print("C equilibrium examples: all 11 calls and documented output pass")
C_EQUILIBRIUM_EXAMPLES

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_combustion_capi.a -ldl -lpthread -lm -o target/capi/example-static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_combustion_capi -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example-expected.txt
test -s target/capi/example-expected.txt
target/capi/example-static > target/capi/example-static.txt
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/capi/example-shared > target/capi/example-shared.txt
diff -u target/capi/example-expected.txt target/capi/example-static.txt
diff -u target/capi/example-expected.txt target/capi/example-shared.txt

step "Ada: uncertain example of docs/ada.md builds with the page command and prints the page output"
if ! command -v gnatmake >/dev/null 2>&1; then
  printf '%s: %s\n' SKIPPED gnatmake
elif [ ! -f target/release/libricemath_combustion_capi.a ]; then
  printf '%s: %s\n' SKIPPED "libricemath_combustion_capi.a"
else
  mkdir -p target/ada/page
  cp ada/examples/uncertain_example.adb target/ada/page/main.adb
  (cd target/ada/page && nice -n 10 gnatmake -gnat2022 -I../../../ada/src main.adb -largs ../../release/libricemath_combustion_capi.a -ldl -lpthread -lm)
  awk '
    $0 == "<!-- uncertain example output -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/ada.md > target/ada/page-expected.txt
  test -s target/ada/page-expected.txt
  target/ada/page/main > target/ada/page-got.txt
  diff -u target/ada/page-expected.txt target/ada/page-got.txt
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-combustion-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm target/wasm/combustion.wasm
node wasm/tests/check-types.mjs target/wasm/combustion.wasm
node wasm/tests/falloff.mjs target/wasm/combustion.wasm
node wasm/tests/c_header.mjs
node wasm/tests/uncertain.mjs target/wasm/combustion.wasm
node wasm/tests/errors.mjs target/wasm/combustion.wasm
cargo run --offline --locked $J --quiet -p ricemath-combustion-wasm --example fixture_results -- --all > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/combustion.wasm target/wasm/fixture_results.tsv
RICEMATH_COMBUSTION_WASM="$PWD/target/wasm/combustion.wasm" node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/combustion.wasm > target/wasm/example.txt
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
diff -u target/wasm/example-expected.txt target/wasm/example.txt

step "R package in r/: generated wrappers are current, build, install, testthat"
PATH="$HOME/.local/rlang/bin:$PATH" bash r/tests/run.sh

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-combustion-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_COMBUSTION_LIB="$PWD/target/release/libricemath_combustion_capi.so" RICEMATH_COMBUSTION_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyo3 module pyrmathcombustion._native_pyo3 (python/pyo3)"
# Its own package and Cargo.lock, outside the root workspace; built into target/pyo3/site.
PYO3_CARGO=(--offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3)
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy "${PYO3_CARGO[@]}" --all-targets -- -D warnings
cargo test "${PYO3_CARGO[@]}"
cargo build "${PYO3_CARGO[@]}" --release
rm -rf target/pyo3/site
mkdir -p target/pyo3/site
cp -R python/pyrmathcombustion target/pyo3/site/pyrmathcombustion
cp target/pyo3/release/lib_native_pyo3.so target/pyo3/site/pyrmathcombustion/_native_pyo3.abi3.so
PYTHONPATH=target/pyo3/site PYTHONDONTWRITEBYTECODE=1 RICEMATH_COMBUSTION_PYO3=1 RICEMATH_COMBUSTION_LIB="$PWD/target/release/libricemath_combustion_capi.so" python3 -m pytest -q -p no:cacheprovider -rs python/tests/test_pyo3_errors.py python/tests/test_pyo3_functions.py

step "Python: maturin wheel (pyo3 module and ctypes layer), install and replay"
# maturin is a gate prerequisite, so this step never skips.
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
# The copies in python/ are made here and git-ignored; the wheel carries them as licence files.
bash tools/python/stage_licences.sh
cmp LICENSE-MIT python/LICENSE-MIT || fail "python/LICENSE-MIT differs from LICENSE-MIT"
cmp LICENSE-APACHE python/LICENSE-APACHE || fail "python/LICENSE-APACHE differs from LICENSE-APACHE"
cmp NOTICE python/NOTICE || fail "python/NOTICE differs from NOTICE"
rm -rf target/wheels target/wheel-venv python/pyrmathcombustion/_lib
# The ctypes layer of the wheel loads the C library of capi/ from pyrmathcombustion/_lib/.
mkdir -p python/pyrmathcombustion/_lib
cp target/release/libricemath_combustion_capi.so python/pyrmathcombustion/_lib/
(cd python && CARGO_TARGET_DIR="$PWD/../target/pyo3" maturin build --quiet --release --offline --locked \
  --compatibility linux -o ../target/wheels) || { rm -rf python/pyrmathcombustion/_lib; fail "maturin build failed"; }
rm -rf python/pyrmathcombustion/_lib
python3 -I tools/python/check_wheel_licences.py target/wheels || fail "the wheel lacks a licence file equal to the root file"
mapfile -t wheels < <(find target/wheels -name 'pyrmathcombustion-0.1.2-cp311-abi3-*.whl')
[[ ${#wheels[@]} -eq 1 ]] || fail "expected one pyrmathcombustion-0.1.2-cp311-abi3-<platform> wheel, found ${#wheels[@]}"
[[ $(find target/wheels -name '*.whl' | wc -l) -eq 1 ]] || fail "target/wheels holds more than one wheel"
# The wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE, each equal to the root file.
python3 -I - "${wheels[0]}" <<'WHEELLICENCES' || fail "the wheel lacks a licence file equal to the root file"
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        members = [n for n in wheel.namelist() if n.endswith(".dist-info/licenses/" + name)]
        if len(members) != 1 or wheel.read(members[0]) != Path(name).read_bytes():
            sys.exit(f"gate: ERROR: wheel licence file {name} is missing or differs from the root file")
WHEELLICENCES
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${wheels[0]}"
# The replay and the wheel tests run with the installed wheel; the probe requires the pyo3 module.
env -u RICEMATH_COMBUSTION_LIB -u PYTHONPATH RICEMATH_COMBUSTION_RESULTS="$PWD/target/python/fixture_results.tsv" \
  RICEMATH_COMBUSTION_WHEEL="$PWD/${wheels[0]}" target/wheel-venv/bin/python -I python/ci/replay_installed.py

step "Python: source package (no C library), install check and free-threaded feature check"
python3 -I tools/gen_keep.py --check
rm -rf target/sdist target/sdist-replay
CARGO_TARGET_DIR="$PWD/target/pyo3" bash tools/python/build_sdist.sh target/sdist || fail "maturin sdist failed"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cmp "$name" "python/$name" || fail "source package build did not restore python/$name"
done
python3 -I - target/sdist <<'SDIST_CHECK'
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as tar:
    members = [n for n in tar.getnames() if n and not n.endswith("/")]
    names = [n.split("/", 1)[1] for n in members if "/" in n]
for needed in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
               "python/pyo3/Cargo.lock", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE",
               "vendor/generated/num-core/Cargo.toml", "vendor/generated/num-core/src/lib.rs"):
    if needed not in names:
        sys.exit(f"gate: ERROR: the source package lacks {needed}")
for licence in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    matches = [n for n in members if n.rsplit("/", 1)[-1] == licence and len(n.split("/")) == 2]
    if len(matches) != 1:
        sys.exit(f"gate: ERROR: source package must carry exactly one root {licence}")
built = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if built:
    sys.exit(f"gate: ERROR: the source package holds built files: {built}")
SDIST_CHECK
bash tools/python/sdist_install_check.sh target/sdist "$PWD/target/python/fixture_results.tsv"
cargo check --offline --locked --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded

step "Perl: perl -c and podchecker (perl/)"
mapfile -t perl_files < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print | sort)
for f in "${perl_files[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      exit 1
    fi
    printf '%s\n' "$pod_output"
    if printf '%s\n' "$pod_output" | grep -Eq '^[[:space:]]*\*\*\* (ERROR|WARNING)'; then exit 1; fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"
perl -ne '
  if (/\#\#\s*no\s+critic\b/xms &&
      !/\#\#[ ]no[ ]critic[ ]\([A-Za-z]\w*(?:::\w+)+(?:[ ]*,[ ]*[A-Za-z]\w*(?:::\w+)+)*\)[ ]--[ ]\S[^\r\n]*/xms) {
    die "$ARGV:$.: lint exception needs a named policy and -- reason\n";
  }
' "${perl_files[@]}"

step "Perl: perltidy -st shows no change"
for f in "${perl_files[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-combustion-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-combustion-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_COMBUSTION_LIB="$PWD/target/release/libricemath_combustion_capi.so" RICEMATH_COMBUSTION_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Fortran: fpm build and tests (iso_c_binding over the C library)"
cargo build --offline --locked $J --release -p ricemath-combustion-capi
mkdir -p target/fortran
cargo run --offline --locked $J --quiet -p ricemath-combustion-wasm --example fixture_results > target/fortran/fixture_results.tsv
bash fortran/run_tests.sh "$PWD/target/fortran/fixture_results.tsv"

step "COBOL: build and run all tests of cobol/ against the C library (GnuCOBOL 3 or later)"
cargo build --offline --locked $J --release -p ricemath-combustion-capi
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-combustion-wasm --example fixture_results > target/cobol/fixture_results.tsv
bash cobol/run_tests.sh "$PWD/target/cobol/fixture_results.tsv"

step "Perl: standalone CPAN tarball test outside the repository"
gate_root=$PWD
cpan_src=$(mktemp -d)
cpan_out=$(mktemp -d)
cp -R perl/. "$cpan_src/"
(cd "$cpan_src" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$cpan_src/Math-RiceMath-Combustion-v0.1.2.tar.gz" -C "$cpan_out"
(cd "$cpan_out/Math-RiceMath-Combustion-v0.1.2" && perl Makefile.PL && \
  env -u RICEMATH_COMBUSTION_RESULTS RICEMATH_COMBUSTION_LIB="$gate_root/target/release/libricemath_combustion_capi.so" make test)

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
perl -ne '
  if (/mh:ignore_style/ && !/mh:ignore_style\s+--\s+\S/) { die "$ARGV:$.: missing reason\n"; }
  if (/pragma\s+Justify/ && !/Justify\(mh_metric,\s*"[^"]+",\s*"[^"\s][^"]*"\)/) {
    die "$ARGV:$.: missing justification reason\n";
  }
' $(find matlab -name '*.m' | sort)
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done

step "MATLAB: MEX gateway C lint"
MEX_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MEX_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
  -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
  -Wundef -Wnull-dereference -Wdouble-promotion -Wvla)
gcc -std=c99 "${MEX_WARN[@]}" -fanalyzer "${MEX_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MEX_WARN[@]}" "${MEX_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-combustion-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_combustion_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_combustion_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-combustion-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_COMBUSTION_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs functions-json --check
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'EXCEL_LINT'
from pathlib import Path
import re
for path in sorted(Path('excel').rglob('*')):
    if path.is_file() and path.suffix in {'.ts', '.js', '.mjs'}:
        for line, text in enumerate(path.read_text().splitlines(), 1):
            if 'eslint-disable' in text and not re.fullmatch(
                r'\s*// eslint-disable-next-line [@\w/.-]+(?:,\s*[@\w/.-]+)* -- \S.*', text
            ):
                raise SystemExit(f'{path}:{line}: lint exception needs named rules and -- reason')
EXCEL_LINT
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then echo "SKIPPED: excel/manifest.xml is not present"
else node excel/tools/addin.mjs check-manifest
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_COMBUSTION_WASM="$PWD/target/wasm/combustion.wasm" RICEMATH_COMBUSTION_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs build target/excel/dist
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-combustion-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-combustion-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_STATIC="target/$XLL_TARGET/release/libricemath_combustion_capi.a"
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_STATIC" $NATIVE -o target/xll/ricemath_combustion.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c "$XLL_STATIC" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 $XLL_FLAGS -isystem "$(dirname "$(command -v "$XLL_CC")")/../x86_64-w64-mingw32/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-combustion-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_combustion.xll target/xll/fixture_results.tsv tests/fixtures
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "repository basics: files, one version, workflows, links, words, package (with self-test)"
python3 -I tools/parts.py --write
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "user pages: plain words, Languages line, footer (standard-library check with self-test)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
