Previously uncaught: 31; killed by this row: 24; equivalent: 7.

Locations below use the original production-source line numbers, which are unchanged.
The new unit tests exercise private root evaluation order and exact boundaries; the
integration tests exercise exact single-species enthalpy, workspace validation, and
restoration after two injected numerical failures. No production code is changed.

## Equivalent mutants

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| temperature_root, 73:21 | `>` to `>=` | When `fg` is zero the loop returns `good` before using the selected endpoint. |
| temperature_root, 86:41 | `>` to `>=` | The preceding `ft == 0` operand already accepts either signed zero. |
| temperature_root, 86:59 | `>` to `>=` | `fg` is nonzero because the loop returns immediately when it is zero. |
| temperature_root, 105:49 | `>` to `>=` | The preceding `ft == 0` operand already accepts either signed zero. |
| temperature_root, 105:67 | `>` to `>=` | Refinement starts with nonzero `fg` and returns before assigning any zero `ft` to it. |
| solve, 193:29 | `>` to `>=` | At equality both branches assign the identical tolerance value. |
| solve, 201:29 | `>` to `>=` | At equality both branches assign the identical tolerance value. |

## Timeout audit

| Location | Mutation | Loop limit |
|---|---|---|
| temperature_root, 82:25 | `-` to `/` | The outer `loop` has no iteration limit; the quotient can repeat a trial without reaching `end`, although refinement has a 30-step limit and the bracket solver has a 200-step limit. |
| temperature_root, 116:21 | `||` to `&&` | The outer `loop` has no iteration limit; a failed refinement can repeat forever because `refining` alone no longer exits, although each refinement has at most 30 steps. |

The bounded callback assertions in the new tests detect both changed paths without
waiting for a process timeout. The production loop is unchanged, as required.

## Regression coverage

| Original locations | Test proving the observable behavior |
|---|---|
| 79:33, 79:59 | `endpoint_walk_halves_distance_in_both_directions`: exact trial order on each side. |
| 99:25, 99:39, 99:50, 102:37, 102:45 | `refinement_stops_strictly_below_relative_limit`: equality requires one more half step. |
| 105:31 | `refinement_keeps_same_sign_point_before_root`: a same-sign value cannot form a bracket. |
| 105:42, 105:49, 105:60, 105:67 (excluding equivalent mutations above) | `refined_root_and_sign_change_in_both_directions`: zero and opposite signs give roots. |
| 185:19, 196:31 | `exact_enthalpy_with_extra_workspace_and_tolerance_floor`: exact single-species endpoints and tolerance floor; `workspace_validation_precedes_species_evaluation`: short storage reports `work`. |
| 201:29, 201:49 (excluding equality equivalence above) | `relaxed_retry_keeps_caller_tolerance`: the forced retry preserves state and adds exactly the two restoration iterations. |

The private tests are in the `src/equilibrium_hs.rs` test module. Public tests are in
`tests/mutants_1_equilibrium_hs.rs`. Eight tests finish in less than 0.02 seconds per
binary on the validation run, including both formerly timed-out paths.

## Validation

`tools/gate.sh` ended with `GATE GREEN`, with writable cache directories under
`target/`. The first complete mutation pass checked all 96 generated mutants against
the library tests and the new integration target. A full-suite `--iterate` pass
checks its survivors after adding the same-sign refinement regression.

With cargo-mutants 27.1.0, the full-suite survivor pass checked 10 mutations:
three were caught and the seven remaining `MISSED` entries are exactly the
seven equivalents listed above. Together the passes classify all 96 generated
mutants as 72 caught, 17 unviable, and seven equivalent; neither pass timed out.
Of the original 31 misses, 24 are now caught and seven are equivalent. Both
original timeout mutations are caught by the bounded private tests.

The complete pass used `--cargo-test-arg=--lib` and
`--cargo-test-arg=--test=mutants_1_equilibrium_hs`. The survivor pass used:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-combustion \
  -f src/equilibrium_hs.rs --no-shuffle -j 2 \
  -o target/mutants-equilibrium-hs-verified --iterate
```

Two workers follow the repository CPU limit. Scratch space and caches were under
`target/`; no generated mutation output is included in the change.
