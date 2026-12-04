import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, ranges, records, slots } from "./lib/fixtures.ts";
import type { Argument } from "./lib/fixtures.ts";
const layouts: Record<string, string> = {
  reaction_s_r: "T L N",
  reaction_cp_r: "T L N",
  reaction_ln_kc: "T L N N",
  arrhenius_rate: "N N N N",
  reverse_rate_constant: "N N",
  rate_of_progress: "N N L E",
  frozen_gamma: "T L N",
  frozen_sound_speed: "T L L N",
  rocket_frozen: "T L L N N",
  characteristic_velocity: "N N N",
  thrust_coefficient: "N N N N",
  exhaust_velocity: "N N N N",
  area_ratio_from_mach: "N N",
  pressure_ratio_from_mach: "N N",
  mach_from_area_ratio: "N N N",
  normal_shock: "N N",
  mach_from_shock_pressure_ratio: "N N",
  rocket_shifting: "S L N N N O L E",
};
await test("Given part 3 members, when exports are checked, then every custom function exists", (): void => {
  for (const name of Object.keys(layouts))
    assert.ok(name in functions, `missing custom function ${name}`);
});
const path = process.env.RICEMATH_COMBUSTION_WASM;
assert.ok(path);
const wasm = await load(await readFile(path));
setEngine(wasm);
const results = process.env.RICEMATH_COMBUSTION_RESULTS;
assert.ok(results);
const rows = await records(results);
const normalize = (name: string): string => name.replaceAll("_", "").toLowerCase();
const bound = functions as unknown as Record<string, (...args: unknown[]) => Argument>;
function wrapperArgs(args: Argument[], layout: string): unknown[] {
  return layout.split(" ").map((kind, i): unknown => {
    const value = args[i];
    if (typeof value === "number" || !value) return value;
    if (kind === "O") return { tol: value.flat()[0], max_iter: value.flat()[1] };
    if (kind !== "T" && kind !== "S") return value.flat();
    const thermo = (kind === "S" ? value.slice(1) : value).map((row) => ({
      t_low: row[0],
      t_mid: row[1],
      t_high: row[2],
      low: row.slice(3, 10),
      high: row.slice(10, 17),
    }));
    if (kind === "T") return thermo;
    const data = value.slice(1);
    const b = value[0] ?? [];
    return { thermo, b, formula: b.flatMap((_, j) => data.map((row) => row[17 + j])) };
  });
}
for (const [name, layout] of Object.entries(layouts)) {
  await test(`Given two valid inputs, when ${name} runs, then wrapper bits match`, (): void => {
    const fn = bound[name];
    assert.ok(fn, `missing custom function ${name}`);
    const member = Object.keys(wasm.f64).find((key): boolean => normalize(key) === normalize(name));
    assert.ok(member, `missing wrapper member ${name}`);
    const wrapper = (
      wasm.f64 as unknown as Record<
        string,
        (...args: unknown[]) => number | Record<string, number | readonly number[]>
      >
    )[member];
    assert.ok(wrapper);
    const seen = new Set<string>();
    for (const row of rows.filter((row): boolean => row[2] === name && row[6] === "0")) {
      const record = row[4] ?? "-";
      if (seen.has(record)) continue;
      const args: unknown[] = ranges(slots(record), layout);
      const direct = wrapperArgs(args as Argument[], layout);
      if (name === "mach_from_area_ratio") args[2] = direct[2] = args[2] !== 0;
      const expected: number | Record<string, number | readonly number[]> = wrapper(...direct);
      const values: number[] =
        typeof expected === "number" ? [expected] : Object.values(expected).flat();
      const actual: Argument = fn(...args);
      assert.deepEqual(
        (typeof actual === "number" ? [actual] : actual.flat()).map(bits),
        values.map(bits),
      );
      seen.add(record);
      if (seen.size === 2) break;
    }
    assert.equal(seen.size, 2, `two distinct valid inputs required for ${name}`);
  });
}
for (const name of ["arrhenius_rate", "rocket_frozen", "normal_shock", "rocket_shifting"]) {
  await test(`Given invalid input, when ${name} runs, then Excel reports its error`, (): void => {
    const row = rows.find((row): boolean => row[2] === name && row[6] !== "0");
    assert.ok(row, `missing error input for ${name}`);
    const fn = bound[name];
    assert.ok(fn, `missing custom function ${name}`);
    const code = Number(row[6]) <= 3 ? "#NUM!" : "#VALUE!";
    assert.throws(() => fn(...ranges(slots(row[4] ?? "-"), layouts[name] ?? "")), new RegExp(code));
  });
}
