# X69: transport properties

## Transport properties

Search (2026-12-16): `grep -rniE "viscosit|conductiv|diffusion|lennard|transport" src spec` finds no
transport function in `src/` or `spec/`. The only mention is in `PLAN.md`, section "Later (not 0.1)":
"transport properties" is listed as later work.

## Decisions that defer the work

- `PLAN.md` "Later (not 0.1)" lists transport properties; no row exists for them.
- `AGENTS.md` 2.1 and 2.2: fixtures come only from `tools/oracle`; a row may not change `tools/` or
  `tests/fixtures/`. The task requires tests with independent reference values (mpmath or a published
  table). No oracle generator for transport exists and this task may not add one. A value typed by
  hand would break the fixture rule.
- `AGENTS.md` 3.1: a new module needs an edit of `src/lib.rs`, which a row may not make. A new row
  needs its own module, spec and PLAN row.
- `AGENTS.md` 1.4: the crate holds no species data. The caller would pass sigma and epsilon/k; this
  is compatible, but the tests need reference values that cannot be made here.

| Function | Status | Reason |
|---|---|---|
| pure-gas viscosity (Chapman-Enskog, `viscosity_ce`) | left out | no PLAN row, no oracle fixture |
| thermal conductivity, Eucken (`conductivity_eu`) and modified Eucken (`conductivity_meu`) | left out | same |
| binary diffusion coefficient (Chapman-Enskog, `binary_diffusion_ce`) | left out | same |
| mixture viscosity, Wilke (`mix_viscosity_wilke`) and Mason-Saxena (`mix_viscosity_ms`) | left out | same |
| mixture conductivity (Mason-Saxena) | left out | same |

No public function was added, so no reference test was added and the no_std status is unchanged.
The Go port adds no transport function: this file lists none as built.
A follow-up needs: a PLAN row with module `transport`, a lib.rs line, an oracle generator in
`tools/oracle` (mpmath collision integrals), and an owner decision on the methods.

## Chemical kinetics

`PLAN.md` "Later (not 0.1)" deferred chemical kinetics from release 0.1. No decision and no licence
forbids these formulas. All functions are generic over `Float` (`f32`, `f64`), `no_std`, use `libm`
and return `Result<T, Error>`.

| Function | Status | Signature, path or reason |
|---|---|---|
| Arrhenius and modified Arrhenius rate constant | already present | `reaction::arrhenius_rate(a: T, b: T, ea_r: T, t: T)` in `src/reaction.rs` (`b = 0` is the plain form) |
| Reverse rate constant from the equilibrium constant | already present | `reaction::reverse_rate_constant(kf: T, ln_kc: T)` in `src/reaction.rs` |
| Equilibrium constant in concentrations | already present | `reaction::reaction_ln_kc(thermo: &[S], nu: &[T], t: T, p_ref: T)` in `src/reaction.rs` |
| Mass-action rate of progress | already present | `reaction::rate_of_progress(kf: T, kr: T, conc: &[T], nu: &[T])` in `src/reaction.rs` |
| Falloff, Lindemann | built | `falloff::falloff_rate_lindemann<T: Float>(k0: T, kinf: T, m: T) -> Result<T, Error>` |
| Falloff, Troe | built | `falloff::falloff_rate_troe<T: Float>(k0: T, kinf: T, m: T, t: T, p: [T; 3], t2: Option<T>) -> Result<T, Error>` |
| Falloff, SRI | built | `falloff::falloff_rate_sri<T: Float>(k0: T, kinf: T, m: T, t: T, p: [T; 5]) -> Result<T, Error>` |
| Species and mechanism data set | left out | named in `PLAN.md` "Later (not 0.1)": it needs a licence check of the data source and an owner decision. It is outside this task. The caller passes all rate parameters |
| Chemically activated (bimolecular) falloff, pressure-log and Chebyshev rate forms, third-body efficiency sums | left out | not named by the task. The caller computes `m` |
| C, WebAssembly/TypeScript, MATLAB and Excel custom function bindings of the falloff functions | built | follow-up task `COMBUST-X69-TRANSPORT-PROPERTIES-CHEMICA-C`; checked by `capi/tests/falloff.rs` and `wasm/tests/falloff.mjs` |
| Python bindings of the falloff functions | built | ctypes in `python/pyrmathcombustion/_native.py` and pyo3 in `python/pyo3/src/falloff.rs`; `python/tests/test_falloff.py` replays `tests/data/falloff.tsv` at the tolerance of `tests/falloff.rs`, and `python/tests/test_pyo3_functions.py` checks that pyo3 matches ctypes |
| Go bindings of the falloff functions | built | `FalloffRateLindemann`, `FalloffRateTroe` and `FalloffRateSri` in `go/falloff.go` |
| Ada port of the falloff functions | built | `Falloff_Rate_Lindemann`, `Falloff_Rate_Troe` and `Falloff_Rate_Sri` in the generic package `Ricemath_Combustion_Falloff` (`ada/src/`); `ada/tests/falloff_tests.adb` replays `tests/data/falloff.tsv` at the tolerance of `tests/falloff.rs` |
| Perl binding of the falloff functions | built | the `Falloff` module (`perl/lib/Math/RiceMath/Combustion/Falloff.pm`) over the C library, each with a `_f32` twin; `perl/t/04-falloff.t` replays `tests/data/falloff.tsv` at the same tolerance |
| MATLAB/Octave, Excel Office.js and Excel XLL bindings of the falloff functions | built | `ricemath.combustion.falloff_rate_*` (`matlab/generated/`), `COMBUSTION.FALLOFF_RATE_*` in `excel/src/functions.ts` and `excel-xll/src/udf_list.h`; `matlab/tests/test_falloff.m`, `excel/tests/falloff.test.ts` and `excel-xll/tests/falloff.h` replay `tests/data/falloff.tsv` at the f64 tolerance of `tests/falloff.rs` |

Transport properties list nothing built, so there is nothing to bind for that part in MATLAB/Octave
or Excel. The falloff functions are not re-exported at the crate root (contract: `spec/falloff.yaml`). The Go
functions are in package `combustion`. No source text was read for the formulas. The reference values
(`tests/data/gen_falloff.py`, mpmath 1.3.0) and the crate have the same author: the test finds coding
and rounding faults, not a wrong formula.
