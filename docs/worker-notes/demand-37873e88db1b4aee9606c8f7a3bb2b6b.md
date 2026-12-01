Continue the retained equilibrium implementation and preserve its acceptance criteria.
Inspect the source and tests, then reduce added lines to the 400-line budget.
Resolve formatting findings and run focused Rust tests plus the declared gate.
Keep fixtures, shared helpers, dependencies, and the project plan unchanged.
Removed redundant workspace views and iteration wrappers; preserve the Newton sums and stopping behavior while reducing the line count.
- 2026-12-01T10:48:05Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-37873e88db1b4aee9606c8f7a3bb2b6b.md, spec/equilibrium_tp.yaml, spec/flame.yaml, spec/nasa9.yaml, spec/rocket_gamma.yaml, src/equilibrium_tp.rs, src/flame.rs, src/nasa9.rs, src/rocket_gamma.rs, tests/equilibrium_tp.rs, tests/flame.rs, tests/nasa9.rs.
Focused tests: f64 replay and all properties pass; f32 has eight failing mole outputs (16 route O/X findings), worst about 172 bounds. Preserve the prescribed method and report the failure as directed.
Gate passes fixtures, specs, formatting and all lint checks, then fails only the retained f32 replay. Consolidated property setup and Newton assembly to meet the budget.
Simplification now meets the 400-line budget; clippy passes without exceptions. Run the final gate and no_std checks, retaining all fixture bounds.
Final gate exits 101 at equilibrium_tp replay_f32; formatting, fixtures, specs and all lint checks pass. The no-default-features run reproduces the same failure; route P and f64 pass in both modes.
Fixture report: equilibrium_tp, cases_f32.tsv, variant "-": xy_stoich at 1500 K and p_ratio 1 fails n:X2, n:Y2, n:XY; at 1000 K and p_ratio 1 fails n:Y2.
Fixture report continued: xyz_trace at 2500 K and p_ratio 1 fails n:Z2 and n:ZY; at 3500 K and p_ratio 10 fails n:Z2 and n:ZY. All eight outputs fail both routes O and X.
Largest observed failing error: f32 172.00471727623554 fixture bounds (xyz_trace, 3500 K, p_ratio 10, n:ZY); f64 has no failing rows and every error is within one bound. Method: prescribed Gibbs Newton iteration, original step factor, default tolerance, exactly one extra iteration after the stop test.
All remaining workspace tests and doctests pass; other modules' f32 replays also pass. Preserve the fixtures and method; owner decision on a generator run remains, as the packet directs.
Stopped with 385 net added lines versus the seed, including these notes (below 400); docs and no_std build pass. RESULT: PARTIAL because the prescribed method still fails the eight f32 fixture outputs and the gate cannot reach GATE GREEN.
