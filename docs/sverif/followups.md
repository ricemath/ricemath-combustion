KEY_TAIL: SVERIF-FIX-R4-1-FRESH-POINTS-D2-REST
TITLE: Combustion SVERIF fix R4-1: fresh oracle points for the D2 functions still without them
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D2.1, D2.2, D2.5 to D2.7, D2.9 to D2.11 and D2.15 stay SKIPPED, because tests/sverif/generated/fresh_points.tsv has no fresh point for element_totals, stoichiometric_ratio, solve_dense, equilibrium_tp, equilibrium_hp, equilibrium_sp, frozen_gamma, frozen_sound_speed, rocket_frozen, rocket_shifting, thrust_coefficient, pressure_ratio_from_mach, mach_from_area_ratio, and no NASA7 or NASA9 property point. No ignored test exists. Use the synthetic species of tests/fixtures/species.tsv only. Use `~/.venvs/sverif/bin/python -I` if `python3 -I -c 'import mpmath'` fails. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs, then fresh_points.tsv holds 3 to 6 fresh points per type for each added function, none equal to a fixture row after rounding.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then each added function passes with the bound of its D2 statement in docs/sverif/dod.md.
3. Given the report, when it is read, then D2.1, D2.2, D2.5 to D2.7, D2.9 to D2.11 and D2.15 are each yes or no with their evidence, or SKIPPED with a reason that names a missing tool.
4. Given a fresh point that fails, when the report is read, then the failure is a new finding with its grade and an ignored test that names it.

KEY_TAIL: SVERIF-FIX-R4-2-D1-D3-EDGE-PROBES
TITLE: Combustion SVERIF fix R4-2: probes for the D1 scope statements and the D3 edge statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D1.17, D1.19, D1.20, D1.22 and D3.1 to D3.16 stay SKIPPED; only partial evidence exists for D3.1, D3.7, D3.12 and D3.14. Write one test per statement in tests/sverif.rs that calls the public API with the edge inputs of the statement (zero, negative, NaN, infinities, signed zero, subnormal, largest finite value, bound equality, length mismatch, workspace size, Singular, NoConvergence, f32 overflow), or check a scope statement by a command and its output. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new edge test passes in both f32 and f64 in under 5 seconds, or is ignored with the id of a new finding.
2. Given the report, when it is read, then D3.1 to D3.16 are each yes or no with the name of the test that proves it.
3. Given the report, when it is read, then D1.17, D1.19, D1.20 and D1.22 are each yes or no with a command and its output, or SKIPPED with a reason that names a missing tool.

KEY_TAIL: SVERIF-FIX-R4-3-D4-PROPERTY-PROBES
TITLE: Combustion SVERIF fix R4-3: property tests for the D4 statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D4.1 to D4.19 stay SKIPPED; only partial evidence exists for D4.14 and D4.18. Write one property test per statement in tests/sverif.rs (derivative identities, scaling, pressure change, sign change on negated nu, permutation, element balance, Gibbs minimum, warm start, round trips, monotonic flame and loss results, nozzle conservation, kinetic and shock limits) with the synthetic species of tests/fixtures/species.tsv. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new property test passes in both f32 and f64 in under 5 seconds, or is ignored with the id of a new finding.
2. Given the report, when it is read, then D4.1 to D4.19 are each yes or no with the name of the test that proves it.
3. Given a property that fails, when the report is read, then the failure is a new finding with its grade, and no line of src/ is changed.

KEY_TAIL: SVERIF-FIX-R4-4-C-REPLAY-SPECIES-CALLBACK
TITLE: Combustion SVERIF fix R4-4: C replay with a species callback for the 23 remaining functions
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and D5.11 of docs/sverif/report.md (recheck 4): capi/tests/replay.rs replays 17 of the 40 mapped functions; the 23 others need an RmCombustionThermo callback array. D5.4 (null detail with a fault) and D5.12 (asymmetric synthetic coefficients across the C callback) stay SKIPPED. Add a callback adapter in the test, the 23 replay calls in f64 and f32, a null-detail probe and an asymmetric-coefficient probe. Files it may change: capi/tests/replay.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given capi/tests/replay.rs, when `cd capi && cargo test --offline --test replay` runs, then all tests pass and each of the 40 mapped functions has a replay call in f64 and f32.
2. Given the report, when it is read, then D5.11 is yes or no with the output of that command.
3. Given the report, when it is read, then D5.4 and the C part of D5.12 are yes or no with the name of the test that proves them.

KEY_TAIL: SVERIF-FIX-R4-5-WASM-PYTHON-ERROR-WITNESS
TITLE: Combustion SVERIF fix R4-5: wasm and Python witnesses for calls and errors
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D5.5 (camelCase calls against call(name,args)), D5.6 (CombustionError for statuses 1 to 5 and BAD_CALL=100), D5.10 (Python errors with all diagnostics) and the wasm, Go and Python parts of D5.12 stay SKIPPED: no witness exists. Add a Node test script under wasm/tests/ and a Python test under python/tests/ that force each status and compare each field. Files it may change: wasm/tests/, python/tests/, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the new Node script, when it runs in the gate, then for every mapped function the camelCase call and call(name,args) give the same result, and statuses 1 to 5 and 100 give a CombustionError with matching status, code, input and reason.
2. Given the new Python test, when it runs in the gate, then statuses 1 to 5 raise the matching public error with all diagnostics.
3. Given the report, when it is read, then D5.5, D5.6, D5.10 and D5.12 are each yes or no with the name of the test that proves it.

KEY_TAIL: SVERIF-FIX-R4-6-DOC-AND-TEST-AUDITS
TITLE: Combustion SVERIF fix R4-6: audit tools for the D6 documentation and D7 test statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D6.1 to D6.5 and D7.1 to D7.4 stay SKIPPED: no documentation inventory, example inventory, f32 rounding probe, dimension audit, citation-locator check, route independence check, tolerance comparison, X point audit or assertion-perturbation run exists. Write audit scripts under tools/sverif/ and run them once; record each command and its output. Files it may change: tools/sverif/, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each new audit script, when it runs with `python3 -I`, then it finishes in under 1 minute and prints one result line per checked item.
2. Given the report, when it is read, then D6.1 to D6.5 and D7.1 to D7.4 are each yes or no with a command and its output, or SKIPPED with a reason that names a missing tool.
3. Given an audit that shows a gap, when the report is read, then the gap is a new finding with its grade, and no line of src/, spec/ or tests/fixtures/ is changed.


## Repair dispositions for F1

This section records the current repair evidence without assigning a grade. Earlier work packets
above remain historical data. `open` means the full statement is still unproved; partial evidence
is named explicitly. An absent probe is not an absent tool. The next independent check must
assess these limits. No page was fetched and no mutation test was run.

Author post-check findings: repaired. The oracle numeric callbacks and enthalpy-scale
helper use the existing `OracleFloat` typing convention of the oracle generators;
`object` does not support their arithmetic. The fixed equilibrium cases use a tuple.
Proof: `pyright tools/sverif/fresh_points.py`, `refurb tools/sverif/fresh_points.py`
and `ruff check --config tools/lint/ruff-baseline.toml tools/sverif/fresh_points.py`.
The Pyright arithmetic diagnostics and Refurb FURB109 reproduced before the repair.
Regenerating with `python3 -I tools/sverif/fresh_points.py --date 2027-01-01`
preserves the TSV byte for byte; `mw-test --full tests/sverif.rs` replays the results.

| Statement | Disposition | Evidence or reason |
|---|---|---|
| D1.17 | open | The Float sealing negative compile test and a field-by-field shared-API consumer are not yet present. Existing compilation proves only successful callers, not rejection of external Float implementations. |
| D1.19 | open | The immutable PLAN.md Later list and the original DOD exclusions predate implemented condensed/ion/finite-area modules. Reconciliation needs an owner-approved scope baseline; this repair does not change PLAN.md or redefine the checklist. |
| D1.20 | open | The upstream catalog is unavailable offline. The task forbids fetching pages and AGENTS.md forbids reading upstream equilibrium program code. Only this repository API is checked; no upstream completeness claim is made. |
| D1.22 | open | PLAN.md Later still lists implemented extensions. The task does not authorize editing that plan; release-scope wording must be reconciled against the owner-approved scope before this statement can pass. |
| D2.1 | repaired | cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 replay NASA7/NASA9 cp,h,s,g with separate 32 eps absolute-term bounds in every interval of X2/XY/N9A/N9B; inputs and coefficients are rounded to the caller type. |
| D2.2 | repaired | cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 replay three new 2x2 systems each, including a row swap, with componentwise 16 n eps abs(A inverse)(abs(A)abs(x)+abs(b)) bounds, calculated by mpmath. |
| D2.5 | repaired | cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 add element_totals and stoichiometric_ratio; existing fresh reaction_h_r, reaction_ln_kp and equivalence_ratio rows remain. New sums/ratios have explicit 16 eps scales. |
| D2.6 | repaired | cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 add three equilibrium_tp states each using mpmath element potentials; component moles and n_total use 1e-9 abs(o)+1e-12 N (f64), 2e-3 abs(o)+1e-6 N (f32). |
| D2.7 | repaired | cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 add three equilibrium_hp and equilibrium_sp states each. Targets are rounded before the independent roots are solved; mixed mole bounds match D2.6. |
| D2.9 | repaired | cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 replay all six nozzle functions using 32 eps times abs(o)+sum abs(input derivative), calculated independently by mpmath for each rounded input and each output. |
| D2.10 | open | Fresh frozen_gamma and frozen_sound_speed points now pass 32 eps derivative condition bounds. Full rocket_frozen output fresh points and the spec throat-specific bounds remain to be added; fixture replay alone is not fresh evidence. |
| D2.11 | open | No fresh rocket_shifting state is added by this repair. Independent chamber/exit/throat reference generation and output-specific spec bounds are still required; existing fixture replay is not substituted for that evidence. |
| D2.15 | repaired | cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 replay arrhenius_rate, reverse_rate_constant and rate_of_progress with independently differentiated 32 eps condition bounds; cancellation has an absolute scale rather than a relative-only limit. |
| D3.1 | open | Only cj_detonation nonfinite/domain checks and the existing module error rows are covered. A parameter-by-parameter first-invalid-argument table for every scoped function in both precisions is still required. |
| D3.2 | open | Constructor fixture replay exists, but no fresh exhaustive constructor invalid-bound/coefficient table is added here. It must cover both polynomial forms and both precisions before this statement passes. |
| D3.3 | open | Existing fixture interval-bound rows are not a fresh statement probe for every species/property/type. Add next-representable temperatures at every endpoint and shared bound. |
| D3.4 | open | The existing NASA7 tests provide interval evidence, but no new both-precision distinguishable-coefficient immediate-neighbor probe is supplied. Equality alone cannot prove neighbor interval selection. |
| D3.5 | open | Existing per-module invalid-input fixtures are partial evidence. The complete fresh matrix of mismatches, zero/negative moles and exterior targets for all listed mixture/reaction/flame functions remains unwritten. |
| D3.6 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d3_6_zero_species_still_checks_temperature calls six mixture/reaction functions in both precisions with a zero-amount species outside its narrower range and asserts the t OutOfRange error. |
| D3.7 | open | Only cj_detonation paired faults and existing module validation-order tests cover part of this statement. A complete System/Options/function paired-fault matrix in both precisions is still required. |
| D3.8 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d3_8_workspace_and_d3_10_iteration_limit checks (e+1)(e+2)+2s=20 and named short n/work errors in both precisions. |
| D3.9 | open | Singular dense/C error witnesses exist, but the fresh both-precision public equilibrium case with an unrepresented element still needs a statement-specific probe. |
| D3.10 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d3_8_workspace_and_d3_10_iteration_limit sets max_iter=1 on a valid fresh four-species problem and asserts NoConvergence { iterations: 1 } for both precisions. |
| D3.11 | open | The endpoint/exterior matrix for all H/S equilibrium, mixture, flame and preheat roots remains incomplete. Interior round trips and fixture endpoints do not prove every fresh endpoint/exterior combination. |
| D3.12 | open | New two-precision nozzle round trips avoid the singular limits. Full closure still needs next-representable gamma, pressure and area limits with analytically conditioned error bounds for both branches. |
| D3.13 | open | Existing rocket validation_order_and_domains covers frozen f64 inputs; the full fresh shifting/frozen both-precision throat-crossing and unreachable-target table remains to be added. |
| D3.14 | open | New CJ/shock identity and flame-loss probes pass in both precisions. Invalid neighboring kinetic/shock/detonation regimes and the full extension check order are not all covered by these positive identity tests. |
| D3.15 | open | No precision-overflow witness was added. A fresh valid f64 case with a bounded finite or documented-error f32 outcome is required; a successful ordinary f32 case is not evidence of overflow handling. |
| D3.16 | open | Existing C witnesses cover all five error kinds; the new probes add OutOfRange and NoConvergence. A fresh core-only both-precision witness per variant with every diagnostic field still needs to be assembled. |
| D4.1 | open | Existing f64 polynomial derivative tests are partial evidence. Both-precision differentiation bounds must include truncation and rounding for NASA7/NASA9; a bare finite-difference tolerance cannot close this statement. |
| D4.2 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_2_scaling_and_inverse_round_trips checks Cp/H/S/U scaling and forward/inverse H/S temperature round trips in both precisions at a fresh composition and temperature. |
| D4.3 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_3_pressure_and_zero_species checks the -N ln(10) entropy pressure change and removal of a valid zero-mole species in both precisions. |
| D4.4 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_4_balance_and_stoichiometry checks balanced synthetic element totals and phi=1 at the computed stoichiometric ratio in both precisions. |
| D4.5 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_5_and_6_reaction_identities checks H/S/Cp/lnKp sign reversal and lnKp=S/R-H/(RT) at a fresh reaction and temperature in both precisions. |
| D4.6 | open | The zero-delta-n lnKc/lnKp identity is now tested exactly in both precisions by probes::d4_5_and_6_reaction_identities. The reaction enthalpy derivative/Cp check still needs an independently justified differentiation error bound. |
| D4.7 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_7_permuted_dense_residual independently forms residuals and checks a row permutation in both precisions; fresh dense oracle points separately use componentwise inverse-matrix bounds. |
| D4.8 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_8_and_10_equilibrium_balance_and_starts checks A n=b, n_total=sum(n), and sum mole fractions=1 with propagated equilibrium/rounding limits in both precisions. |
| D4.9 | open | No Gibbs-energy alternative-feasible-composition sweep or independent element-potential residual probe is added. Element conservation and agreement of starts do not establish minimality. |
| D4.10 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_8_and_10_equilibrium_balance_and_starts compares cold, solution, scaled-solution and unit starts and requires a solution warm start to finish within three iterations in both precisions. |
| D4.11 | open | New independent equilibrium HP/SP oracle outputs check solutions, but a separate both-precision forward target recovery/TP agreement property test remains to be written. Oracle agreement alone does not replace that property. |
| D4.12 | open | Existing energy_conservation_and_hotter_flames is f64 only. The fresh both-precision exothermic Cp/Cv ordering and energy-reconstruction test still needs conditioned energy bounds. |
| D4.13 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_13_loss_identity_and_preheat_round_trip checks exact zero-loss identity, lower temperature with positive loss and the preheat inverse in both precisions. |
| D4.14 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_14_nozzle_round_trips_and_matched_pressure checks sub/supersonic Mach-area inverses, exact M=1 area and matched-pressure Cf=u/cstar in both precisions. |
| D4.15 | open | Existing sonic_throat_and_expansion is partial f64 evidence and uses 1e-5 for sonic agreement rather than the DOD 1e-6. Full entropy/energy, maximal flux and both-precision throat checks remain required; the bound was not silently widened. |
| D4.16 | open | The shifting/frozen ordering property is not newly tested in both precisions. A dissociating fresh common chamber and reconstruction through equilibrium_hp are required. |
| D4.17 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_17_kinetic_identities checks k=A for zero exponent/activation, equilibrium net-rate cancellation, rate reversal and activation monotonicity in both precisions. |
| D4.18 | repaired | cargo test --offline --locked -j 2 --test sverif: probes::d4_18_and_19_shock_and_cj_limits checks exact zero-heat outputs, positive heat-release ordering, compression and T=p/rho within 8 eps in both precisions. |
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
