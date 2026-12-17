# X67: condensed species, ions, combined Newton system

## Condensed species

Search of `src/` (2026-12-15): `grep -rni condensed src` finds one hit, the module doc of
`src/equilibrium_tp.rs` line 14: "Gas phase only (no condensed species in 0.1)". No function
for condensed species or phase checks exists.

Recorded decisions that defer the work:

- `PLAN.md`, "Adjustments to the plan row THERMO-8", item 3: no condensed species, no ions and
  no transport properties in 0.1.
- `PLAN.md`, section "Later (not 0.1)": condensed species and phase checks are a later release.
- `AGENTS.md` 1.4: the crate holds no species data. A published example with a condensed phase
  (for example in NASA RP-1311) needs real species data, so it cannot be a fixture here.
- `AGENTS.md` 2.1 and 2.2: fixtures come only from `tools/oracle` and a row may not change
  `tools/`, `tests/fixtures/` or `src/lib.rs`. A reference test with an independent value
  needs a new oracle generator, which is outside this task's scope.

| Function | Status | Reason or evidence |
|---|---|---|
| condensed-species function (any) | left out | deferred by PLAN.md (0.1 scope), see above |
| phase check (include or remove a condensed phase) | left out | same; no oracle fixture exists |

No public function was added. no_std status is unchanged. To build this later the owner needs to
(a) release the 0.1 scope, (b) approve an oracle generator for a condensed-phase case, and
(c) decide the species-data licence question.

## Ions

Search of `src/` (2026-12-15): `grep -rniE "electron|charge|ionized" src` finds no hit about
charged species. `System` holds elements and formula counts only; there is no electron species
and no charge-balance row. No ion function exists.

Recorded decisions that defer the work:

- `PLAN.md`, "Adjustments to the plan row THERMO-8", item 3: no ions in 0.1.
- `PLAN.md`, section "Later (not 0.1)": ions are a later release.
- `AGENTS.md` 1.4 and 2: the crate holds no species data, and fixtures come only from
  `tools/oracle`. A published ionized case (for example in NASA RP-1311) needs real species
  data, and a row may not change `tools/` or `tests/fixtures/`, so no independent reference
  value can be made in this task.

| Function | Status | Reason or evidence |
|---|---|---|
| ionized equilibrium with electron species and charge balance | left out | deferred by PLAN.md; no oracle fixture |
| charge-sum check (sum of species charges is zero) | left out | needs the ion solver |

## Combined Newton

Search of `src/` (2026-12-15): `equilibrium_tp` solves the gas phase only, with a Newton system
in `ln n` and element multipliers (`src/equilibrium_tp.rs`). `equilibrium_hp` and `equilibrium_sp`
wrap it in a root search on the temperature. `PLAN.md`, adjustment 5 states that this is not the
combined Newton system with `d ln T` of Gordon and McBride (NASA RP-1311), and "Later (not 0.1)"
lists that system as a later release. No combined gas, condensed and ionized Newton function
exists, and it depends on the condensed and ion parts, which are both left out.

| Function | Status | Reason or evidence |
|---|---|---|
| combined Newton iteration (gas, condensed, ions) | left out | deferred by PLAN.md; depends on condensed and ion functions that are left out |
| non-convergence returns the crate error | already present | `equilibrium_tp` returns `Error::NoConvergence` and does not panic (`src/equilibrium_tp.rs`, doc line 100) |

No public function was added. No Rust code, test or fixture changed. To build this later the
owner needs to release the 0.1 scope, approve oracle generators for ionized and condensed
cases, and decide the species-data licence question.

## Equilibrium cp, gamma and sound speed

Search of `src/` (2026-12-15): `grep -rniE "sound|gamma_s|isentropic" src` finds only the frozen
functions in `src/rocket_frozen.rs` and the ideal-gas relations in `src/rocket_gamma.rs`. No
shifting-equilibrium `cp`, isentropic exponent or sound speed exists. `rocket_shifting` gets its
exit state by an equilibrium root search at fixed entropy and pressure (`equilibrium_sp`), not by
composition derivatives.

Recorded decisions that defer the work:

- `PLAN.md`, section "Later (not 0.1)": "derivatives of the equilibrium (equilibrium `cp`, gamma
  and speed of sound)" is a later release.
- The derivatives need the composition response to `d ln T` and `d ln P` from the combined Newton
  system of Gordon and McBride (NASA RP-1311). That system is left out (see above).
- `AGENTS.md` 2.1 and 2.2: an independent reference value needs a new oracle generator under
  `tools/` and a fixture; a row may not change either. Writing a reference value by hand is not
  allowed.
- `AGENTS.md` 3.1: a row may not add to `src/lib.rs`, so a new public function cannot be exported.

| Function | Status | Reason or evidence |
|---|---|---|
| frozen gamma: `frozen_gamma<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error>` | already present | `src/rocket_frozen.rs` |
| frozen sound speed: `frozen_sound_speed<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], molar_mass: &[T], t: T) -> Result<T, Error>` | already present | `src/rocket_frozen.rs` |
| equilibrium (shifting) cp | left out | deferred by PLAN.md; needs combined Newton; no oracle fixture |
| equilibrium gamma (isentropic exponent) | left out | same |
| equilibrium sound speed | left out | same; the check "equilibrium < frozen" waits for the function |

No public function was added. No Rust code, test or fixture changed. To build this later the owner
needs to release the 0.1 scope, build the combined Newton system, approve an oracle generator
(mpmath, finite differences of equilibrium states) and allow the export in `src/lib.rs`.

## Summary of all X67 functions

| Part | Built | Already present | Left out |
|---|---|---|---|
| Condensed species, phase check | none | none | both |
| Ions, charge check | none | none | both |
| Combined Newton | none | non-convergence error | combined iteration |
| Equilibrium cp, gamma, sound speed | none | frozen gamma, frozen sound speed | all three equilibrium forms |

No function was built, so no reference test was added. The checks "equilibrium sound speed is
lower than frozen" and "non-reacting equilibrium values equal frozen values" have no function to
test yet. `docs/sverif/expansion.md` ("Later-list reconciliation") also records that the
deferral of equilibrium cp, gamma and sound speed still holds; its candidates S1 and S2 are
proposals, not an authorization.

Go (`go/`): this file lists nothing built, so no Go function, test or port was added for X67.

C ABI (`capi/`) and wasm/JavaScript/TypeScript (`wasm/`): this file lists nothing built, so no export, test or type declaration was added for X67.

Python (ctypes and pyo3, `python/`): this file lists nothing built, so no Python binding or test was added for X67.

MATLAB/Octave and Excel (Office.js and XLL): this file lists nothing built, so no MATLAB/Octave function, Excel function, test or port was added for X67.

Ada (`ada/`) and Perl (`perl/`): this file lists nothing built, so no Ada function, Perl binding or test was added for X67.
