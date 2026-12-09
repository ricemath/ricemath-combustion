"""Check the npm publish workflow (standard library only).

Rules for .github/workflows/npm.yml:
  1. Every `npm publish` line without --dry-run sits in a job that runs only on a tag
     (its `if:` names github.ref_type == 'tag'), so a manual run cannot publish.
  2. Every such publish job has `environment: npm`.
  3. The tag trigger is `npm-v*`.
  4. The file checks the tag against the "version" of wasm/js/package.json.
  5. A manual run has an `npm publish --dry-run` step.
  6. Every `uses:` line pins its action by a 40-character lowercase sha.

The check makes no network call.

Usage: python3 -I tools/check_npm_workflow.py [--self-test] [workflow-file]
"""

import pathlib
import re
import sys

JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
DEFAULT_FILE = ".github/workflows/npm.yml"


def job_errors(name: str, base: int, block: str) -> list[str]:
    """Return the publish rule failures in one job block; base is the block's line offset."""
    errors: list[str] = []
    for number, line in enumerate(block.splitlines(), start=base + 1):
        if "npm publish" in line and "--dry-run" not in line:
            if not re.search(r"^\s*if:.*github\.ref_type == 'tag'", block, re.MULTILINE):
                errors.append(
                    f"{name}:{number}: npm publish without --dry-run can run on workflow_dispatch "
                    "(the job needs if: github.ref_type == 'tag')"
                )
            if not re.search(r"^\s*environment:\s*npm\s*$", block, re.MULTILINE):
                errors.append(f"{name}:{number}: the publish has no environment: npm")
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return one 'file:line: rule' string per broken rule in one workflow file."""
    errors: list[str] = []
    # Each job starts at a two-space key; the split keeps the header with its job.
    base = 0
    for block in re.split(r"(?m)^(?=  [A-Za-z0-9_-]+:\s*$)", text):
        errors += job_errors(name, base, block)
        base += block.count("\n")
    for number, line in enumerate(text.splitlines(), start=1):
        match = USES.match(line)
        if match and not FULL_SHA.fullmatch(match.group(1).split("@", 1)[-1]):
            errors.append(f"{name}:{number}: action is not pinned by a 40-character sha")
    checks = (
        (re.search(r"(?m)^\s*tags:.*npm-v\*", text), "the tag trigger is not npm-v* (tags: npm-v*)"),
        (re.search(r"npm publish --dry-run", text), "no npm publish --dry-run step for a manual run"),
        ("package.json" in text and "npm-v${" in text, "the tag/version check against wasm/js/package.json is missing"),
    )
    for ok, message in checks:
        if not ok:
            errors.append(f"{name}: {message}")
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build-and-test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: check the tag
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          expected="npm-v${version}"
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish-npm:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
"""


def self_test() -> None:
    """Each rule must fail on its bad case and pass on the good file."""
    name = "sample.yml"
    cases = {
        "dispatch publish": (
            GOOD.replace(
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""
            ),
            "can run on workflow_dispatch",
        ),
        "no environment": (
            GOOD.replace("    environment: npm\n", ""),
            "has no environment: npm",
        ),
        "wrong tag pattern": (
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
            "the tag trigger is not npm-v*",
        ),
        "no version check": (
            GOOD.replace('expected="npm-v${version}"', 'expected="x"').replace(
                "package.json", "pkg.json"
            ),
            "tag/version check",
        ),
        "tag pin": (
            GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "v4"),
            "not pinned by a 40-character sha",
        ),
        "no dry run": (
            GOOD.replace("npm publish --dry-run --access public", "echo skip"),
            "no npm publish --dry-run step",
        ),
    }
    for label, (text, expected) in cases.items():
        errors = check_text(name, text)
        if not any(expected in error for error in errors):
            msg = f"self-test: {label} was not caught; got {errors}"
            raise SystemExit(msg)
    good = check_text(name, GOOD)
    if good:
        msg = f"self-test: the good file failed: {good}"
        raise SystemExit(msg)
    print("check_npm_workflow self-test: ok")


if __name__ == "__main__":
    ARGS = sys.argv[1:]
    if "--self-test" in ARGS:
        self_test()
        ARGS = [arg for arg in ARGS if arg != "--self-test"]
    PATH = ARGS[0] if ARGS else DEFAULT_FILE
    FOUND = check_text(PATH, pathlib.Path(PATH).read_text(encoding="utf-8"))
    for FOUND_ERROR in FOUND:
        print(FOUND_ERROR, file=sys.stderr)
    sys.exit(1 if FOUND else 0)
