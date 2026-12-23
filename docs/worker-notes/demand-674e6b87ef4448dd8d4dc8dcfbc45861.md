Start: read AGENTS.md/PLAN.md, check what JS/Perl/MATLAB uncertain support exists.
Plan: wasm call_u export (flat value,std pairs + optional corr) via core *_propagate; JS record wrapper; then perl, matlab. Turn ~8.
- 2026-12-23T18:02:57Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: CHANGELOG.md, docs/excel-xll.md, docs/excel.md, docs/expansion/x67-condensed-species-ions-combi.md, docs/go.md, docs/worker-notes/demand-674e6b87ef4448dd8d4dc8dcfbc45861.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/added.h, excel-xll/tests/harness.c, excel/generated/functions.json, excel/src/functions.ts.
wasm/src/uncertain.rs written, call_u exports added; compiling
JS wrapper patched; next: build wasm, test, d.ts
JS done; next perl, matlab, docs
perl done (Uncertain.pm, t/05). next: matlab
