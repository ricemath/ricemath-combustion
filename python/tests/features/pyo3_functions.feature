Feature: pyo3 functions match the ctypes layer
  Each scenario has the plain pytest test of the same name in python/tests/test_pyo3_functions.py.

  Scenario: public names and signatures match
    Given the ctypes layer and the pyo3 module
    When their public names are compared
    Then each public name of the ctypes layer exists in the pyo3 module with the same parameter names, order and defaults

  Scenario: f64 and f32 forms exist
    Given each function that the ctypes layer has in f64 and f32 forms
    When the pyo3 module is examined
    Then both forms exist and return values of the same Python type and precision as the ctypes layer

  Scenario: same error class for the same bad input
    Given an input that makes the ctypes call fail with a C status
    When the same input goes to the pyo3 function
    Then the pyo3 function raises the same exception class with the same status number and message

  Scenario: slice inputs through the buffer protocol
    Given slice inputs as array.array, bytes-like memoryview and a numpy array when numpy is installed
    When a slice function runs
    Then an empty, a wrong item type and a non-contiguous buffer give the same result or error class as the ctypes layer

  Scenario: GIL released around pure math
    Given a long pure-math call on one thread
    When a second Python thread increments a counter during the call
    Then the counter advances before the call returns

  Scenario: stubs match the module
    Given the .pyi stubs
    When they are compared with the pyo3 module signatures
    Then each public function has a stub with the same parameters and defaults
