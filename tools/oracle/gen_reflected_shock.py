"""Generate closed-end reflection references without calling the Rust crate."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import platform
from typing import Protocol, Self, SupportsFloat

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
root = importlib.import_module("scipy.optimize").root


class OracleReal(SupportsFloat, Protocol):
    """Arithmetic needed from a high-precision real without binding its dynamic class."""

    def __abs__(self) -> Self:
        """Return the absolute value."""
        ...

    def __gt__(self, _other: float | Self) -> bool:
        """Compare with a smaller real."""
        ...

    def __le__(self, _other: float | Self) -> bool:
        """Compare with a greater or equal real."""
        ...

    def __add__(self, _other: float | Self) -> Self:
        """Add another real."""
        ...

    def __radd__(self, _other: float | Self) -> Self:
        """Add to another real."""
        ...

    def __sub__(self, _other: float | Self) -> Self:
        """Subtract another real."""
        ...

    def __rsub__(self, _other: float | Self) -> Self:
        """Subtract from another real."""
        ...

    def __mul__(self, _other: float | Self) -> Self:
        """Multiply by another real."""
        ...

    def __rmul__(self, _other: float | Self) -> Self:
        """Multiply another real."""
        ...

    def __truediv__(self, _other: float | Self) -> Self:
        """Divide by another real."""
        ...

    def __rtruediv__(self, _other: float | Self) -> Self:
        """Divide another real by this value."""
        ...

    def __pow__(self, _exponent: int) -> Self:
        """Raise to an integer power."""
        ...


def incident(g: OracleReal, m: OracleReal) -> OracleReal:
    """Return u2/a2 from incident mass, momentum and ideal-gas jumps."""
    density = (g + 1) * m**2 / ((g - 1) * m**2 + 2)
    pressure = (2 * g * m**2 - g + 1) / (g + 1)
    return m * (1 - 1 / density) / mp.sqrt(pressure / density)


def closed(g: OracleReal, m: OracleReal) -> tuple[OracleReal, ...]:
    """Route O: eliminate the reflection speed analytically at 80 digits."""
    a = (g + 1) * incident(g, m) / 2
    mr = (a + mp.sqrt(a**2 + 4)) / 2
    pressure = (2 * g * mr**2 - g + 1) / (g + 1)
    density = (g + 1) * mr**2 / ((g - 1) * mr**2 + 2)
    return mr, pressure, density, pressure / density


def solved(g: OracleReal, m: OracleReal) -> tuple[OracleReal, ...]:
    """Route S: solve energy after eliminating pressure and density by conservation."""
    v = incident(g, m)
    # With a2=1, mass gives rho=(v+s)/s and momentum gives p=1+g*v*(v+s).
    # Energy reduces to (s-(g-1)*v/2)*(v+s)=1; solve on the positive branch.
    lower = (g - 1) * v / 2
    s = mp.findroot(lambda s: (s - lower) * (v + s) - 1, (lower, lower + 1))
    mr = v + s
    density = mr / s
    pressure = 1 + g * v * mr
    return mr, pressure, density, pressure / density


def independent(g: float, v: float, seed: tuple[OracleReal, ...]) -> list[float]:
    """Route X: scipy solve of mass, momentum and energy in the front frame."""
    mr, pressure, density, _ = map(float, seed)
    speed = mr / density

    def residual(state: np.ndarray) -> list[float]:
        s, p, rho = state
        upstream = v + s
        return [(rho * s - upstream) / mr,
                (p + g * rho * s**2 - 1 - g * upstream**2) / pressure,
                (p / rho - 1 + (g - 1) * (s**2 - upstream**2) / 2)]

    result = root(residual, [speed, pressure, density], tol=1e-11)
    s, p, rho = result.x
    return [v + s, p, rho, p / rho]


def write_table(folder: pathlib.Path, typ: type, suffix: str, date: str) -> None:
    """Write rounded inputs, both high precision routes, scales and kept X values."""
    rows = []
    for gamma in (1.0001, 1.05, 1.2, 1.4, 5 / 3, 10):
        g = mp.mpf(float(typ(gamma)))
        for mach in (1, 1 + np.finfo(typ).eps, 1.000001, 1.01, 2, 20, 1000,
                     np.finfo(typ).max):
            m = mp.mpf(float(typ(mach)))
            oracle, second = closed(g, m), solved(g, m)
            for o, s in zip(oracle, second, strict=True):
                if abs(o - s) > mp.mpf("1e-65") * abs(o):
                    msg = "independent mpmath conservation solution disagrees"
                    raise ArithmeticError(msg)
            scales = [abs(o) + abs(g * mp.diff(lambda z, m=m, i=i: closed(z, m)[i], g))
                      + abs(m * mp.diff(lambda z, g=g, i=i: closed(g, z)[i], m))
                      for i, o in enumerate(oracle)]
            x = independent(float(g), float(incident(g, m)), oracle)
            kept = [str(v) if np.isfinite(v) and abs(mp.mpf(v) - o) <= abs(o) * mp.mpf("1e-9")
                    else "-" for v, o in zip(x, oracle, strict=True)]
            rows.append(["reflected_shock", str(g), str(m), ",".join(map(str, oracle)),
                         ",".join(map(str, scales)), ",".join(map(str, second)), ",".join(kept)])
    header = [("# generator: tools/oracle/gen_reflected_shock.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}; "
               f"precision 80 decimal digits; type {typ.__name__}"),
              "# Bound: 32 eps scale; scale = |o| + |gamma do/dgamma| + |mach do/dmach|.",
              ("# O: analytic jumps; S: mpmath energy root; "
               "X: scipy conservation root, drop beyond 1e-9."),
              "function\tgamma\tmach\toracle\tscale\ts\tx"]
    (folder / f"reflected_shock{suffix}.tsv").write_text(
        "\n".join(header + ["\t".join(row) for row in rows]) + "\n", encoding="utf-8")


def main() -> None:
    """Generate both float tables using an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    folder = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    with mp.workdps(80):
        for typ, suffix in ((np.float64, ""), (np.float32, "_f32")):
            write_table(folder, typ, suffix, date)


if __name__ == "__main__":
    main()
