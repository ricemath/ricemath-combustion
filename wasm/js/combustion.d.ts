export declare const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; OUT_OF_RANGE: 2; NO_SOLUTION: 3; NO_CONVERGENCE: 4; SINGULAR: 5; NULL_POINTER: 6; PANIC: 7; UNKNOWN_ERROR: 8; BAD_CALL: 100 }>;
export declare class CombustionError extends Error {
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
  constructor(status: number, code: string, input: string, reason: string);
}
export type Numbers = readonly number[] | Float64Array | Float32Array;
export type Species = Readonly<{ t_low: number; t_mid: number; t_high: number; low: Numbers; high: Numbers }>;
export type System = Readonly<{ thermo: readonly Species[]; formula: Numbers; b: Numbers }>;
export type Options = Readonly<{ tol: number; max_iter: number }>;
export type Equilibrium = Readonly<{ t: number; n_total: number; iterations: number; n: readonly number[]; work: readonly number[] }>;
export type Rocket = Readonly<{ t_chamber: number; t_throat: number; pt_pc: number; t_exit: number; velocity_exit: number; area_ratio: number; cstar: number; cf: number; isp_vacuum: number }>;
export type ShiftingRocket = Rocket & Readonly<{ n: readonly number[]; work: readonly number[] }>;
export type Detonation = Readonly<{ mach: number; p_ratio: number; rho_ratio: number; t_ratio: number }>;
export type Shock = Detonation & Readonly<{ p0_ratio: number }>;
export type DenseSolution = Readonly<{ a: readonly number[]; b: readonly number[] }>;
export type ElementTotals = Readonly<{ b: readonly number[] }>;
/** Both precisions use JS numbers; f32 rounds floating inputs inside the module. */
export interface Functions {
  call(name: string, args: Numbers): readonly number[];
  equilibriumWorkLen(elements: number, species: number): number;
  mixtureCpR(thermo: readonly Species[], n: Numbers, t: number): number;
  mixtureHR(thermo: readonly Species[], n: Numbers, t: number): number;
  mixtureSR(thermo: readonly Species[], n: Numbers, t: number, p_ratio: number): number;
  temperatureFromEnthalpy(thermo: readonly Species[], n: Numbers, h_r: number): number;
  temperatureFromEntropy(thermo: readonly Species[], n: Numbers, s_r: number, p_ratio: number): number;
  equilibriumTp(system: System, t: number, p_ratio: number, options: Options, n: Numbers, work: Numbers): Equilibrium;
  equilibriumHp(system: System, h_r: number, p_ratio: number, options: Options, n: Numbers, work: Numbers): Equilibrium;
  equilibriumSp(system: System, s_r: number, p_ratio: number, options: Options, n: Numbers, work: Numbers): Equilibrium;
  solveDense(n: number, a: Numbers, b: Numbers): DenseSolution;
  mixtureUR(thermo: readonly Species[], n: Numbers, t: number): number;
  flameTemperatureHp(thermo: readonly Species[], reactants: Numbers, t_reactants: number, products: Numbers): number;
  flameTemperatureUv(thermo: readonly Species[], reactants: Numbers, t_reactants: number, products: Numbers): number;
  explosionPressureRatio(reactants: Numbers, t_reactants: number, products: Numbers, t_products: number): number;
  flameTemperatureHpLoss(thermo: readonly Species[], reactants: Numbers, t_reactants: number, products: Numbers, heat_loss_r: number): number;
  preheatTemperatureHp(thermo: readonly Species[], reactants: Numbers, products: Numbers, t_flame: number): number;
  cjDetonation(gamma: number, q_rt: number): Detonation;
  elementTotals(formula: Numbers, n: Numbers, b: Numbers): ElementTotals;
  stoichiometricRatio(valence: Numbers, fuel: Numbers, oxidizer: Numbers): number;
  equivalenceRatio(valence: Numbers, fuel: Numbers, oxidizer: Numbers, ratio: number): number;
  reactionHR(thermo: readonly Species[], nu: Numbers, t: number): number;
  reactionLnKp(thermo: readonly Species[], nu: Numbers, t: number): number;
  reactionSR(thermo: readonly Species[], nu: Numbers, t: number): number;
  reactionCpR(thermo: readonly Species[], nu: Numbers, t: number): number;
  reactionLnKc(thermo: readonly Species[], nu: Numbers, t: number, p_ref: number): number;
  arrheniusRate(a: number, b: number, ea_r: number, t: number): number;
  reverseRateConstant(kf: number, ln_kc: number): number;
  rateOfProgress(kf: number, kr: number, conc: Numbers, nu: Numbers): number;
  frozenGamma(thermo: readonly Species[], n: Numbers, t: number): number;
  frozenSoundSpeed(thermo: readonly Species[], n: Numbers, molar_mass: Numbers, t: number): number;
  rocketFrozen(thermo: readonly Species[], n: Numbers, molar_mass: Numbers, t_c: number, pc_pe: number): Rocket;
  characteristicVelocity(gamma: number, r_specific: number, t_c: number): number;
  thrustCoefficient(gamma: number, pe_pc: number, ambient_pc: number, area_ratio: number): number;
  exhaustVelocity(gamma: number, r_specific: number, t_c: number, pe_pc: number): number;
  areaRatioFromMach(gamma: number, mach: number): number;
  pressureRatioFromMach(gamma: number, mach: number): number;
  machFromAreaRatio(gamma: number, area_ratio: number, supersonic: boolean): number;
  falloffRateLindemann(k0: number, kinf: number, m: number): number;
  falloffRateTroe(k0: number, kinf: number, m: number, t: number, a: number, t3: number, t1: number, t2: number, has_t2: boolean): number;
  falloffRateSri(k0: number, kinf: number, m: number, t: number, a: number, b: number, c: number, d: number, e: number): number;
  normalShock(gamma: number, mach: number): Shock;
  machFromShockPressureRatio(gamma: number, p2_p1: number): number;
  rocketShifting(system: System, molar_mass: Numbers, h_r: number, pc_ratio: number, pc_pe: number, options: Options, n: Numbers, work: Numbers): ShiftingRocket;
}
export type Combustion = Readonly<{ version: string; exports: WebAssembly.Exports; functionNames: readonly string[]; f64: Functions; f32: Functions }>;
/** With no argument, loads the packaged combustion.wasm next to combustion.js. */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Combustion>;
