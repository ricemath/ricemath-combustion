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
| Finite-area combustor | Implemented in Rust below; bindings remain separate tasks. |
| Reflected-shock bindings in C, wasm/TypeScript, Go, Python, Ada, Perl, MATLAB/Octave and Excel | Left to subsequent language tasks; this task changes only the Rust API and its references and documentation. Use the signature and result order above. |

All Rust reflected-shock functionality requested by REFLECTED-SHOCK-RS is implemented.

## Rust finite-area combustor (2026-12-22)

`rocket_finite_area` is a public module. NASA RP-1311 Part I sections 6.1, 6.2 and
6.4 were read directly; equations and provenance are recorded in the spec and
PROVENANCE.md. No upstream code, fitted starting estimates or species data is used.

```rust
pub fn rocket_finite_area<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>, molar_mass: &[T], input: FiniteAreaInput<T>,
    n_injector: &mut [T], n_combustor: &mut [T], n_exit: &mut [T], work: &mut [T],
) -> Result<FiniteAreaRocket<T>, Error>
pub fn rocket_finite_area_with_options<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>, molar_mass: &[T], input: FiniteAreaInput<T>,
    options: &Options<T>, n_injector: &mut [T], n_combustor: &mut [T],
    n_exit: &mut [T], work: &mut [T],
) -> Result<FiniteAreaRocket<T>, Error>
```

Inputs: `FiniteAreaInput { h_r, pinj_ratio, pinj_pe, ac_at }`, where `h_r` is in
mol K, `pinj_ratio > 0` is injector/reference pressure, `pinj_pe > 1` is
injector/exit pressure, and `ac_at >= 1` is chamber/throat area. All are finite.
Masses are positive kg/mol, one per species, and must conserve reaction mass.
Each output composition has one slot per species, in system element normalization;
work length is `equilibrium_work_len(elements, species)`.

`FiniteAreaRocket { injector, combustor, p_inf_ratio, rocket }` contains two
`CombustorState { t, p_ratio, velocity, n_total }` values (K, static/reference
pressure, m/s, mol). Injector velocity is zero; the combustor end is subsonic,
sonic at area one. The three caller slices preserve the full station compositions.
`p_inf_ratio` is the fictitious stagnation/reference pressure. The embedded
`Rocket` uses fictitious stagnation temperature and pressure in `t_chamber`,
`pt_pc` and `cstar`, as in RP-1311 equation 6.11. Its remaining fields have the
existing Rocket units and conventions: `cf` is momentum-only; `isp_vacuum` is m/s.
The exit must be below the throat pressure. No allocation or new errors are needed.

The independent generator writes separate f64/f32 tables from 70-digit mpmath
balances and float64 SciPy simultaneous balances. Tests cover both precisions,
chemical-equilibrium composition changes, momentum/energy/continuity, nozzle
entropy, invalid inputs and the infinite-area limit. The old functions are unchanged.

Left out: frozen FAC flow (the report only permits equilibrium FAC), assigned
mass-flow-per-area input (only the requested area-ratio input is implemented),
and all language bindings (reserved for subsequent tasks). No requested Rust
finite-area functionality remains deferred.

## Language binding progress (2026-12-22)

C now exports reflected shock, finite-area rocket and the explicit-options variant
for double and float. Java offers the same three functions with record results,
automatic workspace and callback exception containment. C and Java replay both
reference tables in place with the Rust tolerances and check invalid input.
The MATLAB and R header generators now recognize the new result types.

The remaining language work is not complete: Python ctypes and PyO3 wrappers, Perl,
R user documentation,
Fortran, COBOL, Excel XLL, Go, Ada, WebAssembly/JavaScript and the Excel add-in.
These languages are capable of supporting the functions; none is excluded.

R now has generated nested records and reference replay for both precisions.

MATLAB/Octave generated adapters now compile and test both precisions, invalid
inputs, nested station/nozzle records, and default/options equivalence. Reflected
shock replays its reference tables; FAC checks one row per chemistry mode and
precision, using the Rust tolerance. The user page has tested example outputs.
Python ctypes and direct PyO3 wrappers remain pending together.

## Ada CJ detonation

The native Ada port of CJ detonation is in `ada/src/ricemath_combustion_flame.ads` and `.adb`. `CJ_Detonation` returns `CJ_Values` for `Float` and `Long_Float`; see `docs/ada.md`. Reflected-shock and finite-area combustor bindings remain separate tasks.

## Go reflected shock and finite area

Go now has `ReflectedShock`, `RocketFiniteArea` and `RocketFiniteAreaWithOptions` (native ports, see `docs/go.md`). Ada still lacks these and the Newton, derivative, sound-speed, condensed and ion equilibrium functions.
