I will inspect the plan and existing shock APIs before adding missing Rust functionality.
I will derive reflected-shock equations and generate independent reference values.
I will write failing Rust tests first, then implement and document the public API.
I will run focused tests and the configured gate while preserving existing results.
The new test first failed because the API was absent; the derived implementation is now written. Conservation residual bounds must account for cancellation of reflected-front speed in highly compressed gas; independent references come next.
Both precision tables and all four focused tests pass; the spec, public API docs, expansion signatures, provenance and release note are written. Spec checking passes; I am resolving lint findings and running the full gate next.
The gate exposed a root-reexport documentation rule spanning every language. I kept the new function on its public module path, matching normal_shock, so no unrelated language pages or checker rules need changes.
The full gate now passes pages, specs, rustdoc, formatting and workspace clippy and has reached C checks. The focused tests still pass after retaining the module-only API; no lint exceptions or gate changes were needed.
