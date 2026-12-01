# Compute adiabatic flame temperature

Compute the adiabatic flame temperature in K at constant pressure (`flame_temperature_hp`) or constant volume (`flame_temperature_uv`) for products you specify, and the closed-vessel explosion pressure ratio (`explosion_pressure_ratio`). The balance is `H_products(T) = H_reactants(t_reactants)` or the same with internal energy `U`. The method is cited to Turns, *An Introduction to Combustion*, with `read: none` in the [flame spec](../../spec/flame.yaml).

## Compute the flame temperature at constant pressure or volume

These synthetic species have constant `cp/R = 3.5` and differ only in the enthalpy offset `a6`. They are not real substances. You choose the product moles; no dissociation is computed.

```rust
use ricemath_combustion::{
    Error, Nasa7, explosion_pressure_ratio, flame_temperature_hp, flame_temperature_uv,
};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3500.0, 10.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
let (reactants, products) = ([1.0, 0.0], [0.0, 1.0]); // mol
let t_reactants = 300.0; // K
let t_hp = flame_temperature_hp(&species, &reactants, t_reactants, &products)?;
let t_uv = flame_temperature_uv(&species, &reactants, t_reactants, &products)?;
let ratio = explosion_pressure_ratio(&reactants, t_reactants, &products, t_uv)?;
println!("T(HP) = {t_hp} K, T(UV) = {t_uv} K, p2/p1 = {ratio}");
assert!((t_hp - 1300.0).abs() < 1e-6 && (t_uv - 1700.0).abs() < 1e-6);
assert!((ratio - t_uv / t_reactants).abs() < 1e-9);
Ok::<(), Error>(())
```

For products that dissociate, use `equilibrium_hp` with the reactant enthalpy; see [gas-phase chemical equilibrium](gas-phase-chemical-equilibrium.md).

## Inputs

| Name | Unit | Valid range; outside it |
|---|---|---|
| `thermo` | Species | Nonempty; common temperature range required; `NoSolution` if disjoint |
| `reactants`, `products` | mol | Finite, nonnegative, one per species, positive sum; `InvalidInput` |
| `t_reactants` | K | Finite, positive, inside the common species range; `InvalidInput` or `OutOfRange` |
| `t_products` (pressure ratio) | K | Finite, positive; no species data used; `InvalidInput` |

## Handle errors

Use `?` or match `Error` with a fallback arm. `InvalidInput` names the argument. `NoSolution` means the target enthalpy or energy is not reached in the common range, so check the products and the units. `NoConvergence` follows 200 root iterations. Element balance between reactants and products is not checked.

## Accuracy

The [report](../validation-report.json) lists `worst` for `flame_temperature_hp`, `flame_temperature_uv` and `explosion_pressure_ratio` as 0.238, 0.302 and 0.221 (`f64`) and 0.303, 0.259 and 0.171 (`f32`). `worst` is error divided by the row's `u * scale`, compared with its bound `k`, not relative error. The reference is mpmath at 40 digits with a bisection check (route S). The data are synthetic; this is not a comparison with measured flames.

## Pitfalls

Give temperatures in K, not degrees Celsius. The product moles are fixed, so the result is the temperature for that composition only; real flames with dissociation are cooler. The constant-volume temperature is above the constant-pressure one. `explosion_pressure_ratio` returns `p2/p1`, not a pressure.

## Related

[Compute mixture enthalpy and temperature](mixture-properties-and-temperature.md); [solve equilibrium](gas-phase-chemical-equilibrium.md); [rocket performance](ideal-rocket-performance.md); [function index](../../README.md#find-a-function).
