# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, `Options`,
  the result types `Equilibrium` and `Rocket`, the species trait `Thermo` with `GAS_CONSTANT`, and
  `System` (species data, formula matrix, element totals).
- `Nasa7` (NASA 7-term species form), `solve_dense` (Gaussian elimination with partial pivoting),
  and the mixture functions `mixture_cp_r`, `mixture_h_r`, `mixture_s_r`,
  `temperature_from_enthalpy` and `temperature_from_entropy`, with unit tests and the replay of
  every fixture row (f64 and f32).
- Stub modules and specs for the other 28 functions; fixtures for all 39 functions with an mpmath
  oracle, a second mpmath route and numpy and scipy values; fixture, spec and lint checks in the
  gate.
