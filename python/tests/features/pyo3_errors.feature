Feature: pyo3 module pyrmathcombustion._native_pyo3 and its exception classes
  The pyo3 module has the exception classes of the ctypes layer
  (python/pyrmathcombustion/_errors.py). Each scenario is proved by the pytest
  test of the same name (spaces and quotes as underscores) in
  python/tests/test_pyo3_errors.py.

  Scenario: pyo3 package is outside the root workspace
    Given the root Cargo.toml
    When cargo metadata --no-deps runs at the repository root
    Then python/pyo3 is not a workspace member
    And the list of workspace members is the root package, capi and wasm

  Scenario: compiled module imports
    Given the python/pyo3 package built into the test environment
    When import pyrmathcombustion._native_pyo3 runs
    Then the import succeeds
    And the module name is pyrmathcombustion._native_pyo3

  Scenario: exception classes match the ctypes layer
    Given each exception class in python/pyrmathcombustion/_errors.py
    When the pyo3 module is examined
    Then a class with the same name exists
    And it has the same base class names, the same fields and the same status number

  Scenario: no unsafe and no numpy crate
    Given python/pyo3/src/lib.rs
    When the crate compiles
    Then #![forbid(unsafe_code)] is in effect
    And python/pyo3/Cargo.toml and python/pyo3/Cargo.lock have no numpy dependency
