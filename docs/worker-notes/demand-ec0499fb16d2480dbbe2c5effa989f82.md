I will implement the six constant-gamma rocket relations within the assigned file set.
I will first add fixture replay and property tests and confirm that the stubs fail.
I will preserve the specified input order and stable formulas, then run the project gate.
The CodeGraph index contains no files; its first query returned no source. I read the assigned stub and shared solver directly.
Added fixture replay, route P, and domain tests first. The focused test fails with unresolved imports for all six functions, as required.
Implemented all six functions using Float ln_1p/exp_m1 and the shared Illinois solver. All five focused tests pass, including both fixture types.
The gate found only documentation formatting and Clippy similar_names on pe_pc/pa_pc. I retained the API types and pa_pc error name, and spelled the ambient parameter ambient_pc to pass without exceptions.
Completed: tools/gate.sh exits 0 and ends GATE GREEN. All fixture counts, route P tests, docs, Clippy, no_std tests, and thumbv7em-none-eabihf build pass; protected files were not edited.
