Continue the retained equilibrium implementation and reproduce the reported gate failure.
Keep the specified numerical method, fixtures, and acceptance criteria unchanged.
Fix only authorized source/test/spec paths; run focused Rust tests and the project gate.
Reproduced formatting failure; removed debug allocation/output and restored documented Newton matrix and independent total-mole update, with the approved extra finishing iteration.
Focused tests pass all f64 fixtures and route P checks, but f32 fails eight mole outputs on both routes O and X; no_std reproduces this. Fixed the retained unnecessary_wraps lint without adding an exception.
Formatting, clippy, fixture integrity, spec consistency, and lint checks now pass. The gate reaches tests and fails only replay_equilibrium_tp_f32 (8 passing tests, 1 failing test).
Fixture-rule report for the launcher commit: equilibrium_tp uses the documented Gordon-McBride log-mole Newton iteration, independent ln N, original matrix/right side and step factor, original stop test, then exactly one extra full body iteration with any damping. No tolerances or fixtures changed.
f64: no failed rows among 215 (10 error rows, 178 route X rows); largest error approximately 0.027 fixture bounds, as printed by replay (k = 1). f32: eight failed fixture rows, each failing routes O and X (16 route failures); largest measured route O error is 172.004717276 fixture bounds.
Failed f32 row: function=equilibrium_tp, case=xy_stoich, variant=-, t=1500, p_ratio=1, index=n:X2; routes O and X; error/bound=13.089094198.
Failed f32 row: function=equilibrium_tp, case=xy_stoich, variant=-, t=1500, p_ratio=1, index=n:Y2; routes O and X; error/bound=16.0632467212.
Failed f32 row: function=equilibrium_tp, case=xy_stoich, variant=-, t=1500, p_ratio=1, index=n:XY; routes O and X; error/bound=1.89046120843.
Failed f32 row: function=equilibrium_tp, case=xy_stoich, variant=-, t=1000, p_ratio=1, index=n:Y2; routes O and X; error/bound=58.8472205218.
Failed f32 row: function=equilibrium_tp, case=xyz_trace, variant=-, t=2500, p_ratio=1, index=n:Z2; routes O and X; error/bound=58.4579644491.
Failed f32 row: function=equilibrium_tp, case=xyz_trace, variant=-, t=2500, p_ratio=1, index=n:ZY; routes O and X; error/bound=42.7041983267.
Failed f32 row: function=equilibrium_tp, case=xyz_trace, variant=-, t=3500, p_ratio=10, index=n:Z2; routes O and X; error/bound=28.4986268603.
Failed f32 row: function=equilibrium_tp, case=xyz_trace, variant=-, t=3500, p_ratio=10, index=n:ZY; routes O and X; error/bound=172.004717276.
The work packet explicitly requires RESULT: PARTIAL when fixtures still fail after the approved extra iteration; stop numerical changes here for the owner decision. Git writes are prohibited, so this report is supplied for the launcher commit.
Final verification: full workspace tests and doctests pass in default and no_std modes when only the independently confirmed failing replay_equilibrium_tp_f32 test is filtered out. The new finishing-iteration budget test passes for both float types. No protected files were edited. Stopping with RESULT: PARTIAL because the required unfiltered gate still fails the f32 fixture replay; owner decision on the fixture/method discrepancy remains.
