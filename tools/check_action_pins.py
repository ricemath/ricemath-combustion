"""Check the action pins of the GitHub workflow files (standard library only).

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not exist
(the old pin, aef6c9b6...), or when a `uses: owner/repo@<ref>` line has a sha-like ref that is
not 40 lowercase hex characters. Tags such as v4 are not shas and are not checked here.
The check makes no network call.

Usage: python3 -I tools/check_action_pins.py [--self-test] [workflow-dir]
"""

import pathlib
import re
import sys

BAD_PUBLISH_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)")
SHA_LIKE = re.compile(r"[0-9a-fA-F]{7,40}")
FULL_SHA = re.compile(r"[0-9a-f]{40}")
SKIPPED_PREFIXES = ("./", "docker://")


def check_text(name: str, text: str) -> list[str]:
    """Return one 'file:line: message' string per bad pin in one workflow file."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PUBLISH_PIN in line:
            errors.append(f"{name}:{number}: pins the missing commit {BAD_PUBLISH_PIN}")
        match = USES.match(line)
        if not match:
            continue
        target = match.group(1)
        if target.startswith(SKIPPED_PREFIXES) or "@" not in target:
            continue
        ref = target.split("@", 1)[1]
        if SHA_LIKE.fullmatch(ref) and not FULL_SHA.fullmatch(ref):
            errors.append(f"{name}:{number}: sha '{ref}' is not 40 lowercase hex characters")
    return errors


def self_test() -> int:
    """Run the three self-test cases: the bad pin, a short sha, and a correct file."""
    bad = (
        "jobs:\n"
        "  publish:\n"
        "    steps:\n"
        f"      - uses: {BAD_PUBLISH_PIN} # v1.14.3\n"
    )
    short = (
        "jobs:\n"
        "  build:\n"
        "    steps:\n"
        "      - uses: actions/checkout@7245906\n"
    )
    good = (
        "jobs:\n"
        "  build:\n"
        "    steps:\n"
        "      - uses: actions/checkout@v4\n"
        "      - uses: pypa/gh-action-pypi-publish@"
        "7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    failures = []
    got = check_text("bad.yml", bad)
    if len(got) != 1 or "bad.yml:4:" not in got[0]:
        failures.append(f"bad pin not caught at line 4: {got}")
    got = check_text("short.yml", short)
    if len(got) != 1 or "short.yml:4:" not in got[0]:
        failures.append(f"short sha not caught at line 4: {got}")
    got = check_text("good.yml", good)
    if got:
        failures.append(f"correct file flagged: {got}")
    if failures:
        for failure in failures:
            print("check_action_pins self-test FAILED: " + failure, file=sys.stderr)
        return 1
    print("check_action_pins self-test ok: bad pin, short sha, correct file")
    return 0


def main(argv: list[str]) -> int:
    """Check every workflow file in the directory, or run the self-test."""
    if argv[:1] == ["--self-test"]:
        return self_test()
    root = pathlib.Path(__file__).resolve().parent.parent
    directory = pathlib.Path(argv[0]) if argv else root / ".github" / "workflows"
    files = sorted(directory.glob("*.yml")) + sorted(directory.glob("*.yaml"))
    errors = []
    for path in files:
        text = path.read_text(encoding="utf-8")
        errors.extend(check_text(str(path), text))
    if errors:
        for error in errors:
            print("check_action_pins: " + error, file=sys.stderr)
        return 1
    print(f"check_action_pins: {len(files)} workflow files, all action pins ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
