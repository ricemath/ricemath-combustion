# pyrmathcombustion wheels

## Platforms

The [wheel workflow](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Build runner | Wheel platform tag | Python and ABI tag |
|---|---|---|---|---|
| Linux (glibc) | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` | `cp311-abi3` |
| Linux (glibc) | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` | `cp311-abi3` |
| Windows | AMD64 | `windows-2022` | `win_amd64` | `cp311-abi3` |

The workflow builds no musllinux wheel.

## Minimum system versions

The workflow sets `manylinux: auto` for the Linux builds, so the Linux wheels carry a `manylinux_*` platform tag that PyPI accepts.
The workflow builds the C library of the Linux wheels inside the manylinux container (`before-script-linux`).
The gate fails when a Linux (`ubuntu-*`) build sets `manylinux: "off"`.
For macOS, the workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`.

## Contents of a wheel

- The compiled pyo3 module `pyrmathcombustion._native_pyo3`.
- The C library of the crate, in `pyrmathcombustion/_lib/`.
- The Python files of the package, which include the ctypes layer.
- The type marker `py.typed` and the `.pyi` stub files.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

## Runtime dependencies

A wheel has no runtime dependency (`dependencies = []`).
It uses the Python standard library only.

## Source distribution

The workflow builds wheels only.
It builds no source distribution.
To build from a repository checkout, read the [install guide](python-install.md#build-from-source).

## How the wheels are built

The workflow starts on a tag that matches `v*`, or when a person starts it by hand.
It builds the C library, and then it runs maturin.
On Linux and macOS, it installs the wheel and replays the test records.
On Windows, it installs the wheel and checks the module in use.
It keeps the wheels as workflow artifacts.
The workflow has no publish step.
