# ricemath-combustion

Combustion thermochemistry in Rust for `f32` and `f64`: ideal-gas species data in the NASA 7-term
and 9-term polynomial forms (the caller gives the coefficients), mixture properties, element and
stoichiometry calculations, gas-phase chemical equilibrium by Gibbs-energy minimization at fixed
`(T, p)`, `(H, p)` and `(S, p)`, adiabatic flame temperatures, and ideal rocket performance
(constant gamma, frozen and shifting equilibrium). `no_std`, no allocation (the caller gives the work
memory as slices), no unsafe code, results bit-identical on every platform (all transcendental math
through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (`Float`, `Error`, `Options`, `Thermo`, `System`, the
result types), the NASA 7-term species form, the dense linear solve, the mixture properties and the
temperature inversions, the oracle fixtures of every planned function and the gate. The SkyBuild
factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

Every function is checked against an mpmath oracle at 40 digits (two independent calculations that
must agree), against numpy and scipy in float64 where they have an independent method (the dense
solve and the equilibrium at fixed `T` and `p`), and by properties (derivatives, round trips,
element balance, f32 against f64).

The crate holds no species data. The test species are synthetic (elements X, Y, Z).

```rust
use ricemath_combustion::{Nasa7, Thermo, mixture_cp_r};

// One species with cp/R = 3.5 + 0.0005 t (the same coefficients on both intervals).
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let sp = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap();
assert!((sp.cp_r(1000.0).unwrap() - 4.0).abs() < 1e-12);
let cp = mixture_cp_r(&[sp], &[2.0], 1000.0).unwrap();
assert!((cp - 8.0).abs() < 1e-12);
```

Units: temperatures in K; enthalpies and entropies divided by the gas constant `R`; pressures as
ratios; velocities in m/s with molar masses in kg/mol (`GAS_CONSTANT` in J/(mol K)).

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
