#!/usr/bin/env python3
"""Check the vendored copy of ricemath-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file fails the check and the file is named.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    """Return a list of problem texts (empty when the folder matches SNAPSHOT)."""
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [snap + ": SNAPSHOT is missing"]
    listed = {}
    with open(snap, encoding="utf-8") as handle:
        for line in handle.read().splitlines():
            parts = line.split(" ", 2)
            if len(parts) == 3 and parts[0] == "file":
                listed[parts[2]] = parts[1]
    found = set()
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                problems.append(os.path.relpath(full, folder) + ": linked file")
        for name in files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if rel == "SNAPSHOT" or os.path.islink(full):
                continue
            found.add(rel)
            if rel not in listed:
                problems.append(rel + ": extra file")
                continue
            with open(full, "rb") as handle:
                digest = hashlib.sha256(handle.read()).hexdigest()
            if digest != listed[rel]:
                problems.append(rel + ": changed file")
    for rel in sorted(listed):
        if rel not in found and not os.path.islink(os.path.join(folder, rel)):
            problems.append(rel + ": missing file")
    return problems


def self_test():
    """Work on copies below target/: a clean copy passes; each damage fails and names the file."""
    base = os.path.join("target", "core-snapshot-selftest")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base)
    try:
        def fresh(tag):
            dest = os.path.join(base, tag)
            shutil.copytree(DEFAULT, dest, symlinks=True)
            return dest

        if check(fresh("clean")):
            return "a clean copy was refused"
        changed = fresh("changed")
        with open(os.path.join(changed, "src", "lib.rs"), "ab") as handle:
            handle.write(b" ")
        if not any(p.startswith("src/lib.rs") for p in check(changed)):
            return "a changed file was not named"
        missing = fresh("missing")
        os.remove(os.path.join(missing, "src", "rules.rs"))
        if not any(p.startswith("src/rules.rs") for p in check(missing)):
            return "a missing file was not named"
        extra = fresh("extra")
        with open(os.path.join(extra, "src", "extra.rs"), "w", encoding="utf-8") as handle:
            handle.write("\n")
        if not any(p.startswith("src/extra.rs") for p in check(extra)):
            return "an extra file was not named"
        linked = fresh("linked")
        os.remove(os.path.join(linked, "src", "rules.rs"))
        os.symlink("lib.rs", os.path.join(linked, "src", "rules.rs"))
        if not any(p.startswith("src/rules.rs") for p in check(linked)):
            return "a linked file was not named"
        return None
    finally:
        shutil.rmtree(base, ignore_errors=True)


def main(argv):
    if argv == ["--self-test"]:
        error = self_test()
        if error:
            print("check_core_snapshot self-test FAILED: " + error)
            return 1
        print("check_core_snapshot self-test ok")
        return 0
    folder = argv[0] if argv else DEFAULT
    problems = check(folder)
    for problem in problems:
        print("check_core_snapshot: " + problem)
    if problems:
        return 1
    print("check_core_snapshot: " + folder + " matches SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
