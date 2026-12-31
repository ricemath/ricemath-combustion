# Copyright (c) 2026 Kevin J. Rice
"""The package carries assistant.json, equal to docs/assistant/functions.json."""

import json
from importlib import resources
from pathlib import Path

import pyrmathcombustion

ROOT = Path(__file__).resolve().parents[2]


def test_assistant_json_is_in_the_package() -> None:
    """Open the file through the package and compare it with the source in docs/."""
    packaged = resources.files("pyrmathcombustion").joinpath("assistant.json")
    text = packaged.read_text(encoding="utf-8")
    assert text == (ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8")
    data = json.loads(text)
    assert data["library"] == "pyrmathcombustion"
    names = {e["function"] for e in data["functions"]}
    assert "equilibrium_tp" in names
    assert names <= set(pyrmathcombustion.__all__)
