# Copyright (c) 2026 Kevin J. Rice
"""Keep the executable example and public API table synchronized with the guides."""

import subprocess
import sys
from pathlib import Path

import ricemath_combustion as api

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Read the nonempty text block after the exact example output marker."""
    marker = f"<!-- expected output of {example} -->"
    _, following = document.split(marker, 1)
    _, block = following.split("```text\n", 1)
    text, _ = block.split("```", 1)
    assert text.strip()
    return text


def test_example_output() -> None:
    """Given the example, when run, then stdout equals both Python and C guide blocks."""
    document = (ROOT / "docs/python.md").read_text()
    expected = output_block(document, "python/examples/example.py")
    result = subprocess.run(  # Execute only the repository example using this interpreter.
        [sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert not result.stderr
    assert expected == output_block(
        (ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c"
    )


def test_api_table_and_sections() -> None:
    """Given the Python guide, when read, then all exports and required sections exist."""
    document = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    table = [line.split("|") for line in document.splitlines() if line.startswith("| `")]
    names = {cells[1].strip().strip("`") for cells in table}
    assert set(api.__all__) <= names
    for cells in table:
        name = cells[1].strip().strip("`")
        if name in api.__all__:
            assert cells[2].strip() == f"`rm_combustion_{name}`"
            assert cells[3].strip()
