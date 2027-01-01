# Copyright (c) 2026 Kevin J. Rice
"""Keep the PyPI readme runnable, with absolute links and no repository work text."""

import ast
import asyncio
import re
import sys
import tomllib
from pathlib import Path

import pyrmathcombustion as api
import pytest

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


def prelude() -> str:
    """Supply the synthetic species described in the page, using the guide API."""
    return """# species setup
import ctypes
import math

import pyrmathcombustion as api
from pyrmathcombustion import _native

TYPES = _native.TYPES[""]  # the record types for binary64


def make_species(cp_r, h0_r, s0_r, t_low=200.0, t_high=6000.0):
    '''Make a species whose heat capacity cp/R does not change with temperature.'''

    def evaluate(_ctx, kind, t):
        h_r = h0_r + cp_r * (t - 298.15)
        s_r = s0_r + cp_r * math.log(t / 298.15)
        return [cp_r, h_r / t, s_r, h_r / t - s_r][kind]

    callback = TYPES["f"](evaluate)
    return TYPES["t"]._type_(None, t_low, t_high, callback), callback


atom, _keep_atom = make_species(2.5, 0.0, 20.0)
pair, _keep_pair = make_species(3.5, -1000.0, 30.0)
thermo = [atom, pair]  # species 0 is one atom X, species 1 is X2
options = TYPES["o"](1e-10, 100)
species_array = (TYPES["t"]._type_ * 2)(*thermo)
formula = (ctypes.c_double * 2)(1.0, 2.0)  # atoms of X in each species
totals = (ctypes.c_double * 1)(2.0)  # moles of atoms of X
system = TYPES["y"](species_array, 2, formula, 2, totals, 1)
"""


def examples() -> list[tuple[str, str, str]]:
    """Return (code, expected, id) for each Python block; expected is the text block after it."""
    blocks = fenced_blocks(README)
    found = []
    for index, (language, body) in enumerate(blocks):
        if language != "python":
            continue
        after = blocks[index + 1] if index + 1 < len(blocks) else ("", "")
        expected = after[1] if after[0] == "text" else ""
        code = prelude() + "\n" + body if body.startswith("# uses species setup") else body
        found.append((code, expected, f"block{index}"))
    return found


EXAMPLES = examples()


def test_readme_examples_found() -> None:
    """Given the readme, when its blocks are read, then each function has an example block."""
    functions = re.findall(r"^### `(\w+)`$", README, re.MULTILINE)
    assert len(functions) == 53
    assert len(EXAMPLES) >= len(functions) + 3
    assert len(EXAMPLES) == sum(lang == "python" for lang, _ in fenced_blocks(README))
    assert all(expected.strip() for code, expected, _ in EXAMPLES if "print(" in code)


@pytest.mark.parametrize(("code", "expected", "label"), EXAMPLES, ids=[e[2] for e in EXAMPLES])
def test_readme_example_output(code: str, expected: str, label: str) -> None:
    """Given a page example, when it runs, then stdout equals the text block after it."""
    returncode, stdout, stderr = asyncio.run(run_python(code, wait_s=30))
    assert returncode == 0, stderr
    assert stdout == expected, label
    assert not stderr


def test_readme_sections() -> None:
    """Given the readme, when read, then the title and the sections are in the planned order."""
    lines = README.splitlines()
    assert lines[0] == "# pyrmathcombustion"
    assert lines[2].startswith("**Languages:**")
    assert "pip install pyrmathcombustion" in README
    sections = [line[3:] for line in lines if line.startswith("## ")]
    assert sections == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Numbers with an uncertainty",
        "Help",
    ]
    assert README.rstrip().endswith("<!-- user-page -->")
    assert "https://crates.io/crates/ricemath-combustion" in README
    assert "MIT OR Apache-2.0" in README


def test_readme_function_sections() -> None:
    """Given the package, when its functions are listed, then each has a full section."""
    parts = re.split(r"^### `", README, flags=re.MULTILINE)[1:]
    sections = {part.split("`", 1)[0]: part for part in parts}
    names = [n for n in vars(api)["__all__"] if not n.endswith("_f32")]
    assert names
    for name in names:
        part = sections[name]
        for label in (
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ):
            assert f"**{label}:**" in part, (name, label)
        assert f"{name}_f32" in part, name


def test_pyproject_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the project URLs exist."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert re.search(r'^readme = "README\.md"$', text, re.MULTILINE)
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= DESCRIPTION_LIMIT
    urls = project["urls"]
    base = "https://github.com/ricemath/ricemath-combustion"
    assert {
        key: urls[key] for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog")
    } == {
        "Homepage": base,
        "Documentation": f"{base}/blob/main/docs/python.md",
        "Repository": base,
        "Issues": f"{base}/issues",
        "Changelog": f"{base}/blob/main/CHANGELOG.md",
    }
    assert "combustion" in project["keywords"]
    assert "Intended Audience :: Science/Research" in project["classifiers"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    assert all(url.startswith("https://") for url in urls.values())


def test_readme_links_absolute() -> None:
    """Given the readme, when links are read, then each is absolute or inside the page."""
    prose = re.sub(r"^```.*?^```$", "", README, flags=re.MULTILINE | re.DOTALL)
    links = re.findall(r"\]\(([^)\s]+)\)", prose)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", prose, re.MULTILINE)
    assert links
    for link in links:
        assert link.startswith(("https://", "#")), link


def test_readme_no_work_text() -> None:
    """Given the readme, when searched, then no repository work text occurs."""
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README, text


def test_readme_keeps_setup_details_in_guide() -> None:
    """Given the user page, when read, then setup internals stay in the linked guide."""
    for term in ("ctypes", "pyo3", "_native", "library search"):
        assert term not in README, term
    assert "docs/python.md#api" in README


def test_readme_f32_result_types() -> None:
    """Given paired functions, when documented, then both forms have the same result type."""
    for part in re.split(r"^### `", README, flags=re.MULTILINE)[1:]:
        result_type = re.search(r"\*\*Result:\*\* (?:nothing \()?`(\w+)`", part)
        assert result_type is not None
        result_type = result_type.group(1)
        assert re.search(rf"returns (?:a |an )?`{result_type}`", part) or (
            result_type == "None" and "returns `None`" in part
        ), part.splitlines()[0]


def test_readme_signatures_match_stubs() -> None:
    """Given the stubs, when page signatures are read, then names, types and order match."""
    tree = ast.parse((PYTHON / "pyrmathcombustion/__init__.pyi").read_text())
    aliases = {
        "T": "Sequence[object]",
        "V": "MutableSequence[float]",
        "O": "object",
        "F": "float",
        "R": "float",
    }
    # The page shows the plain float call; Number types describes the additional inputs.
    real_alias = next(
        node.value
        for node in tree.body
        if isinstance(node, ast.AnnAssign)
        and isinstance(node.target, ast.Name)
        and node.target.id == "R"
    )
    assert real_alias is not None
    assert ast.unparse(real_alias) == "float | int | Fraction | _Float32"
    documented = re.findall(r"\*\*Call:\*\* `([^`]+)`", README)
    signatures = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            assert all(arg.annotation is not None for arg in node.args.args)
            assert node.returns is not None
            args = ", ".join(
                f"{arg.arg}: {aliases.get(annotation, annotation)}"
                for arg in node.args.args
                for argument_type in (arg.annotation,)
                if argument_type is not None
                for annotation in (ast.unparse(argument_type),)
            )
            result = ast.unparse(node.returns)
            # The plain overload comes first in the stub; later overloads are for uncertain numbers.
            signatures.setdefault(
                node.name, f"{node.name}({args}) -> {aliases.get(result, result)}"
            )
    for signature in documented:
        name = signature.split("(", 1)[0]
        assert signature == signatures[name]
    assert len(documented) * 2 == len(signatures)
