import { load } from "../../wasm/js/combustion.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (typeof functions)[keyof typeof functions]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  SOLVE_DENSE: functions.solve_dense,
  EQUILIBRIUM_WORK_LEN: functions.equilibrium_work_len,
  EQUILIBRIUM_CONDENSED_WORK_LEN: functions.equilibrium_condensed_work_len,
  EQUILIBRIUM_DERIVATIVES_WORK_LEN: functions.equilibrium_derivatives_work_len,
  EQUILIBRIUM_IONS_WORK_LEN: functions.equilibrium_ions_work_len,
  EQUILIBRIUM_NEWTON_WORK_LEN: functions.equilibrium_newton_work_len,
  EQUILIBRIUM_TP: functions.equilibrium_tp,
  MIXTURE_CP_R: functions.mixture_cp_r,
  MIXTURE_H_R: functions.mixture_h_r,
  MIXTURE_S_R: functions.mixture_s_r,
  TEMPERATURE_FROM_ENTHALPY: functions.temperature_from_enthalpy,
  TEMPERATURE_FROM_ENTROPY: functions.temperature_from_entropy,
  MIXTURE_U_R: functions.mixture_u_r,
  FLAME_TEMPERATURE_HP: functions.flame_temperature_hp,
  FLAME_TEMPERATURE_UV: functions.flame_temperature_uv,
  EXPLOSION_PRESSURE_RATIO: functions.explosion_pressure_ratio,
  FLAME_TEMPERATURE_HP_LOSS: functions.flame_temperature_hp_loss,
  PREHEAT_TEMPERATURE_HP: functions.preheat_temperature_hp,
  CJ_DETONATION: functions.cj_detonation,
  ELEMENT_TOTALS: functions.element_totals,
  STOICHIOMETRIC_RATIO: functions.stoichiometric_ratio,
  EQUIVALENCE_RATIO: functions.equivalence_ratio,
  REACTION_H_R: functions.reaction_h_r,
  REACTION_LN_KP: functions.reaction_ln_kp,
  EQUILIBRIUM_HP: functions.equilibrium_hp,
  EQUILIBRIUM_SP: functions.equilibrium_sp,
  REACTION_S_R: functions.reaction_s_r,
  REACTION_CP_R: functions.reaction_cp_r,
  REACTION_LN_KC: functions.reaction_ln_kc,
  ARRHENIUS_RATE: functions.arrhenius_rate,
  FALLOFF_RATE_LINDEMANN: functions.falloff_rate_lindemann,
  FALLOFF_RATE_TROE: functions.falloff_rate_troe,
  FALLOFF_RATE_SRI: functions.falloff_rate_sri,
  REVERSE_RATE_CONSTANT: functions.reverse_rate_constant,
  RATE_OF_PROGRESS: functions.rate_of_progress,
  FROZEN_GAMMA: functions.frozen_gamma,
  FROZEN_SOUND_SPEED: functions.frozen_sound_speed,
  ROCKET_FROZEN: functions.rocket_frozen,
  CHARACTERISTIC_VELOCITY: functions.characteristic_velocity,
  THRUST_COEFFICIENT: functions.thrust_coefficient,
  EXHAUST_VELOCITY: functions.exhaust_velocity,
  AREA_RATIO_FROM_MACH: functions.area_ratio_from_mach,
  PRESSURE_RATIO_FROM_MACH: functions.pressure_ratio_from_mach,
  NORMAL_SHOCK: functions.normal_shock,
  MACH_FROM_AREA_RATIO: functions.mach_from_area_ratio,
  MACH_FROM_SHOCK_PRESSURE_RATIO: functions.mach_from_shock_pressure_ratio,
  ROCKET_SHIFTING: functions.rocket_shifting,
  EQUILIBRIUM_CONDENSED_TP: functions.equilibrium_condensed_tp,
  EQUILIBRIUM_IONS_TP: functions.equilibrium_ions_tp,
  EQUILIBRIUM_NEWTON_TP: functions.equilibrium_newton_tp,
  EQUILIBRIUM_NEWTON_HP: functions.equilibrium_newton_hp,
  EQUILIBRIUM_NEWTON_SP: functions.equilibrium_newton_sp,
  EQUILIBRIUM_DERIVATIVES: functions.equilibrium_derivatives,
  EQUILIBRIUM_SOUND_SPEED: functions.equilibrium_sound_speed,
  REFLECTED_SHOCK: functions.reflected_shock,
  ROCKET_FINITE_AREA: functions.rocket_finite_area,
  ROCKET_FINITE_AREA_WITH_OPTIONS: functions.rocket_finite_area_with_options,
  ARRHENIUS_RATE_U: functions.arrhenius_rate_u,
  REVERSE_RATE_CONSTANT_U: functions.reverse_rate_constant_u,
  FALLOFF_RATE_LINDEMANN_U: functions.falloff_rate_lindemann_u,
  CHARACTERISTIC_VELOCITY_U: functions.characteristic_velocity_u,
  THRUST_COEFFICIENT_U: functions.thrust_coefficient_u,
  EXHAUST_VELOCITY_U: functions.exhaust_velocity_u,
  AREA_RATIO_FROM_MACH_U: functions.area_ratio_from_mach_u,
  PRESSURE_RATIO_FROM_MACH_U: functions.pressure_ratio_from_mach_u,
  MACH_FROM_AREA_RATIO_U: functions.mach_from_area_ratio_u,
  MACH_FROM_SHOCK_PRESSURE_RATIO_U: functions.mach_from_shock_pressure_ratio_u,
  CJ_DETONATION_U: functions.cj_detonation_u,
  REFLECTED_SHOCK_U: functions.reflected_shock_u,
  NORMAL_SHOCK_U: functions.normal_shock_u,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./combustion.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load combustion.wasm: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
