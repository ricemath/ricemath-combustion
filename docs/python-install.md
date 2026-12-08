# Install pyrmathcombustion

## Install with pip

```sh
pip install pyrmathcombustion
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
Each wheel uses the stable ABI (`cp311-abi3`).
One wheel for each platform serves all these CPython versions.
The [wheel notes](python-wheels.md) list the platforms.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
python -m pip install pyrmathcombustion
```

On Windows (PowerShell):

```powershell
python -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathcombustion
```

## Check the installation

```sh
python -c "import pyrmathcombustion as api; print(api.characteristic_velocity(1.4, 287.0, 3000.0))"
```

The same check as a script:

```python
import pyrmathcombustion as api

velocity = api.characteristic_velocity(1.4, 287.0, 3000.0)
print(f"{velocity:.15g}")  # 1355.13104901334
```

## Build from source

Use this procedure when no wheel matches your platform.

1. Get the [repository](https://github.com/ricemath/ricemath-combustion).
2. Install Rust from the `stable` channel, as `rust-toolchain.toml` specifies.
   The Python module needs Rust 1.85 or later.
3. Install maturin, version 1.9 or later and earlier than 2.
4. Run the commands below from the repository root.

```sh
cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
cargo build --offline --locked --release -p ricemath-combustion-capi
mkdir -p python/pyrmathcombustion/_lib
cp target/release/libricemath_combustion_capi.so python/pyrmathcombustion/_lib/
(cd python && maturin build --release --offline --locked --compatibility linux -o ../target/wheels)
python -m pip install target/wheels/pyrmathcombustion-*.whl
```

These commands are for Linux.
On macOS, copy `libricemath_combustion_capi.dylib`.
On Windows, copy `ricemath_combustion_capi.dll`.
On macOS and Windows, remove `--compatibility linux`.

## Use your own C library

Set `RICEMATH_COMBUSTION_LIB` to the full path of the C library file.
The library must match the package ABI.

```sh
export RICEMATH_COMBUSTION_LIB="$PWD/target/release/libricemath_combustion_capi.so"
```

When this variable has a value, the package tries only that file.
Without it, the package first tries the `_lib/` folder of the package.
Then it tries `target/release/` of a repository checkout.

## When no library is found

The import raises `LibraryNotFoundError`, which is an `OSError`.
The message names each location:

```text
Library not found: RICEMATH_COMBUSTION_LIB=(unset); wheel=<package>/_lib/<file>; default=<root>/target/release/<file>
```

## Uninstall

```sh
python -m pip uninstall pyrmathcombustion
```
