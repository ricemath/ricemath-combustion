# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of tests/features/pyo3_errors.feature: the pyo3 module and its exception classes."""

import importlib
import json
import os
import re
import subprocess
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathcombustion import _native as native
from pyrmathcombustion._errors import ERRORS

ROOT = Path(__file__).resolve().parents[2]
FEATURE = Path(__file__).resolve().parent / "features" / "pyo3_errors.feature"
PYO3 = ROOT / "python" / "pyo3"
# The pyo3 step of tools/gate.sh sets this after it builds the module into the test environment.
SCENARIOS = 4
FIELDS = ("expected", "found", "index", "expected_value", "found_value")
BUILT = os.environ.get("RICEMATH_COMBUSTION_PYO3") == "1"


def require(condition: object, label: str = "contract mismatch") -> None:
    """Fail a scenario with its identifying label."""
    if not condition:
        pytest.fail(label)


@pytest.fixture
def module() -> ModuleType:
    """Import the compiled module; skip only outside the pyo3 step of the gate."""
    if not BUILT:
        pytest.skip("the pyo3 step of tools/gate.sh builds and tests the module")
    return importlib.import_module("pyrmathcombustion._native_pyo3")


def test_every_scenario_has_a_test() -> None:
    """Each scenario of the feature file has the test of the same name in this file."""
    text = FEATURE.read_text(encoding="utf-8")
    names = re.findall(r"^\s*Scenario: (.+)$", text, re.MULTILINE)
    require(len(names) == SCENARIOS, "feature file scenarios")
    for name in names:
        test = "test_" + re.sub(r"\W+", "_", name).strip("_")
        require(callable(globals().get(test)), f"no test for scenario {name!r}")


def test_pyo3_package_is_outside_the_root_workspace() -> None:
    """Scenario: pyo3 package is outside the root workspace."""
    result = subprocess.run(
        ["/usr/bin/env", "cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    metadata = json.loads(result.stdout)
    manifests = sorted(
        Path(package["manifest_path"]).relative_to(ROOT).as_posix()
        for package in metadata["packages"]
        if package["id"] in metadata["workspace_members"]
    )
    require(manifests == ["Cargo.toml", "capi/Cargo.toml", "wasm/Cargo.toml"], str(manifests))


def test_compiled_module_imports(module: ModuleType) -> None:
    """Scenario: compiled module imports."""
    require(module.__name__ == "pyrmathcombustion._native_pyo3", module.__name__)


def present_fields(error: Exception) -> dict[str, object]:
    """Return the instance fields of an error."""
    return dict(vars(error))


def test_exception_classes_match_the_ctypes_layer(module: ModuleType) -> None:
    """Scenario: exception classes match the ctypes layer."""
    pyo3_errors = module.ERRORS
    require(sorted(pyo3_errors) == sorted(ERRORS), "status numbers")
    detail_type = type(native.TYPES[""]["detail"]())
    for status, ctypes_class in ERRORS.items():
        pyo3_class = getattr(module, ctypes_class.__name__)
        require(pyo3_errors[status] is pyo3_class, f"status {status}")
        require(module.class_name(status) == ctypes_class.__name__, f"mapping {status}")
        bases = [base.__name__ for base in pyo3_class.__bases__]
        require(bases == [base.__name__ for base in ctypes_class.__bases__], f"bases {bases}")
        require(pyo3_class.__bases__[0] is module.CombustionError, "CombustionError base")
        for code, numeric in ((status | (3 << 8), {}), (status, {"index": 7, "found": 2})):
            detail = detail_type(code=code, field=b"t", reason=b"bad")
            for bit, field in enumerate(FIELDS):
                if field in numeric:
                    detail.set |= 1 << bit
                    setattr(detail, field, numeric[field])
            ctypes_error = ctypes_class(code, detail)
            pyo3_error = pyo3_class(code, ctypes_error.kind_name, "t", "bad", **numeric)
            require(present_fields(pyo3_error) == present_fields(ctypes_error), f"fields {code}")
            require(str(pyo3_error) == str(ctypes_error), f"message {code}")
    for status in (0, 9, 255):
        require(module.class_name(status) == ERRORS.get(status, ERRORS[8]).__name__, "fallback")


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Scenario: no unsafe and no numpy crate."""
    lib = (PYO3 / "src" / "lib.rs").read_text(encoding="utf-8").splitlines()
    require("#![forbid(unsafe_code)]" in lib, "lib.rs needs #![forbid(unsafe_code)]")
    for name in ("Cargo.toml", "Cargo.lock"):
        text = (PYO3 / name).read_text(encoding="utf-8")
        require(not re.search(r"\bnumpy\b", text), f"{name} names numpy")
