# Copyright (c) 2026 Kevin J. Rice
"""The package carries assistant.json, equal to docs/assistant/functions.json."""

import asyncio
import json
import os
from importlib import resources
from pathlib import Path

import pyrmathcombustion

ROOT = Path(__file__).resolve().parents[2]


def test_assistant_gate_sets_python_import_environment() -> None:
    """The gate part runs both checks without an inherited package search path."""
    environment = {k: v for k, v in os.environ.items() if k != "PYTHONPATH"}

    async def run() -> tuple[int, bytes, bytes]:
        process = await asyncio.create_subprocess_exec(
            "sh",
            str(ROOT / "tools/gate.d/20-assistant-descriptions.sh"),
            cwd=ROOT,
            env=environment,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
        stdout, stderr = await process.communicate()
        return await process.wait(), stdout, stderr

    async def bounded_run() -> tuple[int, bytes, bytes]:
        return await asyncio.wait_for(run(), timeout=30)

    status, stdout, stderr = asyncio.run(bounded_run())
    assert status == 0, stderr.decode()
    assert stdout.count(b"assistant: good,") == 2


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
