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
TAG_LINE = re.compile(r"^\s*tags:\s*\[?(.*)$")
DEFAULT_FILE = ".github/workflows/npm.yml"


def job_spans(lines: list[str]) -> dict[int, str]:
    """Map each line index (0-based) under `jobs:` to the name of its job."""
    owner: dict[int, str] = {}
    in_jobs = False
    current = ""
    for index, line in enumerate(lines):
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" "):
            in_jobs = False
        if not in_jobs:
            continue
        header = JOB_HEADER.match(line)
        if header:
            current = header.group(1)
        if current:
            owner[index] = current
    return owner


def publish_errors(name: str, number: int, body: str) -> list[str]:
    """Return the rule failures for one `npm publish` line inside its job body."""
    errors = []
    if not re.search(r"^\s*if:.*github\.ref_type == 'tag'", body, re.MULTILINE):
        errors.append(
            f"{name}:{number}: npm publish without --dry-run can run on workflow_dispatch "
            "(the job needs if: github.ref_type == 'tag')"
        )
    if not re.search(r"^\s*environment:\s*npm\s*$", body, re.MULTILINE):
        errors.append(f"{name}:{number}: the publish has no environment: npm")
    return errors


def pin_error(name: str, number: int, target: str) -> list[str]:
    """Return a failure when an action reference is not pinned by a 40-character sha."""
    ref = target.split("@", 1)[-1] if "@" in target else ""
    if FULL_SHA.fullmatch(ref):
        return []
    return [f"{name}:{number}: action is not pinned by a 40-character sha"]


def line_errors(name: str, lines: list[str], owners: dict[int, str]) -> tuple[list[str], bool]:
    """Return the per-line failures and whether a tag trigger line was seen."""
    job_text: dict[str, str] = {}
    for index, job in owners.items():
        job_text[job] = job_text.get(job, "") + lines[index] + "\n"

    errors: list[str] = []
    saw_tag_pattern = False
    for number, line in enumerate(lines, start=1):
        tags = TAG_LINE.match(line)
        if tags:
            saw_tag_pattern = True
            if "'npm-v*'" not in line and '"npm-v*"' not in line:
                errors.append(f"{name}:{number}: the tag pattern is not npm-v*")
        if "npm publish" in line and "--dry-run" not in line:
            body = job_text.get(owners.get(number - 1, ""), "")
            errors.extend(publish_errors(name, number, body))
        match = USES.match(line)
        if match:
            errors.extend(pin_error(name, number, match.group(1)))
    return errors, saw_tag_pattern


def check_text(name: str, text: str) -> list[str]:
    """Return one 'file:line: rule' string per broken rule in one workflow file."""
    lines = text.splitlines()
    errors, saw_tag_pattern = line_errors(name, lines, job_spans(lines))
    if not saw_tag_pattern:
        errors.append(f"{name}: the tag trigger is missing (tags: npm-v*)")
    if not re.search(r"npm publish --dry-run", text):
        errors.append(f"{name}: no npm publish --dry-run step for a manual run")
    if "package.json" not in text or "npm-v${" not in text:
        errors.append(f"{name}: the tag/version check against wasm/js/package.json is missing")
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
            "the tag pattern is not npm-v*",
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


def main(argv: list[str]) -> int:
    """Run the self-test when asked, then check the workflow file; return the exit code."""
    if "--self-test" in argv:
        self_test()
        argv = [arg for arg in argv if arg != "--self-test"]
    path = argv[0] if argv else DEFAULT_FILE
    errors = check_text(path, pathlib.Path(path).read_text(encoding="utf-8"))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
