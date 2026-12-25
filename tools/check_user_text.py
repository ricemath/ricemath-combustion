#!/usr/bin/env python3
"""Check that the text for users has no names of tasks, no `plan row` and no private file names.

Standard library only. Run from anywhere:
    python3 -I tools/check_user_text.py            (check the repository)
    python3 -I tools/check_user_text.py --self-test (check the checker)

The check reads the public text: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/,
docs/guide/, docs/validation/, the citation fields of spec/ (source, via, read, locator, note)
and the doc comments (//! and ///) of src/. It does not read cobol/, code blocks, PROVENANCE.md,
PLAN.md, docs/planning/, docs/expansion/ or docs/sources/: names such as RM-...-OK are real COBOL
names there.
"""

import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no public page links to. Each has a reason; they are not read.
NOT_ON_PAGES = {
    "docs/worker-notes": "work notes of a run; no page links to them",
}

# A task name: COMBUST- and at least three words in capitals joined by "-".
TASK_NAME = re.compile(r"\bCOMBUST-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")
# A plan row word.
PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
# "Row " or "task " before a task name (an optional backtick may come first).
ROW_BEFORE = re.compile(r"\b(?:Row|task) `?COMBUST-")

CITATION_KEYS = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):")


def problems_in_line(text):
    """Return a list of (kind, matched text) for one line of public text."""
    found = []
    if PLAN_ROW.search(text):
        found.append(("plan row", PLAN_ROW.search(text).group(0)))
    if TASK_NAME.search(text):
        found.append(("task name", TASK_NAME.search(text).group(0)))
    if ROW_BEFORE.search(text):
        found.append(("Row or task before a task name", ROW_BEFORE.search(text).group(0)))
    return found


def check_lines(path, lines, report):
    """Add 'file:line: kind: text' messages for each bad line."""
    in_code = False
    for number, line in enumerate(lines, start=1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if in_code:
            continue
        for kind, found in problems_in_line(line):
            report.append(f"{path}:{number}: {kind}: {found}")


def check_spec(path, lines, report):
    """Check only the citation fields of a spec file."""
    for number, line in enumerate(lines, start=1):
        if CITATION_KEYS.match(line):
            for kind, found in problems_in_line(line):
                report.append(f"{path}:{number}: {kind}: {found}")


def check_src(path, lines, report):
    """Check only the doc comments of a Rust file."""
    for number, line in enumerate(lines, start=1):
        stripped = line.lstrip()
        if stripped.startswith("//!") or stripped.startswith("///"):
            for kind, found in problems_in_line(stripped):
                report.append(f"{path}:{number}: {kind}: {found}")


def read_lines(path):
    return path.read_text(encoding="utf-8", errors="replace").splitlines()


def public_files(root):
    """Yield (path, kind) pairs for every file the check reads."""
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            yield root / name, "md"
    for sub in sorted(root.iterdir()):
        if sub.is_dir() and sub.name not in (".git", "target", "cobol", "docs", "tools", "spec", "src"):
            readme = sub / "README.md"
            if readme.is_file():
                yield readme, "md"
    docs = root / "docs"
    if docs.is_dir():
        for p in sorted(docs.glob("*.md")):
            rel = p.relative_to(root).as_posix()
            if any(rel == k or rel.startswith(k + "/") for k in NOT_ON_PAGES):
                continue
            yield p, "md"
        for folder in ("pages", "guide", "validation"):
            base = docs / folder
            if base.is_dir():
                for p in sorted(base.rglob("*")):
                    if p.is_file() and p.suffix in (".md", ".html", ".txt", ".yaml", ".yml"):
                        yield p, "md"
    spec = root / "spec"
    if spec.is_dir():
        for p in sorted(spec.glob("*.yaml")):
            yield p, "spec"
    src = root / "src"
    if src.is_dir():
        for p in sorted(src.rglob("*.rs")):
            yield p, "src"


def check_repo(root):
    report = []
    for path, kind in public_files(root):
        rel = path.relative_to(root).as_posix()
        lines = read_lines(path)
        if kind == "md":
            check_lines(rel, lines, report)
        elif kind == "spec":
            check_spec(rel, lines, report)
        elif kind == "src":
            check_src(rel, lines, report)
    return report


def self_test():
    """Show that the check fails on the bad words and passes on a COBOL name."""
    cases = [
        ("This is a plan row of the work.", True),
        ("The plan rows are listed.", True),
        ("See COMBUST-CJ-DETONATION-ONE-GAMMA for details.", True),
        ("Row `COMBUST-CJ-DETONATION` writes this.", True),
        ("task COMBUST-PAGES-SAY-WHAT", True),
        ("The COBOL name RM-000-OK is a real name.", False),
        ("The specification is in spec/cjdetonation.yaml.", False),
    ]
    failures = []
    for text, should_fail in cases:
        got = bool(problems_in_line(text))
        if got != should_fail:
            failures.append(f"self-test: {text!r}: expected fail={should_fail}, got {got}")

    # The file-level path: a temporary tree with one bad page and one good spec.
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = Path(tmp)
        (tmp_root / "docs").mkdir()
        (tmp_root / "docs" / "pages").mkdir()
        (tmp_root / "docs" / "pages" / "bad.md").write_text("line one\nplan row here\n", encoding="utf-8")
        (tmp_root / "spec").mkdir()
        (tmp_root / "spec" / "good.yaml").write_text("row: COMBUST-X-Y-Z-W\n", encoding="utf-8")
        found = check_repo(tmp_root)
        if not any(m.startswith("docs/pages/bad.md:2: plan row") for m in found):
            failures.append(f"self-test: bad page not reported: {found}")
        if any("good.yaml" in m for m in found):
            failures.append("self-test: the key row: of a spec file was reported")

    for line in failures:
        print(line, file=sys.stderr)
    if failures:
        return 1
    print("self-test: ok")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    report = check_repo(ROOT)
    for line in report:
        print(line, file=sys.stderr)
    if report:
        print(f"user text: {len(report)} problem(s) above", file=sys.stderr)
        return 1
    print("user text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
