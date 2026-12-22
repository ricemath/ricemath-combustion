# X68: oblique and reflected shocks, finite-area combustor

## Rust reflected normal shock (2026-12-22)

Implemented in `src/reflected_shock.rs`, available through its public module:

```rust
// ricemath_combustion::reflected_shock
pub fn reflected_shock<T: Float>(gamma: T, mach: T) -> Result<[T; 4], Error>
```

Inputs are dimensionless finite `gamma > 1`, followed by finite incident `mach >= 1`.
The incident front travels into gas at rest. Gamma is the same in every region.
The result is `[Mr, p3/p2, rho3/rho2, T3/T2]`: region 2 is behind the incident front;
region 3 is behind the reflected front and at rest at the wall. `Mr` is measured
relative to the moving gas of region 2. Mach 1 gives four ones. Both float types work.
Invalid inputs give `Error::InvalidInput` naming `gamma` first, then `mach`.
No options, allocation or work memory are required.

The module derives its equations from mass, momentum and energy jumps. No paper,
report, book, fitted constant or upstream code was used (`read: none`, `locator: missing`).
`spec/reflected_shock.yaml` records the method and the validation routes.
`tools/oracle/gen_reflected_shock.py` generates both `tests/data/reflected_shock*.tsv`
tables: 80-digit analytic jumps, a separate mpmath energy solve and a SciPy conservation
solve. `tests/reflected_shock.rs` replays them and checks conservation, weak limits,
invalid arguments and extreme finite inputs.

Already present: `rocket_gamma::normal_shock(gamma, mach) -> Result<[T; 5], Error>`,
`rocket_gamma::mach_from_shock_pressure_ratio(gamma, p2_p1) -> Result<T, Error>` and
`flame::cj_detonation(gamma, q_rt) -> Result<[T; 4], Error>`.

## Left out and binding follow-up

| Item | Status and reason |
|---|---|
| Oblique shock | Covered by `ricemath-fluid-compressible`; outside this Rust task. |
| Finite-area combustor | Still deferred: PLAN.md adjustment 4 uses an infinite-area chamber; the finite-area model needs an owner decision. |
| Reflected-shock bindings in C, wasm/TypeScript, Go, Python, Ada, Perl, MATLAB/Octave and Excel | Left to subsequent language tasks; this task changes only the Rust API and its references and documentation. Use the signature and result order above. |

All Rust reflected-shock functionality requested by REFLECTED-SHOCK-RS is implemented.
