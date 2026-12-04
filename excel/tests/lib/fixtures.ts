import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const view = new DataView(new ArrayBuffer(8));
export function bits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function slots(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex): number => {
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export async function table(path: string): Promise<string[][]> {
  return (await readFile(path, "utf8"))
    .split(/\r?\n/)
    .filter((line): boolean => line !== "" && !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}
export async function records(path: string): Promise<string[][]> {
  const rows = await table(path);
  assert.equal(rows.pop()?.[0], `END ${String(rows.length)}`);
  assert.ok(rows.every((row): boolean => row.length === 8 && row[0] === "R"));
  return rows.filter((row): boolean => row[1] === "f64");
}
export type Argument = number | number[][];
export function ranges(record: number[], layout: string): Argument[] {
  let offset = 0;
  const take = (n: number): number[] => {
    assert.ok(
      Number.isInteger(n) && n >= 0 && n <= record.length - offset,
      "invalid record length",
    );
    return record.slice(offset, (offset += n));
  };
  const scalar = (): number => take(1)[0] ?? NaN;
  const list = (): number[] => take(scalar());
  const args = layout.split(" ").map((kind): Argument => {
    if (kind === "N") return scalar();
    if (kind === "L") return [list()];
    if (kind === "E") return [take(record.length - offset)];
    if (kind === "O") return [take(2)];
    const thermo = Array.from({ length: scalar() }, (): number[] => take(17));
    if (kind === "T") return thermo;
    assert.equal(kind, "S");
    const formula = list();
    const b = list();
    return [
      b,
      ...thermo.map((row, j): number[] => [
        ...row,
        ...b.map((_, i): number => formula[i * thermo.length + j] ?? NaN),
      ]),
    ];
  });
  assert.equal(offset, record.length, "unconsumed record slots");
  return args;
}
