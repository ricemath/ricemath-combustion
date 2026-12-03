# Changelog

## Unreleased

- `python/`: unpublished ctypes package, fixture replay, thread tests and a checked example in `docs/python.md`.

- `wasm/`: private WebAssembly module and JavaScript wrapper, types check, fixture replay and a gate-checked Node example in `docs/wasm.md`.

- `capi/`: 83 C functions, caller-owned error details, replay and thread tests, and a gate-checked C example in `docs/c-api.md`.

## 0.1.0 (not published)

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, `Options`,
  the result types `Equilibrium` and `Rocket`, the species trait `Thermo` with `GAS_CONSTANT`, and
  `System` (species data, formula matrix, element totals).
- `Nasa7` (NASA 7-term species form), `solve_dense` (Gaussian elimination with partial pivoting),
  and the mixture functions `mixture_cp_r`, `mixture_h_r`, `mixture_s_r`,
  `temperature_from_enthalpy` and `temperature_from_entropy`, with unit tests and the replay of
  every fixture row (f64 and f32).
- NASA9 polynomials (`Nasa9`).
- Reaction and stoichiometry (`element_totals`, `stoichiometric_ratio`, `equivalence_ratio`,
  `reaction_h_r`, `reaction_ln_kp`).
- Equilibrium at fixed temperature and pressure (`equilibrium_tp`, `equilibrium_work_len`), and
  at fixed enthalpy and pressure or entropy and pressure (`equilibrium_hp`, `equilibrium_sp`).
- Flame calculations (`mixture_u_r`, `flame_temperature_hp`, `flame_temperature_uv`,
  `explosion_pressure_ratio`).
- Ideal rocket relations (`characteristic_velocity`, `thrust_coefficient`, `exhaust_velocity`,
  `area_ratio_from_mach`, `pressure_ratio_from_mach`, `mach_from_area_ratio`).
- Frozen rocket performance (`frozen_gamma`, `frozen_sound_speed`, `rocket_frozen`) and
  shifting-equilibrium rocket performance (`rocket_shifting`).
- Root re-exports and validation report for all function rows.
- Release 0.1 prepared. Nothing published.
