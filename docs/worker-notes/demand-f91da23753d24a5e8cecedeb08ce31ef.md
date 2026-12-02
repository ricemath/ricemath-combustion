Fix author post-check findings in the reaction thermochemistry generator.
Reuse existing oracle formulas to reduce helper count without changing validation routes.
Run focused Rust tests, generator checks, and the declared project gate.
Read generator and post-check findings; CodeGraph index empty, direct reads used. Next reduce helper count and fix dynamic type and precision setup.
Reproduced Pyright and Vulture findings; removed two generator functions, reused poly_h7, and scoped precision with workdps. All three Python checks pass; checking regenerated f64 data and gate next.
Python checks pass and generator functions fell from four to two (reported total 10 to 8). Preserved sum semantics; both regenerated data hashes match the original files. Focused Rust tests pass; full gate running.
Finished: Pyright, Vulture, Ruff, focused rxthermo tests, and full gate pass; gate ended GATE GREEN. Both data files reproduce byte for byte; only generator and required worker notes changed in this attempt.
