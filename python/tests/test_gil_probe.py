# Copyright (c) 2026 Kevin J. Rice
"""The import of the package must not turn the global lock on."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import gil_probe
import pyrmathcombustion


def test_fresh_process_keeps_the_lock_state() -> None:
    """A fresh process reads the same lock state before and after the import."""
    folder = str(Path(pyrmathcombustion.__file__).resolve().parent.parent)
    tests = str(Path(gil_probe.__file__).resolve().parent)
    env = {**os.environ, "PYTHONPATH": os.pathsep.join([folder, tests])}
    done = subprocess.run(
        [sys.executable, "-m", "gil_probe"],
        capture_output=True,
        text=True,
        env=env,
        timeout=30,
        check=False,
    )
    assert done.returncode == 0, done.stderr
    seen = json.loads(done.stdout.strip().splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert gil_probe.compare(before=seen["before"], after=seen["after"], free_threaded=free) == ""


def test_compare_finds_a_wrong_pair() -> None:
    """The compare function names a pair that changed or that is on in a free build."""
    assert gil_probe.compare(before=False, after=True, free_threaded=False) != ""
    assert gil_probe.compare(before=True, after=False, free_threaded=False) != ""
    assert gil_probe.compare(before=True, after=True, free_threaded=True) != ""
    assert gil_probe.compare(before=False, after=True, free_threaded=True) != ""
    assert gil_probe.compare(before=False, after=False, free_threaded=True) == ""
    assert gil_probe.compare(before=True, after=True, free_threaded=False) == ""
