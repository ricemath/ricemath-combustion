Plan: read AGENTS.md, look at kotlin/csharp packages for pattern, write tools/gen_swift.py, swift package, gate, page.
- read headers, java replay; writing tools/gen_swift.py (parses headers, writes swift wrappers + page table), then Package.swift, tests, gate.sh, page
- 2026-12-27T23:54:02Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-b9c4bafa767b442a811e4dd9efb09790.md.
- gen_swift.py written, Package.swift, modulemap; next: build
- 2026-12-27T23:56:59Z launcher: no commit for 60 s; 329 s elapsed. Files changed so far: docs/worker-notes/demand-b9c4bafa767b442a811e4dd9efb09790.md, swift/Package.swift, swift/README.md, swift/Sources/CRiceMathCombustion/module.modulemap, swift/Sources/RiceMathCombustion/Functions.swift, swift/Sources/RiceMathCombustion/Support.swift, swift/Sources/RiceMathCombustion/Types.swift, swift/Sources/RiceMathCombustionExample/main.swift, swift/tests/RiceMathCombustionTests/T.swift, tools/gen_swift.py.
- tests written; next swift test, gate.sh, page
- done: gate.sh green locally (10 tests), pages ok, ruff clean. Replay covers cases.tsv + reflected shock only.
