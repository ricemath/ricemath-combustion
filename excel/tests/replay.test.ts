import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, ranges, records, slots, table } from "./lib/fixtures.ts";
import type { Argument } from "./lib/fixtures.ts";
const layouts: Record<string, string> = Object.fromEntries(
  [
    ["N L E", "solve_dense"], ["N N", "equilibrium_work_len cj_detonation"],
    ["S N N O L E", "equilibrium_tp equilibrium_hp equilibrium_sp"],
    ["T L N", "mixture_cp_r mixture_h_r mixture_u_r temperature_from_enthalpy"],
    ["T L N", "reaction_h_r reaction_ln_kp"],
    ["T L N N", "mixture_s_r temperature_from_entropy"],
    ["T L N E", "flame_temperature_hp flame_temperature_uv"],
    ["L N L N", "explosion_pressure_ratio"], ["T L N L N", "flame_temperature_hp_loss"],
    ["T L L N", "preheat_temperature_hp"], ["L L E", "element_totals stoichiometric_ratio"],
    ["L L L N", "equivalence_ratio"],
  ].flatMap(([layout = "", names = ""]): [string, string][] =>
    names.split(" ").map((name): [string, string] => [name, layout]),
  ),
);
await test("Given fixture replay, when bindings run, then bits and Excel errors match", async (): Promise<void> => {
  const path = process.env.RICEMATH_COMBUSTION_RESULTS;
  assert.ok(path, "RICEMATH_COMBUSTION_RESULTS must name native fixture results");
  const wasm = process.env.RICEMATH_COMBUSTION_WASM;
  assert.ok(wasm, "RICEMATH_COMBUSTION_WASM must name the wasm module");
  setEngine(await load(await readFile(wasm)));
  const bound = functions as unknown as Record<string, (...args: Argument[]) => Argument>;
  for (const name of Object.keys(layouts)) assert.equal(typeof bound[name], "function", name);
  let replayed = 0;
  let unbound = 0;
  const seen = new Set<string>();
  for (const row of await records(path)) {
    const [, , name = "", label, args = "-", expected = "-", status, detail] = row;
    const layout = layouts[name];
    if (!layout) {
      unbound++;
      continue;
    }
    const fn = bound[name];
    assert.ok(fn);
    const invoke = (): Argument => fn(...ranges(slots(args), layout));
    if (status === "0") {
      const got = invoke();
      assert.deepEqual(
        (typeof got === "number" ? [got] : got.flat()).map(bits),
        slots(expected).map(bits),
        `${name} ${label}`,
      );
    } else {
      const code = Number(status) <= 3 ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (detail === "-" || error.message.includes(`(${detail})`)),
        `${name} ${label}`,
      );
    }
    seen.add(name);
    replayed++;
  }
  assert.deepEqual([...seen].sort(), Object.keys(layouts).sort());
  console.log(`Excel replay: ${replayed} f64 lines with equal bits or mapped errors; ${unbound} unbound lines`);
});
await test("Given fixture tables, when read, then comments and absent slots are handled", async (): Promise<void> => {
  assert.deepEqual(slots("-"), []);
  assert.equal((await table("tests/fixtures/species.tsv")).length, 11);
  for (const name of ["cases", "cases_f32"]) {
    assert.ok((await table(`tests/fixtures/${name}.tsv`)).length > 1200);
  }
  for (const name of ["cjdetonation", "flameloss", "kinetics", "normalshock", "rxthermo"]) {
    for (const suffix of ["", "_f32"]) {
      assert.ok((await table(`tests/data/${name}${suffix}.tsv`)).length > 1);
    }
  }
});
