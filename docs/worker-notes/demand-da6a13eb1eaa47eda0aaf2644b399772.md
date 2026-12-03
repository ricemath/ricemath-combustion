Plan: add 12 exports (f64 and f32) to capi/src/lib.rs with export!/bridge!, two result mirrors (rocket, shock), a flag arg kind for the bool.
Tests: one macro rocket_tests! for both float types, inputs read from the fixtures.
Next: run capi tests, clippy, gate, fix the lint baseline count.
