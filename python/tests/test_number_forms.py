"""Number types dispatch through the existing public Python names."""

from fractions import Fraction

import pyrmathcombustion as api
import pytest


def test_rounded_ratio_refuses_large_integer() -> None:
    """Given 2^53+1, when a rounded form runs, then conversion fails before rounding."""
    with pytest.raises((ValueError, api.CombustionError)):
        api.reverse_rate_constant(2**53 + 1, 0)


def test_bool_is_not_a_real() -> None:
    """Given a boolean real argument, when called, then the binding refuses it."""
    with pytest.raises(TypeError):
        api.reverse_rate_constant(kf=True, ln_kc=0.0)


def test_fraction_uses_ratio() -> None:
    """Given exact arguments, when called, then the rounded ratio result agrees."""
    assert api.reverse_rate_constant(Fraction(3, 2), Fraction(0)) == 1.5
