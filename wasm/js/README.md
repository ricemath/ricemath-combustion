# @ricemath/combustion, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

## Install

```sh
npm install @ricemath/combustion
```

- Versions: use Node 22 or later, or a browser that supports WebAssembly and ES modules.
- Platforms: any platform that runs Node 22 or a current browser. The code is a WebAssembly file, so it needs no build tools.
- The package is an ES module only. It has no dependencies.
- Import line: `import { load, CombustionError } from '@ricemath/combustion';`

## Quick start

Node. This program gets a result:

```js
import { load } from '@ricemath/combustion';

const m = await load();
const shock = m.f64.normalShock(1.4, 2);
console.log(shock.p_ratio, shock.mach);
```

```text
4.5 0.5773502691896257
```

This program shows an error. The call has gamma 1, which is not allowed:

```js
import { load, CombustionError } from '@ricemath/combustion';

const m = await load();
try {
  m.f64.areaRatioFromMach(1, 2);
} catch (error) {
  if (error instanceof CombustionError) console.log(error.code, error.input, error.status);
}
```

```text
invalid_input gamma 257
```

Another Node program:

```js
import { load } from '@ricemath/combustion';

const m = await load();
console.log(m.f64.areaRatioFromMach(1.4, 2));
console.log(m.f64.solveDense(2, [2, 1, 1, 3], [8, 9]).b.join(', '));
```

```text
1.6875000000000004
3, 2
```

Browser. Call `load()` with no argument. The function finds `combustion.wasm` next to `combustion.js` and loads it with `fetch`:

```html
<script type="module">
  import { load } from 'https://cdn.jsdelivr.net/npm/@ricemath/combustion/combustion.js';
  const m = await load(); // fetch finds combustion.wasm next to combustion.js
  console.log(m.f64.normalShock(1.4, 2).p_ratio);
</script>
```

A bundler can move the .wasm file. Then pass the bytes or a compiled `WebAssembly.Module`:

```js
import { load } from '@ricemath/combustion';

const bytes = await (await fetch('https://example.com/combustion.wasm')).arrayBuffer();
const m = await load(bytes); // or load(await WebAssembly.compile(bytes))
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Both `f64` and `f32` have the same methods. The `f32` methods round floating inputs to single precision inside the module. All methods take positional arguments. Results are plain JavaScript numbers, or frozen objects.

The method `call(name, args)` calls a module function by its Rust name with a flat list of numbers. It returns a frozen array of all result slots. For example, `m.f64.call('area_ratio_from_mach', [1.4, 2])` gives `[1.6875000000000004]`.

Not in this language: Nasa7::new, Nasa9::new, System::new, Options::validate. In JavaScript you pass a species, a system and the options as plain objects. There is no constructor.

A species is `{ t_low, t_mid, t_high, low, high }` (temperatures in K, and two lists of 7 NASA numbers). A system is `{ thermo, formula, b }`. The options are `{ tol, max_iter }`. The examples below use toy species with a constant heat capacity. They are not real substances. Each example runs after these lines:

```js
import { load, CombustionError } from '@ricemath/combustion';

const m = await load();
// A toy species: its heat capacity is constant (3.5 R). Species B has a lower energy than species A.
const toy = (h) => ({ t_low: 200, t_mid: 1000, t_high: 6000, low: [3.5, 0, 0, 0, 0, h, 1], high: [3.5, 0, 0, 0, 0, h, 1] });
const thermo = [toy(0), toy(-10000)];
const system = { thermo, formula: [1, 1], b: [1] };
const options = { tol: 1e-10, max_iter: 200 };
```

| Function | Use |
|---|---|
| [`mixtureCpR`](#mixturecpr) | Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. |
| [`mixtureHR`](#mixturehr) | Tells you how much heat energy a gas mixture holds at constant pressure. |
| [`mixtureSR`](#mixturesr) | Tells you the entropy of a gas mixture. |
| [`temperatureFromEnthalpy`](#temperaturefromenthalpy) | Tells you the temperature of a mixture when you know how much heat energy it holds. |
| [`temperatureFromEntropy`](#temperaturefromentropy) | Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. |
| [`elementTotals`](#elementtotals) | Counts how many atoms of each element are in a mixture. |
| [`stoichiometricRatio`](#stoichiometricratio) | Tells you how much oxidizer a fuel needs to burn completely. |
| [`equivalenceRatio`](#equivalenceratio) | Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). |
| [`reactionHR`](#reactionhr) | Tells you how much heat a reaction gives or takes. |
| [`reactionLnKp`](#reactionlnkp) | Tells you which side of a reaction the balance favors. |
| [`mixtureUR`](#mixtureur) | Tells you how much heat energy a gas holds in a closed box of fixed size. |
| [`flameTemperatureHp`](#flametemperaturehp) | Tells you how hot a flame gets at constant pressure when you know the burnt gases. |
| [`flameTemperatureUv`](#flametemperatureuv) | Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. |
| [`explosionPressureRatio`](#explosionpressureratio) | Tells you how many times the pressure rises when a mixture burns in a closed vessel. |
| [`flameTemperatureHpLoss`](#flametemperaturehploss) | Tells you how hot a flame gets at constant pressure when some heat leaves the flame. |
| [`preheatTemperatureHp`](#preheattemperaturehp) | Tells you how warm you must heat the reactants to reach a flame temperature that you want. |
| [`cjDetonation`](#cjdetonation) | Tells you how a detonation wave moves through a gas. |
| [`equilibriumWorkLen`](#equilibriumworklen) | Tells you how much work space the equilibrium functions need. |
| [`equilibriumTp`](#equilibriumtp) | Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled. |
| [`equilibriumHp`](#equilibriumhp) | Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. |
| [`equilibriumSp`](#equilibriumsp) | Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure. |
| [`solveDense`](#solvedense) | Solves a small set of linear equations. |
| [`characteristicVelocity`](#characteristicvelocity) | Tells you how well a rocket chamber turns heat into thrust. |
| [`thrustCoefficient`](#thrustcoefficient) | Tells you how much a nozzle multiplies the chamber pressure into thrust. |
| [`exhaustVelocity`](#exhaustvelocity) | Tells you how fast the gas leaves the nozzle. |
| [`areaRatioFromMach`](#arearatiofrommach) | Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number. |
| [`pressureRatioFromMach`](#pressureratiofrommach) | Tells you how far the pressure drops in a nozzle at a given Mach number. |
| [`machFromAreaRatio`](#machfromarearatio) | Tells you the Mach number at a place in the nozzle when you know its area. |
| [`normalShock`](#normalshock) | Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state. |
| [`machFromShockPressureRatio`](#machfromshockpressureratio) | Tells you how fast a shock moves when you know how much it raises the pressure. |
| [`frozenGamma`](#frozengamma) | Tells you the gamma of a mixture at one temperature when its make-up stays fixed. |
| [`frozenSoundSpeed`](#frozensoundspeed) | Tells you how fast sound moves in a mixture whose make-up stays fixed. |
| [`rocketFrozen`](#rocketfrozen) | Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. |
| [`rocketShifting`](#rocketshifting) | Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. |
| [`reactionSR`](#reactionsr) | Tells you how much the disorder of the energy changes in a reaction. |
| [`reactionCpR`](#reactioncpr) | Tells you how the heat of a reaction changes when the temperature rises. |
| [`reactionLnKc`](#reactionlnkc) | Tells you which side of a reaction the balance favors, in terms of concentration and not pressure. |
| [`arrheniusRate`](#arrheniusrate) | Tells you how fast a reaction goes at a given temperature. |
| [`reverseRateConstant`](#reverserateconstant) | Tells you how fast a reaction runs backward when you know its forward speed and its balance. |
| [`rateOfProgress`](#rateofprogress) | Tells you how fast a reaction moves forward, net of the backward movement. |
| [`equilibriumCondensedTp`](#equilibriumcondensedtp) | Finds the gas and solid make-up of a mixture at a set temperature and pressure, when some species are solid or liquid. |
| [`equilibriumDerivatives`](#equilibriumderivatives) | Tells you how the equilibrium make-up changes when the temperature or the pressure changes a little. |
| [`equilibriumIonsTp`](#equilibriumionstp) | Finds the make-up of a gas with charged species at a set temperature and pressure. |
| [`equilibriumNewtonTp`](#equilibriumnewtontp) | Finds the gas make-up at a set temperature and pressure with the Newton method. |
| [`equilibriumNewtonHp`](#equilibriumnewtonhp) | Finds the gas make-up and temperature at a set enthalpy and pressure with the Newton method. |
| [`equilibriumNewtonSp`](#equilibriumnewtonsp) | Finds the gas make-up and temperature at a set entropy and pressure with the Newton method. |
| [`equilibriumSoundSpeed`](#equilibriumsoundspeed) | Tells you the speed of sound in a gas that stays in equilibrium. |
| [`reflectedShock`](#reflectedshock) | Tells you the state behind a shock that has bounced off a wall. |
| [`rocketFiniteArea`](#rocketfinitearea) | Tells you the performance of a rocket with a combustor of finite area. |
| [`rocketFiniteAreaWithOptions`](#rocketfiniteareawithoptions) | Does the same as `rocketFiniteArea` and lets you set the solver options. |

### `mixtureCpR`

- **In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Call:** `m.f64.mixtureCpR(thermo, n, t)` returns `number`. `m.f32.mixtureCpR` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles of each species (0 or more, total above 0) | above 0 |
  | `t` | `number` | K | the temperature in K, above 0 and inside the range of each species | above 0 |

- **Result:** The heat capacity divided by R, in the unit of `n` (moles). In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.mixtureCpR(thermo, [1, 2], 300)));
  ```

  ```text
  10.5
  ```

- **Method:** It adds the heat capacity of each species, weighted by its moles.

### `mixtureHR`

- **In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Call:** `m.f64.mixtureHR(thermo, n, t)` returns `number`. `m.f32.mixtureHR` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles (0 or more, total above 0) | above 0 |
  | `t` | `number` | K | the temperature in K, inside the range of each species | inside the range of each species |

- **Result:** The enthalpy divided by R, in mole kelvin. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `n` is not valid, `t` is not valid, or `t` is outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.mixtureHR(thermo, [1, 2], 300)));
  ```

  ```text
  -16850
  ```

- **Method:** It adds the enthalpy of each species, weighted by its moles.

### `mixtureSR`

- **In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Call:** `m.f64.mixtureSR(thermo, n, t, p_ratio)` returns `number`. `m.f32.mixtureSR` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles (0 or more, total above 0) | above 0 |
  | `t` | `number` | K | the temperature in K | finite number |
  | `p_ratio` | `number` | none | the pressure divided by the pressure of the species data, above 0, no unit | above 0 |

- **Result:** The entropy divided by R, with the term for the mixing of the species. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.mixtureSR(thermo, [1, 2], 300, 1)));
  ```

  ```text
  64.79925848877454
  ```

- **Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `temperatureFromEnthalpy`

- **In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Call:** `m.f64.temperatureFromEnthalpy(thermo, n, h_r)` returns `number`. `m.f32.temperatureFromEnthalpy` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles (0 or more, total above 0) | above 0 |
  | `h_r` | `number` | mol K | the enthalpy divided by R in mole kelvin | finite number |

- **Result:** The temperature in K. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.temperatureFromEnthalpy(thermo, [1, 2], 11500)));
  ```

  ```text
  3000
  ```

- **Method:** It searches the temperature range with a bracketing root search.

### `temperatureFromEntropy`

- **In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Call:** `m.f64.temperatureFromEntropy(thermo, n, s_r, p_ratio)` returns `number`. `m.f32.temperatureFromEntropy` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles | finite number |
  | `s_r` | `number` | mol | the entropy divided by R | finite number |
  | `p_ratio` | `number` | none | the new pressure divided by the data pressure, above 0, no unit | above 0 |

- **Result:** The temperature in K. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.temperatureFromEntropy(thermo, [1, 2], 76, 1)));
  ```

  ```text
  871.764886028813
  ```

- **Method:** It searches the temperature range with a bracketing root search.

### `elementTotals`

- **In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Call:** `m.f64.elementTotals(formula, n, b)` returns `ElementTotals`. `m.f32.elementTotals` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `formula` | `Numbers` | see meaning | the atoms of each element in each species (one row for each element, one column for each species) | finite number |
  | `n` | `Numbers` | mol | the moles of each species (0 or more) | finite number |
  | `b` | `Numbers` | see meaning | the output list for the totals | finite number |

- **Result:** The moles of atoms of each element, written into `b`. In TypeScript the type is `ElementTotals`.

- **Errors:** The call throws `CombustionError` when `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.elementTotals([1, 1], [1, 2], [0])));
  ```

  ```text
  {"b":[3]}
  ```

- **Method:** It multiplies the formula matrix by the moles.

### `stoichiometricRatio`

- **In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Call:** `m.f64.stoichiometricRatio(valence, fuel, oxidizer)` returns `number`. `m.f32.stoichiometricRatio` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `valence` | `Numbers` | see meaning | the signed charge number of each element | finite number |
  | `fuel` | `Numbers` | see meaning | the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass) | finite number |
  | `oxidizer` | `Numbers` | see meaning | the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass) | finite number |

- **Result:** The units of oxidizer for each unit of fuel. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.stoichiometricRatio([4, 1, -2], [1, 4, 0], [0, 0, 2])));
  ```

  ```text
  2
  ```

- **Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `equivalenceRatio`

- **In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Call:** `m.f64.equivalenceRatio(valence, fuel, oxidizer, ratio)` returns `number`. `m.f32.equivalenceRatio` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `valence` | `Numbers` | see meaning | `fuel` and `oxidizer` as for `stoichiometric_ratio` | finite number |
  | `fuel` | `Numbers` | see meaning | `fuel` and `oxidizer` as for `stoichiometric_ratio` | finite number |
  | `oxidizer` | `Numbers` | see meaning | `fuel` and `oxidizer` as for `stoichiometric_ratio` | finite number |
  | `ratio` | `number` | none | the units of oxidizer for each unit of fuel in your mixture, above 0 | above 0 |

- **Result:** The equivalence ratio, with no unit. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equivalenceRatio([4, 1, -2], [1, 4, 0], [0, 0, 2], 0.25)));
  ```

  ```text
  8
  ```

- **Method:** It divides the stoichiometric ratio by your ratio.

### `reactionHR`

- **In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Call:** `m.f64.reactionHR(thermo, nu, t)` returns `number`. `m.f32.reactionHR` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `nu` | `Numbers` | see meaning | the coefficient of each species (negative for reactants, positive for products) | finite number |
  | `t` | `number` | K | the temperature in K, inside the range of every species | inside the range of every species |

- **Result:** The reaction enthalpy divided by R, in K. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.reactionHR(thermo, [-1, 1], 1000)));
  ```

  ```text
  -10000
  ```

- **Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `reactionLnKp`

- **In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Call:** `m.f64.reactionLnKp(thermo, nu, t)` returns `number`. `m.f32.reactionLnKp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `nu` | `Numbers` | see meaning | the coefficient of each species (negative for reactants) | finite number |
  | `t` | `number` | K | the temperature in K, inside the range of every species | inside the range of every species |

- **Result:** The natural logarithm of the equilibrium constant, with no unit. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.reactionLnKp(thermo, [-1, 1], 1000)));
  ```

  ```text
  10
  ```

- **Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

### `mixtureUR`

- **In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Call:** `m.f64.mixtureUR(thermo, n, t)` returns `number`. `m.f32.mixtureUR` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles (0 or more, total above 0) | above 0 |
  | `t` | `number` | K | the temperature in K, inside the range of each species | inside the range of each species |

- **Result:** The internal energy divided by R, in mole kelvin. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `n` or `t` is not valid, or `t` is outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.mixtureUR(thermo, [1, 2], 300)));
  ```

  ```text
  -17750
  ```

- **Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `flameTemperatureHp`

- **In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Call:** `m.f64.flameTemperatureHp(thermo, reactants, t_reactants, products)` returns `number`. `m.f32.flameTemperatureHp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `reactants` | `Numbers` | mol | the moles of each species (0 or more, totals above 0) | above 0 |
  | `t_reactants` | `number` | K | the start temperature in K, inside the common range | inside the common range |
  | `products` | `Numbers` | mol | the moles of each species (0 or more, totals above 0) | above 0 |

- **Result:** The flame temperature in K. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.flameTemperatureHp(thermo, [1, 0], 300, [0, 1])));
  ```

  ```text
  3157.1428571428573
  ```

- **Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `flameTemperatureUv`

- **In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Call:** `m.f64.flameTemperatureUv(thermo, reactants, t_reactants, products)` returns `number`. `m.f32.flameTemperatureUv` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `reactants` | `Numbers` | mol | the moles | finite number |
  | `t_reactants` | `number` | K | the start temperature in K, inside the common range | inside the common range |
  | `products` | `Numbers` | mol | the moles | finite number |

- **Result:** The flame temperature in K. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.flameTemperatureUv(thermo, [1, 0], 300, [0, 1])));
  ```

  ```text
  4300
  ```

- **Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `explosionPressureRatio`

- **In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Call:** `m.f64.explosionPressureRatio(reactants, t_reactants, products, t_products)` returns `number`. `m.f32.explosionPressureRatio` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reactants` | `Numbers` | mol | the moles (equal lengths, totals above 0) | above 0 |
  | `t_reactants` | `number` | K | the temperatures in K, above 0 | above 0 |
  | `products` | `Numbers` | mol | the moles (equal lengths, totals above 0) | above 0 |
  | `t_products` | `number` | K | the temperatures in K, above 0 | above 0 |

- **Result:** The final pressure divided by the start pressure, with no unit. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when a list or a temperature is not valid, or the lists differ in length. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.explosionPressureRatio([1, 2], 300, [2, 2], 1200)));
  ```

  ```text
  5.333333333333333
  ```

- **Method:** It uses the ideal gas law for the total moles and the temperatures.

### `flameTemperatureHpLoss`

- **In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Call:** `m.f64.flameTemperatureHpLoss(thermo, reactants, t_reactants, products, heat_loss_r)` returns `number`. `m.f32.flameTemperatureHpLoss` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | See the plain words above | finite number |
  | `reactants` | `Numbers` | mol | See the plain words above | finite number |
  | `t_reactants` | `number` | K | See the plain words above | finite number |
  | `products` | `Numbers` | mol | See the plain words above | finite number |
  | `heat_loss_r` | `number` | mol K | As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin | finite number |

- **Result:** The flame temperature in K. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.flameTemperatureHpLoss(thermo, [1, 0], 300, [0, 1], 1000)));
  ```

  ```text
  2871.4285714285716
  ```

- **Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `preheatTemperatureHp`

- **In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Call:** `m.f64.preheatTemperatureHp(thermo, reactants, products, t_flame)` returns `number`. `m.f32.preheatTemperatureHp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `reactants` | `Numbers` | mol | the moles | finite number |
  | `products` | `Numbers` | mol | the moles | finite number |
  | `t_flame` | `number` | K | the wanted flame temperature in K, inside every species range | inside every species range |

- **Result:** The start temperature of the reactants in K. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.preheatTemperatureHp(thermo, [1, 0], [0, 1], 3500)));
  ```

  ```text
  642.8571428571429
  ```

- **Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `cjDetonation`

- **In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Call:** `m.f64.cjDetonation(gamma, q_rt)` returns `Detonation`. `m.f32.cjDetonation` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1, no unit | finite number |
  | `q_rt` | `number` | none | the heat released divided by R times the start temperature, 0 or more, no unit | finite number |

- **Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. In TypeScript the type is `Detonation`.

- **Errors:** The call throws `CombustionError` when `gamma` or `q_rt` is not valid, or the result is not finite. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.cjDetonation(1.4, 10)));
  ```

  ```text
  {"mach":3.9560573227817075,"p_ratio":9.54606056566195,"rho_ratio":1.639460532801421,"t_ratio":5.822683971141508}
  ```

- **Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

### `equilibriumWorkLen`

- **In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Call:** `m.f64.equilibriumWorkLen(elements, species)` returns `number`. `m.f32.equilibriumWorkLen` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `elements` | `number` | count | the number of elements | finite number |
  | `species` | `number` | count | the number of species | finite number |

- **Result:** The length that the `work` list must have. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when it does not fail. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumWorkLen(1, 2)));
  ```

  ```text
  10
  ```

- **Method:** It computes the size of the matrix and the vectors that the solver uses.

### `equilibriumTp`

- **In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Call:** `m.f64.equilibriumTp(system, t, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumTp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `system` | `System` | see meaning | the species and the atom totals | finite number |
  | `t` | `number` | K | the temperature in K, inside every species range | inside every species range |
  | `p_ratio` | `number` | none | the pressure divided by the data pressure, above 0 | above 0 |
  | `options` | `Options` | see meaning | the iteration settings | finite number |
  | `n` | `Numbers` | mol | the list that receives the moles of each species | finite number |
  | `work` | `Numbers` | see meaning | the work list | finite number |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws `CombustionError` when an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumTp(system, 1500, 1, options, [0, 0], new Array(10).fill(0))));
  ```

  ```text
  {"t":1500,"n_total":1.0000000000000007,"iterations":11,"n":[0.0012710162630813577,0.9987289837369192],"work":[1.0000000000000042,1.0000000000000042,0,-1.0000000000000013,-29.76420984617206,0,-6.667938491356007,-0.0012718246893391346,-23.096271354816054,-29.76293802148272]}
  ```

- **Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `equilibriumHp`

- **In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Call:** `m.f64.equilibriumHp(system, h_r, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumHp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `system` | `System` | see meaning |  | finite number |
  | `h_r` | `number` | mol K | the enthalpy divided by R in mole kelvin | finite number |
  | `p_ratio` | `number` | none | the pressure ratio, above 0 | above 0 |
  | `options` | `Options` | see meaning |  | finite number |
  | `n` | `Numbers` | mol | as for `equilibrium_tp` | finite number |
  | `work` | `Numbers` | see meaning | as for `equilibrium_tp` | finite number |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws `CombustionError` when an input is not valid, `h_r` is outside the range of the data, or the inner solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumHp(system, 0, 1, options, [0, 0], new Array(10).fill(0))));
  ```

  ```text
  {"t":2780.856110972388,"n_total":1.0000000000000002,"iterations":49,"n":[0.026700361159664166,0.973299638840336],"work":[1.0000000000000038,1.0000000000000038,0,-1.0000000000000002,-28.87987758211188,0,-3.6230781870882343,-0.027063290616915096,-25.25679939502365,-28.852814291494965]}
  ```

- **Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `equilibriumSp`

- **In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Call:** `m.f64.equilibriumSp(system, s_r, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumSp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `system` | `System` | see meaning |  | finite number |
  | `s_r` | `number` | mol | the entropy divided by R | finite number |
  | `p_ratio` | `number` | none | the pressure ratio, above 0 | above 0 |
  | `options` | `Options` | see meaning |  | finite number |
  | `n` | `Numbers` | mol | as for `equilibrium_tp` | finite number |
  | `work` | `Numbers` | see meaning | as for `equilibrium_tp` | finite number |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws `CombustionError` when an input is not valid, `s_r` is outside the range of the data, or the inner solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumSp(system, 26, 1, options, [0, 0], new Array(10).fill(0))));
  ```

  ```text
  {"t":1263.8588951663146,"n_total":1.000000000000001,"iterations":63,"n":[0.00036608616314484676,0.9996339138368563],"work":[1.000000000000001,1.000000000000001,0,-1.000000000000001,-30.409379106006185,0,-7.912641833840935,-0.0003661531890417995,-22.49673727216525,-30.409012952817143]}
  ```

- **Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `solveDense`

- **In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Call:** `m.f64.solveDense(n, a, b)` returns `DenseSolution`. `m.f32.solveDense` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | mol | the number of equations, at least 1 | at least 1 |
  | `a` | `Numbers` | see meaning | the `n` by `n` numbers, row by row | finite number |
  | `b` | `Numbers` | see meaning | the `n` right-hand numbers | finite number |

- **Result:** Nothing. The answer replaces `b`. In TypeScript the type is `DenseSolution`.

- **Errors:** The call throws `CombustionError` when a size is wrong, a number is not finite, or the matrix is singular (has no single answer). Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.solveDense(2, [2, 0, 0, 4], [6, 8])));
  ```

  ```text
  {"a":[2,0,0,4],"b":[3,2]}
  ```

- **Method:** Gaussian elimination with partial pivoting.

### `characteristicVelocity`

- **In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Call:** `m.f64.characteristicVelocity(gamma, r_specific, t_c)` returns `number`. `m.f32.characteristicVelocity` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1 | finite number |
  | `r_specific` | `number` | J/(kg K) | the gas constant for one kilogram, in J/(kg K), above 0 | above 0 |
  | `t_c` | `number` | K | the chamber temperature in K, above 0 | above 0 |

- **Result:** The characteristic velocity in m/s. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not finite or not in its range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.characteristicVelocity(1.4, 287, 3000)));
  ```

  ```text
  1355.1310490133417
  ```

- **Method:** It uses the closed-form relation for a gas with constant gamma.

### `thrustCoefficient`

- **In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Call:** `m.f64.thrustCoefficient(gamma, pe_pc, ambient_pc, area_ratio)` returns `number`. `m.f32.thrustCoefficient` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1 | finite number |
  | `pe_pc` | `number` | none | the exit pressure divided by the chamber pressure, above 0 and at most 1 | above 0 |
  | `ambient_pc` | `number` | see meaning | the outside pressure divided by the chamber pressure, 0 or more | finite number |
  | `area_ratio` | `number` | none | the exit area divided by the throat area, at least 1 | at least 1 |

- **Result:** The thrust coefficient, with no unit. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not finite or not in its range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.thrustCoefficient(1.4, 0.02, 0, 10)));
  ```

  ```text
  1.6861717353486507
  ```

- **Method:** It uses the closed-form relation, with a term for the outside pressure.

### `exhaustVelocity`

- **In plain words:** Tells you how fast the gas leaves the nozzle.

- **Call:** `m.f64.exhaustVelocity(gamma, r_specific, t_c, pe_pc)` returns `number`. `m.f32.exhaustVelocity` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1 | finite number |
  | `r_specific` | `number` | J/(kg K) | in J/(kg K), above 0 | above 0 |
  | `t_c` | `number` | K | in K, above 0 | above 0 |
  | `pe_pc` | `number` | none | the exit pressure divided by the chamber pressure, above 0 and at most 1 | above 0 |

- **Result:** The exit speed in m/s. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not finite or not in its range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.exhaustVelocity(1.4, 287, 3000, 0.02)));
  ```

  ```text
  2013.9574627369955
  ```

- **Method:** It uses the closed-form relation for an ideal, smooth expansion.

### `areaRatioFromMach`

- **In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Call:** `m.f64.areaRatioFromMach(gamma, mach)` returns `number`. `m.f32.areaRatioFromMach` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1 | finite number |
  | `mach` | `number` | none | above 0 | above 0 |

- **Result:** The local area divided by the throat area. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `gamma` or `mach` is not finite or not in its range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.areaRatioFromMach(1.4, 2)));
  ```

  ```text
  1.6875000000000004
  ```

- **Method:** It uses the closed-form area-Mach relation.

### `pressureRatioFromMach`

- **In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Call:** `m.f64.pressureRatioFromMach(gamma, mach)` returns `number`. `m.f32.pressureRatioFromMach` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1 | finite number |
  | `mach` | `number` | none | above 0 | above 0 |

- **Result:** The local pressure divided by the chamber pressure. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `gamma` or `mach` is not finite or not in its range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.pressureRatioFromMach(1.4, 2)));
  ```

  ```text
  0.12780452546295096
  ```

- **Method:** It uses the closed-form smooth-flow pressure relation.

### `machFromAreaRatio`

- **In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Call:** `m.f64.machFromAreaRatio(gamma, area_ratio, supersonic)` returns `number`. `m.f32.machFromAreaRatio` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1 | finite number |
  | `area_ratio` | `number` | none | at least 1 | at least 1 |
  | `supersonic` | `boolean` | see meaning | true for the faster answer and false for the slower one | finite number |

- **Result:** The Mach number. At area ratio 1 it is 1. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid, the search has no answer in its range, or the search does not finish. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.machFromAreaRatio(1.4, 2, true)));
  ```

  ```text
  2.197198121652186
  ```

- **Method:** It solves the area-Mach relation for the branch that you choose.

### `normalShock`

- **In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Call:** `m.f64.normalShock(gamma, mach)` returns `Shock`. `m.f32.normalShock` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1 | finite number |
  | `mach` | `number` | none | the Mach number in front of the shock, at least 1 | at least 1 |

- **Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. In TypeScript the type is `Shock`.

- **Errors:** The call throws `CombustionError` when `gamma` or `mach` is not finite or not in its range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.normalShock(1.4, 2)));
  ```

  ```text
  {"mach":0.5773502691896257,"p_ratio":4.5,"rho_ratio":2.666666666666667,"t_ratio":1.6874999999999998,"p0_ratio":0.7208738614847447}
  ```

- **Method:** It uses the closed-form shock relations.

### `machFromShockPressureRatio`

- **In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Call:** `m.f64.machFromShockPressureRatio(gamma, p2_p1)` returns `number`. `m.f32.machFromShockPressureRatio` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `number` | none | above 1 | finite number |
  | `p2_p1` | `number` | none | the pressure behind the shock divided by the pressure in front, at least 1 | at least 1 |

- **Result:** The Mach number in front of the shock. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `gamma` or `p2_p1` is not finite or not in its range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.machFromShockPressureRatio(1.4, 4.5)));
  ```

  ```text
  2
  ```

- **Method:** It inverts the closed-form shock relation.

### `frozenGamma`

- **In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Call:** `m.f64.frozenGamma(thermo, n, t)` returns `number`. `m.f32.frozenGamma` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles (0 or more, total above 0) | above 0 |
  | `t` | `number` | K | the temperature in K, inside every species range | inside every species range |

- **Result:** Gamma, with no unit. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `n` or `t` is not valid, or `t` is outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.frozenGamma(thermo, [1, 2], 300)));
  ```

  ```text
  1.4
  ```

- **Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `frozenSoundSpeed`

- **In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Call:** `m.f64.frozenSoundSpeed(thermo, n, molar_mass, t)` returns `number`. `m.f32.frozenSoundSpeed` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles | finite number |
  | `molar_mass` | `Numbers` | kg/mol | the mass of one mole of each species in kg/mol, above 0 | above 0 |
  | `t` | `number` | K | the temperature in K | finite number |

- **Result:** The speed of sound in m/s. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.frozenSoundSpeed(thermo, [1, 2], [0.028, 0.03], 300)));
  ```

  ```text
  345.033313590433
  ```

- **Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### `rocketFrozen`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Call:** `m.f64.rocketFrozen(thermo, n, molar_mass, t_c, pc_pe)` returns `Rocket`. `m.f32.rocketFrozen` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `n` | `Numbers` | mol | the moles in the chamber | finite number |
  | `molar_mass` | `Numbers` | kg/mol | in kg/mol | finite number |
  | `t_c` | `number` | K | the chamber temperature in K | finite number |
  | `pc_pe` | `number` | none | the chamber pressure divided by the exit pressure, above 1 | finite number |

- **Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). In TypeScript the type is `Rocket`.

- **Errors:** The call throws `CombustionError` when an input is not valid, a temperature is outside a species range, or an inner search fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.rocketFrozen(thermo, [1, 2], [0.028, 0.03], 3000, 50)));
  ```

  ```text
  {"t_chamber":3000,"t_throat":2499.9999856889035,"pt_pc":0.5282817771327664,"t_exit":981.0728413568746,"velocity_exit":2001.454534081415,"area_ratio":5.158477790334008,"cstar":1346.7182065684208,"cf":1.4861717353486525,"isp_vacuum":2140.394853249848}
  ```

- **Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `rocketShifting`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Call:** `m.f64.rocketShifting(system, molar_mass, h_r, pc_ratio, pc_pe, options, n, work)` returns `ShiftingRocket`. `m.f32.rocketShifting` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `system` | `System` | see meaning |  | finite number |
  | `molar_mass` | `Numbers` | kg/mol | in kg/mol | finite number |
  | `h_r` | `number` | mol K | the reactant enthalpy divided by R in mole kelvin | finite number |
  | `pc_ratio` | `number` | none | the chamber pressure divided by the data pressure | finite number |
  | `pc_pe` | `number` | none | the chamber pressure divided by the exit pressure, above 1 | finite number |
  | `options` | `Options` | see meaning |  | finite number |
  | `n` | `Numbers` | mol | as for `equilibrium_tp` | finite number |
  | `work` | `Numbers` | see meaning | as for `equilibrium_tp` | finite number |

- **Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`. In TypeScript the type is `ShiftingRocket`.

- **Errors:** The call throws `CombustionError` when an input is not valid, an equilibrium solve fails, or the throat search fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.rocketShifting(system, [0.028, 0.03], 0, 100, 50, options, [0, 0], new Array(40).fill(0))));
  ```

  ```text
  {"t_chamber":2780.856110972388,"t_throat":2357.4578212224424,"pt_pc":0.5343119157587923,"t_exit":941.8793161834888,"velocity_exit":1929.2952416223375,"area_ratio":5.226380761368328,"cstar":1296.7378822737578,"cf":1.4878066477393455,"isp_vacuum":2064.840160031399,"n":[0.000024493667408570525,0.9999755063325892],"work":[0.9999999999999978,0.9999999999999978,0,-1.0000000000000013,-31.39151879808254,0,-10.617095946943097,-0.00002449396738552204,-21.467570031699385,-32.084641484675096,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

### `reactionSR`

- **In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Call:** `m.f64.reactionSR(thermo, nu, t)` returns `number`. `m.f32.reactionSR` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `nu` | `Numbers` | see meaning | the signed coefficients | finite number |
  | `t` | `number` | K | the temperature in K | finite number |

- **Result:** The reaction entropy divided by R. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `nu` or `t` is not valid, or `t` is outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.reactionSR(thermo, [-1, 1], 1000)));
  ```

  ```text
  0
  ```

- **Method:** It adds the entropy of each species, weighted by its coefficient.

### `reactionCpR`

- **In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Call:** `m.f64.reactionCpR(thermo, nu, t)` returns `number`. `m.f32.reactionCpR` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `nu` | `Numbers` | see meaning | the signed coefficients | finite number |
  | `t` | `number` | K | the temperature in K | finite number |

- **Result:** The reaction heat capacity divided by R. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `nu` or `t` is not valid, or `t` is outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.reactionCpR(thermo, [-1, 1], 1000)));
  ```

  ```text
  0
  ```

- **Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `reactionLnKc`

- **In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Call:** `m.f64.reactionLnKc(thermo, nu, t, p_ref)` returns `number`. `m.f32.reactionLnKc` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `readonly Species[]` | see meaning | the species | finite number |
  | `nu` | `Numbers` | see meaning | the signed coefficients | finite number |
  | `t` | `number` | K | the temperature in K | finite number |
  | `p_ref` | `number` | none | the reference pressure in Pa, above 0 | above 0 |

- **Result:** The natural logarithm of the concentration equilibrium constant. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.reactionLnKc(thermo, [-1, 1], 1000, 1)));
  ```

  ```text
  10
  ```

- **Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `arrheniusRate`

- **In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Call:** `m.f64.arrheniusRate(a, b, ea_r, t)` returns `number`. `m.f32.arrheniusRate` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | see meaning | the rate factor, above 0 | above 0 |
  | `b` | `number` | see meaning | the temperature exponent | finite number |
  | `ea_r` | `number` | K | the activation energy divided by R in K | finite number |
  | `t` | `number` | K | the temperature in K, above 0 | above 0 |

- **Result:** The rate constant, in logarithmic form. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid or the result is not finite. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.arrheniusRate(1e6, 0.5, 1000, 800)));
  ```

  ```text
  8103579.388092587
  ```

- **Method:** It uses the Arrhenius formula in logarithmic form.

### `reverseRateConstant`

- **In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Call:** `m.f64.reverseRateConstant(kf, ln_kc)` returns `number`. `m.f32.reverseRateConstant` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `kf` | `number` | see meaning | the forward rate constant, 0 or more | finite number |
  | `ln_kc` | `number` | see meaning | the natural logarithm of the concentration equilibrium constant | finite number |

- **Result:** The reverse rate constant. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid or the result is not finite. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.reverseRateConstant(2, 0.5)));
  ```

  ```text
  1.2130613194252668
  ```

- **Method:** It divides the forward rate constant by the equilibrium constant.

### `rateOfProgress`

- **In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Call:** `m.f64.rateOfProgress(kf, kr, conc, nu)` returns `number`. `m.f32.rateOfProgress` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `kf` | `number` | see meaning | the forward and reverse rate constants | finite number |
  | `kr` | `number` | see meaning | the forward and reverse rate constants | finite number |
  | `conc` | `Numbers` | mol/m3 | the concentrations (0 or more) | finite number |
  | `nu` | `Numbers` | see meaning | the signed coefficients, one for each concentration | finite number |

- **Result:** The net rate. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid, the lists differ in length, or the result is not finite. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.rateOfProgress(2, 1, [1, 2], [-1, 1])));
  ```

  ```text
  0
  ```

- **Method:** It uses the law of mass action for the forward and the reverse step.

### `falloffRateLindemann`

- **In plain words:** Tells you the speed of a reaction that depends on pressure, with the simplest blend of its two limits.

- **Call:** `m.f64.falloffRateLindemann(k0, kinf, m)` returns `number`. `m.f32.falloffRateLindemann` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k0` | `number` | see meaning | the low-pressure rate constant | finite number, 0 or more |
  | `kinf` | `number` | see meaning | the high-pressure rate constant | finite number, more than 0 |
  | `m` | `number` | concentration | the concentration of the third body | finite number, 0 or more |

- **Result:** The rate constant. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid or the result is not finite. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.falloffRateLindemann(2, 8, 1)));
  ```

  ```text
  1.6000000000000003
  ```

- **Method:** It uses the Lindemann form of the falloff rate.

### `falloffRateTroe`

- **In plain words:** Tells you the speed of a reaction that depends on pressure, with the Troe correction.

- **Call:** `m.f64.falloffRateTroe(k0, kinf, m, t, a, t3, t1, t2, has_t2)` returns `number`. `m.f32.falloffRateTroe` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k0`, `kinf`, `m` | `number` | see `falloffRateLindemann` | as in `falloffRateLindemann` | as there |
  | `t` | `number` | K | the temperature | finite number, more than 0 |
  | `a`, `t3`, `t1` | `number` | none, K, K | the Troe parameters | finite numbers |
  | `t2` | `number` | K | the optional fourth Troe parameter | read only when `has_t2` is true |
  | `has_t2` | `boolean` | none | says if `t2` is used | `true` or `false` |

- **Result:** The rate constant. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid or the result is not finite. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.falloffRateTroe(2, 8, 1, 1000, 0.6, 100, 2000, 5000, true)));
  ```

  ```text
  0.7281405426932892
  ```

- **Method:** It multiplies the Lindemann rate by the Troe broadening factor.

Uncertainty: give `{ value, stdDev }` for any real argument. The result has `value`, `stdDev` and `gradient` (8 items; `t2` has no effect when `has_t2` is false).

### `falloffRateSri`

- **In plain words:** Tells you the speed of a reaction that depends on pressure, with the SRI correction.

- **Call:** `m.f64.falloffRateSri(k0, kinf, m, t, a, b, c, d, e)` returns `number`. `m.f32.falloffRateSri` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k0`, `kinf`, `m` | `number` | see `falloffRateLindemann` | as in `falloffRateLindemann` | as there |
  | `t` | `number` | K | the temperature | finite number, more than 0 |
  | `a`, `b`, `c`, `d`, `e` | `number` | see the method | the five SRI parameters | finite numbers |

- **Result:** The rate constant. In TypeScript the type is `number`.

- **Errors:** The call throws `CombustionError` when an input is not valid or the result is not finite. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.falloffRateSri(2, 8, 1, 1000, 0.54, 201, 1024, 1, 0)));
  ```

  ```text
  1.3809952631735591
  ```

- **Method:** It multiplies the Lindemann rate by the SRI broadening factor.

Uncertainty: give `{ value, stdDev }` for any real argument. The result has `value`, `stdDev` and `gradient` (9 items, in the order of the arguments).

### `equilibriumCondensedTp`

- **In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

- **Call:** `m.f64.equilibriumCondensedTp(system, gas_species, t, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumCondensedTp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `gas_species` (count, no unit), `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** `gas_species` is the number of species that are gas; the rest are condensed. The call throws when `gas_species` is not valid or the solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  // Three species, two elements. The third species is a solid.
  const sc = { thermo: [toy(0), toy(-10000), toy(-20000)], formula: [1, 0, 1, 0, 1, 1], b: [1, 1] };
  console.log(JSON.stringify(m.f64.equilibriumCondensedTp(sc, 2, 1000, 1, options, [0, 0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":1000,"n_total":2,"iterations":1,"n":[1,1,0],"work":[1,0,1,0,0,1,1,0,0,0,-2,0,0,0,0,1,-22.370290656997422,-32.370290656997426,0,0,-21.67714347643748,-31.67714347643748,-41.67714347643748,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It solves the gas equilibrium and keeps condensed species at unit activity.

### `equilibriumDerivatives`

- **In plain words:** Find heat capacity and sound gamma at equilibrium.

- **Call:** `m.f64.equilibriumDerivatives(system, t, p_ratio, options, n, work)` returns `EquilibriumDerivatives`. `m.f32.equilibriumDerivatives` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `EquilibriumDerivatives`.

- **Errors:** The call throws when an input is not valid or the equilibrium solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumDerivatives(system, 1000, 1, options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":1000,"n_total":1.000000000000005,"iterations":12,"cp_r":3.5045395807736113,"cv_r":2.5045395807736064,"dlnv_dlnt":1,"dlnv_dlnp":-1,"gamma":1.3992749835844571,"gamma_s":1.3992749835844571,"n":[0.00004539786870243476,0.9999546021313026],"work":[1.000000000000005,1.000000000000005,0,-1.000000000000005,1.000000000000005,1.000000000000005,0,-1.000000000000005,6.499546021312976,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It solves the equilibrium, then solves a linear system for the derivatives.

### `equilibriumIonsTp`

- **In plain words:** Finds charged gas amounts while keeping total charge zero.

- **Call:** `m.f64.equilibriumIonsTp(system, charges, electron, t, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumIonsTp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `charges` (one per species, in elementary charges), `electron` (species index), `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws when a charge is not finite, `electron` is not a species index, or the solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  // A neutral gas, a positive ion and an electron, with one element.
  const si = { thermo: [toy(0), toy(-10000), toy(-5000)], formula: [1, 1, 0], b: [1] };
  console.log(JSON.stringify(m.f64.equilibriumIonsTp(si, [0, 1, -1], 2, 1000, 1, options, [0, 0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":1000,"n_total":1.9999999999999876,"iterations":22,"n":[5.892356036629915e-17,0.9999999999999927,0.9999999999999949],"work":[1.0000000000024476,1.0000000000024476,1.0000000000024476,0,1.0000000000024392,-1.0000000000024392,0,0,-1.9999999999999905,-59.74058131399486,27.370290656997426,3.552713678800518e-15,-21.67714347643748,-31.67714347643748,-26.67714347643748,-37.37029065699744,-7.35620924932753e-15,-5.080252048845959e-15,-4.899192163065891e-12,-2.454925152051146e-12,-2.4442670110147446e-12,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It adds a charge balance to the gas equilibrium.

### `equilibriumNewtonTp`

- **In plain words:** Solve at fixed temperature and pressure.

- **Call:** `m.f64.equilibriumNewtonTp(system, t, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumNewtonTp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws when an input is not valid or the solve does not converge. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumNewtonTp(system, 1000, 1, options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":1000,"n_total":1.0000000000000042,"iterations":12,"n":[0.000045397868702434517,0.9999546021313017],"work":[1.0000000000000078,1.0000000000000078,-6.499546021313026,0,-0.9999999999999998,0,0,0,1,-31.677188875336693,0,0,-10.000045398899214,-0.00004539889921271154,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It uses Newton steps on the element balance.

### `equilibriumNewtonHp`

- **In plain words:** Solve at fixed enthalpy and pressure.

- **Call:** `m.f64.equilibriumNewtonHp(system, h_r, p_ratio, t_start, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumNewtonHp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `h_r` (mol K), `p_ratio` (none), `t_start` (K, first guess), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws when an input is not valid or the solve does not converge. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumNewtonHp(system, 0, 1, 2000, options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":2780.856110972388,"n_total":0.9999999999999998,"iterations":12,"n":[0.026700361159664225,0.9732996388403355],"work":[0.9999999999999998,0.9999999999999998,-2.914335439641036e-16,0,-1.0000000000000016,0,0,0,3.8360521376496077,-28.87987758211188,0,8.148050310454673e-17,-3.623078187088232,-0.02706329061691551,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It uses Newton steps on the element balance and the enthalpy.

### `equilibriumNewtonSp`

- **In plain words:** Solve at fixed entropy and pressure.

- **Call:** `m.f64.equilibriumNewtonSp(system, s_r, p_ratio, t_start, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumNewtonSp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `s_r` (mol), `p_ratio` (none), `t_start` (K, first guess), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws when an input is not valid or the solve does not converge. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumNewtonSp(system, 20, 1, 2000, options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":227.82355062508034,"n_total":0.999999999999998,"iterations":17,"n":[8.654534749735072e-20,0.999999999999998],"work":[20.000000000000032,20.000000000000032,-804.3723685556988,0,-0.9999999999999966,-0.17499999999999716,0,0,-0.17499999999999716,-60.393618427783196,0,4.0602442043434954e-14,-43.89361842778309,-2.048931263487896e-15,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It uses Newton steps on the element balance and the entropy.

### `equilibriumSoundSpeed`

- **In plain words:** Find sound speed at equilibrium.

- **Call:** `m.f64.equilibriumSoundSpeed(system, t, p_ratio, molar_mass, options, n, work)` returns `SoundSpeed`. `m.f32.equilibriumSoundSpeed` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `t` (K), `p_ratio` (none), `molar_mass` (kg/mol, one per species), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `SoundSpeed`.

- **Errors:** The call throws when an input is not valid or the equilibrium solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumSoundSpeed(system, 1000, 1, [0.028, 0.03], options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"sound_speed":622.7427172031787,"n":[0.00004539786870243476,0.9999546021313026],"work":[1.000000000000005,1.000000000000005,0,-1.000000000000005,1.000000000000005,1.000000000000005,0,-1.000000000000005,6.499546021312976,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It uses the equilibrium derivatives to get the speed of sound.

### `reflectedShock`

- **In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

- **Call:** `m.f64.reflectedShock(gamma, mach)` returns `ReflectedShock`. `m.f32.reflectedShock` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `gamma` (none, above 1), `mach` (none, above 1).

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `ReflectedShock`.

- **Errors:** The call throws `invalid_input` when `gamma` is not above 1 or `mach` is not above 1. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.reflectedShock(1.4, 2)));
  ```

  ```text
  {"mach":1.7320508075688776,"p_ratio":3.3333333333333344,"rho_ratio":2.250000000000001,"t_ratio":1.4814814814814814}
  ```

- **Method:** It applies the reflected shock relations for a perfect gas.

### `rocketFiniteArea`

- **In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

- **Call:** `m.f64.rocketFiniteArea(system, molar_mass, input, n_injector, n_combustor, n_exit, work)` returns `FiniteAreaRocket`. `m.f32.rocketFiniteArea` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `molar_mass` (kg/mol), `input` (`h_r`, `pinj_ratio`, `pinj_pe`, `ac_at`), `n_injector`, `n_combustor`, `n_exit` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `FiniteAreaRocket`.

- **Errors:** The call throws when an input is not valid or a solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.rocketFiniteArea(system, [0.03, 0.03], { h_r: 0, pinj_ratio: 100, pinj_pe: 50, ac_at: 3 }, [0, 0], [0, 0], [0, 0], new Array(256).fill(0))));
  ```

  ```text
  {"injector_t":2780.856110972388,"injector_p_ratio":100,"injector_velocity":0,"injector_n_total":1.0000000000000002,"combustor_t":2761.61353588194,"combustor_p_ratio":94.92751265323464,"combustor_velocity":202.23315256160205,"combustor_n_total":1.0000000000000002,"p_inf_ratio":97.48890707097105,"t_chamber":2780.856110972388,"t_throat":2357.4579256830957,"pt_pc":0.5343120045777989,"t_exit":948.7424875695658,"velocity_exit":1924.1176900773016,"area_ratio":5.141496296752688,"cstar":1295.5832559029536,"cf":1.4851362745779642,"isp_vacuum":2060.7739869318866,"n_injector":[0.026700361159664166,0.9732996388403361],"n_combustor":[0.02605686953609973,0.9739431304639005],"n_exit":[0.000026448942993572444,0.9999735510570051],"work":[0.9999999999999987,0.9999999999999987,0,-0.9999999999999987,-31.34012811886822,0,-10.54029436289431,-0.000026449292774321433,-21.49298093653385,-32.03324885013539,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It solves the injector, combustor and exit states in turn.

### `rocketFiniteAreaWithOptions`

- **In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

- **Call:** `m.f64.rocketFiniteAreaWithOptions(system, molar_mass, input, options, n_injector, n_combustor, n_exit, work)` returns `FiniteAreaRocket`. `m.f32.rocketFiniteAreaWithOptions` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** as for `rocketFiniteArea`, with `options` after `input`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `FiniteAreaRocket`.

- **Errors:** The call throws when an input is not valid or a solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.rocketFiniteAreaWithOptions(system, [0.03, 0.03], { h_r: 0, pinj_ratio: 100, pinj_pe: 50, ac_at: 3 }, options, [0, 0], [0, 0], [0, 0], new Array(256).fill(0))));
  ```

  ```text
  {"injector_t":2780.856110972388,"injector_p_ratio":100,"injector_velocity":0,"injector_n_total":1.0000000000000002,"combustor_t":2761.6135358819524,"combustor_p_ratio":94.92751265323442,"combustor_velocity":202.23315256160967,"combustor_n_total":0.9999999999999993,"p_inf_ratio":97.48890707097553,"t_chamber":2780.856110972388,"t_throat":2357.457774126342,"pt_pc":0.5343118757147682,"t_exit":948.7424875695475,"velocity_exit":1924.1176900773169,"area_ratio":5.141496296752746,"cstar":1295.5832559029725,"cf":1.4851362745779542,"isp_vacuum":2060.773986931899,"n_injector":[0.026700361159664166,0.9732996388403361],"n_combustor":[0.026056869536100008,0.9739431304638994],"n_exit":[0.000026448942993567182,0.9999735510570117],"work":[1.0000000000000053,1.0000000000000053,0,-1.0000000000000018,-31.340128118868346,0,-10.540294362894508,-0.00002644929276777094,-21.492980936533783,-32.03324885013552,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It is `rocketFiniteArea` with your `options`.
## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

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


## Errors

A failed call throws `CombustionError`. It extends `Error`. It has these fields:

- `status`: the full return code of the module.
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the argument that failed, for example `gamma`.
- `reason`: the text of the cause.

The frozen object `STATUS` lists the core error kinds: `INVALID_INPUT`, `OUT_OF_RANGE`, `NO_SOLUTION`, `NO_CONVERGENCE`, `SINGULAR`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.

- `invalid_input`: an input is not finite, or it is outside its allowed domain, or a list has the wrong size. Correct the argument in `error.input`.
- `out_of_range`: a temperature is outside the range of a species. Use a temperature inside the range.
- `no_solution`: the state that you asked for does not exist in the search range. Change the target value.
- `no_convergence`: the iteration did not settle in the limit. Raise `max_iter` or change the start values.
- `singular`: a matrix has no single answer. Check the formula matrix.
- `bad_call` (status 100): an unknown function name, a wrong argument count or an oversized record. A record is limited to 16,777,216 values.

Compare `error.status & 255` with `STATUS` for the core error kinds. A panic in the module traps as a `WebAssembly.RuntimeError`.

## Number types

Plain calls use JavaScript `number` values. `Numbers` means an array of numbers,
a `Float32Array` or a `Float64Array`. The `f64` methods use double precision.

Add `F32` to a method name for single precision, for example
`m.f64.areaRatioFromMachF32(1.4, 1)` returns `1`. Scalar real inputs are rounded
with `Math.fround`; the module also rounds coefficients, arrays and options.
Results use binary32 arithmetic and are returned as JavaScript numbers.
The existing `m.f32.areaRatioFromMach(1.4, 1)` remains available.

Add `Ratio` to pass integers as `bigint`, or fractions as `{ num, den }` with
`bigint` parts. You can mix these forms, including inside numeric arrays.
`m.f64.reverseRateConstantRatio(2n, 0n)` returns `2`.
`m.f64.reverseRateConstantRatio({ num: 4n, den: 2n }, 0n)` also returns `2`.
Each part must fit a signed 64-bit integer and the denominator must be nonzero.
The fraction is reduced before conversion. A part that loses integer bits when
converted to a JavaScript number is an error: `9007199254740993n` is rejected.
These ratio methods have rounded results, returned as `number`; none of the
current JavaScript functions has an exact ratio result.

```js
console.log(m.f64.areaRatioFromMachF32(1.4, 1));
console.log(m.f64.reverseRateConstantRatio(2n, 0n));
console.log(m.f64.reverseRateConstantRatio({ num: 4n, den: 2n }, 0n));
```

```text
1
2
2
```

Functions with species, systems, solver options or mutable matrix outputs have
no ratio method when the shared number-form list has no ratio form. Work-length
helpers have no real input and need neither form. All existing functions with
real inputs have an `F32` method. `nasa7_cp_r_batch` and `nasa7_h_rt_batch` have
neither form in JavaScript because the module has no batch ABI; call the
existing mixture or reaction methods for individual inputs.

Use one module instance for each thread. Call each instance one call at a time.

## Accuracy

The test values come from independent routes: a calculation with 40 digits in the Python library mpmath, a second check of the mathematics, and checks of properties such as round trips and atom balance. The validation report records 1,258 rows for double precision and 1,245 rows for single precision. The largest error is 1.736 times the allowed unit for double precision and 2.562 times for single precision. Both are for the Mach number inversion. The checks use toy species, not measured data of real substances. The results of the WebAssembly module have the same bits as the results of the native Rust build. See the [validation report](https://github.com/ricemath/ricemath-combustion/blob/main/docs/validation-report.json).

## Release notes

- **0.1.1 (2026-12-12):** the npm package `@ricemath/combustion` is available. It runs the library as a WebAssembly module and has TypeScript types.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues).

## Technical notes

How the module is made, the layers and the checks are in [docs/wasm.md](https://github.com/ricemath/ricemath-combustion/blob/main/docs/wasm.md). The module has no imports. The gate replays the test records through `call` and compares all result bits. A test runs each example of this page with Node and compares the output with the block after it.

The C functions `equilibrium_newton_work_len`, `equilibrium_derivatives_work_len`, `equilibrium_condensed_work_len` and `equilibrium_ions_work_len` have no JavaScript function: the work array is made by the caller, and the page of each solver gives its length. `wasm/tests/c_header.mjs` reads the C headers and fails when a C function is not in JavaScript and has no reason.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
