import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

function value(name: string, args: number[], params: number[]): number {
  const [k0 = 0, kinf = 0, m = 0, t = 0] = args;
  const [a = 0, b = 0, c = 0, d = 0, e = 0] = params;
  if (name === "falloff_rate_lindemann") return functions.falloff_rate_lindemann(k0, kinf, m);
  if (name === "falloff_rate_troe") {
    const hasT2 = params.length === 4 ? 1 : 0;
    return functions.falloff_rate_troe(k0, kinf, m, t, a, b, c, d, hasT2);
  }
  assert.equal(name, "falloff_rate_sri");
  return functions.falloff_rate_sri(k0, kinf, m, t, a, b, c, d, e);
}

await test("Given the falloff table, when the custom functions run, then they agree", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_COMBUSTION_WASM;
  assert.ok(wasm, "RICEMATH_COMBUSTION_WASM must name the wasm module");
  setEngine(await load(await readFile(wasm)));
  const text = await readFile("tests/data/falloff.tsv", "utf8");
  let rows = 0;
  for (const line of text.split("\n").filter((l): boolean => l.startsWith("falloff_"))) {
    const [name = "", k0, kinf, m, t, p = "-", k, kx] = line.split("\t");
    const params = p === "-" ? [] : p.split(",").map(Number);
    const got = value(name, [k0, kinf, m, t].map(Number), params);
    for (const expected of [k, kx].map(Number)) {
      assert.ok(Math.abs(got - expected) <= 1e-13 * Math.abs(expected), `${line}: ${String(got)}`);
    }
    rows++;
  }
  assert.equal(rows, 10);
});
