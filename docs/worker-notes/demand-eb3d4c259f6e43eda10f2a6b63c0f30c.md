Tests-only mutation coverage for equilibrium, thermodynamics, scalar roots and rocket boundaries.
Inspect the declared operators and add exact boundary assertions without changing production code.
Record equivalent mutations and timeout loop bounds, then run focused tests and the project gate.
The installed mutation runner found 580 mutations; the baseline run is active. CodeGraph has no indexed symbols, so source reads are the fallback. Exact step-factor and interval-intersection cases are next.
Added private step-factor, common-range and scalar-root tests plus public float and pressure validation tests. Focused tests are compiling; the unmutated mutation baseline passes.
The first root count assertion failed; replaced it with an exact narrow bracket whose first width equals the specified tolerance. The full 580-mutant run is too slow for this session; inspect filtering options to validate the named survivors directly.
- 2026-12-03T11:29:25Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-eb3d4c259f6e43eda10f2a6b63c0f30c.md, src/equilibrium_tp.rs, src/solver.rs, src/thermo.rs, tests/mutants_2_equilibrium_tp_thermo.rs.
Stopped the slow full sweep after its baseline; a 67-operator run now isolates the named sites with the new test targets. The max_flux while loop has no iteration cap, so the five timeout cases need explicit documentation.
- 2026-12-03T11:30:56Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/worker-notes/demand-eb3d4c259f6e43eda10f2a6b63c0f30c.md, src/equilibrium_tp.rs, src/solver.rs, src/thermo.rs, tests/mutants_2_equilibrium_tp_thermo.rs.
Focused mutation output exposed a missing negative-root boundary and an existing unbounded search test. Added the mirrored bracket assertion and a 100-evaluation assertion in that existing test so timeout mutations fail promptly; production search remains unchanged.
- 2026-12-03T11:32:26Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/worker-notes/demand-eb3d4c259f6e43eda10f2a6b63c0f30c.md, src/equilibrium_tp.rs, src/rocket_frozen.rs, src/solver.rs, src/thermo.rs, tests/mutants_2_equilibrium_tp_thermo.rs.
