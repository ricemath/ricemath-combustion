# Guide index: ricemath-combustion how-to pages

Find the page for your task: thermodynamic properties of species and mixtures, reaction enthalpy, chemical equilibrium, adiabatic flame temperature, and ideal rocket performance. The [README](../../README.md) lists every function with units.

## Pages

- [Evaluate NASA species polynomials](nasa-species-polynomials.md): heat capacity, enthalpy, entropy and Gibbs energy of a NASA 7-term or 9-term species.
- [Compute mixture properties and temperature](mixture-properties-and-temperature.md): fixed-composition sums and temperature from enthalpy or entropy.
- [Compute reaction enthalpy and stoichiometry](reaction-enthalpy-and-stoichiometry.md): element totals, oxidizer-to-fuel ratio, equivalence ratio and equilibrium constants.
- [Solve gas-phase chemical equilibrium](gas-phase-chemical-equilibrium.md): Gordon-McBride composition at fixed temperature, enthalpy or entropy and pressure.
- [Compute adiabatic flame temperature](adiabatic-flame-temperature.md): constant-pressure or constant-volume flame temperature for given products, and closed-vessel pressure ratio.
- [Compute ideal rocket performance](ideal-rocket-performance.md): characteristic velocity, exhaust velocity, thrust coefficient and nozzle area ratio with constant gamma, frozen or shifting composition.

## Later reading

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): pass a measured number (value and standard deviation) and get the spread of the result. Plain calls do not change.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Specific heat, `cp`, enthalpy, entropy or Gibbs energy of one species | `Nasa7`, `Nasa9` with `Thermo` | [NASA species polynomials](nasa-species-polynomials.md) |
| Mixture `Cp`, `H`, `S`, internal energy | `mixture_cp_r`, `mixture_h_r`, `mixture_s_r`, `mixture_u_r` | [Mixture properties](mixture-properties-and-temperature.md) |
| Temperature from enthalpy or entropy | `temperature_from_enthalpy`, `temperature_from_entropy` | [Mixture properties](mixture-properties-and-temperature.md) |
| Heat of reaction, `Kp`, equilibrium constant | `reaction_h_r`, `reaction_ln_kp` | [Reaction enthalpy](reaction-enthalpy-and-stoichiometry.md) |
| Atoms per element, element balance | `element_totals` | [Reaction enthalpy](reaction-enthalpy-and-stoichiometry.md) |
| Air-fuel ratio, oxidizer-fuel ratio, phi | `stoichiometric_ratio`, `equivalence_ratio` | [Reaction enthalpy](reaction-enthalpy-and-stoichiometry.md) |
| Equilibrium composition, Gibbs minimization, Gordon-McBride | `equilibrium_tp`, `equilibrium_hp`, `equilibrium_sp` | [Chemical equilibrium](gas-phase-chemical-equilibrium.md) |
| Flame temperature with dissociation | `equilibrium_hp` | [Chemical equilibrium](gas-phase-chemical-equilibrium.md) |
| Adiabatic flame temperature, given products | `flame_temperature_hp`, `flame_temperature_uv` | [Flame temperature](adiabatic-flame-temperature.md) |
| Explosion pressure, constant-volume combustion | `explosion_pressure_ratio` | [Flame temperature](adiabatic-flame-temperature.md) |
| Isp, specific impulse, exhaust velocity, `c*`, `Cf` | `exhaust_velocity`, `characteristic_velocity`, `thrust_coefficient` | [Rocket performance](ideal-rocket-performance.md) |
| Nozzle area ratio, Mach number, pressure ratio | `area_ratio_from_mach`, `mach_from_area_ratio`, `pressure_ratio_from_mach` | [Rocket performance](ideal-rocket-performance.md) |
| Frozen or shifting nozzle flow | `rocket_frozen`, `rocket_shifting` | [Rocket performance](ideal-rocket-performance.md) |
| Frozen gamma, speed of sound | `frozen_gamma`, `frozen_sound_speed` | [Rocket performance](ideal-rocket-performance.md) |

## Pages still to write

None. Every task group in the README has a page. `solve_dense` is a helper and has no page; see the [README table](../../README.md#find-a-function).
