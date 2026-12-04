Implement the Excel metadata generator, manifest, registration runtime, and build in the task paths.
Start with Node tests for metadata drift, manifest validation, and complete function registration.
Read the plan and provenance rules; preserve the existing gate and generated-fixture rules.
Run focused Excel checks and the full project gate before finishing.
- 2026-12-04T12:47:17Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-4d6d35af9446408bac5fbcfedbaad735.md, excel/tests/addin.test.ts.
Tests first failed for the absent implementation; wrote generator, XML validator, manifest, page and all 40 runtime associations.
Focused metadata, manifest, and association tests pass; strict TypeScript passes. Checking the build and full gate next.
Build preserves the import layout and correctly reports an absent wasm module; fixed the runtime lint and added an Office-ready integration test.
The full gate is still compiling Rust tests; focused Excel checks pass. Added successful Office-ready initialization and error mapping coverage for the wasm-enabled gate.
All focused checks and ESLint pass; metadata contains 40 entries. The full gate passed the workspace tests and is checking no_std.
- 2026-12-04T12:51:51Z launcher: no commit for 60 s; 396 s elapsed. Files changed so far: docs/worker-notes/demand-4d6d35af9446408bac5fbcfedbaad735.md, excel/generated/functions.json, excel/manifest.xml, excel/src/functions.html, excel/src/register.ts, excel/tests/addin.test.ts, excel/tools/addin.mjs.
Full gate stopped at staticcheck because its default cache is read-only; retrying unchanged gate with XDG_CACHE_HOME inside target.
