#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust hex results; no reference numbers are hand-entered."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from dataclasses import astuple
from pathlib import Path

import pytest
import ricemath_combustion as api
from ricemath_combustion import _native as native
from ricemath_combustion._errors import ERRORS

REQUIRED = 2
ROOT = Path(__file__).resolve().parents[2]


def require(condition: bool, label: str = "contract mismatch") -> None:
    """Fail a replay or package contract with its identifying label."""
    if not condition:
        pytest.fail(label)


@pytest.fixture(scope="session")
def oracle() -> ct.CDLL:
    """Compile test-only Rust species callbacks, preserving libm bits in both precisions."""
    # fmt: off
    subprocess.check_output([
        "/usr/bin/env", "nice", "-n", "10", "cargo", "build", "--offline", "--locked", "-j2",
    ])
    library = ROOT / "target/debug/libricemath_combustion.rlib"
    # fmt: on
    source = ROOT / "target/python/species.rs"
    source.write_text("""use ricemath_combustion::{Nasa7, Thermo};
macro_rules! export { ($name:ident, $t:ty) => { #[no_mangle] pub extern "C" fn $name(kind: i32, t: $t, data: *const $t) -> $t {
 // SAFETY: the caller owns an initialized 17-scalar array through this call.
 let v = unsafe { std::slice::from_raw_parts(data,17) };
 let sp = Nasa7::new(v[0],v[1],v[2],v[3..10].try_into().unwrap(),v[10..17].try_into().unwrap()).unwrap();
 match kind { 0 => sp.cp_r(t), 1 => sp.h_rt(t), 2 => sp.s_r(t),
 _ => sp.g_rt(t) }.unwrap()
}}; }
export!(eval64, f64); export!(eval32, f32);
""")
    output = source.with_suffix(".so")
    # fmt: off
    command = [
        "env", "nice", "-n", "10", "rustc", str(source), "--edition=2021", "--crate-type=cdylib",
        "--extern=ricemath_combustion=" + str(library), "-o", str(output),
        "-Ldependency=" + str(library.parent / "deps"),
    ]
    # fmt: on
    _, status = os.waitpid(os.posix_spawn("/usr/bin/env", command, os.environ.copy()), 0)
    require(status == 0, "Rust species callback compilation failed")
    return ct.CDLL(str(output))


def species(record: list[float], types: dict, oracle: ct.CDLL) -> object:
    """Keep each caller-owned species and callback alive throughout the C call."""
    evaluate = oracle.eval32 if types["s"] == ct.c_float else oracle.eval64
    evaluate.argtypes, evaluate.restype = [ct.c_int32, types["s"], types["p"]], types["s"]
    data = (types["s"] * len(record))(*record)
    callback = types["f"](lambda _ctx, kind, t: evaluate(kind, t, data))
    return types["t"]._type_(None, record[0], record[2], callback)


def decode(name: str, values: list[float], types: dict, oracle: ct.CDLL) -> dict:
    """Decode the existing Rust numbered-call record into named Python arguments."""
    values = values.copy()

    def take(count: int) -> list[float]:
        result, values[:] = values[:count], values[count:]
        return result

    def listed() -> list[float]:
        return take(int(take(1)[0]))

    arguments = {}
    for key in inspect.signature(getattr(api, name)).parameters:
        if key in {"thermo", "system"}:
            thermo = [species(take(17), types, oracle) for _ in range(int(take(1)[0]))]
            value = thermo
            if key == "system":
                formula, totals = listed(), listed()
                buffers = [(types["t"]._type_ * len(thermo))(*thermo)]
                buffers += [(types["s"] * len(v))(*v) for v in (formula, totals)]
                value = types["y"](*(part for v in buffers for part in (v, len(v))))
        elif key == "options":
            value = types["o"](take(1)[0], int(take(1)[0]))
        elif key in {"a", "n", "reactants", "products", "b", "work"} and not (
            key == "n" and name.startswith("solve_dense")
        ):
            final = key in {"b", "work"} or (
                key == "products" and "flame_temperature_" in name and "loss" not in name
            )
            value = take(len(values)) if final else listed()
        else:
            value = take(1)[0]
            if key in {"n", "elements", "species"}:
                value = int(value)
        arguments[key] = value
    return arguments


def rows() -> list:
    """Select two distinct successful input records per function and precision, plus errors."""
    selected, seen = [], {}
    for line in Path(os.environ["RICEMATH_COMBUSTION_RESULTS"]).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, label, args, result, status, field = line.split("\t")
        name += "_f32" if precision == "f32" else ""
        if name not in api.__all__:
            continue
        seen.setdefault(name, set())
        if status == "0" and (args in seen[name] or len(seen[name]) >= REQUIRED):
            continue
        if status == "0":
            seen[name].add(args)
        selected.append((name, label, args, result, int(status), field))
    require(set(seen) == set(api.__all__))
    require(all(len(inputs) == REQUIRED for inputs in seen.values()))
    return selected


@pytest.mark.parametrize("row", rows())
def test_native_bits(row: tuple, oracle: ct.CDLL, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given Rust inputs, when ctypes calls, then result bits or native diagnostics match."""
    name, label, args, result, status, field = row
    types = native.TYPES["_f32" if name.endswith("_f32") else ""]
    inputs = [struct.unpack(">d", bytes.fromhex(v))[0] for v in args.split(",")]
    arguments = decode(name, inputs, types, oracle)
    if status:
        function_name = "rm_combustion_" + name
        original = getattr(native.LIB, function_name)
        captured = []

        def observe(*args: ct.c_void_p) -> int:
            code = original(*args)
            captured.append((code, ct.cast(args[-1], ct.POINTER(native.DETAIL)).contents))
            return code

        monkeypatch.setattr(native.LIB, function_name, observe)
        with pytest.raises(ERRORS[status]) as caught:
            getattr(api, name)(**arguments)
        error = caught.value
        code, detail = captured[0]
        position = (code >> 8) - 1 if code >> 8 else None
        expected = (code, detail.reason.decode(), position, status, "" if field == "-" else field)
        actual = (error.status, error.reason, error.position, error.kind, error.name)
        require(actual == expected, label)
        return
    value = getattr(api, name)(**arguments)
    values = list(astuple(value)) if hasattr(value, "__dataclass_fields__") else [value]
    if name.startswith("solve_dense"):
        values = arguments["a"] + arguments["b"]
    elif name.startswith("equilibrium_") and not name.startswith("equilibrium_work_len"):
        values += arguments["n"] + arguments["work"]
    # These hex bit patterns come from one run of the Rust core, not the oracle tolerances.
    if types["s"] == ct.c_float and not name.startswith("equilibrium_work_len"):
        values = [struct.unpack("<f", struct.pack("<f", v))[0] for v in values]
    require(",".join(struct.pack(">d", float(v)).hex() for v in values) == result, label)


def test_package_contract() -> None:
    """Given the package, when inspected, then stubs, version and missing-library errors match."""
    tree = ast.parse((ROOT / "python/ricemath_combustion/__init__.pyi").read_text())
    signatures = {
        node.name: [arg.arg for arg in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name, (_, arguments) in native.PROTOTYPES.items():
        function = getattr(native.LIB, "rm_combustion_" + name)
        require(function.argtypes == arguments and function.restype is not None, name)
    for name in api.__all__:
        function = getattr(api, name)
        require(
            function.__doc__ and signatures[name] == list(inspect.signature(function).parameters)
        )
    require(f'version = "{api.__version__}"' in (ROOT / "Cargo.toml").read_text())
    env = os.environ | {"RICEMATH_COMBUSTION_LIB": str(ROOT / "target/nonexistent-library")}
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_combustion"],
        env=env,
        capture_output=True,
        check=False,
    )
    require(result.returncode != 0 and b"LibraryNotFoundError" in result.stderr)
