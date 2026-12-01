# Evaluate NASA species polynomials

Evaluate ideal-gas molar heat capacity, enthalpy, entropy and Gibbs energy with NASA 7-term or 9-term polynomials at a temperature in K. `Thermo` returns dimensionless `cp/R`, `h/(R t)`, `s/R` and `g/(R t)` from caller-supplied coefficients. The forms are cited to Gordon and McBride (NASA RP-1311) and McBride, Zehe and Gordon (NASA TP-2002-211556) in the [specs](../../spec/nasa7.yaml) ([9-term](../../spec/nasa9.yaml)); both citations have `read: none`.

## Compute species properties

These synthetic coefficients illustrate the API; they describe no real substance.

```rust
use ricemath_combustion::{Error, GAS_CONSTANT, Nasa7, Nasa9, Thermo};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let seven = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?;
let a = [0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
let nine = Nasa9::new(&[200.0, 6000.0], &[a])?;
let t = 1000.0; // K
println!("cp = {} J/(mol K)", seven.cp_r(t)? * GAS_CONSTANT);
println!("h = {} J/mol", seven.h_rt(t)? * GAS_CONSTANT * t);
println!("s = {} J/(mol K)", seven.s_r(t)? * GAS_CONSTANT);
println!("g = {} J/mol", seven.g_rt(t)? * GAS_CONSTANT * t);
println!("NASA9 cp/R = {}", nine.cp_r(t)?);
assert_eq!(nine.cp_r(t)?, 2.5);
assert!(matches!(
    seven.cp_r(0.0),
    Err(Error::InvalidInput { name: "t", .. })
));
Ok::<(), Error>(())
```

## Inputs

| Name | Unit | Valid range; outside it |
|---|---|---|
| NASA7 bounds | K | Finite `0 < t_low < t_mid < t_high`; `InvalidInput` |
| NASA7 `low`, `high` | Polynomial coefficients | Finite arrays `[a1, ..., a7]`; `InvalidInput` |
| NASA9 bounds, coefficients | K; polynomial coefficients | One to three intervals, one more bound than rows; finite, positive rising bounds and finite rows `[a1, ..., a7, b1, b2]`; `InvalidInput` |
| `t` | K | Finite, positive and inside the inclusive data range; `InvalidInput` or `OutOfRange` |

## Handle errors

Propagate errors with `?`, as above, or match `Error` with a fallback arm because it is non-exhaustive. For `InvalidInput`, correct the named bounds, coefficients or temperature. For `OutOfRange`, obtain data covering the temperature; evaluation does not extrapolate.

## Accuracy

The [validation report](../validation-report.json) gives NASA7 `worst` values for cp/h/s/g of 0.574/0.873/1.523/0.765 (`f64`) and 0.376/0.530/1.037/0.710 (`f32`). NASA9 values are 0.481/0.610/0.917/0.473 and 0.345/0.340/0.781/0.521, respectively. `worst` is error divided by the fixture's `u * scale`, compared with its bound `k`; it is not relative error. These synthetic-data checks do not establish accuracy for real substances. See [validation limits](../../PLAN.md).

## Pitfalls

Use K and molar coefficients, not Celsius or mass-specific data. Multiply by `R`, and by `t` for enthalpy and Gibbs energy. A shared interval bound takes the lower interval. Constructors do not check continuity. Choose `f32` or `f64` consistently; the report measures each separately, with inputs rounded to that type.

## Related

[Compute mixture properties and temperature](mixture-properties-and-temperature.md); [compute reaction enthalpy](reaction-enthalpy-and-stoichiometry.md). Use `mixture_cp_r`, `mixture_h_r` and `mixture_s_r` for sums over species; see the [function index](../../README.md#find-a-function).
