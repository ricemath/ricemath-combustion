Fix author post-check findings in the reaction thermochemistry generator.
Reuse existing oracle formulas to reduce helper count without changing validation routes.
Run focused Rust tests, generator checks, and the declared project gate.
Read generator and post-check findings; CodeGraph index empty, direct reads used. Next reduce helper count and fix dynamic type and precision setup.
Reproduced Pyright and Vulture findings; removed two generator functions, reused poly_h7, and scoped precision with workdps. All three Python checks pass; checking regenerated f64 data and gate next.
