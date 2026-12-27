"""Checks that each wheel in FOLDER carries LICENSE-MIT, LICENSE-APACHE and NOTICE.

Each file must sit in *.dist-info/licenses/ and equal the root file of the same name,
with line ends made the same (Windows can change them). Standard library only.
"""

import sys
import zipfile
from pathlib import Path

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal_text(data: bytes) -> bytes:
    """Return the bytes with Windows line ends made Unix line ends."""
    return data.replace(b"\r\n", b"\n")


def wheel_faults(wheel_path: Path, root: Path) -> list[str]:
    """List the licence faults of one wheel against the root files."""
    faults = []
    with zipfile.ZipFile(wheel_path) as wheel:
        names = wheel.namelist()
        for name in LICENCE_FILES:
            expected = normal_text((root / name).read_bytes())
            members = [n for n in names if n.endswith(".dist-info/licenses/" + name)]
            if not members:
                faults.append(f"{wheel_path.name}: no *.dist-info/licenses/{name}")
                continue
            if normal_text(wheel.read(members[0])) != expected:
                faults.append(f"{wheel_path.name}: {members[0]} differs from {name}")
    return faults


def main(argv: list[str]) -> int:
    """Check every wheel in FOLDER and return the exit status."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = Path(argv[1])
    root = Path(__file__).resolve().parents[2]
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: ERROR: no .whl file in {folder}", file=sys.stderr)
        return 1
    faults = []
    for wheel in wheels:
        faults.extend(wheel_faults(wheel, root))
    for fault in faults:
        print(f"check_wheel_licences: ERROR: {fault}", file=sys.stderr)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
