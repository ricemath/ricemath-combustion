# Compute mixture properties and temperature

Compute fixed-composition ideal-gas heat capacity, enthalpy and entropy, or recover temperature in K from enthalpy or entropy with an Illinois regula-falsi root search. The [mixture spec](../../spec/mixture.yaml) defines the extensive sums and entropy mixing term; [PLAN D9](../../PLAN.md) defines the root search.

## Compute properties and invert temperature

The species below are synthetic. Moles are in mol; pressure is relative to the species reference pressure.

```rust
use ricemath_combustion::{
    Error, GAS_CONSTANT, Nasa7, mixture_cp_r, mixture_h_r, mixture_s_r,
    temperature_from_enthalpy, temperature_from_entropy,
};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
let n = [1.0, 3.0]; // mol
let t = 1800.0; // K
let p_ratio = 1.0; // p / reference pressure
let h_r = mixture_h_r(&species, &n, t)?;
let s_r = mixture_s_r(&species, &n, t, p_ratio)?;
let from_h = temperature_from_enthalpy(&species, &n, h_r)?;
let from_s = temperature_from_entropy(&species, &n, s_r, p_ratio)?;
println!(
    "Cp = {} J/K, H = {} J, S = {} J/K",
    mixture_cp_r(&species, &n, t)? * GAS_CONSTANT,
    h_r * GAS_CONSTANT,
    s_r * GAS_CONSTANT
);
println!("T from H = {from_h} K; T from S = {from_s} K");
assert!((from_h - t).abs() < 1e-9 && (from_s - t).abs() < 1e-9);
Ok::<(), Error>(())
```

## Inputs

| Name | Unit | Valid range; outside it |
|---|---|---|
| `thermo`, `n` | Species; mol | Matching lengths, finite nonnegative moles with positive finite sum; `InvalidInput` |
| `t` | K | Finite, positive, in every species range; `InvalidInput` or `OutOfRange` |
| `p_ratio` | Dimensionless | Finite and positive; `InvalidInput` |
| `h_r`, `s_r` | mol K; mol | Finite targets (`H/R`, `S/R`); `InvalidInput` if nonfinite, `NoSolution` if not bracketed in the common data range |

## Handle errors

Use `?` to propagate failures. Match the named `InvalidInput` to fix moles, target or pressure. For `OutOfRange`, correct the temperature or supply data covering it. For `NoSolution`, check the target units and common temperature range; do not extrapolate. A root search can return `NoConvergence`; inspect the coefficients and target before retrying. Use a fallback arm when matching `Error`.

## Accuracy

The [report](../validation-report.json) lists `worst` for Cp/H/S as 0.895/1.503/0.940 (`f64`) and 0.659/0.596/1.410 (`f32`). Enthalpy/entropy inversion values are 0.663/0.727 (`f64`) and 0.586/0.606 (`f32`). `worst` is error divided by the fixture's `u * scale`, compared with its bound `k`, not relative error. The spec uses a rounding scale that accounts for inversion conditioning. Synthetic-data checks are not accuracy guarantees for real mixtures.

## Pitfalls

`H/R` is not J; divide an energy in J by `GAS_CONSTANT` before inversion. Cp and S are extensive, not per mole of mixture. Entropy includes mixing and pressure terms. Every species is evaluated, even with zero moles; its data range still matters. Do not expect `f64` residuals from `f32`; use the type's validation bounds and avoid subtracting nearly equal energies.

## Related

[Evaluate species polynomials](nasa-species-polynomials.md); [solve chemical equilibrium](gas-phase-chemical-equilibrium.md). Use `mixture_u_r` for internal energy and `equilibrium_hp` for composition changes; see the [function index](../../README.md#find-a-function).
