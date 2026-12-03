"""Contract checks for the first Python binding row."""

import inspect

import ricemath_combustion as combustion


def test_public_signature() -> None:
    """Given the package, when inspected, then Rust parameter names are retained."""
    assert str(inspect.signature(combustion.solve_dense)) == "(n, a, b)"
