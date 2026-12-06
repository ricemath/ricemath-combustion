# Excel add-in

## Status

The Office.js add-in is private and nothing is published to AppSource or npm.
The Excel chain supplies the functions, generated metadata, shared runtime,
manifest, build, tests, and this guide. The native XLL chain follows this work.
Only double precision is exposed (`f64`); there is no Excel `f32` interface.
The caller supplies thermodynamic coefficients; no species database is included.

## Functions

The namespace is `COMBUSTION`. Enter `=COMBUSTION.ID(arguments)` in a cell;
use commas as below or the argument separator of your Excel locale.
The table lists every generated ID, its positional arguments with units and
ranges, and its Rust function. Argument descriptions follow the add-in metadata.
All numeric arguments must be finite unless explicitly stated otherwise.

A range is read row by row. `thermo` uses one NASA7 species per row:
`t_low, t_mid, t_high, low[7], high[7]` (17 columns). Bounds are positive,
`t_low < t_mid < t_high`; coefficients are finite. Temperatures are in K and
must lie in every species interval; the lower interval wins at `t_mid`.
NASA9 records are supported by the Rust and wasm APIs but are not exposed by
these Excel range functions.

A `system` range has a first row with the element totals, padded to the width
of the species rows. Each following row contains the 17 NASA7 fields followed
by one count for each element. The number of elements is the row width minus
17; the first entries of the first row supply the totals. Element counts and
totals are finite and nonnegative; species and totals are nonempty.
`options` is one row `[tol, max_iter]`; `tol > 0` is finite, and `max_iter` is
an integer in 1..4294967295. `work` and `n` are supplied as cell ranges; results
spill into cells, leaving the input ranges unchanged. Keep the spill area free.
For equilibrium, allocate at least `EQUILIBRIUM_WORK_LEN(elements,species)`
workspace values. Positive finite `n` starts enable warm starts.

Values with `_r` are divided by `R = 8.31446261815324 J/(mol K)`:
heat capacities and entropies have units mol, enthalpies have units mol K,
for the caller's mole amounts. Pressure ratios are dimensionless and refer to
the pressure of the supplied species data unless chamber/exit is specified.

| Excel name | Arguments, units and ranges (in call order) | Rust function |
|---|---|---|
| `COMBUSTION.SOLVE_DENSE` | `n`: Matrix order, integer 1..4294967295, no unit.<br>`a`: Finite n by n matrix, no unit; read row by row.<br>`b`: Finite right side of length n, no unit; read row by row. | `solve_dense` |
| `COMBUSTION.EQUILIBRIUM_WORK_LEN` | `elements`: Element count, integer 0..4294967295, no unit.<br>`species`: Species count, integer 0..4294967295, no unit. | `equilibrium_work_len` |
| `COMBUSTION.EQUILIBRIUM_TP` | `system`: First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.<br>`t`: Temperature in K, finite, positive, within every species range.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `equilibrium_tp` |
| `COMBUSTION.MIXTURE_CP_R` | `thermo`: One row per NASA7 species: t_low, t_mid, t_high (K), low[7], high[7] coefficients; ordered positive bounds.<br>`n`: Moles, one finite nonnegative value per species, positive sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `mixture_cp_r` |
| `COMBUSTION.MIXTURE_H_R` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `mixture_h_r` |
| `COMBUSTION.MIXTURE_S_R` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range.<br>`p_ratio`: Pressure divided by reference pressure, finite and positive, no unit. | `mixture_s_r` |
| `COMBUSTION.TEMPERATURE_FROM_ENTHALPY` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`h_r`: Finite enthalpy H/R in mol K, reachable in the common species range. | `temperature_from_enthalpy` |
| `COMBUSTION.TEMPERATURE_FROM_ENTROPY` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`s_r`: Finite entropy S/R in mol, reachable in the common species range.<br>`p_ratio`: Pressure divided by reference pressure, finite and positive, no unit. | `temperature_from_entropy` |
| `COMBUSTION.MIXTURE_U_R` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `mixture_u_r` |
| `COMBUSTION.FLAME_TEMPERATURE_HP` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_reactants`: Reactant temperature in K, finite, positive, within the common species range.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row. | `flame_temperature_hp` |
| `COMBUSTION.FLAME_TEMPERATURE_UV` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_reactants`: Reactant temperature in K, finite, positive, within the common species range.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row. | `flame_temperature_uv` |
| `COMBUSTION.EXPLOSION_PRESSURE_RATIO` | `reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_reactants`: Reactant temperature in K, finite and positive.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_products`: Product temperature in K, finite and positive. | `explosion_pressure_ratio` |
| `COMBUSTION.FLAME_TEMPERATURE_HP_LOSS` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_reactants`: Reactant temperature in K, finite, positive, within the common species range.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row.<br>`heat_loss_r`: Finite heat removed divided by R in mol K; negative adds heat. | `flame_temperature_hp_loss` |
| `COMBUSTION.PREHEAT_TEMPERATURE_HP` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_flame`: Flame temperature in K, finite, positive, within every species range. | `preheat_temperature_hp` |
| `COMBUSTION.CJ_DETONATION` | `gamma`: Heat capacity ratio, finite and greater than 1, no unit.<br>`q_rt`: Heat release q/(R_specific T1), finite and nonnegative, no unit. | `cj_detonation` |
| `COMBUSTION.ELEMENT_TOTALS` | `formula`: Finite element counts, one row per element and column per species, no unit.<br>`n`: Finite nonnegative species moles, one per formula column; read row by row.<br>`b`: Nonempty element totals workspace in mol of atoms; read row by row. | `element_totals` |
| `COMBUSTION.STOICHIOMETRIC_RATIO` | `valence`: Finite signed valences, one per element, no unit; read row by row.<br>`fuel`: Finite atoms per fuel unit, one per valence, positive valence sum; read row by row.<br>`oxidizer`: Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row. | `stoichiometric_ratio` |
| `COMBUSTION.EQUIVALENCE_RATIO` | `valence`: Finite signed valences, one per element, no unit; read row by row.<br>`fuel`: Finite atoms per fuel unit, one per valence, positive valence sum; read row by row.<br>`oxidizer`: Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row.<br>`ratio`: Oxidizer units per fuel unit, same mole or mass basis, finite and positive. | `equivalence_ratio` |
| `COMBUSTION.REACTION_H_R` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed reaction coefficients, one per species, negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `reaction_h_r` |
| `COMBUSTION.REACTION_LN_KP` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed reaction coefficients, one per species, negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `reaction_ln_kp` |
| `COMBUSTION.EQUILIBRIUM_HP` | `system`: First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.<br>`h_r`: Finite enthalpy H/R in mol K, in the moles of system element totals.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `equilibrium_hp` |
| `COMBUSTION.EQUILIBRIUM_SP` | `system`: First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.<br>`s_r`: Finite entropy S/R in mol, in the moles of system element totals.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `equilibrium_sp` |
| `COMBUSTION.REACTION_S_R` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed coefficients, one per species; negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `reaction_s_r` |
| `COMBUSTION.REACTION_CP_R` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed coefficients, one per species; negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `reaction_cp_r` |
| `COMBUSTION.REACTION_LN_KC` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed coefficients, one per species; negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range.<br>`p_ref`: Finite positive species reference pressure in Pa. | `reaction_ln_kc` |
| `COMBUSTION.ARRHENIUS_RATE` | `a`: Finite positive prefactor; rate units divided by K^b.<br>`b`: Finite temperature exponent, no unit.<br>`ea_r`: Finite activation energy divided by R in K.<br>`t`: Finite positive temperature in K. | `arrhenius_rate` |
| `COMBUSTION.REVERSE_RATE_CONSTANT` | `kf`: Finite nonnegative forward rate constant, reaction-dependent units.<br>`ln_kc`: Finite logarithm of Kc in concentration units, no unit. | `reverse_rate_constant` |
| `COMBUSTION.RATE_OF_PROGRESS` | `kf`: Finite nonnegative forward constant, units consistent with conc and nu.<br>`kr`: Finite nonnegative reverse constant, units consistent with conc and nu.<br>`conc`: Finite nonnegative concentrations in a consistent concentration unit; read row by row.<br>`nu`: Finite signed coefficients, one per concentration, negative for reactants; read row by row. | `rate_of_progress` |
| `COMBUSTION.FROZEN_GAMMA` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Finite nonnegative moles, one per species, positive finite sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `frozen_gamma` |
| `COMBUSTION.FROZEN_SOUND_SPEED` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Finite nonnegative moles, one per species, positive finite sum; read row by row.<br>`molar_mass`: Finite positive molar masses in kg/mol, one per species; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `frozen_sound_speed` |
| `COMBUSTION.ROCKET_FROZEN` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Finite nonnegative moles, one per species, positive finite sum; read row by row.<br>`molar_mass`: Finite positive molar masses in kg/mol, one per species; read row by row.<br>`t_c`: Finite positive chamber temperature in K. Within every species range.<br>`pc_pe`: Finite chamber/exit pressure ratio greater than 1, exit below throat, no unit. | `rocket_frozen` |
| `COMBUSTION.CHARACTERISTIC_VELOCITY` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`r_specific`: Finite positive specific gas constant in J/(kg K).<br>`t_c`: Finite positive chamber temperature in K. | `characteristic_velocity` |
| `COMBUSTION.THRUST_COEFFICIENT` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`pe_pc`: Exit/chamber pressure ratio in (0, 1], finite, no unit.<br>`ambient_pc`: Finite nonnegative ambient/chamber pressure ratio, no unit.<br>`area_ratio`: Finite exit/throat area ratio at least 1, no unit. | `thrust_coefficient` |
| `COMBUSTION.EXHAUST_VELOCITY` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`r_specific`: Finite positive specific gas constant in J/(kg K).<br>`t_c`: Finite positive chamber temperature in K.<br>`pe_pc`: Exit/chamber pressure ratio in (0, 1], finite, no unit. | `exhaust_velocity` |
| `COMBUSTION.AREA_RATIO_FROM_MACH` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`mach`: Finite Mach number greater than 0, no unit. | `area_ratio_from_mach` |
| `COMBUSTION.PRESSURE_RATIO_FROM_MACH` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`mach`: Finite Mach number greater than 0, no unit. | `pressure_ratio_from_mach` |
| `COMBUSTION.NORMAL_SHOCK` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`mach`: Finite Mach number at least 1, no unit. | `normal_shock` |
| `COMBUSTION.MACH_FROM_AREA_RATIO` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`area_ratio`: Finite area/throat area ratio at least 1, no unit.<br>`supersonic`: TRUE selects the supersonic branch; FALSE selects subsonic, no unit. | `mach_from_area_ratio` |
| `COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`p2_p1`: Finite downstream/upstream pressure ratio at least 1, no unit. | `mach_from_shock_pressure_ratio` |
| `COMBUSTION.ROCKET_SHIFTING` | `system`: First row: element totals (mol), padded; species rows: NASA7's 17 fields then finite element counts; nonempty species and totals.<br>`molar_mass`: Finite positive molar masses in kg/mol, one per species; read row by row.<br>`h_r`: Finite reactant enthalpy H/R in mol K, reachable in the common species range.<br>`pc_ratio`: Finite positive chamber/reference pressure ratio, no unit.<br>`pc_pe`: Finite chamber/exit pressure ratio greater than 1, exit below throat, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles workspace, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace of at least equilibrium_work_len values; read row by row. | `rocket_shifting` |

Scalar functions return one number. Range functions return one horizontal row:

- `SOLVE_DENSE`: eliminated matrix row by row, then the solution vector.
- `ELEMENT_TOTALS`: element totals in mol of atoms.
- `EQUILIBRIUM_TP`, `EQUILIBRIUM_HP`, `EQUILIBRIUM_SP`: temperature (K),
  total moles (mol), iteration count, species moles, workspace.
- `CJ_DETONATION`: Mach number, pressure ratio, density ratio, temperature ratio.
- `NORMAL_SHOCK`: downstream Mach number, pressure ratio, density ratio,
  temperature ratio, stagnation pressure ratio.
- `ROCKET_FROZEN`: chamber temperature (K), throat temperature (K),
  throat/chamber pressure ratio, exit temperature (K), exit velocity (m/s),
  area ratio, characteristic velocity (m/s), thrust coefficient,
  vacuum specific impulse expressed as velocity (m/s).
- `ROCKET_SHIFTING`: the same rocket fields, then species moles and workspace.

Other output units follow the function: temperatures in K, sound speed and
rocket velocities in m/s, gamma, Mach, equilibrium logarithms and pressure/area
ratios dimensionless, and rates in the units chosen for the inputs.
`REACTION_CP_R` and `REACTION_S_R` are per stoichiometric reaction, divided by R;
`REACTION_H_R` is reaction enthalpy divided by R. `RATE_OF_PROGRESS` returns
concentration per time for consistent rate constants and concentration units.

## Errors

| Core or wrapper error | Excel cell |
|---|---|
| `invalid_input` | `#NUM!` |
| `out_of_range` | `#NUM!` |
| `no_solution` | `#NUM!` |
| `no_convergence` | `#VALUE!` |
| `singular` | `#VALUE!` |
| `bad_call` and other `CombustionError` codes | `#VALUE!` |

The shared runtime converts these to `CustomFunctions.Error`. Hover over an
error cell to see the wrapper message, which retains the error code, argument
name when supplied, and reason. For example, invalid `gamma` identifies the
argument and its lower bound. `#N/A` is supported by the error factory but is
not currently selected for a core error. Other JavaScript exceptions propagate
to the host; this mapping applies to `CombustionError` instances.

## How it works

`excel/src/functions.html` loads Office.js and the compiled `register.js` in a
shared runtime page. After `Office.onReady`, registration fetches the adjacent
`combustion.wasm`, loads it through `wasm/js/combustion.js`, calls `setEngine`,
installs the Office error factory, and associates every ID with its function.
The adapters flatten Excel ranges and call the double precision wasm wrapper.
Rust provides the numeric algorithms; the numbered wasm ABI and the JavaScript
wrapper are described in [wasm.md](wasm.md). The core uses `libm`, and the wasm
module has no imports.

`excel/tools/addin.mjs functions-json` generates
`excel/generated/functions.json` from the JSDoc in `excel/src/`. Do not edit
the JSON by hand. `functions-json --check` checks it without writing it.
The manifest declares namespace `COMBUSTION`, the shared runtime page, and the
metadata URL. The build compiles erasable TypeScript and copies the runtime,
metadata, manifest, wasm wrapper, and built wasm module with their relative
paths preserved. It reports a skip if the module has not been built.

## Build and sideload

These are **owner steps**, performed outside the gate. Nothing is published.
From the repository root, with the Rust wasm target and host tools installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-combustion-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_combustion_wasm.wasm target/wasm/combustion.wasm
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate
trusted by the machine running Excel. Choose an HTTPS server and certificate
setup appropriate to the owner environment; the build does not start a server.
The `https://localhost:3000/...` URLs in `excel/manifest.xml` are placeholders
for local sideloading. Set matching URLs and resources for the intended host.
With a compatible Excel host that supports shared runtime custom functions,
use **Insert > Add-ins > Upload My Add-in**, select the built
`target/excel/dist/manifest.xml`, and enter an example formula. The gate does
not open Excel or verify sideloading on a real Office host.

The online `office-addin-manifest validate target/excel/dist/manifest.xml`
command is an additional owner check with the owner's installed manifest tool;
it is not run by the offline gate. The local manifest check is limited to this
repository's XML subset, version, resource paths, IDs, and namespace.

## Lint and tests

Install host tools once as an owner step (outside the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The private add-in has no runtime npm dependency. The tool prefix defaults to
`~/.local/share/ricemath-js-tools` and can be set with `RICEMATH_JS_TOOLS`.
Use Node 22 with `--experimental-strip-types` for the erasable TypeScript tests
and example. The gate never runs `npm install`.

Run the project checks from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Excel steps check generated metadata against JSDoc; run strict `tsc
--noEmit` for adapters and tests; check lint exception syntax and run ESLint
with typescript-eslint strict rules; run Prettier over `excel/`; check the
manifest; run every `excel/tests/*.test.ts` with `node:test` against the built
wasm module; and build the add-in into `target/excel/dist`. The final line of a
successful gate is `GATE GREEN`. Missing optional tools or the wasm target
produce explicit `SKIPPED:` messages. `@types/node` is needed to type-check tests.

Lint exceptions use only this syntax, with a named rule and a concrete reason:

```text
// eslint-disable-next-line <rule> -- <reason>
```

Fixture replay compares result bits and errors with the independent fixture
records through the existing wrapper tests. Dispatch tests cover range layout,
workspace, warm starts and error conversion; build tests cover metadata,
registration and runtime file layout. No Excel installation is needed.
`excel/tests/docs.test.ts` runs the example with `RICEMATH_COMBUSTION_WASM`,
compares its output with the block below, checks the embedded source byte for
byte, and verifies the sections and all generated IDs. Output mismatches name
the differing line. To run these document checks alone after building:

```sh
RICEMATH_COMBUSTION_WASM="$PWD/target/wasm/combustion.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

Run the checked example from the repository root, passing a built module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/combustion.wasm
```

The five successful formulas exercise workspace sizing, flame pressure rise,
kinetics, ideal rocket flow, and normal shock inversion. Each scalar is printed
with 12 significant digits. The last two cells deliberately show `#NUM!` and
`#VALUE!`, followed by their hover messages. Array constants such as `{2}`
represent one-cell ranges. This is a Node rendering of the formulas and cells;
it loads the same adapters and engine used by Excel.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits) or error and hover message
=COMBUSTION.EQUILIBRIUM_WORK_LEN(2,3) | 18.0000000000
=COMBUSTION.EXPLOSION_PRESSURE_RATIO({2},300,{1},1200) | 2.00000000000
=COMBUSTION.ARRHENIUS_RATE(1E7,0,1000,1500) | 5134171.19033
=COMBUSTION.AREA_RATIO_FROM_MACH(1.4,2) | 1.68750000000
=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(1.4,4.5) | 2.00000000000
=COMBUSTION.AREA_RATIO_FROM_MACH(1,2) | #NUM!: invalid_input (gamma): must be finite and above the lower bound
=COMBUSTION.SOLVE_DENSE(1,{0},{1}) | #VALUE!: singular: the linear system is singular
```

Source ([excel/examples/example.ts](../excel/examples/example.ts)):

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export async function example(path: string): Promise<string> {
  setEngine(await load(await readFile(path)));
  const rows: [string, () => number][] = [
    ["=COMBUSTION.EQUILIBRIUM_WORK_LEN(2,3)", (): number => functions.equilibrium_work_len(2, 3)],
    [
      "=COMBUSTION.EXPLOSION_PRESSURE_RATIO({2},300,{1},1200)",
      (): number => functions.explosion_pressure_ratio([[2]], 300, [[1]], 1200),
    ],
    [
      "=COMBUSTION.ARRHENIUS_RATE(1E7,0,1000,1500)",
      (): number => functions.arrhenius_rate(1e7, 0, 1000, 1500),
    ],
    [
      "=COMBUSTION.AREA_RATIO_FROM_MACH(1.4,2)",
      (): number => functions.area_ratio_from_mach(1.4, 2),
    ],
    [
      "=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(1.4,4.5)",
      (): number => functions.mach_from_shock_pressure_ratio(1.4, 4.5),
    ],
    ["=COMBUSTION.AREA_RATIO_FROM_MACH(1,2)", (): number => functions.area_ratio_from_mach(1, 2)],
    [
      "=COMBUSTION.SOLVE_DENSE(1,{0},{1})",
      (): number => {
        functions.solve_dense(1, [[0]], [[1]]);
        throw new Error("Expected singular matrix error");
      },
    ],
  ];
  return (
    "Formula | Cell value (12 significant digits) or error and hover message\n" +
    rows
      .map(([formula, evaluate]): string => {
        try {
          return `${formula} | ${evaluate().toPrecision(12)}`;
        } catch (error) {
          if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
          return `${formula} | ${error.message}`;
        }
      })
      .join("\n") +
    "\n"
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
  process.stdout.write(await example(path));
}
```
