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
A follow-up needs: a PLAN row with module `transport`, a lib.rs line, an oracle generator in
`tools/oracle` (mpmath collision integrals), and an owner decision on the methods.

## Chemical kinetics

Search (2026-12-16): `grep -rniE "arrhenius|lindemann|troe|falloff|kinetic|rate const" src`.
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
| Python, C, WebAssembly and other language bindings of the falloff functions | left out | the task adds functions to the Rust crate only |

The falloff functions are in `src/falloff.rs`, not re-exported at the crate root; their contract is in
`spec/falloff.yaml`. The Go port test (`TestEveryRustFunctionHasAGoFunction`) lists the ported modules
by name and does not include `falloff`: ports to Go and the other languages need a follow-up task. No source text was read for the formulas (`read: none`);
they are written from the mathematics. The reference values of `tests/falloff.rs` are in
`tests/data/falloff.tsv`, made by `tests/data/gen_falloff.py` with mpmath 1.3.0 at 40 digits. The
formulas of the script and of the crate were written by the same author: the test finds coding and
rounding faults, not a wrong formula.
