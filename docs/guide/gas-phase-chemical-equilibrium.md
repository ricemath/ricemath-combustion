# Solve gas-phase chemical equilibrium

Solve ideal-gas chemical equilibrium composition in mol by Gordon-McBride Gibbs-energy minimization at fixed temperature in K and pressure, or at fixed enthalpy or entropy and pressure. The method is cited to Gordon and McBride, NASA RP-1311, with `read: none` in the [TP spec](../../spec/equilibrium_tp.yaml) and [HP/SP spec](../../spec/equilibrium_hs.yaml).

## Compute equilibrium composition

These synthetic species represent a diatomic molecule and its atom. No real-substance data are included.

```rust
use ricemath_combustion::{
    Error, Nasa7, Options, System, element_totals, equilibrium_tp, equilibrium_work_len,
};
let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
let formula = [2.0, 1.0]; // one element row; molecule then atom
let b = [2.0]; // mol of atoms
let system = System::new(&species, &formula, &b)?;
let mut n = [0.0; 2]; // cold start; overwritten with mol of species
let mut work = [0.0; 10]; // (elements + 1)(elements + 2) + 2 * species
assert_eq!(
    work.len(),
    equilibrium_work_len(system.elements(), system.species())
);
let state = equilibrium_tp(&system, 1000.0, 1.0, &Options::default(), &mut n, &mut work)?;
println!(
    "T = {} K, total = {} mol, species = {n:?} mol",
    state.t, state.n_total
);
let mut balanced = [0.0];
element_totals(&formula, &n, &mut balanced)?;
assert!((balanced[0] - b[0]).abs() < 1e-9);
Ok::<(), Error>(())
```

For constant enthalpy, call `equilibrium_hp` with `h_r = mixture_h_r(reactants, moles, t_reactants)` and the same element totals. This gives an adiabatic flame temperature with dissociation. For constant entropy, call `equilibrium_sp` with `s_r = mixture_s_r(...)` including mixing and pressure. Both return temperature and overwrite `n`; both use the same work size.

## Inputs

| Name | Unit | Valid range; outside it |
|---|---|---|
| `System` species, `b`, `formula` | Species; mol atoms; atoms/species | Nonempty species and `b`; finite nonnegative totals with positive finite sum; finite nonnegative matrix of `elements * species` entries; `InvalidInput` |
| `t` (TP) | K | Finite, positive, in the common species range; `InvalidInput` or `OutOfRange` |
| `p_ratio` | Dimensionless | Finite positive pressure / species reference pressure; `InvalidInput` |
| `h_r` (HP), `s_r` (SP) | mol K; mol | Finite `H/R`, `S/R` on the `b` basis; `InvalidInput` if nonfinite, `NoSolution` if no bracket is found |
| `options` | Dimensionless; count | Finite `0 < tol < 1`, `max_iter >= 1`; `InvalidInput` |
| `n`, `work` | mol; scratch values | `n` length equals species count, work length at least `equilibrium_work_len`; `InvalidInput` |

## Handle errors

Use `?` or match `Error` with a fallback arm. Correct named inputs and buffer sizes for `InvalidInput`; obtain covering species data for `OutOfRange`. For `NoSolution`, check the target, element balance and common temperature range. For `Singular`, check for dependent element rows or an element absent from all species. For `NoConvergence`, check feasibility and coefficients, try a cold start, and review `Options` before increasing its iteration limit. Treat output moles as a result only after success.

## Accuracy

The [report](../validation-report.json) lists TP/HP/SP `worst` as 0.001/0.000/0.000 (`f64`) and 0.621/0.058/0.008 (`f32`). Printed zeros are rounded report values, not exactness claims. `worst` is error divided by the fixture's `u * scale`, compared with its bound `k`, not relative error. TP has 178 scipy comparison rows for `f64` and 172 for `f32`; HP/SP use independent mpmath route S instead of X. The specs give mole bounds `1e-9 |o| + 1e-12 N` (`f64`) and `2e-3 |o| + 1e-6 N` (`f32`), where `o` is the reference species amount and `N` the reference total. Synthetic-data validation does not establish accuracy for real mixtures.

## Pitfalls

Store the formula by element rows; `b` counts atoms, not molecules. Include every allowed gas species; condensed phases and ions are outside this model. All-positive finite `n` requests a warm start; otherwise the solver starts cold. Work storage is caller-owned and needs no heap allocation. Default tolerance is `sqrt(EPSILON)` with 200 iterations per TP solve. Do not impose an `f64`-sized tolerance on `f32`; trace species need the absolute term in the mole bound.

## Related

[Compute mixture enthalpy and entropy](mixture-properties-and-temperature.md); [compute element totals and reaction constants](reaction-enthalpy-and-stoichiometry.md). Use `equilibrium_hp` for dissociating flames and `equilibrium_sp` for isentropic states; see the [function index](../../README.md#find-a-function).
