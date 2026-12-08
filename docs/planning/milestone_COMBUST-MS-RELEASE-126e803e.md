# Milestone COMBUST-MS-RELEASE-126e803e: Release: the next version

- COMBUST-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/combustion: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 4549ae8e41c1c36c114b2aa52a1281ba98809743
- COMBUST-PYTHON-PYO3-PYRMATHCOMBUSTION | Python pyrmathcombustion by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - COMBUST-PYTHON-PYO3-PYRMATHCOMBUSTION-1 | pyrmathcombustion pyo3 (a): Cargo package python/pyo3 and exception classes equal to _errors.py | ea7c80433f9d5f01c30bdf4d22eaa9604303e840
    - COMBUST-PYTHON-WHEEL-PYRMATHCOMBUSTION | Python wheel pyrmathcombustion: the Rust C library inside a platform wheel, import package pyrmathcombustion, gate step, wheel workflow | b5588da540ea2ae094bd8cb4d923599a4f915399
  - COMBUST-PYTHON-PYO3-PYRMATHCOMBUSTION-2 | pyrmathcombustion pyo3 (b): every public ctypes function in the pyo3 module, by source module, with signature parity test and .pyi stubs | 351d230512b47e61249f77bfd8adce9159b142e4
  - COMBUST-PYTHON-PYO3-PYRMATHCOMBUSTION-3 | pyrmathcombustion pyo3 (c): module selection in __init__, bit-equal replay, maturin wheel, workflow, gate wheel step and docs | 2e756f558fb0d425a4372ffba5fe0662c136fcb8
