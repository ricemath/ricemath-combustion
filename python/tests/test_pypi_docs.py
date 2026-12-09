# Copyright (c) 2026 Kevin J. Rice
"""Keep the documents that the PyPI sidebar links to complete and runnable."""

import asyncio
import re
import sys
import tomllib
from pathlib import Path

import pytest
from test_readme import fenced_blocks

PYTHON = Path(__file__).resolve().parents[1]
DOCS = PYTHON.parent / "docs"
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-combustion/blob/main/"


def read(name: str) -> str:
    """Return the text of one document."""
    return (DOCS / name).read_text(encoding="utf-8")


def python_blocks() -> list:
    """Return each runnable Python block of the install guide and the notes."""
    return [
        pytest.param(body, id=f"{name}-{index}")
        for name in ("python-install.md", "python-notes.md")
        for index, (language, body) in enumerate(fenced_blocks(read(name)))
        if language == "python" and body.splitlines()[0] != "# not run"
    ]


@pytest.mark.parametrize("name", NAMES)
def test_document_text(name: str) -> None:
    """Given a document, when read, then title and links are good and no work text occurs."""
    text = read(name)
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)\s]+)\)", text):
        if not link.startswith(("https://", "#")):
            assert (DOCS / link.split("#")[0]).is_file(), link
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in text, banned


def test_install_guide_content() -> None:
    """Given the install guide, when read, then it has the commands that the gate uses."""
    text = read("python-install.md")
    gate = (PYTHON.parent / "tools/gate.sh").read_text(encoding="utf-8")
    assert "maturin build --release --offline --locked" in text
    assert "maturin build --quiet --release --offline --locked" in gate
    for part in (
        "pip install pyrmathcombustion",
        "3.11",
        "source .venv/bin/activate",
        r".venv\Scripts\Activate.ps1",
        "RICEMATH_COMBUSTION_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathcombustion",
    ):
        assert part in text, part


def test_wheel_table_lists_each_runner() -> None:
    """Given the wheel notes, when read, then each runner of the workflow has a table row."""
    workflow = (PYTHON.parent / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    found = re.search(r"^\s*os: \[([^\]]+)\]$", workflow, re.MULTILINE)
    assert found
    rows = [line for line in read("python-wheels.md").splitlines() if line.startswith("|")]
    for runner in found.group(1).split(", "):
        assert sum(f"`{runner}`" in row for row in rows) == 1, runner


def test_project_urls_and_readme_links() -> None:
    """Given pyproject.toml and the readme, when read, then they link the documents."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(text)["project"]["urls"]
    readme = (PYTHON / "README.md").read_text(encoding="utf-8")
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        assert urls[key] == f"{BASE}docs/{name}"
        assert urls[key] in readme
    assert urls["Changelog"] == f"{BASE}CHANGELOG.md"
    assert all(url.startswith("https://") for url in urls.values())


async def run_python(code: str) -> tuple[int | None, str, str]:
    """Run code with this interpreter; return the exit code, stdout and stderr."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        code,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        out, err = await asyncio.wait_for(process.communicate(), timeout=10)
    finally:
        if process.returncode is None:
            process.kill()
            await process.wait()
    return process.returncode, out.decode(), err.decode()


@pytest.mark.parametrize("code", python_blocks())
def test_python_block_runs(code: str) -> None:
    """Given a Python block, when it runs, then it ends without an error."""
    returncode, _, stderr = asyncio.run(run_python(code))
    assert returncode == 0, stderr
