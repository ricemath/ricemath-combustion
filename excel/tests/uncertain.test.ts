import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Range = number[][];
type Row = (number | string | Error)[];
const path = process.env.RICEMATH_COMBUSTION_WASM;
assert.ok(path, "RICEMATH_COMBUSTION_WASM must name the wasm module");
const wasm = await load(await readFile(path));
setEngine(wasm);
const table = (
  await readFile(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8")
)
  .trim()
  .split("\n");
const close = (a: number, b: number, scale: number): boolean =>
  Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(b), scale);
type Fn = (...a: (number | boolean)[]) => Range;
const fns = functions as unknown as Record<string, Fn>;
const rowsOf = (name: string, x: (number | boolean)[], s: number[]): Row[] =>
  fns[`${name}_u`]?.(...x, ...s) as unknown as Row[];

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  const seen = new Set<string>();
  for (const line of table) {
    const [name = "", , flag = "-", inputs = "", k = "0", value = "", grad = ""] = line.split("\t");
    const x = inputs.split(",").map(Number);
    const want = grad.split(",").map(Number);
    const args: (number | boolean)[] = flag === "-" ? x : [...x, flag === "supersonic"];
    // exact inputs: std_dev 0, and the value has the bits of the plain call
    const exact =
      rowsOf(
        name,
        args,
        x.map((): number => 0),
      )[Number(k)] ?? [];
    assert.ok(close(exact[0] as number, Number(value), 0), `${name} value`);
    assert.equal(exact[1], 0, `${name} std_dev of exact inputs`);
    assert.equal(exact[2], "", `${name} note is empty`);
    const plain = fns[name]?.(...args) as unknown as number | Range;
    const plainValue = typeof plain === "number" ? plain : plain[0]?.[Number(k)];
    assert.ok(Object.is(exact[0], plainValue), `${name} value has the plain bits`);
    // one input measured at a time: std_dev = |gradient| * u
    x.forEach((_, i): void => {
      const s = x.map((): number => 0);
      s[i] = 1e-3 * Math.abs(x[i] ?? 1);
      const r = rowsOf(name, args, s)[Number(k)] ?? [];
      if (r[2] === "") assert.ok(close(r[1] as number, Math.abs(want[i] ?? 0) * (s[i] ?? 0), 0));
    });
    seen.add(name);
  }
  assert.equal(seen.size, 13);
});
await test("Given an empty std_dev cell, when called, then it counts as 0", (): void => {
  const r = fns.reverse_rate_constant_u?.(
    2,
    1,
    undefined as unknown as number,
    0,
  ) as unknown as Row[];
  assert.equal(r[0]?.[1], 0);
});
await test("Given a negative std_dev, when called, then the error names std_dev", (): void => {
  assert.throws((): unknown => fns.reverse_rate_constant_u?.(2, 1, -1, 0), /#NUM!.*std_dev/);
});
await test("Given a std_dev near the limit, when called, then the note holds the warning", (): void => {
  const warn = console.warn;
  console.warn = (): void => undefined;
  const r = fns.reverse_rate_constant_u?.(2, 1, 1.5, 0) as unknown as Row[];
  console.warn = warn;
  assert.match(String(r[0]?.[2]), /near_limit: kf/);
  assert.equal(typeof r[0]?.[0], "number");
});
await test("Given a plain call, when called, then the result is a number", (): void => {
  assert.equal(typeof functions.arrhenius_rate(1e10, 0.5, 8000, 1000), "number");
});
await test("Given a negative std_dev, when called, then the error is NUM", (): void => {
  assert.throws(
    (): unknown => fns.reverse_rate_constant_u?.(2, 1, -1, 0),
    /^Error: #NUM!.*std_dev/,
  );
});
