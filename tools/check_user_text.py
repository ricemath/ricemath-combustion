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

import re
import sys
import tempfile
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no public page links to. Each has a reason; they are not read.
NOT_ON_PAGES = {
    "docs/worker-notes": "work notes of a run; no page links to them",
}

# Each check is (kind, pattern). The first match on a line is reported.
CHECKS = (
    # A claim that a package is absent from a supported registry.
    ("registry availability claim", re.compile(
        r"\bnot\s+(?:yet\s+)?(?:on|in)\s+"
        r"(?:nuget|maven\s+central|npm|cpan|pypi|crates\.io)\b",
        re.IGNORECASE,
    )),
    # A plan row word.
    ("plan row", re.compile(r"\bplan rows?\b", re.IGNORECASE)),
    # A task name: COMBUST- and at least three words in capitals joined by "-".
    ("task name", re.compile(r"\bCOMBUST-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")),
    # "Row " or "task " before a task name (an optional backtick may come first).
    ("Row or task before a task name", re.compile(r"\b(?:Row|task) `?COMBUST-")),
)

CITATION_KEYS = re.compile(r"^\s*(?:-\s*)?(source|via|read|locator|note):")
SKIPPED_TOP_DIRS = (".git", "target", "cobol", "docs", "tools", "spec", "src")


def problems_in_line(text: str) -> list[tuple[str, str]]:
    """Return a list of (kind, matched text) for one line of public text."""
    found = []
    for kind, pattern in CHECKS:
        match = pattern.search(text)
        if match:
            found.append((kind, match.group(0)))
    return found


def check_lines(path: str, lines: list[str], report: list[str]) -> None:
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


def check_spec(path: str, lines: list[str], report: list[str]) -> None:
    """Check only the citation fields of a spec file."""
    for number, line in enumerate(lines, start=1):
        if CITATION_KEYS.match(line):
            for kind, found in problems_in_line(line):
                report.append(f"{path}:{number}: {kind}: {found}")


def check_src(path: str, lines: list[str], report: list[str]) -> None:
    """Check only the doc comments of a Rust file."""
    for number, line in enumerate(lines, start=1):
        stripped = line.lstrip()
        if stripped.startswith(("//!", "///")):
            for kind, found in problems_in_line(stripped):
                report.append(f"{path}:{number}: {kind}: {found}")


def read_lines(path: Path) -> list[str]:
    """Return the lines of a text file."""
    return path.read_text(encoding="utf-8", errors="replace").splitlines()


def _md_files(root: Path) -> Iterator[Path]:
    """Yield the top-level pages and the README of each folder next to them."""
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            yield root / name
    if not (root / "CHANGELOG.md").is_file():
        yield from sorted((root / "CHANGELOG.d").glob("*.md"))
    for sub in sorted(root.iterdir()):
        if sub.is_dir() and sub.name not in SKIPPED_TOP_DIRS:
            readme = sub / "README.md"
            if readme.is_file():
                yield readme


def _docs_files(root: Path) -> Iterator[Path]:
    """Yield the docs/*.md pages and the pages, guide and validation folders."""
    docs = root / "docs"
    if not docs.is_dir():
        return
    for p in sorted(docs.glob("*.md")):
        rel = p.relative_to(root).as_posix()
        if not any(rel == k or rel.startswith(k + "/") for k in NOT_ON_PAGES):
            yield p
    for folder in ("pages", "guide", "validation"):
        base = docs / folder
        if base.is_dir():
            for p in sorted(base.rglob("*")):
                if p.is_file() and p.suffix in (".md", ".html", ".txt", ".yaml", ".yml"):
                    yield p


def public_files(root: Path) -> Iterator[tuple[Path, str]]:
    """Yield (path, kind) pairs for every file the check reads."""
    for p in _md_files(root):
        yield p, "md"
    for p in _docs_files(root):
        yield p, "md"
    if (root / "spec").is_dir():
        for p in sorted((root / "spec").glob("*.yaml")):
            yield p, "spec"
    if (root / "src").is_dir():
        for p in sorted((root / "src").rglob("*.rs")):
            yield p, "src"


def check_repo(root: Path) -> list[str]:
    """Return the problem messages of every public file under root."""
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


def self_test() -> int:
    """Show that the check fails on the bad words and passes on a COBOL name."""
    cases = [
        ("This is a plan row of the work.", True),
        ("The plan rows are listed.", True),
        ("See COMBUST-CJ-DETONATION-ONE-GAMMA for details.", True),
        ("Row `COMBUST-CJ-DETONATION` writes this.", True),
        ("task COMBUST-PAGES-SAY-WHAT", True),
        ("The COBOL name RM-000-OK is a real name.", False),
        ("The specification is in spec/cjdetonation.yaml.", False),
        ("The package is not on NuGet yet.", True),
        ("This build is not in Maven Central.", True),
        ("Install it with dotnet add package RiceMath.Combustion.", False),
    ]
    failures = []
    for text, should_fail in cases:
        got = bool(problems_in_line(text))
        if got != should_fail:
            failures.append(f"self-test: {text!r}: expected fail={should_fail}, got {got}")

    # The file-level path: a temporary tree with one bad page and one good spec.
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = Path(tmp)
        (tmp_root / "docs" / "pages").mkdir(parents=True)
        bad = tmp_root / "docs" / "pages" / "bad.md"
        bad.write_text(
            "line one\nplan row here\nThe package is not on NuGet yet.\n", encoding="utf-8"
        )
        (tmp_root / "spec").mkdir()
        (tmp_root / "spec" / "good.yaml").write_text("row: COMBUST-X-Y-Z-W\n", encoding="utf-8")
        found = check_repo(tmp_root)
        if not any(m.startswith("docs/pages/bad.md:2: plan row") for m in found):
            failures.append(f"self-test: bad page not reported: {found}")
        if not any(m.startswith("docs/pages/bad.md:3: registry availability claim") for m in found):
            failures.append(f"self-test: registry wording not reported with path and line: {found}")
        if any("good.yaml" in m for m in found):
            failures.append("self-test: the key row: of a spec file was reported")

    for line in failures:
        print(line, file=sys.stderr)
    if failures:
        return 1
    print("self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the repository check."""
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
