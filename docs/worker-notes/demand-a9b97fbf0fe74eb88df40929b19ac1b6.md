Plan: npm package @ricemath/combustion.
- package.json: drop private, version/files/publishConfig/repository/engines.
- load() no-arg reads combustion.wasm next to the js (node fs / browser fetch).
- wasm/build-npm.sh, .gitignore, README, .github/workflows/npm.yml, wasm/tests/package.mjs.
- wrote load(), d.ts, README, npm.yml, package.mjs; running tests
- package.mjs passes (12 s); docs updated; running gate
