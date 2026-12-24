import * as functions from "../../src/functions.ts";

type Range = number[][];
export type Sheet = Map<string, number>;
const letters = 26;

function column(name: string): number {
  return Array.from(name).reduce((sum, ch): number => sum * letters + ch.charCodeAt(0) - 64, 0);
}
function columnName(index: number): string {
  let name = "";
  for (let rest = index; rest > 0; rest = Math.floor((rest - 1) / letters))
    name = String.fromCharCode(65 + ((rest - 1) % letters)) + name;
  return name;
}
function split(ref: string): [number, number] {
  const match = /^([A-Z]+)(\d+)$/.exec(ref);
  if (!match) throw new Error(`bad cell ${ref}`);
  return [column(match[1] ?? ""), Number(match[2])];
}
/** Read the sheet block: each line is `CELL | v1, v2, ...` and fills one row. */
export function parseSheet(text: string): Sheet {
  const sheet: Sheet = new Map();
  for (const line of text.split("\n")) {
    if (line.trim() === "") continue;
    const [ref = "", values = ""] = line.split(" | ");
    const [col, row] = split(ref.trim());
    values.split(",").forEach((value, i): void => {
      sheet.set(`${columnName(col + i)}${String(row)}`, Number(value));
    });
  }
  return sheet;
}
function cell(sheet: Sheet, ref: string): number {
  const value = sheet.get(ref);
  if (value === undefined) throw new Error(`empty cell ${ref}`);
  return value;
}
function argument(text: string, sheet: Sheet): number | Range {
  const range = /^([A-Z]+\d+):([A-Z]+\d+)$/.exec(text);
  if (range) {
    const [c1, r1] = split(range[1] ?? "");
    const [c2, r2] = split(range[2] ?? "");
    return Array.from({ length: r2 - r1 + 1 }, (_, i): number[] =>
      Array.from({ length: c2 - c1 + 1 }, (_, j): number =>
        cell(sheet, `${columnName(c1 + j)}${String(r1 + i)}`),
      ),
    );
  }
  return /^[A-Z]+\d+$/.test(text) ? cell(sheet, text) : Number(text);
}
function one(v: number | string | Error): string {
  if (typeof v === "number") return v.toPrecision(12);
  if (typeof v === "string") return v === "" ? '""' : v;
  return v.message;
}
function format(value: number | Range): string {
  if (typeof value === "number") return one(value);
  return value.map((row): string => row.map(one).join(", ")).join("; ");
}
/** Replay one formula such as `=COMBUSTION.MIXTURE_CP_R(A11:Q12, A4:B4, 500)`. */
export function replay(formula: string, sheet: Sheet): string {
  const match = /^=COMBUSTION\.([A-Z_0-9]+)\((.*)\)$/.exec(formula);
  if (!match) throw new Error(`bad formula ${formula}`);
  const name = (match[1] ?? "").toLowerCase();
  const fn = (functions as unknown as Record<string, (...a: (number | Range)[]) => number | Range>)[
    name
  ];
  if (!fn) throw new Error(`no function ${name}`);
  const args = (match[2] ?? "").split(",").map((a): number | Range => argument(a.trim(), sheet));
  try {
    return format(fn(...args));
  } catch (error) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
    return error.message;
  }
}
