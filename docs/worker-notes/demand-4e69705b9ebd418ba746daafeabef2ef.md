I will inspect the existing Excel implementation and the task scope before editing.
I will preserve the base branch and limit changes to the named files and this required note.
I will verify wrapper dispatch, error mapping, lint checks, and the complete project gate.
Existing Excel implementation is present; prettier fails on three files, while strict eslint passes.
CodeGraph reports an empty checkout index, so I am reading the named source files directly.
Formatted the three failing files. Initial dispatch run fails because the wasm artifact is not built yet; building it offline.
