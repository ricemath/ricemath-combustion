# Copyright (c) 2026 Kevin J. Rice
"""Keep the PyPI readme runnable, with absolute links and no repository work text."""

import asyncio
import re
import sys
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
DESCRIPTION_LIMIT = 120


def fenced_blocks(text: str) -> list[tuple[str, str]]:
    """Return (language, body) for each fenced block, in document order."""
    return re.findall(r"^```(\w*)\n(.*?)^```$", text, re.MULTILINE | re.DOTALL)


async def run_python(
    code: str, *, cwd: Path | None = None, wait_s: float = 10
) -> tuple[int | None, str, str]:
    """Run code with this interpreter; return the exit code, stdout and stderr."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        code,
        cwd=cwd,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        out, err = await asyncio.wait_for(process.communicate(), timeout=wait_s)
    finally:
        if process.returncode is None:
            process.kill()
            await process.wait()
    return process.returncode, out.decode(), err.decode()


def test_readme_example_output() -> None:
    """Given the readme, when its first Python block runs, then stdout equals the text block."""
    blocks = fenced_blocks(README)
    languages = [language for language, _ in blocks]
    first = languages.index("python")
    code = blocks[first][1]
    expected = next(body for language, body in blocks[first + 1 :] if language == "text")
    returncode, stdout, stderr = asyncio.run(run_python(code))
    assert returncode == 0, stderr
    assert expected.strip()
    assert stdout == expected
    assert not stderr


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and the required sections are in order."""
    assert README.splitlines()[0] == "# pyrmathcombustion"
    assert "pip install pyrmathcombustion" in README
    sections = [line[3:] for line in README.splitlines() if line.startswith("## ")]
    assert sections == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "https://crates.io/crates/ricemath-combustion" in README
    assert "MIT OR Apache-2.0" in README


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the project URLs exist."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', text, re.MULTILINE)
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= DESCRIPTION_LIMIT
    urls = project["urls"]
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(urls)
    assert all(url.startswith("https://") for url in urls.values())


def test_readme_links_absolute() -> None:
    """Given the readme, when its links are read, then each starts with https://."""
    links = re.findall(r"\]\(([^)\s]+)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert links
    for link in links:
        assert link.startswith("https://"), link


def test_readme_no_work_text() -> None:
    """Given the readme, when searched, then no repository work text occurs."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README, text
