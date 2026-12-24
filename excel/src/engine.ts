import { CombustionError, STATUS } from "../../wasm/js/combustion.js";
import type { Combustion } from "../../wasm/js/combustion.js";
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
let current: Combustion | undefined;
let errorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code}: ${message}`);
export function setEngine(value: Combustion): void {
  current = value;
}
export function engine(): Combustion {
  if (!current) throw new Error("Excel engine has not been set");
  return current;
}
export function setErrorFactory(factory: (code: ExcelErrorCode, message: string) => Error): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof CombustionError)) throw error;
    const code =
      error.code === "invalid_input" ||
      error.code === "out_of_range" ||
      error.code === "no_solution" ||
      error.code === "bad_std_dev" ||
      error.code === "bad_correlation"
        ? "#NUM!"
        : error.code === "unavailable"
          ? "#N/A"
          : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
export function integer(value: number, name: string): number {
  if (!Number.isInteger(value) || value < 0 || value > 0xffffffff)
    throw new CombustionError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      "must be an integer in [0, 4294967295]",
    );
  return value;
}
/** An error value for one cell of a result row (the call itself does not fail). */
export function cellError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}
