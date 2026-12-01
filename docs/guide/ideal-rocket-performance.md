# Compute ideal rocket performance

Compute ideal rocket nozzle performance: characteristic velocity `c*` (m/s), exhaust velocity (m/s), thrust coefficient `Cf`, area ratio and Mach number. Use constant gamma (`characteristic_velocity`, `exhaust_velocity`, `thrust_coefficient`), frozen composition (`rocket_frozen`) or shifting equilibrium (`rocket_shifting`). Methods are cited to Sutton and Biblarz, *Rocket Propulsion Elements*, and Gordon and McBride, NASA RP-1311, with `read: none` in the [constant-gamma](../../spec/rocket_gamma.yaml), [frozen](../../spec/rocket_frozen.yaml) and [shifting](../../spec/rocket_shifting.yaml) specs.

## Compute exhaust velocity and thrust coefficient

This synthetic gas has constant `cp/R = 3.5`, so the frozen result must equal the constant-gamma result. It is not a real propellant.

```rust
use ricemath_combustion::{
    Error, GAS_CONSTANT, Nasa7, characteristic_velocity, exhaust_velocity, frozen_gamma,
    rocket_frozen, thrust_coefficient,
};
let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let (n, molar_mass) = ([1.0], [0.028]); // mol; kg/mol
let (t_c, pc_pe) = (3000.0, 20.0); // K; chamber / exit pressure
let gamma = frozen_gamma(&species, &n, t_c)?;
let r_specific = GAS_CONSTANT / molar_mass[0]; // J/(kg K)
let cstar = characteristic_velocity(gamma, r_specific, t_c)?;
let u_e = exhaust_velocity(gamma, r_specific, t_c, 1.0 / pc_pe)?;
let rocket = rocket_frozen(&species, &n, &molar_mass, t_c, pc_pe)?;
println!("c* = {cstar} m/s, exit velocity = {u_e} m/s, Cf = {}", rocket.cf);
let area_ratio = rocket.area_ratio;
let cf = thrust_coefficient(gamma, 1.0 / pc_pe, 1.0 / pc_pe, area_ratio)?;
assert!((rocket.velocity_exit - u_e).abs() < 1e-6 * u_e);
assert!((rocket.cstar - cstar).abs() < 1e-6 * cstar);
assert!((cf - rocket.cf).abs() < 1e-6 * cf);
Ok::<(), Error>(())
```

For composition that shifts with temperature, call `rocket_shifting` with a `System`, the chamber `h_r`, the same work-slice size as `equilibrium_tp`, and `pc_pe`. For Mach number and area ratio at constant gamma, see `area_ratio_from_mach`, `mach_from_area_ratio` and `pressure_ratio_from_mach`.

## Inputs

| Name | Unit | Valid range; outside it |
|---|---|---|
| `gamma` | Dimensionless | Finite, above 1; `InvalidInput` |
| `r_specific`, `t_c` | J/(kg K); K | Finite, positive; `t_c` inside the species range for `rocket_frozen`; `InvalidInput` or `OutOfRange` |
| `pe_pc`, `pc_pe` | Dimensionless | `0 < pe_pc <= 1`; `pc_pe` above 1 and the exit pressure below the throat; `InvalidInput` |
| `pa_pc`, `area_ratio` | Dimensionless | `pa_pc >= 0`; area ratio at least 1; `InvalidInput` |
| `n`, `molar_mass` | mol; kg/mol | Nonnegative moles with positive sum; positive molar masses; `InvalidInput` |

## Handle errors

Use `?` or match `Error` with a fallback arm. `InvalidInput` names the argument; check that `pc_pe` is not inverted. `OutOfRange` means `t_c` lies outside the species data. `NoSolution` or `NoConvergence` from the frozen or shifting expansion means a state was not found in the common range or in 200 root iterations; for the shifting case, check the options and chamber enthalpy.

## Accuracy

The [report](../validation-report.json) lists `worst` as 0.844 for `characteristic_velocity`, 0.372 for `exhaust_velocity`, 0.586 for `thrust_coefficient`, 0.047 for `rocket_frozen` and 0.421 for `rocket_shifting` (`f64`), and 1.736 (`f64`) and 2.562 (`f32`) for `mach_from_area_ratio`. `worst` is error divided by the row's `u * scale`, compared with its bound `k`, not relative error. The data are synthetic; there is no comparison with CEA or measured engines.

## Pitfalls

Use exit over chamber pressure for `pe_pc`, and its reciprocal for `pc_pe`. Velocities, including `isp_vacuum`, are in m/s, not seconds. `Rocket::cf` assumes ambient pressure equal to exit pressure. The model is ideal-gas, chamber at rest, with no losses, condensed phases or kinetics.

## Related

[Solve gas-phase equilibrium](gas-phase-chemical-equilibrium.md); [compute flame temperature](adiabatic-flame-temperature.md); [mixture properties](mixture-properties-and-temperature.md); [function index](../../README.md#find-a-function).
