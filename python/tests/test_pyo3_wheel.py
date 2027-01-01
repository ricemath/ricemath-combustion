# Copyright (c) 2026 Kevin J. Rice
"""The maturin wheel: module selection, fallback, wheel contents, workflow and docs.

The scenarios of `features/pyo3_wheel.feature`. The tests of the installed wheel run in the wheel
step of `tools/gate.sh` (`RICEMATH_COMBUSTION_WHEEL` names the wheel); elsewhere they skip.
"""

import asyncio
import os
import re
import struct
import sys
import sysconfig
import tomllib
import zipfile
from pathlib import Path

import pyrmathcombustion as api
import pytest
from pyrmathcombustion._functions import FUNCTIONS
from test_readme import run_python

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
WHEEL = os.environ.get("RICEMATH_COMBUSTION_WHEEL")
PYO3 = "pyrmathcombustion._native_pyo3"
CTYPES = "pyrmathcombustion._native"
FALLBACK = f"""
import struct
import sys
import sysconfig
sys.modules[{PYO3!r}] = None
import pyrmathcombustion as p
print(p.BACKEND)
print(sorted(set(p.SOURCES.values())))
print(sorted(p.__all__) == sorted({sorted(FUNCTIONS)!r}))
"""


def require(condition: object, label: str) -> None:
    """Fail the scenario with its label."""
    if not condition:
        pytest.fail(label)


def installed() -> Path:
    """Return the installed wheel, or skip outside the wheel step of the gate."""
    if not WHEEL:
        pytest.skip("the wheel step of tools/gate.sh builds, installs and tests the wheel")
    return Path(WHEEL)


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Scenario 'installed wheel uses the pyo3 module'."""
    installed()
    require(api.BACKEND == PYO3, f"backend {api.BACKEND}")
    require(not Path(api.__file__).is_relative_to(ROOT / "python"), f"loaded from {api.__file__}")
    compiled = sys.modules[PYO3]
    assert compiled.__file__ is not None
    compiled_path = Path(compiled.__file__)
    require(compiled_path.name.startswith("_native_pyo3."), compiled.__file__)
    sites = {Path(sysconfig.get_path(key)).resolve() for key in ("platlib", "purelib")}
    require(
        any(compiled_path.resolve().is_relative_to(site) for site in sites),
        f"compiled module is outside site-packages: {compiled.__file__}",
    )
    public = api.pressure_ratio_from_mach(1.4, 2.0)
    native = compiled.pressure_ratio_from_mach(1.4, 2.0)
    require(struct.pack("d", public) == struct.pack("d", native), "plain backend bits differ")
    require(PYO3 in api.SOURCES.values(), "no function comes from the pyo3 module")


def test_fallback_to_the_ctypes_layer() -> None:
    """Scenario 'fallback to the ctypes layer': no `_native_pyo3`, the same public names."""
    returncode, stdout, stderr = asyncio.run(run_python(FALLBACK, cwd=ROOT, wait_s=50))
    require(returncode == 0, stderr)
    output = stdout.splitlines()
    require(output == [CTYPES, repr([CTYPES]), "True"], f"fallback output {output}")


def test_public_names_are_the_same() -> None:
    """Given the package, then each public function name exists, whatever the backend."""
    require(
        sorted(vars(api)["__all__"]) == sorted(FUNCTIONS),
        "public names differ from the ctypes layer",
    )
    for name in FUNCTIONS:
        require(callable(getattr(api, name)), name)


def test_pyo3_errors_are_the_public_error_classes() -> None:
    """Given the pyo3 module, then its errors are instances of the public classes of that name."""
    installed()
    compiled = sys.modules[PYO3]
    require(sorted(compiled.RAISES) == sorted(compiled.ERRORS), "RAISES status numbers")
    for kind, cls in compiled.RAISES.items():
        public = vars(api)["errors"].ERRORS[kind]
        require(issubclass(cls, public) and cls.__name__ == public.__name__, cls.__name__)
        require(issubclass(cls, compiled.ERRORS[kind]), cls.__name__)
        require(issubclass(cls, api.CombustionError), cls.__name__)
        # The table of the compiled module itself stays unchanged.
        require(getattr(compiled, cls.__name__) is compiled.ERRORS[kind], cls.__name__)


def test_pyproject_uses_maturin() -> None:
    """Scenario 'wheel contents', part 1: the build backend and the maturin table."""
    data = tomllib.loads((ROOT / "python/pyproject.toml").read_text())
    require(data["build-system"]["build-backend"] == "maturin", "backend")
    maturin = data["tool"]["maturin"]
    require(maturin["bindings"] == "pyo3", "bindings")
    require(maturin["module-name"] == PYO3, "module-name")
    cargo = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text())
    features = cargo["features"]
    require(features["default"] == ["abi3"], "abi3 is not the default feature")
    require(features["abi3"] == ["pyo3/abi3-py311"], "pyo3 is not abi3")
    require("free-threaded" in features, "no free-threaded feature")


def test_wheel_contents() -> None:
    """Scenario 'wheel contents', part 2: the pyo3 module and the ctypes layer files."""
    wheel = installed()
    require(re.fullmatch(r"pyrmathcombustion-0\.1\.2-cp311-abi3-.+\.whl", wheel.name), wheel.name)
    names = zipfile.ZipFile(wheel).namelist()
    needed = [
        "pyrmathcombustion/__init__.py",
        "pyrmathcombustion/_native.py",
        "pyrmathcombustion/_functions.py",
        "pyrmathcombustion/_errors.py",
        "pyrmathcombustion/py.typed",
    ]
    for name in needed:
        require(name in names, f"wheel has no {name}")
    require(any(n.startswith("pyrmathcombustion/_native_pyo3.") for n in names), "no pyo3 module")
    library = "pyrmathcombustion/_lib/libricemath_combustion_capi"
    require(any(n.startswith(library) for n in names), "no C library")


def test_workflow_builds_and_publishes_on_py_tags() -> None:
    """Scenario 'workflow builds and publishes on py-v tags'."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text()
    # The platform template builds with the maturin module, not with maturin-action.
    require("maturin build --release --locked" in text, "no maturin build")
    require("cibuildwheel" not in text, "cibuildwheel is still in use")
    platforms = [
        "ubuntu-24.04",
        "ubuntu-24.04-arm",
        "macos-15-intel",
        "macos-15",
        "windows-2025",
        "windows-11-arm",
    ]
    for platform in platforms:
        require(f"os: {platform}," in text, f"no wheel runner {platform}")
    require("secrets." not in text, "the workflow references a secret")
    require('tags: ["py-v*"]' in text, "the trigger is not py-v* tags")
    require("replay_installed.py" in text, "no replay of this library")
    require("catalog" not in text, "a step names the pilot feature catalog")
    require("  publish:" in text, "no publish job")
    require("pypa/gh-action-pypi-publish@" in text, "no trusted publisher action")
    require("url: https://pypi.org/p/pyrmathcombustion" in text, "no pypi environment url")
    for use in re.findall(r"uses: (\S+)", text):
        require(re.fullmatch(r"[\w.-]+/[\w.-]+@[0-9a-f]{40}", use), f"unpinned action {use}")


def test_docs_describe_the_compiled_module() -> None:
    """Scenario 'docs describe the compiled module'."""
    text = " ".join((ROOT / "docs/python.md").read_text().split())
    require("pyrmathcombustion._native_pyo3" in text, "no module name")
    require("the wheel uses the compiled pyo3 module" in text.lower(), "no wheel statement")
    require("call overhead" in text.lower(), "no call-overhead note")
