# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_functions.feature: pyo3 functions against the ctypes layer."""

import array
import ast
import importlib
import inspect
import math
import os
import re
import sys
import threading
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathcombustion._functions import FUNCTIONS

HERE = Path(__file__).resolve().parent
FEATURE = HERE / "features" / "pyo3_functions.feature"
STUBS = HERE.parent / "pyrmathcombustion" / "_native_pyo3.pyi"
SCENARIOS = 6
BUILT = os.environ.get("RICEMATH_COMBUSTION_PYO3") == "1"
# Source modules of the crate that the continuation task still wraps; their names are the only
# expected-missing names of the pyo3 module.
REMAINING = [
    "equilibrium_work_len",
    "mixture_cp_r",
    "mixture_h_r",
    "mixture_s_r",
    "temperature_from_enthalpy",
    "temperature_from_entropy",
    "equilibrium_tp",
    "equilibrium_hp",
    "equilibrium_sp",
    "mixture_u_r",
    "flame_temperature_hp",
    "flame_temperature_uv",
    "explosion_pressure_ratio",
    "flame_temperature_hp_loss",
    "preheat_temperature_hp",
    "cj_detonation",
    "element_totals",
    "stoichiometric_ratio",
    "equivalence_ratio",
    "reaction_h_r",
    "reaction_ln_kp",
    "reaction_s_r",
    "reaction_cp_r",
    "reaction_ln_kc",
    "arrhenius_rate",
    "reverse_rate_constant",
    "rate_of_progress",
    "frozen_gamma",
    "frozen_sound_speed",
    "rocket_frozen",
    "rocket_shifting",
    "equilibrium_condensed_tp",
    "equilibrium_derivatives",
    "equilibrium_ions_tp",
    "equilibrium_newton_tp",
    "equilibrium_newton_hp",
    "equilibrium_newton_sp",
    "equilibrium_sound_speed",
    "reflected_shock",
    "rocket_finite_area",
    "rocket_finite_area_with_options",
]
EXPECTED_MISSING = {name + suffix for name in REMAINING for suffix in ("", "_f32")}
WRAPPED = sorted(set(FUNCTIONS) - EXPECTED_MISSING)
SUFFIXES = ("", "_f32")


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


def parameters(function: Callable[..., object]) -> list[tuple[str, object, object]]:
    """Return the name, kind and default of each parameter."""
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def outcome(function: Callable[..., object], *args: object) -> tuple[object, ...]:
    """Return the value, or the class name, status, message and fields of the raised error."""
    try:
        value = function(*args)
    except (ArithmeticError, ValueError, TypeError, NotImplementedError) as error:
        fields = {k: v for k, v in vars(error).items() if not k.startswith("_")}
        return ("raise", type(error).__name__, str(error), fields)
    if hasattr(value, "__dataclass_fields__"):
        return ("value", type(value).__name__, vars(value))
    return ("value", type(value).__name__, value)


def same(left: tuple[object, ...], right: tuple[object, ...]) -> bool:
    """Compare two outcomes; NaN equals NaN."""
    return repr(left) == repr(right)


def test_every_scenario_has_a_test() -> None:
    """Each scenario of the feature file has the test of the same name in this file."""
    text = FEATURE.read_text(encoding="utf-8")
    names = re.findall(r"^\s*Scenario: (.+)$", text, re.MULTILINE)
    require(len(names) == SCENARIOS, "feature file scenarios")
    for name in names:
        test = "test_" + re.sub(r"\W+", "_", name).strip("_").lower()
        require(callable(globals().get(test)), f"no test for scenario {name!r}")


def test_public_names_and_signatures_match(module: ModuleType) -> None:
    """Scenario: public names and signatures match."""
    require(set(FUNCTIONS) >= EXPECTED_MISSING, "expected-missing names exist in ctypes")
    for name in sorted(FUNCTIONS):
        present = callable(getattr(module, name, None))
        require(present != (name in EXPECTED_MISSING), f"presence of {name}")
        if present:
            got, want = parameters(getattr(module, name)), parameters(FUNCTIONS[name])
            require(got == want, f"signature of {name}: {got} != {want}")


SCALARS = {
    "characteristic_velocity": [
        (1.2, 300.0, 3000.0),
        (0.5, 300.0, 3000.0),
        (1.2, -1.0, 1.0),
    ],
    "thrust_coefficient": [
        (1.2, 0.01, 0.0, 10.0),
        (1.2, 2.0, 0.0, 10.0),
        (1.2, 0.01, -1.0, 1.0),
    ],
    "exhaust_velocity": [(1.2, 300.0, 3000.0, 0.01), (1.2, 300.0, math.nan, 0.01)],
    "area_ratio_from_mach": [(1.4, 2.0), (1.4, 0.0), (math.nan, 2.0)],
    "pressure_ratio_from_mach": [(1.4, 2.0), (1.4, -2.0), (1.0, 2.0)],
    "mach_from_area_ratio": [
        (1.4, 4.0, 1),
        (1.4, 4.0, 0),
        (1.4, 4.0, 2),
        (1.4, 0.5, 1),
    ],
    "normal_shock": [(1.4, 2.0), (1.4, 0.5), (math.inf, 2.0)],
    "mach_from_shock_pressure_ratio": [(1.4, 4.5), (1.4, 0.5), (1.4, math.nan)],
    "falloff_rate_lindemann": [
        (2.0, 4.0, 2.0),
        (1.0, 1.0, 0.0),
        (-1.0, 1.0, 1.0),
        (1.0, 1.0, -1.0),
    ],
    "falloff_rate_troe": [
        (1.5e3, 2.0e6, 40.0, 1000.0, 0.6, 100.0, 2000.0, 5000.0, 1),
        (1.5e3, 2.0e6, 40.0, 1000.0, 0.6, 100.0, 2000.0, 0.0, 0),
        (1.0, 1.0, 1.0, 1000.0, 0.6, 100.0, 2000.0, 0.0, 2),
        (-1.0, 1.0, 1.0, 1000.0, 0.6, 100.0, 2000.0, 0.0, 0),
    ],
    "falloff_rate_sri": [
        (1.5e3, 2.0e6, 40.0, 1000.0, 0.54, 201.0, 1024.0, 1.0, 0.0),
        (2.0, 3.0, 0.0, 1000.0, 0.5, 200.0, 1000.0, 1.0, 0.0),
        (1.0, 1.0, 1.0, 1000.0, 0.5, 200.0, 1000.0, 0.0, 0.0),
        (1.0, 1.0, 1.0, -1.0, 0.5, 200.0, 1000.0, 1.0, 0.0),
    ],
}


def test_f64_and_f32_forms_exist(module: ModuleType) -> None:
    """Scenario: f64 and f32 forms exist."""
    for base in sorted({name.removesuffix("_f32") for name in WRAPPED}):
        for suffix in SUFFIXES:
            require(callable(getattr(module, base + suffix, None)), f"{base}{suffix}")
    for base, cases in SCALARS.items():
        for suffix in SUFFIXES:
            args = cases[0]
            got = outcome(getattr(module, base + suffix), *args)
            want = outcome(FUNCTIONS[base + suffix], *args)
            require(
                got[0] == "value" and same(got, want),
                f"{base}{suffix}: {got} != {want}",
            )
    single = module.characteristic_velocity_f32(1.2, 300.0, 3000.0)
    require(single == float(array.array("f", [single])[0]), "f32 precision")


def test_same_error_class_for_the_same_bad_input(module: ModuleType) -> None:
    """Scenario: same error class for the same bad input."""
    raised = 0
    for base, cases in SCALARS.items():
        for suffix in SUFFIXES:
            for args in cases:
                got = outcome(getattr(module, base + suffix), *args)
                want = outcome(FUNCTIONS[base + suffix], *args)
                require(same(got, want), f"{base}{suffix}{args}: {got} != {want}")
                raised += got[0] == "raise"
    for suffix in SUFFIXES:
        for n, a, b in (
            (2, [1.0, 1.0, 1.0, 1.0], [1.0, 2.0]),
            (0, [], []),
            (2, [1.0, 0.0, 0.0, 1.0], [1.0]),
            (2, [1.0, math.nan, 0.0, 1.0], [1.0, 2.0]),
            (2, [2.0, 1.0, 1.0, 3.0], [1.0, 2.0]),
        ):
            pa, pb, ca, cb = list(a), list(b), list(a), list(b)
            got = outcome(getattr(module, "solve_dense" + suffix), n, pa, pb)
            want = outcome(FUNCTIONS["solve_dense" + suffix], n, ca, cb)
            require(
                same(got, want) and repr((pa, pb)) == repr((ca, cb)),
                f"solve_dense {got}",
            )
            raised += got[0] == "raise"
    require(raised >= 20, f"bad inputs raised {raised}")


def buffers() -> list[tuple[str, Callable[[list[float]], object]]]:
    """Return the slice input kinds of the scenario; numpy only when it is installed."""
    kinds = [
        ("list", list),
        ("array d", lambda v: array.array("d", v)),
        ("array i", lambda v: array.array("i", [int(x) for x in v])),
        ("array f", lambda v: array.array("f", v)),
        ("memoryview", lambda v: memoryview(array.array("d", v))),
        ("bytes memoryview", lambda v: memoryview(bytes(int(x) for x in v))),
        (
            "non-contiguous",
            lambda v: memoryview(array.array("d", [y for x in v for y in (x, 0)]))[::2],
        ),
    ]
    try:
        np = importlib.import_module("numpy")
    except ImportError:
        return kinds
    kinds.append(("numpy", lambda v: np.array(v, dtype=float)))
    kinds.append(
        (
            "numpy strided",
            lambda v: np.array([y for x in v for y in (x, 0)], float)[::2],
        )
    )
    return kinds


def test_slice_inputs_through_the_buffer_protocol(module: ModuleType) -> None:
    """Scenario: slice inputs through the buffer protocol."""
    for kind, make in buffers():
        for suffix in SUFFIXES:
            for n, a, b in ((2, [2.0, 1.0, 1.0, 3.0], [1.0, 2.0]), (0, [], [])):
                pa, pb, ca, cb = make(a), make(b), make(a), make(b)
                got = outcome(getattr(module, "solve_dense" + suffix), n, pa, pb)
                want = outcome(FUNCTIONS["solve_dense" + suffix], n, ca, cb)
                require(same(got, want), f"{kind}{suffix} n={n}: {got} != {want}")
                require(
                    list(pa) == list(ca) and list(pb) == list(cb),
                    f"{kind}{suffix} values",
                )


def test_gil_released_around_pure_math(module: ModuleType) -> None:
    """Scenario: GIL released around pure math."""
    n = 300
    a = [float(n) if i == j else 1.0 for i in range(n) for j in range(n)]
    b = [1.0] * n
    count, started, stop = [0], threading.Event(), threading.Event()

    def counter() -> None:
        started.set()
        while not stop.is_set():
            count[0] += 1

    interval = sys.getswitchinterval()
    sys.setswitchinterval(5.0)
    worker = threading.Thread(target=counter)
    try:
        worker.start()
        started.wait()
        before = count[0]
        module.solve_dense(n, a, b)
        after = count[0]
    finally:
        stop.set()
        worker.join()
        sys.setswitchinterval(interval)
    require(after > before, f"counter did not advance during the call: {before} {after}")


def test_stubs_match_the_module(module: ModuleType) -> None:
    """Scenario: stubs match the module."""
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubs = {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}
    public = sorted(
        name
        for name, value in vars(module).items()
        if not name.startswith("_") and inspect.isbuiltin(value)
    )
    require(sorted(stubs) == public, f"stubs {sorted(stubs)} != module {public}")
    for name in public:
        arguments = stubs[name].args
        defaults = [None] * (len(arguments.args) - len(arguments.defaults)) + arguments.defaults
        stub = [
            (arg.arg, inspect.Parameter.empty if d is None else ast.literal_eval(d))
            for arg, d in zip(arguments.args, defaults, strict=True)
        ]
        live = [
            (p.name, p.default)
            for p in inspect.signature(getattr(module, name)).parameters.values()
        ]
        require(stub == live, f"stub of {name}: {stub} != {live}")
