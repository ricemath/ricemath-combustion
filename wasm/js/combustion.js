/** C error kinds; full core statuses also encode the C argument position. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, OUT_OF_RANGE: 2,
  NO_SOLUTION: 3, NO_CONVERGENCE: 4, SINGULAR: 5, NULL_POINTER: 6,
  PANIC: 7, UNKNOWN_ERROR: 8, BAD_CALL: 100 });
/** A core failure or a malformed wrapper call. */
export class CombustionError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'CombustionError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}
// Member, module name, and Rust argument names: the single method definition table.
const members = [
  ['equilibriumWorkLen', 'equilibrium_work_len', 'elements species'],
  ['mixtureCpR', 'mixture_cp_r', 'thermo n t'],
  ['mixtureHR', 'mixture_h_r', 'thermo n t'],
  ['mixtureSR', 'mixture_s_r', 'thermo n t p_ratio'],
  ['temperatureFromEnthalpy', 'temperature_from_enthalpy', 'thermo n h_r'],
  ['temperatureFromEntropy', 'temperature_from_entropy', 'thermo n s_r p_ratio'],
  ['equilibriumTp', 'equilibrium_tp', 'system t p_ratio options n work'],
  ['equilibriumHp', 'equilibrium_hp', 'system h_r p_ratio options n work'],
  ['equilibriumSp', 'equilibrium_sp', 'system s_r p_ratio options n work'],
  ['solveDense', 'solve_dense', 'n a b'],
  ['mixtureUR', 'mixture_u_r', 'thermo n t'],
  ['flameTemperatureHp', 'flame_temperature_hp', 'thermo reactants t_reactants products'],
  ['flameTemperatureUv', 'flame_temperature_uv', 'thermo reactants t_reactants products'],
  ['explosionPressureRatio', 'explosion_pressure_ratio', 'reactants t_reactants products t_products'],
  ['flameTemperatureHpLoss', 'flame_temperature_hp_loss', 'thermo reactants t_reactants products heat_loss_r'],
  ['preheatTemperatureHp', 'preheat_temperature_hp', 'thermo reactants products t_flame'],
  ['cjDetonation', 'cj_detonation', 'gamma q_rt'],
  ['elementTotals', 'element_totals', 'formula n b'],
  ['stoichiometricRatio', 'stoichiometric_ratio', 'valence fuel oxidizer'],
  ['equivalenceRatio', 'equivalence_ratio', 'valence fuel oxidizer ratio'],
  ['reactionHR', 'reaction_h_r', 'thermo nu t'],
  ['reactionLnKp', 'reaction_ln_kp', 'thermo nu t'],
  ['reactionSR', 'reaction_s_r', 'thermo nu t'],
  ['reactionCpR', 'reaction_cp_r', 'thermo nu t'],
  ['reactionLnKc', 'reaction_ln_kc', 'thermo nu t p_ref'],
  ['arrheniusRate', 'arrhenius_rate', 'a b ea_r t'],
  ['reverseRateConstant', 'reverse_rate_constant', 'kf ln_kc'],
  ['rateOfProgress', 'rate_of_progress', 'kf kr conc nu'],
  ['frozenGamma', 'frozen_gamma', 'thermo n t'],
  ['frozenSoundSpeed', 'frozen_sound_speed', 'thermo n molar_mass t'],
  ['rocketFrozen', 'rocket_frozen', 'thermo n molar_mass t_c pc_pe'],
  ['characteristicVelocity', 'characteristic_velocity', 'gamma r_specific t_c'],
  ['thrustCoefficient', 'thrust_coefficient', 'gamma pe_pc ambient_pc area_ratio'],
  ['exhaustVelocity', 'exhaust_velocity', 'gamma r_specific t_c pe_pc'],
  ['areaRatioFromMach', 'area_ratio_from_mach', 'gamma mach'],
  ['pressureRatioFromMach', 'pressure_ratio_from_mach', 'gamma mach'],
  ['machFromAreaRatio', 'mach_from_area_ratio', 'gamma area_ratio supersonic'],
  ['normalShock', 'normal_shock', 'gamma mach'],
  ['machFromShockPressureRatio', 'mach_from_shock_pressure_ratio', 'gamma p2_p1'],
  ['rocketShifting', 'rocket_shifting', 'system molar_mass h_r pc_ratio pc_pe options n work'],
  ['falloffRateLindemann', 'falloff_rate_lindemann', 'k0 kinf m'],
  ['falloffRateTroe', 'falloff_rate_troe', 'k0 kinf m t a t3 t1 t2 has_t2'],
  ['falloffRateSri', 'falloff_rate_sri', 'k0 kinf m t a b c d e'],
  ['equilibriumCondensedTp', 'equilibrium_condensed_tp', 'system gas_species t p_ratio options n work'],
  ['equilibriumDerivatives', 'equilibrium_derivatives', 'system t p_ratio options n work'],
  ['equilibriumIonsTp', 'equilibrium_ions_tp', 'system charges electron t p_ratio options n work'],
  ['equilibriumNewtonTp', 'equilibrium_newton_tp', 'system t p_ratio options n work'],
  ['equilibriumNewtonHp', 'equilibrium_newton_hp', 'system h_r p_ratio t_start options n work'],
  ['equilibriumNewtonSp', 'equilibrium_newton_sp', 'system s_r p_ratio t_start options n work'],
  ['equilibriumSoundSpeed', 'equilibrium_sound_speed', 'system t p_ratio molar_mass options n work'],
  ['reflectedShock', 'reflected_shock', 'gamma mach'],
  ['rocketFiniteArea', 'rocket_finite_area', 'system molar_mass input n_injector n_combustor n_exit work'],
  ['rocketFiniteAreaWithOptions', 'rocket_finite_area_with_options', 'system molar_mass input options n_injector n_combustor n_exit work'],
];
const rocket = 't_chamber t_throat pt_pc t_exit velocity_exit area_ratio cstar cf isp_vacuum';
/** @type {Record<string, string>} */
const fields = { equilibrium_tp: 't n_total iterations', equilibrium_hp: 't n_total iterations',
  equilibrium_sp: 't n_total iterations', rocket_frozen: rocket, rocket_shifting: rocket,
  cj_detonation: 'mach p_ratio rho_ratio t_ratio', normal_shock: 'mach p_ratio rho_ratio t_ratio p0_ratio',
  equilibrium_condensed_tp: 't n_total iterations', equilibrium_ions_tp: 't n_total iterations',
  equilibrium_newton_tp: 't n_total iterations', equilibrium_newton_hp: 't n_total iterations',
  equilibrium_newton_sp: 't n_total iterations',
  equilibrium_derivatives: 't n_total iterations cp_r cv_r dlnv_dlnt dlnv_dlnp gamma gamma_s',
  equilibrium_sound_speed: 'sound_speed', reflected_shock: 'mach p_ratio rho_ratio t_ratio',
  rocket_finite_area: `injector_t injector_p_ratio injector_velocity injector_n_total combustor_t combustor_p_ratio combustor_velocity combustor_n_total p_inf_ratio ${rocket}`,
  rocket_finite_area_with_options: `injector_t injector_p_ratio injector_velocity injector_n_total combustor_t combustor_p_ratio combustor_velocity combustor_n_total p_inf_ratio ${rocket}` };

// Functions with an uncertain form: the number of outputs. A name in this table accepts
// `{ value, stdDev }` for any real argument; one output has `value`, more have named outputs.
const uncertain = new Set(['cj_detonation', 'arrhenius_rate', 'reverse_rate_constant', 'characteristic_velocity',
  'thrust_coefficient', 'exhaust_velocity', 'area_ratio_from_mach', 'pressure_ratio_from_mach',
  'mach_from_area_ratio', 'normal_shock', 'mach_from_shock_pressure_ratio', 'falloff_rate_lindemann', 'falloff_rate_troe', 'falloff_rate_sri', 'reflected_shock']);
/** Private signal: an argument is not a number, a flag or a list. */
const RECORD = Symbol('record');
/** @param {unknown} v @returns {v is {value: number, stdDev: number}} */
function isRecord(v) { return typeof v === 'object' && v !== null && !ArrayBuffer.isView(v) && !Array.isArray(v); }
/** @param {unknown} v A value of the RiceMath uncertain library keeps correlations; a record cannot. */
function isUncertainObject(v) {
  return typeof v === 'object' && v !== null && /** @type {object} */ (v).constructor?.name === 'Uncertain';
}
/** @param {string} reason @returns {never} */
function bad(reason) { throw new CombustionError(STATUS.BAD_CALL, 'bad_call', '', reason); }
/** @typedef {readonly number[] | Float64Array | Float32Array} Numbers */
/** @typedef {{t_low: number, t_mid: number, t_high: number, low: Numbers, high: Numbers}} Species */
/** @typedef {{thermo: readonly Species[], formula: Numbers, b: Numbers}} System */
/** @typedef {{tol: number, max_iter: number}} Options */
/** @typedef {number | boolean | Numbers | readonly Species[] | System | Options} Argument */
/** @param {unknown} v @returns {v is Numbers} */
function list(v) { return Array.isArray(v) || v instanceof Float32Array || v instanceof Float64Array; }
/** @param {readonly Species[]} thermo @param {number[]} slots */
function species(thermo, slots) {
  slots.push(thermo.length);
  for (const s of thermo) {
    if (s.low.length !== 7 || s.high.length !== 7) bad('NASA7 requires seven coefficients per interval');
    slots.push(s.t_low, s.t_mid, s.t_high, ...s.low, ...s.high);
  }
}
/** The packaged module file next to this file. @returns {Promise<ArrayBuffer | ArrayBufferView>} */
async function packaged() {
  const url = new URL('combustion.wasm', import.meta.url);
  if (url.protocol === 'file:') {
    // Specifiers in variables: the browser build of the type check has no Node types.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    /** @type {{readFile(path: string): Promise<Uint8Array>}} */
    const fs = await import(fsName);
    /** @type {{fileURLToPath(url: URL): string}} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) bad(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}
/** Compile module bytes; of a view, only the bytes that it covers.
 * @param {ArrayBuffer | ArrayBufferView} source
 */
function compile(source) {
  return WebAssembly.compile(
    ArrayBuffer.isView(source) ? new Uint8Array(/** @type {ArrayBuffer} */ (source.buffer), source.byteOffset, source.byteLength) : source);
}
/** Load caller-provided bytes or a compiled module; with no argument, load the packaged
 * combustion.wasm next to this file (Node: readFile, browser: fetch).
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [given]
 */
export async function load(given) {
  const source = given === undefined ? await packaged() : given;
  const module = source instanceof WebAssembly.Module ? source : await compile(source);
  const instance = await WebAssembly.instantiate(module, {});
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {...number} args @returns {number} */
  const invoke = (name, ...args) => /** @type {Function} */ (exports[`rm_combustion_wasm_${name}`])(...args);
  /** @param {number} ptr @returns {string} */
  const string = (ptr) => {
    const bytes = new Uint8Array(memory.buffer);
    let end = ptr;
    while (bytes[end] !== 0 && end < bytes.length) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  };
  const version = string(invoke('version'));
  const functionNames = Object.freeze(Array.from({ length: invoke('function_count') }, (_, i) => string(invoke('function_name', i))));
  const numbers = new Map(functionNames.map((name, i) => [name, i]));
  /** @param {number} status @returns {never} */
  const fail = (status) => {
    const ptr = invoke('error_ptr');
    const input = string(ptr + 48), reason = string(ptr + 80);
    const code = string(invoke('status_name', status));
    throw new CombustionError(status, code, input, reason);
  };
  /** @param {string} precision */
  const functions = (precision) => {
    /** Call using the flat ABI record; returns a frozen copy of all result slots.
     * @param {string} name @param {Numbers} args @returns {readonly number[]}
     */
    const call = (name, args) => {
      const id = numbers.get(name);
      if (id === undefined) bad(`unknown function: ${name}`);
      if (!list(args) || args.length > 16777216) bad('invalid argument record');
      const ptr = invoke('args', args.length);
      if (!ptr) fail(STATUS.BAD_CALL);
      new Float64Array(memory.buffer, ptr, args.length).set(args);
      const status = invoke(precision, id);
      if (status !== STATUS.OK) fail(status);
      const result = invoke('result_ptr'), length = invoke('result_len');
      return Object.freeze(Array.from(new Float64Array(memory.buffer, result, length)));
    };
    /** Uncertain call: a record `{ value, stdDev }` for an input; a plain number is exact.
     * @param {string} name @param {string[]} names @param {readonly Argument[]} args
     */
    const measured = (name, names, args) => {
      /** @type {number[]} */
      const values = [];
      /** @type {number[]} */
      const sds = [];
      /** @type {number[]} */
      const flags = [];
      names.forEach((key, i) => {
        const v = args[i];
        if (typeof v === 'boolean') { flags.push(v ? 1 : 0); return; }
        if (isUncertainObject(v)) bad(`${key}: an Uncertain object would lose its correlations; pass { value, stdDev } and use the gradient`);
        if (typeof v === 'number') { values.push(v); sds.push(0); return; }
        if (!isRecord(v) || typeof v.value !== 'number') bad(`invalid argument: ${key}`);
        const sd = /** @type {unknown} */ (v.stdDev);
        if (typeof sd !== 'number') bad(`std_dev is missing or not a number: ${key}`);
        values.push(v.value); sds.push(sd);
      });
      const id = /** @type {number} */ (numbers.get(name));
      const slots = [...values, ...flags, ...sds, 0];
      const ptr = invoke('args', slots.length);
      if (!ptr) fail(STATUS.BAD_CALL);
      new Float64Array(memory.buffer, ptr, slots.length).set(slots);
      const status = invoke(precision === 'call' ? 'call_u' : 'call_u_f32', id);
      if (status !== STATUS.OK) fail(status);
      const result = invoke('result_ptr'), length = invoke('result_len');
      const data = Array.from(new Float64Array(memory.buffer, result, length));
      const lines = string(invoke('text_ptr')).split('\n');
      const width = values.length + 3, keys = fields[name]?.split(' ') ?? [''];
      /** @type {string[]} */
      const warnings = [];
      /** @type {Record<string, string>} */
      const unavailable = {};
      /** @type {Record<string, unknown>} */
      const outputs = {};
      keys.forEach((key, k) => {
        const row = data.slice(k * width, (k + 1) * width), line = lines[k] ?? '';
        const out = { value: row[0], stdDev: row[1], gradient: Object.freeze(row.slice(3)) };
        if (row[2] === 2) {
          unavailable[key || name] = line;
          Object.assign(out, { value: null, stdDev: null, gradient: null });
        } else if (row[2] === 1) {
          const text = `near_limit: ${line}`;
          if (!warnings.includes(text)) warnings.push(text);
        }
        outputs[key] = Object.freeze(out);
      });
      for (const text of warnings) console.warn(`${name}: ${text}`);
      const rest = { warnings: Object.freeze(warnings), unavailable: Object.freeze(unavailable) };
      return Object.freeze(fields[name] ? { ...outputs, ...rest } : { .../** @type {Record<string, unknown>} */ (outputs['']), ...rest });
    };
    /** @type {Record<string, Function>} */
    const api = { call };
    for (const [member, name, arguments_] of members) {
      const names = arguments_.split(' ');
      /** @param {...Argument} args */
      /** @param {...Argument} args */
      const plain = (...args) => {
        if (args.length !== names.length) bad(`wrong argument count: ${name}`);
        /** @type {number[]} */
        const slots = [];
        names.forEach((key, i) => {
          const value = args[i];
          if (key === 'thermo') species(/** @type {readonly Species[]} */ (value), slots);
          else if (key === 'system') {
            const s = /** @type {System} */ (value);
            species(s.thermo, slots);
            slots.push(s.formula.length);
            for (const v of s.formula) slots.push(v);
            slots.push(s.b.length);
            for (const v of s.b) slots.push(v);
          } else if (key === 'input') {
            const o = /** @type {Record<string, number>} */ (value);
            slots.push(o.h_r, o.pinj_ratio, o.pinj_pe, o.ac_at);
          } else if (key === 'options') {
            const o = /** @type {Options} */ (value);
            slots.push(o.tol, o.max_iter);
          } else if (list(value)) {
            if (i !== names.length - 1) slots.push(value.length);
            for (const v of value) slots.push(v);
          } else if (typeof value === 'boolean') slots.push(value ? 1 : 0);
          else if (typeof value === 'number') slots.push(value);
          else if (uncertain.has(name) && isRecord(value)) throw RECORD;
          else bad(`invalid argument: ${key}`);
        });
        const values = call(name, slots);
        const keys = fields[name]?.split(' ');
        /** @type {Record<string, number | readonly number[]>} */
        const result = {};
        let offset = 0;
        if (keys) for (const key of keys) result[key] = values[offset++];
        const outputs = name === 'solve_dense' ? ['a', 'b'] : name === 'element_totals' ? ['b'] :
          name.startsWith('rocket_finite_area') ? ['n_injector', 'n_combustor', 'n_exit', 'work'] :
          name.startsWith('equilibrium_') && name !== 'equilibrium_work_len' || name === 'rocket_shifting' ? ['n', 'work'] : [];
        for (const key of outputs) {
          const length = /** @type {Numbers} */ (args[names.indexOf(key)]).length;
          result[key] = Object.freeze(values.slice(offset, offset + length));
          offset += length;
        }
        return keys || outputs.length ? Object.freeze(result) : values[0];
      };
      if (!uncertain.has(name)) { api[member] = plain; continue; }
      /** @param {...Argument} args */
      api[member] = (...args) => {
        try { return plain(...args); } catch (e) { if (e !== RECORD) throw e; }
        return measured(name, names, args);
      };
    }
    return Object.freeze(api);
  };
  return Object.freeze({ version, exports, functionNames, f64: functions('call'), f32: functions('call_f32') });
}
