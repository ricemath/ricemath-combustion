"""Check the vendored copy of ricemath-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file fails the check and the file is named.
"""

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = Path("vendor/generated/num-core")
SELF_TEST_DIR = Path("target/core-snapshot-selftest")
PARTS = 3


def read_listed(snap: Path) -> dict[str, str]:
    """Return the path to sha256 map of the `file` lines of SNAPSHOT."""
    listed = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == PARTS and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def one_file(folder: Path, path: Path, listed: dict[str, str]) -> str | None:
    """Return the problem of one file of the folder, or None."""
    rel = path.relative_to(folder).as_posix()
    if path.is_symlink():
        return rel + ": linked file"
    if rel == "SNAPSHOT" or path.is_dir():
        return None
    if rel not in listed:
        return rel + ": extra file"
    if hashlib.sha256(path.read_bytes()).hexdigest() != listed[rel]:
        return rel + ": changed file"
    return None


def check(folder: Path) -> list[str]:
    """Return the problem texts (empty when the folder matches SNAPSHOT)."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [str(snap) + ": SNAPSHOT is missing"]
    listed = read_listed(snap)
    found = sorted(folder.rglob("*"))
    problems = [p for p in (one_file(folder, f, listed) for f in found) if p]
    present = {f.relative_to(folder).as_posix() for f in found}
    problems.extend(
        rel + ": missing file" for rel in sorted(listed) if rel not in present
    )
    return problems


def names(folder: Path, rel: str) -> bool:
    """Return True when check names the file `rel`."""
    return any(p.startswith(rel + ":") for p in check(folder))


def self_test() -> str | None:
    """Work on copies below target/. Return an error text, or None when all is right."""
    shutil.rmtree(SELF_TEST_DIR, ignore_errors=True)
    SELF_TEST_DIR.mkdir(parents=True)
    try:

        def fresh(tag: str) -> Path:
            dest = SELF_TEST_DIR / tag
            shutil.copytree(DEFAULT, dest, symlinks=True)
            return dest

        if check(fresh("clean")):
            return "a clean copy was refused"
        changed = fresh("changed")
        with (changed / "src" / "lib.rs").open("ab") as handle:
            handle.write(b" ")
        missing = fresh("missing")
        (missing / "src" / "rules.rs").unlink()
        extra = fresh("extra")
        (extra / "src" / "extra.rs").write_text("\n", encoding="utf-8")
        linked = fresh("linked")
        (linked / "src" / "rules.rs").unlink()
        (linked / "src" / "rules.rs").symlink_to("lib.rs")
        cases = [
            (changed, "src/lib.rs"),
            (missing, "src/rules.rs"),
            (extra, "src/extra.rs"),
            (linked, "src/rules.rs"),
        ]
        for folder, rel in cases:
            if not names(folder, rel):
                return "the problem of " + rel + " was not named"
        return None
    finally:
        shutil.rmtree(SELF_TEST_DIR, ignore_errors=True)


def main(argv: list[str]) -> int:
    """Run the check or the self-test and return the exit code."""
    if argv == ["--self-test"]:
        error = self_test()
        if error:
            sys.stdout.write("check_core_snapshot self-test FAILED: " + error + "\n")
            return 1
        sys.stdout.write("check_core_snapshot self-test ok\n")
        return 0
    folder = Path(argv[0]) if argv else DEFAULT
    problems = check(folder)
    for problem in problems:
        sys.stdout.write("check_core_snapshot: " + problem + "\n")
    if problems:
        return 1
    sys.stdout.write("check_core_snapshot: " + str(folder) + " matches SNAPSHOT\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
