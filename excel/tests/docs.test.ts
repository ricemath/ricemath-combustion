import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { example } from "../examples/example.ts";

const root = new URL("../../", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
function block(document: string, language: string, after = ""): string {
  const start = after ? document.indexOf(after) : 0;
  assert.ok(start >= 0, `missing ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(document.slice(start));
  assert.ok(match, `missing ${language} block`);
  return match[1] ?? "";
}
function equalLines(actual: string, expected: string): void {
  const lines = actual.split("\n");
  const expectedLines = expected.split("\n");
  for (let i = 0; i < Math.max(lines.length, expectedLines.length); i++) {
    assert.equal(lines[i], expectedLines[i], `example output line ${String(i + 1)}`);
  }
}
await test("Given the document, when checked, then sections and all function ids are present", async (): Promise<void> => {
  const document = await readFile(new URL("docs/excel.md", root), "utf8");
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(document, /owner steps/i);
  assert.doesNotMatch(document, /TODO/);
  const metadata = JSON.parse(
    await readFile(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  for (const fn of metadata.functions)
    assert.ok(document.includes(`\`COMBUSTION.${fn.id}\``), `missing ${fn.id}`);
});
await test("Given the example source, when documented, then the TypeScript block is exact", async (): Promise<void> => {
  const document = await readFile(new URL("docs/excel.md", root), "utf8");
  assert.equal(
    block(document, "ts"),
    await readFile(new URL("excel/examples/example.ts", root), "utf8"),
  );
});
await test("Given wasm, when the example runs, then its output equals the document", async (): Promise<void> => {
  const path = process.env.RICEMATH_COMBUSTION_WASM;
  assert.ok(path, "RICEMATH_COMBUSTION_WASM must name the wasm module");
  const document = await readFile(new URL("docs/excel.md", root), "utf8");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", new URL("excel/examples/example.ts", root).pathname, path],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  equalLines(result.stdout, block(document, "text", marker));
  equalLines(await example(path), result.stdout);
});
await test("Given one changed document output line, when compared, then the diagnostic names that line", async (): Promise<void> => {
  const document = await readFile(new URL("docs/excel.md", root), "utf8");
  const expected = block(document, "text", marker);
  const lines = expected.trimEnd().split("\n");
  assert.equal(lines.length, 8, "one header, five results, and two error cells");
  for (const [index, line] of lines.entries()) {
    const changed = document.replace(line, `${line} changed`);
    assert.notEqual(changed, document);
    assert.throws(
      (): void => {
        equalLines(expected, block(changed, "text", marker));
      },
      new RegExp(`example output line ${String(index + 1)}\\b`),
    );
  }
  assert.throws((): void => {
    equalLines("formula\nchanged\n", "formula\nvalue\n");
  }, /example output line 2/);
  assert.throws((): void => {
    equalLines("formula\n", "formula\nextra\n");
  }, /example output line 2/);
});
