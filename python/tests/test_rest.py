# Copyright (c) 2026 Kevin J. Rice
"""Replay the reference files of tests/data for the ten functions added last, and bad inputs."""

import ctypes as ct
import math
import sys
from pathlib import Path
from typing import Any

import pyrmathcombustion as api
import pytest
from pyrmathcombustion import _native as native

ROOT = Path(__file__).resolve().parents[2]
TYPES = native.TYPES[""]
EPS = sys.float_info.epsilon


def numbers(text: str) -> list[float]:
    """Split a comma list of numbers."""
    return [float(v) for v in text.split(",")]


KEEP: list[object] = []


def nasa7(mid: float, low: list[float], high: list[float]) -> object:
    """Return the callback of a NASA 7-term species: kind 0 cp/R, 1 h/RT, 2 s/R, 3 g/RT."""

    def evaluate(_ctx: object, kind: int, t: float) -> float:
        a = low if t < mid else high
        cp = a[0] + t * (a[1] + t * (a[2] + t * (a[3] + t * a[4])))
        h = a[0] + t * (a[1] / 2 + t * (a[2] / 3 + t * (a[3] / 4 + t * a[4] / 5))) + a[5] / t
        s = a[0] * math.log(t) + t * (a[1] + t * (a[2] / 2 + t * (a[3] / 3 + t * a[4] / 4))) + a[6]
        return (cp, h, s, h - s)[kind]

    callback = TYPES["f"](evaluate)
    KEEP.append(callback)
    return callback


def species_table() -> dict[str, list[str]]:
    """Read the synthetic species of tests/fixtures."""
    lines = (ROOT / "tests/fixtures/species.tsv").read_text().splitlines()
    return {f[0]: f for f in (line.split("\t") for line in lines if not line.startswith("#"))}


def system_of(names: list[str], elements: list[str], totals: list[float]) -> tuple:
    """Build a C System over the species; return it, its arrays, the molar masses, the count."""
    table = species_table()
    records, masses, atoms = [], [], []
    for name in names:
        f = table[name]
        low, high = f[5].split("|")
        lo, mid, hi = numbers(f[4])
        records.append(TYPES["t"]._type_(None, lo, hi, nasa7(mid, numbers(low), numbers(high))))
        masses.append(float(f[3]))
        atoms.append({k: float(v) for k, v in (p.split(":") for p in f[2].split(","))})
    formula = [a.get(e, 0.0) for e in elements for a in atoms]
    array = (TYPES["t"]._type_ * len(records))(*records)
    f_arr = (ct.c_double * len(formula))(*formula)
    b_arr = (ct.c_double * len(totals))(*totals)
    system = TYPES["y"](array, len(records), f_arr, len(formula), b_arr, len(totals))
    return system, (array, f_arr, b_arr), masses, len(records)


def rows(name: str) -> list[list[str]]:
    """Read the data rows of a tests/data file."""
    lines = (ROOT / "tests/data" / name).read_text().splitlines()
    return [line.split("\t") for line in lines if not line.startswith("#")][1:]


def inputs_of(field: str) -> dict[str, str]:
    """Split the `key=value;...` input field."""
    return dict(part.split("=", 1) for part in field.split(";"))


def test_reflected_shock_matches_reference() -> None:
    """Given the reference rows, when called, then each value is within 32 eps of the scale."""
    count = 0
    for row in rows("reflected_shock.tsv"):
        got: Any = api.reflected_shock(float(row[1]), float(row[2]))
        values = [got.mach, got.p_ratio, got.rho_ratio, got.t_ratio]
        for value, want, scale in zip(values, numbers(row[3]), numbers(row[4]), strict=True):
            assert abs(value - want) <= 32 * EPS * scale
        count += 1
    assert count >= 40


def test_reflected_shock_f32_runs() -> None:
    """Given a valid state, when called in f32, then the shock is finite."""
    shock: Any = api.reflected_shock_f32(1.4, 2.0)
    assert shock.p_ratio > 1.0


def run_system(row: list[str]) -> tuple:
    """Make the System for the input field of a row of the multi-species files."""
    fields = inputs_of(row[3])
    names = fields["species"].split(",")
    return fields, names, system_of(names, fields["elements"].split(","), numbers(fields["b"]))


def test_newton_matches_reference() -> None:
    """Given the newton rows, when solved, then each value is within the row bound."""
    count = 0
    for row in rows("equilibrium_newton.tsv"):
        fields, names, (system, keep, _, species) = run_system(row)
        n, work = [0.0] * species, [0.0] * 4000
        options = TYPES["o"](1e-12, 100)
        p = float(fields["p_ratio"])
        if row[0] == "equilibrium_newton_tp":
            out: Any = api.equilibrium_newton_tp(system, float(fields["t"]), p, options, n, work)
        elif row[0] == "equilibrium_newton_hp":
            start = float(fields["t_start"])
            out: Any = api.equilibrium_newton_hp(
                system, float(fields["h_r"]), p, start, options, n, work
            )
        else:
            start = float(fields["t_start"])
            out: Any = api.equilibrium_newton_sp(
                system, float(fields["s_r"]), p, start, options, n, work
            )
        if row[4].startswith("n:"):
            got = n[names.index(row[4][2:])]
        elif row[4] == "n_total":
            got = out.n_total
        elif row[4] == "t":
            got = out.t
        else:
            continue
        assert abs(got - float(row[6])) <= float(row[9]) * float(row[10]), row[:5]
        count += 1
        del keep
    assert count >= 60


def test_derivatives_and_sound_speed_match_reference() -> None:
    """Given the derivative rows, when called, then each value is within the row bound."""
    count = 0
    for row in rows("equilibrium_derivatives.tsv"):
        fields, _, (system, keep, masses, species) = run_system(row)
        n, work = [0.0] * species, [0.0] * 4000
        t, p, options = float(fields["t"]), float(fields["p_ratio"]), TYPES["o"](1e-12, 100)
        d = api.equilibrium_derivatives(system, t, p, options, n, work)
        got = getattr(d, row[4], None)
        if got is None:
            got = api.equilibrium_sound_speed(system, t, p, masses, options, n, work)
        assert abs(got - float(row[6])) <= float(row[9]) * float(row[10]), row[:5]
        count += 1
        del keep
    assert count >= 54


def test_invalid_inputs_raise_errors() -> None:
    """Given a bad input, when each new function is called, then a CombustionError is raised."""
    system, keep, masses, species = system_of(
        ["X2", "Y2", "X2Y", "XY", "X", "Y"], ["X", "Y"], [2.0, 1.0]
    )
    n, work, options = [0.0] * species, [0.0] * 4000, TYPES["o"](1e-12, 100)
    bad = [
        lambda: api.equilibrium_condensed_tp(system, 99, 2500.0, 1.0, options, n, work),
        lambda: api.equilibrium_derivatives(system, -1.0, 1.0, options, n, work),
        lambda: api.equilibrium_ions_tp(system, [0.0], 9, 2500.0, 1.0, options, n, work),
        lambda: api.equilibrium_newton_tp(system, -1.0, 1.0, options, n, work),
        lambda: api.equilibrium_newton_hp(system, 0.0, -1.0, 2000.0, options, n, work),
        lambda: api.equilibrium_newton_sp(system, 0.0, -1.0, 2000.0, options, n, work),
        lambda: api.equilibrium_sound_speed(system, -1.0, 1.0, masses, options, n, work),
        lambda: api.reflected_shock(1.4, 0.5),
        lambda: api.rocket_finite_area(
            system, masses, 0.0, -1.0, 2.0, 2.0, n.copy(), n.copy(), n.copy(), work
        ),
        lambda: api.rocket_finite_area_with_options(
            system, masses, 0.0, -1.0, 2.0, 2.0, options, n.copy(), n.copy(), n.copy(), work
        ),
    ]
    for call in bad:
        with pytest.raises(api.errors.CombustionError):
            call()
    del keep
