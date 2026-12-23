# WebAssembly module and JavaScript wrapper
## Status
| Part | Scope | Status |
|---|---|---|
| 1 | Numbered module ABI and native tests | done |
| 2 | JavaScript wrapper | done |
| 3 | Types check and fixture replay in the gate | done |
| 4 | Wrapper guide and calculator example | done |
## Install from npm

```sh
npm install @ricemath/combustion
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/combustion

## Build

From the repository root, build the private module without wasm-bindgen or npm
packages. Installing the Rust target is an owner step, performed once:

```sh
rustup target add wasm32-unknown-unknown
```

Then build with the installed target:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-combustion-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm`.
The gate also copies it to `target/wasm/combustion.wasm`.

## Use from Node

Use the ES module wrapper directly from a local checkout. `load` accepts bytes
or a compiled `WebAssembly.Module`; the caller reads the file:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/combustion.js';

const m = await load(readFileSync(
  'target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm'));
console.log(m.f64.areaRatioFromMach(1.4, 2));
```

Run this code as an `.mjs` file from the repository root, or pass it to
`node --input-type=module`. Choose `m.f64` or `m.f32` for the computation.
Named members use the arguments in the wrapper table below. Scalar calls return
a Number; structured results and updated slices are returned as frozen copies,
so input arrays are not changed. Catch `CombustionError` for a core or wrapper
failure and inspect `status`, `code`, `input` and `reason`.

## Rules

- Use one module instance per thread, and call each instance sequentially.
- The import list is empty (`[]`); no host callbacks or wasm-bindgen are needed.
- `f32` calls round floating inputs, including coefficients and options, to
  `f32` before evaluation. Results widen to JavaScript Numbers; integer and
  boolean slots keep their meaning.
- An argument record is limited to 16,777,216 values, including length slots.
  Oversized records fail with `bad_call` (status 100).
- A panic traps as a `WebAssembly.RuntimeError`.
- The JavaScript package `@ricemath/combustion` (`npm install @ricemath/combustion`) holds the
  module as `combustion.wasm`; `load()` with no argument loads it. `wasm/build-npm.sh` builds and
  copies it, and `.github/workflows/npm.yml` publishes on a tag `npm-v*` (trusted publishing).
  The caller supplies species coefficients; no species database is included.

## Module ABI
Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-combustion-wasm`. The module has no imports and exports its linear `memory`. No wasm-bindgen or host callbacks are required. Call `rm_combustion_wasm_args(count: u32) -> u32`, refresh the memory view, and write `count` f64 slots at its returned byte address. Then call `rm_combustion_wasm_call(function: u32) -> i32` or `rm_combustion_wasm_call_f32(function: u32) -> i32`. The latter rounds each floating input, including coefficients and options, to f32 before calling the core; outputs widen to f64. Integer and boolean slots retain their meaning. Read `rm_combustion_wasm_result_ptr() -> u32` and `rm_combustion_wasm_result_len() -> u32` after success. Each result slot is f64. Read `rm_combustion_wasm_error_ptr() -> u32` for the C error detail on either outcome. Refresh JavaScript views after any allocating call; addresses belong to module state and are invalidated by the next allocation. Calls on one instance are sequential; state is per thread. `rm_combustion_wasm_function_count() -> u32` returns 40. `rm_combustion_wasm_function_name(function: u32) -> u32`, `rm_combustion_wasm_status_name(status: i32) -> u32`, and `rm_combustion_wasm_version() -> u32` return addresses of static nul-terminated UTF-8 strings; an unknown function name returns zero.
### Record layout
Arguments follow Rust parameter order in the table. A slice consumes the remaining slots when it is the final argument; otherwise it has a preceding integer length. Empty final slices use no slots. Each `thermo` starts with a species count followed by NASA7 records: `t_low, t_mid, t_high, low[7], high[7]`. Coefficients are caller data; no species database is embedded. `system` is `thermo`, then length-prefixed row-major `formula`, then length-prefixed element totals `b`. `options` is `tol, max_iter`; no implicit defaults are inserted. Mutable slices contain their initial values, including the entire workspace. Their returned values follow the result fields, in argument order, without length prefixes. The caller knows their lengths from the arguments. Integers through 2^53-1 use numerical f64 slots. Wider unsigned integers use their u64 bit pattern in an f64 slot (`f64::from_bits`); a future wrapper reads these with `BigInt`. On wasm32, an integer that cannot fit `usize` is a bad call. Booleans are exactly 0 or 1. Counts must be integers; neither the argument buffer nor the safe dispatcher accepts more than 16777216 slots. Workspace and matrix dimension overflow is rejected at the boundary. Result abbreviations: `equilibrium = t, n_total, iterations`; `rocket = t_chamber, t_throat, pt_pc, t_exit, velocity_exit, area_ratio, cstar, cf, isp_vacuum`; `detonation = mach, p_ratio, rho_ratio, t_ratio`; `shock = mach, p_ratio, rho_ratio, t_ratio, p0_ratio`. These are the core field orders. All units and the numerical methods are those of the [C API](c-api.md).
### Status codes and detail
Zero is success. Core errors use the C code, including its C parameter position (pointer and length count separately), and the core field name. Status 100, named `bad_call`, means an unknown function, wrong count, malformed record, oversized list or integer overflow. Every failed call empties the result list; success clears the whole error detail. An oversized `args` request returns zero, clears both lists and sets detail.code to 100. The detail record is the C library's `RmCombustionErrorDetail`, little endian: i32 `code` at byte 0, u32 `set` at 4, u64 `expected, found, index` at 8, 16, 24, f64 `expected_value, found_value` at 32, 40, nul-terminated `field[32]` at 48 and `reason[128]` at 80 (208 bytes total). Flags and core status names are documented in [C diagnostics](c-api.md#codes-and-diagnostics). Status 100 places its explanation in `reason`.
### Function numbers
| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | `equilibrium_work_len` | `elements, species` | workspace count |
| 1 | `mixture_cp_r` | `thermo, n, t` | scalar |
| 2 | `mixture_h_r` | `thermo, n, t` | scalar |
| 3 | `mixture_s_r` | `thermo, n, t, p_ratio` | scalar |
| 4 | `temperature_from_enthalpy` | `thermo, n, h_r` | scalar |
| 5 | `temperature_from_entropy` | `thermo, n, s_r, p_ratio` | scalar |
| 6 | `equilibrium_tp` | `system, t, p_ratio, options, n, work` | equilibrium, n, work |
| 7 | `equilibrium_hp` | `system, h_r, p_ratio, options, n, work` | equilibrium, n, work |
| 8 | `equilibrium_sp` | `system, s_r, p_ratio, options, n, work` | equilibrium, n, work |
| 9 | `solve_dense` | `n, a, b` | a, b |
| 10 | `mixture_u_r` | `thermo, n, t` | scalar |
| 11 | `flame_temperature_hp` | `thermo, reactants, t_reactants, products` | scalar |
| 12 | `flame_temperature_uv` | `thermo, reactants, t_reactants, products` | scalar |
| 13 | `explosion_pressure_ratio` | `reactants, t_reactants, products, t_products` | scalar |
| 14 | `flame_temperature_hp_loss` | `thermo, reactants, t_reactants, products, heat_loss_r` | scalar |
| 15 | `preheat_temperature_hp` | `thermo, reactants, products, t_flame` | scalar |
| 16 | `cj_detonation` | `gamma, q_rt` | detonation |
| 17 | `element_totals` | `formula, n, b` | b |
| 18 | `stoichiometric_ratio` | `valence, fuel, oxidizer` | scalar |
| 19 | `equivalence_ratio` | `valence, fuel, oxidizer, ratio` | scalar |
| 20 | `reaction_h_r` | `thermo, nu, t` | scalar |
| 21 | `reaction_ln_kp` | `thermo, nu, t` | scalar |
| 22 | `reaction_s_r` | `thermo, nu, t` | scalar |
| 23 | `reaction_cp_r` | `thermo, nu, t` | scalar |
| 24 | `reaction_ln_kc` | `thermo, nu, t, p_ref` | scalar |
| 25 | `arrhenius_rate` | `a, b, ea_r, t` | scalar |
| 26 | `reverse_rate_constant` | `kf, ln_kc` | scalar |
| 27 | `rate_of_progress` | `kf, kr, conc, nu` | scalar |
| 28 | `frozen_gamma` | `thermo, n, t` | scalar |
| 29 | `frozen_sound_speed` | `thermo, n, molar_mass, t` | scalar |
| 30 | `rocket_frozen` | `thermo, n, molar_mass, t_c, pc_pe` | rocket |
| 31 | `characteristic_velocity` | `gamma, r_specific, t_c` | scalar |
| 32 | `thrust_coefficient` | `gamma, pe_pc, ambient_pc, area_ratio` | scalar |
| 33 | `exhaust_velocity` | `gamma, r_specific, t_c, pe_pc` | scalar |
| 34 | `area_ratio_from_mach` | `gamma, mach` | scalar |
| 35 | `pressure_ratio_from_mach` | `gamma, mach` | scalar |
| 36 | `mach_from_area_ratio` | `gamma, area_ratio, supersonic` | scalar |
| 37 | `normal_shock` | `gamma, mach` | shock |
| 38 | `mach_from_shock_pressure_ratio` | `gamma, p2_p1` | scalar |
| 39 | `rocket_shifting` | `system, molar_mass, h_r, pc_ratio, pc_pe, options, n, work` | rocket, n, work |
## JavaScript wrapper
`wasm/js/combustion.js` exports `STATUS` (frozen C error kinds and `BAD_CALL: 100`), `CombustionError`, and async `load(source)`. No dependencies are required; `load()` with no argument reads the packaged `combustion.wasm` (Node: `readFile`, browser: `fetch`). Node 22 and browsers supply WebAssembly and TextDecoder. `load` accepts an ArrayBuffer, an ArrayBuffer view (including its offset and length), or a WebAssembly.Module. It creates a separate instance and returns exactly `version`, `exports`, `functionNames`, `f64`, and `f32`. `exports` gives access to the raw module exports. Function numbers are resolved from the module's names when loaded.
Both precision objects have the following positional methods, generated from one table. Arguments retain the Rust names and order. `Numbers` means an array of numbers, Float32Array, or Float64Array. `thermo` is an array of NASA7 objects `{t_low, t_mid, t_high, low, high}`; `low` and `high` each contain seven coefficients. `system` is `{thermo, formula, b}` and `options` is `{tol, max_iter}`. Supply every argument; no numerical defaults are computed.
| Member | Module function | Arguments |
|---|---|---|
| `equilibriumWorkLen` | `equilibrium_work_len` | `elements, species` |
| `mixtureCpR` | `mixture_cp_r` | `thermo, n, t` |
| `mixtureHR` | `mixture_h_r` | `thermo, n, t` |
| `mixtureSR` | `mixture_s_r` | `thermo, n, t, p_ratio` |
| `temperatureFromEnthalpy` | `temperature_from_enthalpy` | `thermo, n, h_r` |
| `temperatureFromEntropy` | `temperature_from_entropy` | `thermo, n, s_r, p_ratio` |
| `equilibriumTp` | `equilibrium_tp` | `system, t, p_ratio, options, n, work` |
| `equilibriumHp` | `equilibrium_hp` | `system, h_r, p_ratio, options, n, work` |
| `equilibriumSp` | `equilibrium_sp` | `system, s_r, p_ratio, options, n, work` |
| `solveDense` | `solve_dense` | `n, a, b` |
| `mixtureUR` | `mixture_u_r` | `thermo, n, t` |
| `flameTemperatureHp` | `flame_temperature_hp` | `thermo, reactants, t_reactants, products` |
| `flameTemperatureUv` | `flame_temperature_uv` | `thermo, reactants, t_reactants, products` |
| `explosionPressureRatio` | `explosion_pressure_ratio` | `reactants, t_reactants, products, t_products` |
| `flameTemperatureHpLoss` | `flame_temperature_hp_loss` | `thermo, reactants, t_reactants, products, heat_loss_r` |
| `preheatTemperatureHp` | `preheat_temperature_hp` | `thermo, reactants, products, t_flame` |
| `cjDetonation` | `cj_detonation` | `gamma, q_rt` |
| `elementTotals` | `element_totals` | `formula, n, b` |
| `stoichiometricRatio` | `stoichiometric_ratio` | `valence, fuel, oxidizer` |
| `equivalenceRatio` | `equivalence_ratio` | `valence, fuel, oxidizer, ratio` |
| `reactionHR` | `reaction_h_r` | `thermo, nu, t` |
| `reactionLnKp` | `reaction_ln_kp` | `thermo, nu, t` |
| `reactionSR` | `reaction_s_r` | `thermo, nu, t` |
| `reactionCpR` | `reaction_cp_r` | `thermo, nu, t` |
| `reactionLnKc` | `reaction_ln_kc` | `thermo, nu, t, p_ref` |
| `arrheniusRate` | `arrhenius_rate` | `a, b, ea_r, t` |
| `reverseRateConstant` | `reverse_rate_constant` | `kf, ln_kc` |
| `rateOfProgress` | `rate_of_progress` | `kf, kr, conc, nu` |
| `frozenGamma` | `frozen_gamma` | `thermo, n, t` |
| `frozenSoundSpeed` | `frozen_sound_speed` | `thermo, n, molar_mass, t` |
| `rocketFrozen` | `rocket_frozen` | `thermo, n, molar_mass, t_c, pc_pe` |
| `characteristicVelocity` | `characteristic_velocity` | `gamma, r_specific, t_c` |
| `thrustCoefficient` | `thrust_coefficient` | `gamma, pe_pc, ambient_pc, area_ratio` |
| `exhaustVelocity` | `exhaust_velocity` | `gamma, r_specific, t_c, pe_pc` |
| `areaRatioFromMach` | `area_ratio_from_mach` | `gamma, mach` |
| `pressureRatioFromMach` | `pressure_ratio_from_mach` | `gamma, mach` |
| `machFromAreaRatio` | `mach_from_area_ratio` | `gamma, area_ratio, supersonic` |
| `normalShock` | `normal_shock` | `gamma, mach` |
| `machFromShockPressureRatio` | `mach_from_shock_pressure_ratio` | `gamma, p2_p1` |
| `rocketShifting` | `rocket_shifting` | `system, molar_mass, h_r, pc_ratio, pc_pe, options, n, work` |
`call(name, args)` accepts a flat ABI record as Numbers and returns a frozen array of all result slots. Unknown names throw status 100 before calling any export. Named methods return numbers for scalar results, or frozen objects with the result field names listed above. `solveDense` returns `{a, b}` and `elementTotals` returns `{b}`. Equilibrium results and `rocketShifting` include returned `n` and `work` arrays. Arrays are frozen copies; input arrays are unchanged. All memory views are made after export calls to handle memory growth. Both precisions use JavaScript numbers; the f32 core rounds floating inputs inside the module.
`CombustionError extends Error` has `status` (the full C return code), `code` (the module's status name such as `invalid_input`), `input` (the detail field), and `reason`. Compare `error.status & 255` with `STATUS` for core error kinds; `BAD_CALL` is exactly 100. The hand-written `combustion.d.ts` declares all methods and exports result types. The ES-module package is named `@ricemath/combustion`; only `.github/workflows/npm.yml` publishes it.
```js
import { load, CombustionError } from './wasm/js/combustion.js';
// bytes are supplied by the caller, for example a Node Buffer or an ArrayBuffer.
const m = await load(bytes);
console.log(m.f64.areaRatioFromMach(1.4, 2));
console.log(m.f32.normalShock(1.4, 2).p_ratio);
try { m.f64.areaRatioFromMach(1, 2); }
catch (error) { if (error instanceof CombustionError) console.log(error.code, error.input); }
```
### Wrapper validation
After the build command above, run from the repository root. These Node scenarios prove core results, C diagnostics, unknown names, declaration parity, and memory refresh without adding a test dependency. The gate also runs fixture replay.
```sh
node --input-type=module -e "import {readFileSync} from 'node:fs'; import {load} from './wasm/js/combustion.js'; const m=await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm')); console.log(m.f64.areaRatioFromMach(1.4,2),m.f64.normalShock(1.4,2).p_ratio);"
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, CombustionError, STATUS } from './wasm/js/combustion.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm'));
for (const f of [m.f64, m.f32]) {
  assert.equal(f.areaRatioFromMach(1.4, 1), 1);
  assert.equal(f.normalShock(1.4, 2).p_ratio, 4.5);
  assert.throws(() => f.areaRatioFromMach(1, 2), e => e instanceof CombustionError && e.status === 257 && e.code === 'invalid_input' && e.input === 'gamma');
  assert.throws(() => f.call('unknown', []), e => e instanceof CombustionError && e.status === STATUS.BAD_CALL);
}
const body = readFileSync('wasm/js/combustion.d.ts', 'utf8').split('export interface Functions {')[1].split('\n}')[0];
assert.deepEqual([...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]).sort(), Object.keys(m.f64).sort());
const shock = m.f64.normalShock(1.4, 2);
m.exports.memory.grow(1);
assert.deepEqual(m.f64.normalShock(1.4, 2), shock);
assert.ok(Object.isFrozen(shock));
console.log('core values, errors, 41 declarations, memory refresh: PASS');
JS
nice -n 10 tools/gate.sh
```

## Tests and proof of equal bits

`tools/gate.sh` builds the release module and runs `wasm/tests/check-types.mjs`
and `wasm/tests/replay.mjs` when Node and `wasm32-unknown-unknown` are available.
Otherwise, the step prints `SKIPPED:`. The type check compares JavaScript exports,
TypeScript declarations, and both precision interfaces, and checks the
package is not private and has no dependencies. `node --test wasm/tests/package.mjs` packs the
npm package, installs the tarball offline, and checks `load()` and `load(bytes)` against a recorded
result.

The native `wasm/examples/fixture_results.rs` includes the generated fixture files
and writes an `R` record for each supported function row, followed by `END <count>`.
It validates success or the expected core error before writing each record.
Species records supply caller data; NASA polynomial rows have no numbered module
function and are skipped. Node checks that the module has no imports, replays
the records through `call`, and compares all result bits, error kinds and input
fields. It also checks row counts, function coverage, and three named members
against `call`. No fixture values or tolerances change.

## Example

Run [`wasm/js/example.mjs`](../wasm/js/example.mjs) from the repository root,
passing the module path:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm
```

The example prints five computations from different modules and one deliberate
invalid-gamma error. Every printed number comes from the module, including the
`f32` rate. The gate compares the output byte for byte with this block whenever
Node and the WebAssembly target are installed; otherwise it prints `SKIPPED:`.

<!-- expected output of wasm/js/example.mjs -->
```text
solveDense = 3, 2
equilibriumWorkLen = 10
explosionPressureRatio = 5.333333333333333
characteristicVelocity = 1385.482278074008
arrheniusRate_f32 = 5370693.5
error: status=257 code=invalid_input input=gamma reason=must be finite and above the lower bound
```

## Numbers with an uncertainty

Plain calls do not change: same signature, same return type, same result bits, no new argument.

A caller who has a measured number can pass `(value, std_dev)` for any input instead of a plain number. The two calls side by side:

```js
const k = m.f64.arrheniusRate(1e10, 0.5, 8000, 1000);
```

```js
const k = m.f64.arrheniusRate(1e10, 0.5, 8000, { value: 1000, stdDev: 10 });
console.log(k.value, k.stdDev, k.gradient);
```

The result has the fields `value`, `std_dev` and `gradient` (one partial derivative for each input, in the order of the plain function). The value has the same bits as the plain result. A plain number mixed into the call counts as exact (`std_dev` 0).

The inputs count as independent. If they are not, use the `gradient` and your own correlation matrix: variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j].

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. A nominal value outside the range of the input is an error, as in the plain call.

Near a limit (nominal +/- 2 standard deviations leaves the range of an input) the call gives the full result and a `near_limit` warning that names the input. The result has a `warnings` array, and the call also runs `console.warn`.

An output with no correct `std_dev` (a jump of the function) is `null`; the result has `unavailable`, which maps the output name to the reason. An `Uncertain` object of the RiceMath uncertain library gives an error, because its correlations would be lost; pass `{ value, stdDev }`. The `.d.ts` file has the plain signature first, then the overload for records.
