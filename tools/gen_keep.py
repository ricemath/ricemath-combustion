"""Generate python/pyo3/src/keep.rs: one pointer to every exported C function (--check compares)."""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADERS = (
    "capi/include/ricemath_combustion.h",
    "capi/include/ricemath_combustion_uncertain.h",
)
OUTPUT = "python/pyo3/src/keep.rs"
RUSTFMT_WIDTH = 100
DECLARATION = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_combustion_\w+)\(", re.MULTILINE)


def exported(root: pathlib.Path) -> list[str]:
    """Return the sorted names of the C functions that the headers declare."""
    names: set[str] = set()
    for header in HEADERS:
        text = (root / header).read_text(encoding="utf-8")
        names.update(
            m.group(1)
            for m in DECLARATION.finditer(text)
            if not text.startswith("typedef", m.start())
        )
    return sorted(names)


def render(names: list[str]) -> str:
    """Return the text of keep.rs for these names."""
    lines = [
        "//! Pointers to every exported C function of the capi crate.",
        "//!",
        "//! The linker keeps the exports in the module file when something refers to them, so",
        "//! the source package works with no built C library. Made by `tools/gen_keep.py`.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer for each exported C function.",
        "#[used]",
        f"pub static KEEP: [AtomicPtr<()>; {len(names)}] = [",
    ]
    for name in names:
        line = f"    AtomicPtr::new(ricemath_combustion_capi::{name} as *mut ()),"
        if len(line) > RUSTFMT_WIDTH:
            # The same wrapping as rustfmt, so that `cargo fmt --check` accepts the file.
            inner = f"        ricemath_combustion_capi::{name} as *mut (),"
            if len(inner) > RUSTFMT_WIDTH:
                inner = f"        ricemath_combustion_capi::{name}\n            as *mut (),"
            line = f"    AtomicPtr::new(\n{inner}\n    ),"
        lines.append(line)
    lines.append("];")
    return "\n".join(lines) + "\n"


def main(argv: list[str]) -> int:
    """Write keep.rs, or with --check compare it with the headers."""
    root = pathlib.Path(argv[argv.index("--root") + 1]) if "--root" in argv else ROOT
    text = render(exported(root))
    path = root / OUTPUT
    if "--check" in argv:
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            sys.stderr.write(f"{OUTPUT} is out of date: run tools/gen_keep.py\n")
            return 1
        return 0
    path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
