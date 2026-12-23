import { load } from '../../../wasm/js/combustion.js';
import { readFileSync, writeFileSync } from 'node:fs';
const m = await load(readFileSync('target/wasm/combustion.wasm'));
const toy = (h) => ({ t_low: 200, t_mid: 1000, t_high: 6000, low: [3.5, 0, 0, 0, 0, h, 1], high: [3.5, 0, 0, 0, 0, h, 1] });
const system = { thermo: [toy(0), toy(-10000)], formula: [1, 1], b: [1] };
const options = { tol: 1e-10, max_iter: 200 };
const sc = { thermo: [toy(0), toy(0), toy(-1000)], formula: [1, 0, 1, 0, 1, 0], b: [1, 1] };
const si = { thermo: [toy(0), toy(5000), toy(5000)], formula: [1, 1, 0], b: [1] };
const W = 'new Array(128).fill(0)';
const FA = '{ h_r: 0, pinj_ratio: 100, pinj_pe: 50, ac_at: 3 }';
const defs = [
  ['equilibriumCondensedTp', 'Finds the gas and solid make-up of a mixture at a set temperature and pressure, when some species are solid or liquid.', 'system, gas_species, t, p_ratio, options, n, work', 'Equilibrium', `m.f64.equilibriumCondensedTp(sc, 2, 1000, 1, options, [0, 0, 0], ${W})`, '`gas_species` is the number of species that are gas; the rest are condensed. The call throws when `gas_species` is not valid or the solve fails.', 'It solves the gas equilibrium and keeps condensed species at unit activity.', '`system`, `gas_species` (count, no unit), `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.'],
  ['equilibriumDerivatives', 'Tells you how the equilibrium make-up changes when the temperature or the pressure changes a little.', 'system, t, p_ratio, options, n, work', 'EquilibriumDerivatives', `m.f64.equilibriumDerivatives(system, 1000, 1, options, [0, 0], ${W})`, 'The call throws when an input is not valid or the equilibrium solve fails.', 'It solves the equilibrium, then solves a linear system for the derivatives.', '`system`, `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.'],
  ['equilibriumIonsTp', 'Finds the make-up of a gas with charged species at a set temperature and pressure.', 'system, charges, electron, t, p_ratio, options, n, work', 'Equilibrium', `m.f64.equilibriumIonsTp(si, [0, 1, -1], 2, 1000, 1, options, [0, 0, 0], ${W})`, 'The call throws when a charge is not finite, `electron` is not a species index, or the solve fails.', 'It adds a charge balance to the gas equilibrium.', '`system`, `charges` (one per species, in elementary charges), `electron` (species index), `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.'],
  ['equilibriumNewtonTp', 'Finds the gas make-up at a set temperature and pressure with the Newton method.', 'system, t, p_ratio, options, n, work', 'Equilibrium', `m.f64.equilibriumNewtonTp(system, 1000, 1, options, [0, 0], ${W})`, 'The call throws when an input is not valid or the solve does not converge.', 'It uses Newton steps on the element balance.', '`system`, `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.'],
  ['equilibriumNewtonHp', 'Finds the gas make-up and temperature at a set enthalpy and pressure with the Newton method.', 'system, h_r, p_ratio, t_start, options, n, work', 'Equilibrium', `m.f64.equilibriumNewtonHp(system, 0, 1, 2000, options, [0, 0], ${W})`, 'The call throws when an input is not valid or the solve does not converge.', 'It uses Newton steps on the element balance and the enthalpy.', '`system`, `h_r` (mol K), `p_ratio` (none), `t_start` (K, first guess), `options`, `n` (mol), `work`.'],
  ['equilibriumNewtonSp', 'Finds the gas make-up and temperature at a set entropy and pressure with the Newton method.', 'system, s_r, p_ratio, t_start, options, n, work', 'Equilibrium', `m.f64.equilibriumNewtonSp(system, 20, 1, 2000, options, [0, 0], ${W})`, 'The call throws when an input is not valid or the solve does not converge.', 'It uses Newton steps on the element balance and the entropy.', '`system`, `s_r` (mol), `p_ratio` (none), `t_start` (K, first guess), `options`, `n` (mol), `work`.'],
  ['equilibriumSoundSpeed', 'Tells you the speed of sound in a gas that stays in equilibrium.', 'system, t, p_ratio, molar_mass, options, n, work', 'SoundSpeed', `m.f64.equilibriumSoundSpeed(system, 1000, 1, [0.028, 0.03], options, [0, 0], ${W})`, 'The call throws when an input is not valid or the equilibrium solve fails.', 'It uses the equilibrium derivatives to get the speed of sound.', '`system`, `t` (K), `p_ratio` (none), `molar_mass` (kg/mol, one per species), `options`, `n` (mol), `work`.'],
  ['reflectedShock', 'Tells you the state behind a shock that has bounced off a wall.', 'gamma, mach', 'ReflectedShock', 'm.f64.reflectedShock(1.4, 2)', 'The call throws `invalid_input` when `gamma` is not above 1 or `mach` is not above 1.', 'It applies the reflected shock relations for a perfect gas.', '`gamma` (none, above 1), `mach` (none, above 1).'],
  ['rocketFiniteArea', 'Tells you the performance of a rocket with a combustor of finite area.', 'system, molar_mass, input, n_injector, n_combustor, n_exit, work', 'FiniteAreaRocket', `m.f64.rocketFiniteArea(system, [0.03, 0.03], ${FA}, [0, 0], [0, 0], [0, 0], new Array(256).fill(0))`, 'The call throws when an input is not valid or a solve fails.', 'It solves the injector, combustor and exit states in turn.', '`system`, `molar_mass` (kg/mol), `input` (`h_r`, `pinj_ratio`, `pinj_pe`, `ac_at`), `n_injector`, `n_combustor`, `n_exit` (mol), `work`.'],
  ['rocketFiniteAreaWithOptions', 'Does the same as `rocketFiniteArea` and lets you set the solver options.', 'system, molar_mass, input, options, n_injector, n_combustor, n_exit, work', 'FiniteAreaRocket', `m.f64.rocketFiniteAreaWithOptions(system, [0.03, 0.03], ${FA}, options, [0, 0], [0, 0], [0, 0], new Array(256).fill(0))`, 'The call throws when an input is not valid or a solve fails.', 'It is `rocketFiniteArea` with your `options`.', 'as for `rocketFiniteArea`, with `options` after `input`.'],
];
let out = '';
let table = '';
for (const [name, plain, args, type, call, err, method, inputs] of defs) {
  const r = eval(call);
  table += `| [\`${name}\`](#${name.toLowerCase()}) | ${plain} |\n`;
  out += `### \`${name}\`

- **In plain words:** ${plain}

- **Call:** \`m.f64.${name}(${args})\` returns \`${type}\`. \`m.f32.${name}\` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** ${inputs}

- **Result:** A record of numbers. The moles are in \`n\` and the workspace is in \`work\`. In TypeScript the type is \`${type}\`.

- **Errors:** ${err} Read \`error.code\` for the kind and \`error.input\` for the name of the argument to correct.

- **Example:**

  \`\`\`js
  console.log(JSON.stringify(${call}));
  \`\`\`

  \`\`\`text
  ${JSON.stringify(r)}
  \`\`\`

- **Method:** ${method}

`;
}
writeFileSync('docs/worker-notes/out/sections.md', out);
writeFileSync('docs/worker-notes/out/table.md', table);
