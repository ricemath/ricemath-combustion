import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
const root = new URL("../../", import.meta.url);
function sandbox(run: (dir: string, cli: (...args: string[]) => string) => void): void {
  const dir = mkdtempSync(join(tmpdir(), "combustion-addin-"));
  try {
    cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
    const cli = (...args: string[]): string => {
      const result = spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
        encoding: "utf8",
        timeout: 10000,
      });
      return `${String(result.status)} ${result.stdout}${result.stderr}`;
    };
    run(dir, cli);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
await test("Given JSDoc, when generated and checked, then 40 functions match and drift names the function", (): void => {
  sandbox((dir, cli): void => {
    assert.match(cli("functions-json"), /^0 /);
    assert.match(cli("functions-json", "--check"), /^0 /);
    const file = join(dir, "excel/generated/functions.json");
    const original = readFileSync(file, "utf8");
    const metadata = JSON.parse(original) as {
      functions: { id: string; parameters: { name: string; description: string }[] }[];
    };
    assert.equal(metadata.functions.length, 40);
    const mixture = metadata.functions.find((fn): boolean => fn.id === "MIXTURE_CP_R");
    assert.match(
      mixture?.parameters.find((param): boolean => param.name === "t")?.description ?? "",
      /^Temperature/,
    );
    const source = join(dir, "excel/src/functions.ts");
    const text = readFileSync(source, "utf8");
    writeFileSync(source, text.replace("@param n Matrix order", "@param n Changed order"));
    assert.match(cli("functions-json", "--check"), /^1 .*SOLVE_DENSE.*line/s);
    assert.equal(readFileSync(file, "utf8"), original);
    writeFileSync(source, text.replace(/@param n Matrix order[^\n]*/, "@param n"));
    assert.match(cli("functions-json"), /^1 .*SOLVE_DENSE.*param/s);
    writeFileSync(source, text.replace("Solve a dense square linear system.", ""));
    assert.match(cli("functions-json"), /^1 .*SOLVE_DENSE.*description/s);
  });
});
await test("Given the manifest, when validated, then namespace, resources and XML are checked", (): void => {
  sandbox((dir, cli): void => {
    assert.match(cli("check-manifest"), /^0 /);
    const file = join(dir, "excel/manifest.xml");
    const xml = readFileSync(file, "utf8");
    for (const [changed, expected] of [
      [xml.replace("COMBUSTION", "WRONG"), /namespace/i],
      [xml.replace("functions.json", "missing.json"), /missing.json/],
      [xml.replace("</OfficeApp>", "</Wrong>"), /XML/],
      [xml.replace("0.1.0.0", "0.2.0.0"), /Version/],
    ] as const) {
      writeFileSync(file, changed);
      assert.match(cli("check-manifest"), /^1 /);
      assert.match(cli("check-manifest"), expected);
    }
    writeFileSync(file, xml);
  });
});
await test("Given registration, when compared with metadata, then every id has its function", (): void => {
  const source = readFileSync(new URL("excel/src/register.ts", root), "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const pairs = [...source.matchAll(/^  ([A-Z_]+): functions\.([a-z_]+),$/gm)];
  assert.deepEqual(
    pairs.map((pair): string | undefined => pair[1]).sort(),
    metadata.functions.map((fn): string => fn.id).sort(),
  );
  for (const pair of pairs) assert.equal(pair[1]?.toLowerCase(), pair[2]);
});
await test(
  "Given Office and wasm, when ready, then loading precedes all associations and errors map",
  { skip: !process.env.RICEMATH_COMBUSTION_WASM },
  async (): Promise<void> => {
    let ready: Promise<void> | undefined;
    const ids: string[] = [];
    const originalFetch = globalThis.fetch;
    class OfficeError extends Error {
      constructor(code: string, message: string) {
        super(`${code}: ${message}`);
      }
    }
    Object.assign(globalThis, {
      Office: {
        onReady: (fn: () => Promise<void>): void => {
          ready = fn();
        },
      },
      CustomFunctions: {
        associate: (id: string): void => {
          ids.push(id);
        },
        Error: OfficeError,
        ErrorCode: { invalidNumber: "num", notAvailable: "na", invalidValue: "value" },
      },
      fetch: (url: URL): Promise<Response> => {
        assert.ok(url.href.endsWith("/excel/src/combustion.wasm"));
        return Promise.resolve(
          new Response(readFileSync(process.env.RICEMATH_COMBUSTION_WASM ?? "")),
        );
      },
    });
    try {
      const { registrations } = await import("../src/register.ts");
      await ready;
      assert.deepEqual(ids, Object.keys(registrations));
      assert.throws((): unknown => registrations.MIXTURE_CP_R([], [], -1), /num:/);
      assert.throws((): unknown => registrations.SOLVE_DENSE(1, [[0]], [[1]]), /value:/);
    } finally {
      globalThis.fetch = originalFetch;
      Reflect.deleteProperty(globalThis, "Office");
      Reflect.deleteProperty(globalThis, "CustomFunctions");
    }
  },
);
await test("Given the manifest, when built, then all runtime files retain their layout", (): void => {
  const out = mkdtempSync(join(tmpdir(), "combustion-build-"));
  try {
    const result = spawnSync(
      process.execPath,
      [new URL("excel/tools/addin.mjs", root).pathname, "build", out],
      { encoding: "utf8", timeout: 30000 },
    );
    assert.equal(result.status, 0, result.stderr);
    for (const file of [
      "excel/src/register.js",
      "excel/src/functions.js",
      "excel/src/engine.js",
      "wasm/js/combustion.js",
      "excel/src/functions.html",
      "excel/generated/functions.json",
      "manifest.xml",
    ])
      assert.ok(existsSync(join(out, file)), file);
    assert.equal(
      existsSync(join(out, "excel/src/combustion.wasm")),
      existsSync(new URL("target/wasm/combustion.wasm", root)),
    );
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});
