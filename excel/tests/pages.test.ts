import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import { parseSheet, replay } from "./lib/pages.ts";

const root = new URL("../../", import.meta.url);
const marker = "<!-- example sheet -->";

await test("Given the page, when each function example is replayed, then the shown value is exact", async (): Promise<void> => {
  const path = process.env.RICEMATH_COMBUSTION_WASM;
  assert.ok(path, "RICEMATH_COMBUSTION_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  const document = await readFile(new URL("docs/excel.md", root), "utf8");
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "missing example sheet");
  const sheetBlock = /```text\n([\s\S]*?)```/.exec(document.slice(start));
  assert.ok(sheetBlock, "missing sheet block");
  const sheet = parseSheet(sheetBlock[1] ?? "");
  let count = 0;
  for (const match of document.matchAll(/```text\n(=COMBUSTION\.[\s\S]*?)```/g)) {
    for (const line of (match[1] ?? "").trimEnd().split("\n")) {
      const [formula = "", shown = ""] = line.split(" | ");
      assert.equal(replay(formula, sheet), shown, `example ${formula}`);
      count += 1;
    }
  }
  const functions = [...document.matchAll(/^### `([A-Z_0-9]+)`$/gm)].length;
  assert.ok(count >= functions, "each function section has an example");
});
await test("Given a wrong shown value, when replayed, then the comparison fails", async (): Promise<void> => {
  const path = process.env.RICEMATH_COMBUSTION_WASM;
  assert.ok(path, "RICEMATH_COMBUSTION_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  const sheet = parseSheet("A1 | 1.4, 2");
  const shown = replay("=COMBUSTION.AREA_RATIO_FROM_MACH(A1, B1)", sheet);
  assert.equal(shown, "1.68750000000");
  assert.notEqual(shown, "1.68750000001");
});
