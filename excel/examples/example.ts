import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export async function example(path: string): Promise<string> {
  setEngine(await load(await readFile(path)));
  const rows: [string, () => number][] = [
    ["=COMBUSTION.EQUILIBRIUM_WORK_LEN(2,3)", (): number => functions.equilibrium_work_len(2, 3)],
    [
      "=COMBUSTION.EXPLOSION_PRESSURE_RATIO({2},300,{1},1200)",
      (): number => functions.explosion_pressure_ratio([[2]], 300, [[1]], 1200),
    ],
    [
      "=COMBUSTION.ARRHENIUS_RATE(1E7,0,1000,1500)",
      (): number => functions.arrhenius_rate(1e7, 0, 1000, 1500),
    ],
    [
      "=COMBUSTION.AREA_RATIO_FROM_MACH(1.4,2)",
      (): number => functions.area_ratio_from_mach(1.4, 2),
    ],
    [
      "=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(1.4,4.5)",
      (): number => functions.mach_from_shock_pressure_ratio(1.4, 4.5),
    ],
    ["=COMBUSTION.AREA_RATIO_FROM_MACH(1,2)", (): number => functions.area_ratio_from_mach(1, 2)],
    [
      "=COMBUSTION.SOLVE_DENSE(1,{0},{1})",
      (): number => {
        functions.solve_dense(1, [[0]], [[1]]);
        throw new Error("Expected singular matrix error");
      },
    ],
  ];
  return (
    "Formula | Cell value (12 significant digits) or error and hover message\n" +
    rows
      .map(([formula, evaluate]): string => {
        try {
          return `${formula} | ${evaluate().toPrecision(12)}`;
        } catch (error) {
          if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
          return `${formula} | ${error.message}`;
        }
      })
      .join("\n") +
    "\n"
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
  process.stdout.write(await example(path));
}
