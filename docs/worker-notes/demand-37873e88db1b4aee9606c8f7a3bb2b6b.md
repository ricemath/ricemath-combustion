Continue the retained equilibrium implementation and reproduce the reported gate failure.
Keep the specified numerical method, fixtures, and acceptance criteria unchanged.
Fix only authorized source/test/spec paths; run focused Rust tests and the project gate.
Reproduced formatting failure; removed debug allocation/output and restored documented Newton matrix and independent total-mole update, with the approved extra finishing iteration.
Focused tests pass all f64 fixtures and route P checks, but f32 fails eight mole outputs on both routes O and X; no_std reproduces this. Fixed the retained unnecessary_wraps lint without adding an exception.
