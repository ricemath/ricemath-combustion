# X68: oblique and reflected shocks, finite-area combustor

## Search (2026-12-16)

`grep -rniE "oblique|reflected|finite" src` finds no oblique-shock, reflected-shock or
finite-area-combustor function. The only hits for "finite" are `is_finite` checks and the input
rule "finite" in `src/equilibrium_hs.rs`, `src/float.rs`, `src/solver.rs` and `src/reaction.rs`.

Already present (not part of this task):

- `rocket_gamma::normal_shock(gamma, mach) -> Result<[T; 5], Error>` (spec `spec/normalshock.yaml`,
  test `tests/normalshock.rs`).
- `rocket_gamma::mach_from_shock_pressure_ratio(gamma, p2_p1)`.
- `flame::cj_detonation(gamma, q_rt) -> Result<[T; 4], Error>` (spec `spec/cjdetonation.yaml`,
  test `tests/cjdetonation.rs`). The "CJ detonation built" note in the task title refers to this.

## Decisions that defer the work

- `PLAN.md`, section "Later (not 0.1)": "Chapman-Jouguet detonations and shocks, finite-area
  combustors" are listed as later. The CJ detonation and the normal shock were later added as rows;
  no row exists for oblique shocks, reflected shocks or finite-area combustors.
- `PLAN.md`, adjustment 4: the rocket model is the infinite-area chamber (chamber at rest). A
  finite-area combustor changes the model (chamber Mach number, contraction ratio, Rayleigh
  heat-addition and an iteration on the injector pressure). It needs an owner decision on the model.
- `AGENTS.md` 2.1 and 2.2: fixtures come only from `tools/oracle`; a row may not change `tools/` or
  `tests/fixtures/`. The task requires tests with independent reference values (mpmath or a
  published table). No oracle generator for oblique or reflected shocks exists, and this task may
  not add one. A value typed by hand into a test would break the fixture rule.
- `AGENTS.md` 3.1: a function row edits only its own module, test and spec files. A new row needs
  its own module, spec and a PLAN row; this task has no such row.

| Function | Status | Reason |
|---|---|---|
| oblique shock (theta-beta-M, weak and strong branch, detachment check) | left out | no PLAN row, no oracle fixture (AGENTS.md 2) |
| reflected shock (incident normal shock reflected from a wall, one gamma) | left out | same |
| finite-area combustor (contraction ratio, chamber Mach number) | left out | PLAN.md adjustment 4 and "Later"; model decision needed |
| normal shock | already present | `rocket_gamma::normal_shock` |
| CJ detonation | already present | `flame::cj_detonation` |

No public function was added, so no reference test was added and no_std status is unchanged.

## What the owner needs to do to build them

(a) Add a PLAN row for each function (module, spec, test file). (b) Approve an oracle generator in
`tools/oracle/formulas.py` with mpmath (the theta-beta-M relation and the reflected-shock relation
for one gamma are closed form and can be written from Anderson, "Modern Compressible Flow", and
NACA Report 1135; the author of this note did not read these, so the locators are not recorded).
(c) For the finite-area combustor, decide the model (Rayleigh-line heat addition or the
Gordon-McBride finite-area-combustor iteration) and the contraction-ratio inputs.

C and wasm/TypeScript part (X68-C): the document lists no oblique shock, reflected shock or finite-area combustor as built, so no C ABI or wasm export was added.
Go part (X68-GO): the document lists no oblique shock, reflected shock or finite-area combustor as built, and the repository has no such part, so no Go function was added.


Python part (X68-PY): the document lists no oblique shock, reflected shock or finite-area combustor as built, so no ctypes or pyo3 binding was added for this part.

Ada and Perl part (X68-ADAPL): the document lists no oblique shock, reflected shock or finite-area combustor as built, so no Perl binding was added for this part. The Ada port of the built CJ detonation is now in `ada/src/ricemath_combustion_flame.ads` (`CJ_Detonation`, record `CJ_Values`), tested in `ada/tests/cj_detonation_tests.adb` and described in `docs/ada.md`.

MATLAB/Octave and Excel part (X68-MLXL): the document lists no oblique shock, reflected shock or finite-area combustor as built, so no MATLAB, Octave, Office.js or XLL function was added for this part.
