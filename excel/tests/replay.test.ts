import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, ranges, records, slots, table } from "./lib/fixtures.ts";
import type { Argument } from "./lib/fixtures.ts";
const layouts: Record<string, string> = Object.fromEntries(
  Object.entries({
    "N L E": "solve_dense",
    "N N":
      "equilibrium_work_len cj_detonation reverse_rate_constant area_ratio_from_mach pressure_ratio_from_mach normal_shock reflected_shock mach_from_shock_pressure_ratio",
    "S N N O L E":
      "equilibrium_tp equilibrium_hp equilibrium_sp equilibrium_newton_tp equilibrium_derivatives",
    "S N N N O L E": "equilibrium_newton_hp equilibrium_newton_sp",
    "T L N":
      "mixture_cp_r mixture_h_r mixture_u_r temperature_from_enthalpy reaction_h_r reaction_ln_kp reaction_s_r reaction_cp_r frozen_gamma",
    "T L N N": "mixture_s_r temperature_from_entropy reaction_ln_kc",
    "T L L N N": "rocket_frozen",
    "S L N N N O L E": "rocket_shifting",
    "N N N N": "arrhenius_rate thrust_coefficient exhaust_velocity",
    "N N N": "characteristic_velocity mach_from_area_ratio",
    "N N L E": "rate_of_progress",
    "T L N E": "flame_temperature_hp flame_temperature_uv",
    "L N L N": "explosion_pressure_ratio",
    "T L N L N": "flame_temperature_hp_loss",
    "T L L N": "preheat_temperature_hp frozen_sound_speed",
    "L L E": "element_totals stoichiometric_ratio",
    "L L L N": "equivalence_ratio",
    // Not in the native fixture results; wasm/tests/falloff.mjs checks their values.
    "-": "equilibrium_condensed_work_len equilibrium_derivatives_work_len equilibrium_ions_work_len equilibrium_newton_work_len arrhenius_rate_u reverse_rate_constant_u falloff_rate_lindemann_u characteristic_velocity_u thrust_coefficient_u exhaust_velocity_u area_ratio_from_mach_u pressure_ratio_from_mach_u mach_from_area_ratio_u mach_from_shock_pressure_ratio_u cj_detonation_u reflected_shock_u normal_shock_u falloff_rate_lindemann falloff_rate_troe falloff_rate_sri equilibrium_condensed_tp equilibrium_ions_tp equilibrium_sound_speed rocket_finite_area rocket_finite_area_with_options",
  }).flatMap(([layout, names]): [string, string][] =>
    names.split(" ").map((name): [string, string] => [name, layout]),
  ),
);
await test("Given fixtures, when replayed, then bits and errors match", async (): Promise<void> => {
  assert.deepEqual(Object.keys(functions).sort(), Object.keys(layouts).sort());
  const path = process.env.RICEMATH_COMBUSTION_RESULTS;
  assert.ok(path, "RICEMATH_COMBUSTION_RESULTS must name native fixture results");
  const wasm = process.env.RICEMATH_COMBUSTION_WASM;
  assert.ok(wasm, "RICEMATH_COMBUSTION_WASM must name the wasm module");
  const loaded = await load(await readFile(wasm));
  setEngine(loaded);
  const source = await readFile("excel/src/functions.ts", "utf8");
  coverage(loaded.f64, functions, source);
  const missing = { ...functions } as Record<string, unknown>;
  delete missing.normal_shock;
  assert.throws(() => {
    coverage(loaded.f64, missing, source);
  }, /normalShock/);
  assert.throws(() => {
    coverage(loaded.f64, functions, source.replace("@customfunction NORMAL_SHOCK", ""));
  }, /normalShock/);
  const bound = functions as unknown as Record<
    string,
    (...args: (Argument | boolean)[]) => Argument
  >;
  let replayed = 0;
  const seen = new Set<string>();
  for (const row of await records(path)) {
    const [, , name = "", label = "", a = "-", want = "-", status, detail = "-"] = row;
    const layout = layouts[name];
    const fn = bound[name];
    assert.ok(fn, `missing custom function for ${name}`);
    assert.ok(layout, `missing replay layout for ${name}`);
    const args: (Argument | boolean)[] = ranges(slots(a), layout);
    if (name === "mach_from_area_ratio") args[2] = args[2] !== 0;
    const invoke = (): Argument => fn(...args);
    if (status === "0") {
      const got = invoke();
      const values = typeof got === "number" ? [got] : got.flat();
      assert.deepEqual(values.map(bits), slots(want).map(bits), `${name} ${label}`);
    } else {
      const code = Number(status) <= 3 ? "#NUM!" : "#VALUE!";
      const field = detail === "-" ? "" : `\\(${detail}\\)`;
      assert.throws(invoke, new RegExp(`${code}.*${field}`), `${name} ${label}`);
    }
    replayed++;
    seen.add(name);
  }
  assert.deepEqual(
    [...seen].sort(),
    Object.keys(functions)
      .filter((name): boolean => layouts[name] !== "-")
      .sort(),
  );
  console.log(`Excel replay: ${String(replayed)} f64; 0 unbound lines`);
});
await test("Given tables, when parsed, then comments and none work", async (): Promise<void> => {
  assert.deepEqual(slots("-"), []);
  for (const name of ["species", "cases", "cases_f32"]) {
    assert.ok((await table(`tests/fixtures/${name}.tsv`)).length > 1);
  }
  for (const name of ["cjdetonation", "flameloss", "kinetics", "normalshock", "rxthermo"]) {
    for (const suffix of ["", "_f32"]) {
      assert.ok((await table(`tests/data/${name}${suffix}.tsv`)).length > 1);
    }
  }
});

function coverage(api: object, custom: object, source: string): void {
  const ids = [...source.matchAll(/@customfunction (\w+)/g)].map((match): string => match[1] ?? "");
  for (const member of Object.keys(api).filter((name): boolean => name !== "call")) {
    // Named JS number forms have no Office custom function: cells cannot carry bigint
    // ratios or select a binary32 result type. The plain function remains checked below.
    if (/(F32|Ratio)$/.test(member)) {
      assert.ok(member.replace(/(F32|Ratio)$/, "") in api, `plain function for ${member}`);
      continue;
    }
    const names = Object.keys(custom).filter(
      (name): boolean => name.replaceAll("_", "").toLowerCase() === member.toLowerCase(),
    );
    assert.equal(names.length, 1, `missing or duplicate custom function for ${member}`);
    assert.equal(
      ids.filter((id): boolean => id === names[0]?.toUpperCase()).length,
      1,
      `missing or duplicate custom function ID for ${member}`,
    );
  }
}
