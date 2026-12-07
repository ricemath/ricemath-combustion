# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of `capi/` with cargo and put it in the platform wheel."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 has the command in the wheel package
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
PACKAGE = "pyrmcombustion"


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_combustion_capi.dll"
    suffix = "dylib" if sys.platform == "darwin" else "so"
    return f"libricemath_combustion_capi.{suffix}"


class BuildWithLibrary(build_py):
    """Run cargo, then copy the C library into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files and the C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH: it builds the C library of the wheel"
            raise RuntimeError(message)
        command = [cargo, "build", "--release", "--locked", "-p", "ricemath-combustion-capi"]
        subprocess.run(command, cwd=ROOT, check=True)
        release = ROOT / "target"
        triple = os.environ.get("CARGO_BUILD_TARGET")
        if triple:
            release /= triple
        library = release / "release" / library_name()
        if not library.is_file():
            message = f"cargo built no C library at {library}"
            raise RuntimeError(message)
        destination = Path(self.build_lib) / PACKAGE / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, destination / library.name)


class PlatformDistribution(Distribution):
    """A distribution with a native library: the wheel has a platform tag."""

    def has_ext_modules(self) -> bool:
        """Return True so that the wheel is never `-any`."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag of setuptools; use any Python 3 and no ABI."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
