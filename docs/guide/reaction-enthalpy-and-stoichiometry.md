# Compute reaction enthalpy and stoichiometry

Compute reaction enthalpy divided by R in K, the natural logarithm of the pressure equilibrium constant Kp, and stoichiometric oxidizer-to-fuel and equivalence ratios from element valences. These ideal-gas relations are cited to Gordon and McBride (NASA RP-1311) and Turns in the [reaction spec](../../spec/reaction.yaml), with `read: none`.

## Compute reaction and mixture ratios

This synthetic example converts between two species with the same elemental formula; it describes no real reaction.

```rust
use ricemath_combustion::{
    Error, GAS_CONSTANT, Nasa7, element_totals, equivalence_ratio, reaction_h_r,
    reaction_ln_kp, stoichiometric_ratio,
};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let d = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?,
    Nasa7::new(200.0, 1000.0, 6000.0, d, d)?,
];
let nu = [-1.0, 1.0]; // reactant negative, product positive
let t = 1000.0; // K
println!(
    "reaction enthalpy = {} J/mol of reaction; ln Kp = {}",
    reaction_h_r(&species, &nu, t)? * GAS_CONSTANT,
    reaction_ln_kp(&species, &nu, t)?
);
let mut b = [0.0];
element_totals(&[2.0, 2.0], &[1.0, 3.0], &mut b)?;
println!("element totals = {b:?} mol of atoms");
let (v, fuel, oxidizer) = ([1.0, -2.0], [2.0, 0.0], [0.0, 2.0]);
let ratio = stoichiometric_ratio(&v, &fuel, &oxidizer)?;
let phi = equivalence_ratio(&v, &fuel, &oxidizer, ratio)?;
println!("stoichiometric oxidizer/fuel = {ratio}; equivalence ratio = {phi}");
assert_eq!(phi, 1.0);
Ok::<(), Error>(())
```

## Inputs

| Name | Unit | Valid range; outside it |
|---|---|---|
| `formula`, `n`, output `b` | Atoms/species; mol; mol atoms | Nonempty `b`, matrix length `n.len() * b.len()`, finite matrix entries, finite nonnegative `n`; `InvalidInput` |
| `valence`, `fuel`, `oxidizer` | Signed valence; mol atoms per fuel or oxidizer unit | Equal lengths, finite entries; `InvalidInput`. Fuel valence sum positive and oxidizer sum negative; otherwise `NoSolution` |
| `ratio` | Oxidizer units / fuel unit | Finite and positive; `InvalidInput` |
| `nu` | Stoichiometric coefficients | One finite signed value per species; `InvalidInput` |
| `t` | K | Finite, positive, in every species range; `InvalidInput` or `OutOfRange` |

## Handle errors

Propagate errors with `?`, or match `Error` with a fallback arm. Correct lengths and named nonfinite inputs for `InvalidInput`. For `NoSolution`, check the element valences and fuel/oxidizer signs. For `OutOfRange`, supply coefficients covering the temperature.

## Accuracy

The [report](../validation-report.json) gives `worst` for element totals/stoichiometric ratio/equivalence ratio of 0.549/0.488/0.325 (`f64`) and 0.281/0.252/0.168 (`f32`). Reaction enthalpy/ln Kp values are 0.439/0.368 (`f64`) and 0.592/0.425 (`f32`). `worst` is error divided by the fixture's `u * scale`, compared with its bound `k`; it is not relative error. These are synthetic-data checks, not real-substance accuracy claims.

## Pitfalls

Keep the fuel and oxidizer element vectors on the same mole or mass basis. The ratio is oxidizer/fuel; equivalence ratio is stoichiometric ratio divided by supplied ratio. `formula` is stored by element rows, not species rows. `nu` must describe the intended balanced reaction; the reaction functions do not check balance. Kp uses pressures relative to the species reference pressure. Keep ln Kp in logarithmic form to avoid overflow, especially with `f32`. Even species with zero `nu` must cover `t`; avoid Celsius and do not confuse `reaction_h_r` with J/mol.

## Related

[Evaluate species polynomials](nasa-species-polynomials.md); [solve chemical equilibrium](gas-phase-chemical-equilibrium.md). Use `element_totals` to build `System::new`; see the [function index](../../README.md#find-a-function).
