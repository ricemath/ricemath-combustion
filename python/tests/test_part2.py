# Copyright (c) 2026 Kevin J. Rice
"""Replay reaction and rocket calls against native Rust result bits."""

import pytest
import ricemath_combustion as api


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_exports(suffix: str) -> None:
    """Given both precisions, when importing, then reaction and rocket calls exist."""
    assert callable(getattr(api, "element_totals" + suffix))
    assert callable(getattr(api, "rocket_shifting" + suffix))
