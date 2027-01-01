# SVERIF follow-ups (recheck 5)

Grade: B (finding F1). Recheck 5 ran on base commit a22d8fdb. It did not take `repaired` as proof:
`cargo test --offline --locked -j 2 --test sverif --test sverif_repairs` passes (23 tests, 0 ignored),
regenerating `tools/sverif/fresh_points.py --date 2027-01-01` leaves `tests/sverif/generated/fresh_points.tsv`
byte for byte unchanged, and `cd capi && cargo test --offline --test replay` passes (3 tests).
No code was corrected in this task. The rows below are still open; each one is a statement that no
test or command proves yet. Fresh-point repairs are closed and are not listed.

F1 (grade B): open statements, one row each.

| Statement | Disposition | Reason |
|---|---|---|
| D1.17 | open | The Float sealing negative compile test and a field-by-field shared-API consumer are not yet present. Existing compilation proves only successful callers, not rejection of external Float implementations. |
| D1.19 | open | The immutable PLAN.md Later list and the original DOD exclusions predate implemented condensed/ion/finite-area modules. Reconciliation needs an owner-approved scope baseline; this repair does not change PLAN.md or redefine the checklist. |
| D1.20 | open | The upstream catalog is unavailable offline. The task forbids fetching pages and AGENTS.md forbids reading upstream equilibrium program code. Only this repository API is checked; no upstream completeness claim is made. |
| D1.22 | open | PLAN.md Later still lists implemented extensions. The task does not authorize editing that plan; release-scope wording must be reconciled against the owner-approved scope before this statement can pass. |
| D2.10 | open | Fresh frozen_gamma and frozen_sound_speed points now pass 32 eps derivative condition bounds. Full rocket_frozen output fresh points and the spec throat-specific bounds remain to be added; fixture replay alone is not fresh evidence. |
| D2.11 | open | No fresh rocket_shifting state is added by this repair. Independent chamber/exit/throat reference generation and output-specific spec bounds are still required; existing fixture replay is not substituted for that evidence. |
| D3.1 | open | Only cj_detonation nonfinite/domain checks and the existing module error rows are covered. A parameter-by-parameter first-invalid-argument table for every scoped function in both precisions is still required. |
| D3.2 | open | Constructor fixture replay exists, but no fresh exhaustive constructor invalid-bound/coefficient table is added here. It must cover both polynomial forms and both precisions before this statement passes. |
| D3.3 | open | Existing fixture interval-bound rows are not a fresh statement probe for every species/property/type. Add next-representable temperatures at every endpoint and shared bound. |
| D3.4 | open | The existing NASA7 tests provide interval evidence, but no new both-precision distinguishable-coefficient immediate-neighbor probe is supplied. Equality alone cannot prove neighbor interval selection. |
| D3.5 | open | Existing per-module invalid-input fixtures are partial evidence. The complete fresh matrix of mismatches, zero/negative moles and exterior targets for all listed mixture/reaction/flame functions remains unwritten. |
| D3.7 | open | Only cj_detonation paired faults and existing module validation-order tests cover part of this statement. A complete System/Options/function paired-fault matrix in both precisions is still required. |
| D3.9 | open | Singular dense/C error witnesses exist, but the fresh both-precision public equilibrium case with an unrepresented element still needs a statement-specific probe. |
| D3.11 | open | The endpoint/exterior matrix for all H/S equilibrium, mixture, flame and preheat roots remains incomplete. Interior round trips and fixture endpoints do not prove every fresh endpoint/exterior combination. |
| D3.12 | open | New two-precision nozzle round trips avoid the singular limits. Full closure still needs next-representable gamma, pressure and area limits with analytically conditioned error bounds for both branches. |
| D3.13 | open | Existing rocket validation_order_and_domains covers frozen f64 inputs; the full fresh shifting/frozen both-precision throat-crossing and unreachable-target table remains to be added. |
| D3.14 | open | New CJ/shock identity and flame-loss probes pass in both precisions. Invalid neighboring kinetic/shock/detonation regimes and the full extension check order are not all covered by these positive identity tests. |
| D3.15 | open | No precision-overflow witness was added. A fresh valid f64 case with a bounded finite or documented-error f32 outcome is required; a successful ordinary f32 case is not evidence of overflow handling. |
| D3.16 | open | Existing C witnesses cover all five error kinds; the new probes add OutOfRange and NoConvergence. A fresh core-only both-precision witness per variant with every diagnostic field still needs to be assembled. |
| D4.1 | open | Existing f64 polynomial derivative tests are partial evidence. Both-precision differentiation bounds must include truncation and rounding for NASA7/NASA9; a bare finite-difference tolerance cannot close this statement. |
| D4.6 | open | The zero-delta-n lnKc/lnKp identity is now tested exactly in both precisions by probes::d4_5_and_6_reaction_identities. The reaction enthalpy derivative/Cp check still needs an independently justified differentiation error bound. |
| D4.9 | open | No Gibbs-energy alternative-feasible-composition sweep or independent element-potential residual probe is added. Element conservation and agreement of starts do not establish minimality. |
| D4.11 | open | New independent equilibrium HP/SP oracle outputs check solutions, but a separate both-precision forward target recovery/TP agreement property test remains to be written. Oracle agreement alone does not replace that property. |
| D4.12 | open | Existing energy_conservation_and_hotter_flames is f64 only. The fresh both-precision exothermic Cp/Cv ordering and energy-reconstruction test still needs conditioned energy bounds. |
| D4.15 | open | Existing sonic_throat_and_expansion is partial f64 evidence and uses 1e-5 for sonic agreement rather than the DOD 1e-6. Full entropy/energy, maximal flux and both-precision throat checks remain required; the bound was not silently widened. |
| D4.16 | open | The shifting/frozen ordering property is not newly tested in both precisions. A dissociating fresh common chamber and reconstruction through equilibrium_hp are required. |
| D4.19 | open | New probes::d4_18_and_19_shock_and_cj_limits checks exact sonic outputs, subsonic downstream Mach, monotone stagnation loss and pressure-jump inverse in both precisions. A quantified approach-to-sonic sweep beyond one nearby point remains required. |
| D5.4 | open | The C optional-null-detail fault probe and complete write-once detail witness remain absent. Existing successful null-detail use does not prove null-detail fault behavior. |
| D5.5 | open | wasm/tests/replay.mjs checks generic calls and three named members only. A fresh named-member versus generic-call comparison for every one of the 40 mapped functions remains required. |
| D5.6 | open | wasm/tests/errors.mjs checks ten invalid extension calls, but does not force all statuses 1 through 5 and boundary statuses 6 through 8/100 with every error field. No full-error claim is made. |
| D5.10 | open | python/tests/test_part1.py compares native error diagnostics when such records exist, but does not independently require witnesses for every status and every detail field. A complete explicit status inventory is still required. |
| D5.11 | open | capi/tests/replay.rs still lacks species callbacks for 23 of the 40 mapped functions. Add a caller-owned asymmetric NASA callback adapter and replay these functions in both precisions before binding parity can be claimed. |
| D5.12 | open | No complete asymmetric-species round trip over C, wasm, Go and Python with every structured result field is added. Existing ordinary replay cannot rule out consistent coefficient/field permutations across all interfaces. |
| D6.1 | open | A complete public function/type/field/constant documentation inventory with semantic units, domain, errors and citations remains absent. check_fn_docs.py checks sections only and cannot certify their content. |
| D6.2 | open | No all-callable/all-surface example inventory exists. Existing doctests and page-example tests are partial evidence; their passing output cannot establish that every callable has an example. |
| D6.3 | open | No precision-policy discrimination probe is added. Distinguishing one-rounding coefficient formulas from caller-type algorithms requires a documented policy and carefully chosen inputs for each category. |
| D6.4 | open | No full dimensional audit of signatures, fields and examples is added. Existing unit descriptions are not a completed audit of ratio orientation, pressure reference and impulse units. |
| D6.5 | open | The bibliography retains honestly unread citations. The task forbids fetching pages, so unread sources/locators cannot be independently confirmed here. Do not invent locators or treat the source catalog as proof that a source was read. |
| D7.1 | open | tools/check_fixtures.py verifies generated-file/source hashes, but no complete code-dependency audit of every oracle route is supplied here. Hash agreement alone does not prove independence or absence of hand-entered references. |
| D7.2 | open | New dense/nozzle/frozen/equilibrium bounds are explained and preserved, but not every original numerical/property assertion has been compared against its spec. Assertions outside the focused SVERIF replay still need their own audit. |
| D7.3 | open | The fresh header identifies upstream numpy/scipy versions and uses a dash for unavailable X; full retained/dropped route-X counts and S-substitute counts across every original function still need an audit. |
| D7.4 | open | The task expressly forbids mutation testing. No mutation result is invented; a separately authorized mutation/observable-outcome audit is needed. No ignored SVERIF test exists to remove. |
