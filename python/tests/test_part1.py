#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust hex results; no reference numbers are hand-entered."""

import ast
import ctypes as ct
import inspect
import json
import os
import struct
import subprocess
import sys
from dataclasses import astuple
from pathlib import Path

import pyrmathcombustion as api
import pytest
from pyrmathcombustion import _native as native
from pyrmathcombustion._errors import ERRORS

REQUIRED = 2
ROOT = Path(__file__).resolve().parents[2]


def require(condition: object, label: str = "contract mismatch") -> None:
    """Fail a replay or package contract with its identifying label."""
    if not condition:
        pytest.fail(label)


@pytest.fixture(scope="session")
def oracle() -> ct.CDLL:
    """Compile test-only Rust species callbacks, preserving libm bits in both precisions."""
    # Use release code for the evaluator as well as the C library: the thread replay
    # exercises it many times within its runtime bound.
    # fmt: off
    build = subprocess.check_output([
        "/usr/bin/env", "nice", "-n", "10", "cargo", "build", "--offline", "--locked", "-j2",
        "--release", "--message-format=json",
    ])
    libraries = {item["target"]["name"]: path for item in map(json.loads, build.splitlines())
                 if item.get("reason") == "compiler-artifact" for path in item["filenames"]
                 if path.endswith(".rlib")}
    # fmt: on
    library = libraries["ricemath_combustion"]
    source = ROOT / "target/python/species.rs"
    source.write_text("""use ricemath_combustion::{Nasa7, Thermo};
macro_rules! export { ($name:ident, $t:ty) => {
#[no_mangle]
pub extern "C" fn $name(kind: i32, t: $t, lo: $t, mid: $t, hi: $t,
 a: $t,b: $t,c: $t,d: $t,e: $t,f: $t,g: $t,
 h: $t,i: $t,j: $t,k: $t,l: $t,m: $t,n: $t) -> $t {
 let sp = Nasa7::new(lo,mid,hi,[a,b,c,d,e,f,g],[h,i,j,k,l,m,n]).unwrap();
 match kind { 0 => sp.cp_r(t), 1 => sp.h_rt(t), 2 => sp.s_r(t),
 _ => sp.g_rt(t) }.unwrap()
}}; }
export!(eval64, f64); export!(eval32, f32);
""")
    output = source.with_suffix(".so")
    # fmt: off
    command = [
        "env", "nice", "-n", "10", "rustc", str(source), "--edition=2021", "--crate-type=cdylib",
        "-O", "--extern=ricemath_combustion=" + library, "-o", str(output),
        "-Ldependency=" + str(Path(library).parent),
        "-Ldependency=" + str(Path(libraries["libm"]).parent),
        "-Ldependency=" + str(Path(libraries["ricemath_core"]).parent),
    ]
    # fmt: on
    _, status = os.waitpid(os.posix_spawn("/usr/bin/env", command, os.environ.copy()), 0)
    if status:
        pytest.fail("Rust species callback compilation failed")
    return ct.CDLL(str(output))


def species(record: list[float], types: dict, oracle: ct.CDLL) -> object:
    """Keep each caller-owned species and callback alive throughout the C call."""
    evaluate = oracle.eval32 if types["s"] == ct.c_float else oracle.eval64
    evaluate.argtypes, evaluate.restype = [ct.c_int32] + [types["s"]] * 18, types["s"]
    callback = types["f"](lambda _ctx, kind, t: evaluate(kind, t, *record))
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
    """Replay all scoped Rust records, including errors and distinct valid inputs."""
    records = [
        line.split("\t")[1:]
        for line in Path(os.environ["RICEMATH_COMBUSTION_RESULTS"]).read_text().splitlines()
        if line.startswith("R\t")
    ]
    rows = [
        (name + ("_f32" if p == "f32" else ""), label, args, result, int(status), field)
        for p, name, label, args, result, status, field in records
    ]
    names = tuple(native.PROTOTYPES)[:34]
    scoped = [row for row in rows if row[0] in names]
    for name in names:
        require(len({row[2] for row in scoped if row[0] == name and row[4] == 0}) >= REQUIRED)
    return scoped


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
    tree = ast.parse((ROOT / "python/pyrmathcombustion/__init__.pyi").read_text())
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
            function.__doc__ and signatures[name] == list(inspect.signature(function).parameters),
            name,
        )
    require(f'version = "{api.__version__}"' in (ROOT / "Cargo.toml").read_text())
    env = os.environ | {"RICEMATH_COMBUSTION_LIB": str(ROOT / "target/nonexistent-library")}
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathcombustion"],
        env=env,
        capture_output=True,
        check=False,
    )
    require(result.returncode != 0 and b"LibraryNotFoundError" in result.stderr)
