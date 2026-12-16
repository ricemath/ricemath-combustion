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
