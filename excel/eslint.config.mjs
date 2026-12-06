import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
const require = createRequire(
  resolve(
    process.env.RICEMATH_JS_TOOLS ?? `${homedir()}/.local/share/ricemath-js-tools`,
    "package.json",
  ),
);
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const config = ts.readConfigFile(
  new URL("./tsconfig.json", import.meta.url).pathname,
  ts.sys.readFile,
).config;
const program = ts.createProgram({
  rootNames: ts.sys.readDirectory(new URL(".", import.meta.url).pathname, [".ts"], undefined, [
    "src/**/*.ts",
    "tests/**/*.ts",
  ]),
  options: {
    ...ts.convertCompilerOptionsFromJson(
      config.compilerOptions,
      new URL(".", import.meta.url).pathname,
    ).options,
    types: ["node"],
    typeRoots: [resolve(require.resolve("@types/node/package.json"), "../..")],
  },
});
export default tseslint.config({
  files: ["**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program] } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
