Plan: npm package @ricemath/combustion.
- package.json: drop private, version/files/publishConfig/repository/engines.
- load() no-arg reads combustion.wasm next to the js (node fs / browser fetch).
- wasm/build-npm.sh, .gitignore, README, .github/workflows/npm.yml, wasm/tests/package.mjs.
- wrote load(), d.ts, README, npm.yml, package.mjs; running tests
- package.mjs passes (12 s); docs updated; running gate
- 2026-12-07T23:06:39Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-a9b97fbf0fe74eb88df40929b19ac1b6.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/combustion.d.ts, wasm/js/combustion.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:07:40Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-a9b97fbf0fe74eb88df40929b19ac1b6.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/combustion.d.ts, wasm/js/combustion.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:08:41Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-a9b97fbf0fe74eb88df40929b19ac1b6.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/combustion.d.ts, wasm/js/combustion.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:09:43Z launcher: no commit for 60 s; 396 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-a9b97fbf0fe74eb88df40929b19ac1b6.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/combustion.d.ts, wasm/js/combustion.js, wasm/js/package.json, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
