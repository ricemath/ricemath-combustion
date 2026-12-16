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
