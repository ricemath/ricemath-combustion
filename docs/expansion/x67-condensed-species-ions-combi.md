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
