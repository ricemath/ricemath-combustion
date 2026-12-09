# @ricemath/combustion

This package calculates combustion thermochemistry: chemical equilibrium, flame temperature, rocket performance, nozzle flow and shocks. Every number comes from the packaged .wasm file. The caller supplies all species data.

## Install

```sh
npm install @ricemath/combustion
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.

## Example (Node)

```js
import { load, CombustionError } from '@ricemath/combustion';

const m = await load();
console.log(m.f64.areaRatioFromMach(1.4, 2)); // 1.6875000000000004
console.log(m.f64.normalShock(1.4, 2).p_ratio); // 4.5
console.log(m.f64.solveDense(2, [2, 1, 1, 3], [8, 9]).b.join(', ')); // 3, 2
try {
  m.f64.areaRatioFromMach(1, 2);
} catch (error) {
  if (error instanceof CombustionError) console.log(error.code, error.input); // invalid_input gamma
}
```

## Example (browser)

Call `load()` with no argument. The function finds `combustion.wasm` next to `combustion.js`. In a browser, it uses `fetch`. In Node, it reads the file.

A bundler can move the .wasm file. Then pass the bytes or a compiled `WebAssembly.Module`:

```js
import { load } from '@ricemath/combustion';

const bytes = await (await fetch('https://example.com/combustion.wasm')).arrayBuffer();
const m = await load(bytes); // or load(await WebAssembly.compile(bytes))
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the same methods. The `f32` methods round floating inputs to single precision inside the module. All methods take positional arguments.

| Function or group | Use |
|---|---|
| `call(name, args)` | Call a module function by name with a flat list of numbers. |
| `equilibriumWorkLen` | Get the length of the work array for an equilibrium call. |
| `equilibriumTp`, `equilibriumHp`, `equilibriumSp` | Find the equilibrium at fixed temperature, enthalpy or entropy, with pressure. |
| `mixtureCpR`, `mixtureHR`, `mixtureSR`, `mixtureUR` | Get the heat capacity, enthalpy, entropy or internal energy of a mixture. |
| `temperatureFromEnthalpy`, `temperatureFromEntropy` | Find the temperature from enthalpy or entropy. |
| `flameTemperatureHp`, `flameTemperatureUv`, `flameTemperatureHpLoss`, `preheatTemperatureHp` | Find the flame and preheat temperatures. |
| `explosionPressureRatio` | Get the pressure ratio of a constant-volume explosion. |
| `cjDetonation` | Get the Chapman-Jouguet detonation state. |
| `elementTotals`, `stoichiometricRatio`, `equivalenceRatio` | Do the element and mixture-ratio bookkeeping. |
| `reactionHR`, `reactionSR`, `reactionCpR`, `reactionLnKp`, `reactionLnKc` | Get the reaction properties and equilibrium constants. |
| `arrheniusRate`, `reverseRateConstant`, `rateOfProgress` | Do the reaction rate calculations. |
| `frozenGamma`, `frozenSoundSpeed` | Get the frozen heat-capacity ratio and sound speed. |
| `rocketFrozen`, `rocketShifting` | Get the rocket performance with frozen or shifting equilibrium. |
| `characteristicVelocity`, `thrustCoefficient`, `exhaustVelocity` | Get the ideal rocket figures. |
| `areaRatioFromMach`, `pressureRatioFromMach`, `machFromAreaRatio` | Get the isentropic nozzle relations. |
| `normalShock`, `machFromShockPressureRatio` | Get the normal shock relations. |
| `solveDense` | Solve a dense linear system. |

The package also exports `STATUS` and `CombustionError`. The file `combustion.d.ts` has all the types.

## Errors

A failed call throws `CombustionError`. It extends `Error`. It has these fields:

- `status`: the full return code of the module.
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the argument that failed, for example `gamma`.
- `reason`: the text of the cause.

The frozen object `STATUS` lists the core error kinds: `INVALID_INPUT`, `OUT_OF_RANGE`, `NO_SOLUTION`, `NO_CONVERGENCE`, `SINGULAR`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`. The code `bad_call` (status 100) means an unknown function name, a wrong argument count or an oversized record. A record is limited to 16,777,216 values. Compare `error.status & 255` with `STATUS` for the core error kinds. A panic in the module traps as a `WebAssembly.RuntimeError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers. `Numbers` means an array of numbers, a `Float32Array` or a `Float64Array`. The `f64` methods use double precision. The `f32` methods round floating inputs, coefficients and options to single precision before they calculate. Results widen to JavaScript numbers. The results of the module are bit-for-bit equal to the native Rust build.

Use one module instance for each thread. Call each instance one call at a time.

## Documentation

All functions, arguments and results are in https://github.com/ricemath/ricemath-combustion/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. The files are `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
