# COMBUST-X69-TRANSPORT-PROPERTIES-CHEMICA-GO

Port the public functions that docs/expansion/x69-transport-properties-chemica.md lists as built into go/.
Transport rows are left out (no PLAN row, no oracle). Built kinetics are falloff_rate_lindemann, falloff_rate_troe and falloff_rate_sri.
Go bindings of those three are listed as left out. Follow go/ layout and agree with Rust results. Then run tools/gate.sh.
Next: read src/falloff.rs, go/reaction.go and the falloff tests, then add go/falloff.go and tests.
Read falloff.rs and tests/falloff.rs. Transport stays out. Added go/falloff.go and go/falloff_test.go for the three built rates. Next: run the Go tests.
Falloff tests passed (f64 relative 1e-13, f32 5e-5, identities, bad inputs). Lint clean. Next: full go test, then tools/gate.sh.
Full go test: 109 passed. First gate run was killed during no_std tests; every step before that passed. Restarted tools/gate.sh detached. About 15 minutes remain. Next: wait for GATE GREEN.
- 2026-12-17T00:15:44Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md.
- 2026-12-17T00:16:47Z launcher: no commit for 61 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md.
- 2026-12-17T00:17:50Z launcher: no commit for 60 s; 217 s elapsed. Files changed so far: docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md.
- 2026-12-17T00:18:53Z launcher: no commit for 61 s; 280 s elapsed. Files changed so far: docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md.
- 2026-12-17T00:19:56Z launcher: no commit for 61 s; 343 s elapsed. Files changed so far: docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md.
- 2026-12-17T00:24:10Z launcher: no commit for 61 s; 597 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:25:46Z launcher: no commit for 61 s; 693 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:26:48Z launcher: no commit for 60 s; 755 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:27:52Z launcher: no commit for 61 s; 819 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:28:55Z launcher: no commit for 62 s; 882 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:29:59Z launcher: no commit for 60 s; 946 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:31:28Z launcher: no commit for 85 s; 1035 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:32:31Z launcher: no commit for 60 s; 1098 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:33:32Z launcher: no commit for 60 s; 1159 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:34:39Z launcher: no commit for 63 s; 1226 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
- 2026-12-17T00:36:44Z launcher: no commit for 60 s; 1351 s elapsed. Files changed so far: docs/expansion/x69-transport-properties-chemica.md, docs/worker-notes/demand-4459b50ff1c44f08bfeb05257f9ffee8.md, go/README.md, go/doc.go, go/docs_examples_test.go, go/falloff.go, go/falloff_test.go.
