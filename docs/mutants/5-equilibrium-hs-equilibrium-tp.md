23 mutants not caught before this row; 0 killed by this row; 23 equivalent.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/equilibrium_hs.rs` `temperature_root` 73:21 | `>` to `>=` | Zero `fg` returns before the selected endpoint is used. |
| `src/equilibrium_hs.rs` `temperature_root` 86:41 | `>` to `>=` | The preceding zero check already accepts either signed zero `ft`. |
| `src/equilibrium_hs.rs` `temperature_root` 86:59 | `>` to `>=` | Zero `fg` has already returned at the loop head. |
| `src/equilibrium_hs.rs` `temperature_root` 105:49 | `>` to `>=` | The preceding zero check already accepts either signed zero `ft`. |
| `src/equilibrium_hs.rs` `temperature_root` 105:67 | `>` to `>=` | Refinement starts with nonzero `fg` and returns before assigning a zero `ft`. |
| `src/equilibrium_hs.rs` solve 193:29 | `>` to `>=` | Equal positive tolerances have identical bits in both branches. |
| `src/equilibrium_hs.rs` solve 201:29 | `>` to `>=` | Equal positive tolerances have identical bits in both branches. |
| `src/equilibrium_tp.rs` `equilibrium_tp` 189:25 | `>` to `>=` | Equal nonnegative magnitudes produce the same convergence size. |
| `src/equilibrium_tp.rs` `step_factor` 277:23 | `+` to `*` | The first operation gives four for both `2 + 2` and `2 * 2`, before adding one. |
| `src/equilibrium_tp.rs` `step_factor` 287:20 | `>` to `>=` | Assigning the same absolute magnitude leaves `big` unchanged. |
| `src/equilibrium_tp.rs` `step_factor` 290:22 | `-` to `+` | When predicates differ, the trace cap cannot beat the total-step cap, as shown below. |
| `src/equilibrium_tp.rs` `step_factor` 290:28 | `>` to `>=` | Equal steps divide the positive trace numerator by zero, yielding infinity that cannot lower `lam2`. |
| `src/equilibrium_tp.rs` `step_factor` 292:21 | `<` to `<=` | Assigning the same nonnegative step cap leaves `lam2` unchanged. |
| `src/float.rs` `from_f64` 106:17 | OR to XOR | The exponent mask and shifted fraction occupy disjoint bits. |
| `src/float.rs` `from_f64` 118:45 | `<` to `<=` | At exponent 897 both paths give shift 29 and base zero. |
| `src/float.rs` `from_f64` 123:40 | OR to XOR | The fraction mask excludes the inserted bit 52. |
| `src/float.rs` `from_f64` 130:46 | OR to XOR | The sign uses bit 31 and the magnitude never sets that bit. |
| `src/reaction.rs` `rate_of_progress` 470:14 | `<` to `<=` | Either signed zero exponent gives exactly one for every accepted finite nonnegative concentration. |
| `src/reaction.rs` `rate_of_progress` 473:14 | `>` to `>=` | Either signed zero exponent gives exactly one for every accepted finite nonnegative concentration. |
| `src/solver.rs` root 68:29 | `<` to `<=` | Equal endpoints give the same strict interior check and midpoint fallback. |
| `src/solver.rs` root 92:31 | `>` to `>=` | Equal absolute endpoint magnitudes give identical width tolerances. |
| `src/thermo.rs` `common_range` 56:14 | `>` to `>=` | Assigning an equal valid positive lower bound leaves the range unchanged. |
| `src/thermo.rs` `common_range` 59:14 | `<` to `<=` | Assigning an equal valid positive upper bound leaves the range unchanged. |

For the trace predicate, write `D = dj - dln`. Where the two predicates
disagree, `abs(D) <= 2 abs(dln)`. The trace numerator is at least about 9.21,
so its candidate cap is at least `9.21 / (2 abs(dln))`, whereas the total
cap is at most `2 / (5 abs(dln))`. If the total cap is one, the trace cap
exceeds one instead. Thus the changed predicate cannot change the selected
step. Division by zero gives infinity, also unable to lower the cap.

Locations refer to the original packet; function names identify the current code.

The boundary tests cover rounding bits, zero reaction coefficients, damping,
root evaluation counts, refinement and equal range bounds. Equivalent mutants
are justified by the code facts above, rather than claimed as killed.

Validation uses cargo-mutants 27.1.0. The requested unfiltered command selected
537 mutations; it was interrupted after its baseline passed and three mutations
were caught because its per-mutation rebuild cost exceeded the session budget.
The follow-up run selects exactly the 23 packet locations and operators and runs
`--lib --test mutants_5_equilibrium_hs_equilibrium_tp`. This checks the inherited
private-helper tests and the public boundary tests without repeating all doctests
for each equivalent mutation. It does not establish results for the other 514
mutations in an uninterrupted full sweep.

The targeted run completed: 23 tested, 23 missed, zero caught, zero timeouts,
and zero unviable mutations. All 23 misses have equivalence entries above.
Cargo-mutants exits 2 for these surviving mutations; that result agrees with
the equivalence audit and is not a failing unmutated test.

As a separate positive control, changing OR to AND at `src/float.rs:106:17`
was caught using only `tests/mutants_5_equilibrium_hs_equilibrium_tp.rs`. This
control is outside the original 23 and is excluded from the first-line counts.
The four integration tests pass together in under 0.01 seconds.

The requested unfiltered command was invoked again after the test changes;
its baseline passed (27 seconds build, 40 seconds test), then the sweep was
interrupted to reserve time for the complete project gate. Neither unfiltered
sweep completed all 537 mutations.

The full project gate reached its final Wine UDF harness after all preceding
stages completed. It did not finish with GATE GREEN: wineserver could not
create its server directory under read-only `/run/user/1000`. The environment
also reports pre-existing Python Ruff findings; protected files were unchanged.
