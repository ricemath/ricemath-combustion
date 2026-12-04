import * as fs from "node:fs";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => fs.readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const metadataPath = "excel/generated/functions.json";
function functionsJson(check) {
  const functions = [];
  for (const file of fs
    .readdirSync(join(root, "excel/src"))
    .sort()
    .filter((f) => f.endsWith(".ts"))) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*(\w+)/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const shape = (type) => ({
        type: type === "boolean" ? "boolean" : "number",
        dimensionality: type === "Range" ? "matrix" : "scalar",
      });
      const parameters = match[3]
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => {
          const [name, type] = p.split(":").map((part) => part.trim());
          if (!["Range", "number", "boolean"].includes(type))
            fail(`${id}: unsupported type ${type}`);
          const text = new RegExp(`@param ${name}([^\\n]*)`).exec(doc)?.[1]?.trim();
          if (!text) fail(`${id}: @param ${name} needs text`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((fn) => fn.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  const output = `${JSON.stringify({ functions }, null, 2)}\n`;
  if (check) {
    const actual = read(metadataPath).split("\n"),
      expected = output.split("\n");
    const line = expected.findIndex((value, i) => value !== actual[i]);
    if (line !== -1 || actual.length !== expected.length) {
      const index = line === -1 ? expected.length : line;
      const id = expected
        .slice(0, index + 1)
        .join("\n")
        .match(/"id": "[^"]+"/g)
        ?.at(-1);
      fail(`${id ?? "functions.json"}: differs at line ${index + 1}`);
    }
  } else {
    fs.mkdirSync(join(root, "excel/generated"), { recursive: true });
    fs.writeFileSync(join(root, metadataPath), output);
  }
}
// Validate the manifest's XML subset without a parser dependency or external entities.
function xmlElements(xml) {
  const stack = [],
    elements = [];
  let roots = 0;
  const tokens = xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml) fail("XML: malformed markup");
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?")) continue;
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("XML: text outside root");
      if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token)) fail("XML: entity");
      continue;
    }
    const close = /^<\/([\w:.-]+)\s*>$/.exec(token);
    if (close) {
      if (stack.pop() !== close[1]) fail("XML: mismatched closing tag");
      continue;
    }
    const open = /^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*\/?>$/.exec(token);
    if (!open) fail("XML: malformed element");
    if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(open[2]))
      fail("XML: attribute entity");
    const attrs = [...open[2].matchAll(/([\w:.-]+)\s*=\s*["']([^"']*)["']/g)];
    if (new Set(attrs.map((a) => a[1])).size !== attrs.length) fail("XML: duplicate attribute");
    if (!stack.length && ++roots > 1) fail("XML: multiple roots");
    elements.push({ name: open[1], attrs: Object.fromEntries(attrs.map((a) => [a[1], a[2]])) });
    if (!token.endsWith("/>")) stack.push(open[1]);
  }
  if (stack.length || roots !== 1 || !xml.trim().endsWith(">")) fail("XML: incomplete document");
  return elements;
}
const assets = new Map([
  ["excel/src/functions.html", "excel/src/functions.html"],
  ["excel/generated/functions.json", metadataPath],
  ["manifest.xml", "excel/manifest.xml"],
]);
function checkManifest() {
  const xml = read("excel/manifest.xml"),
    elements = xmlElements(xml);
  const value = (tag) => new RegExp(`<${tag}[^>]*>([^<]+)</${tag}>`).exec(xml)?.[1];
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(value("Id") ?? ""))
    fail("Id must be a GUID");
  if (value("Version") !== `${JSON.parse(read("excel/package.json")).version}.0`)
    fail("Version differs from package.json");
  if (
    !elements.some(
      (e) =>
        e.name === "bt:String" &&
        e.attrs.id === "Functions.Namespace" &&
        e.attrs.DefaultValue === "COMBUSTION",
    )
  )
    fail("Wrong function namespace");
  for (const element of elements) {
    const url = element.attrs.DefaultValue;
    if (element.name === "bt:Url" || (element.name === "SourceLocation" && !element.attrs.resid)) {
      const path = url?.replace(/^https:\/\/localhost:3000\//, "");
      if (!assets.has(path) || !fs.existsSync(join(root, assets.get(path))))
        fail(`Missing manifest resource: ${url}`);
    }
    for (const [key, id] of Object.entries(element.attrs)) {
      if (key === "resid" && !elements.some((e) => e.attrs.id === id))
        fail(`Missing resource id: ${id}`);
    }
  }
}
function build(out) {
  if (!out) fail("build needs an output directory");
  checkManifest();
  functionsJson(true);
  out = resolve(out);
  execFileSync(
    "tsc",
    ["-p", join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  const files = new Map([...assets, ["wasm/js/combustion.js", "wasm/js/combustion.js"]]);
  for (const [dest, source] of files) {
    fs.mkdirSync(dirname(join(out, dest)), { recursive: true });
    fs.copyFileSync(join(root, source), join(out, dest));
  }
  const wasm = join(root, "target/wasm/combustion.wasm");
  if (fs.existsSync(wasm)) fs.copyFileSync(wasm, join(out, "excel/src/combustion.wasm"));
  else console.log("SKIPPED: combustion.wasm is not built");
  // Keep the emitted JavaScript usable as ES modules under Node as well as Excel.
  fs.copyFileSync(join(root, "excel/package.json"), join(out, "excel/package.json"));
  fs.copyFileSync(join(root, "wasm/js/package.json"), join(out, "wasm/js/package.json"));
}
try {
  const [command, arg, extra] = process.argv.slice(2);
  if (extra) fail("Unexpected argument");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
