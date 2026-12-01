Continue the existing equilibrium TP implementation and retain the specified method and criteria.
Read the repository plan and source contracts, then reproduce the retained gate failures.
Change only the assigned implementation, tests, and spec as needed, plus this required work record.
Run focused replay/property tests and the declared gate; report any fixture disagreement without changing fixtures.
Reproduced f32 replay failures; f64 replay passes (worst 0.027 fixture bounds), all existing property tests pass, and formatting passes. Corrected species-step addition order to match the module contract before retesting; stop rule and fixtures remain unchanged.
