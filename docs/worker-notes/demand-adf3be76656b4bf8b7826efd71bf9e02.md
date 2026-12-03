I will inspect the retained C rocket wrappers and resolve the review failures.
I will preserve the existing ABI and task scope, using the core results as the test oracle.
I will run focused C library tests and the repository gate, then record the outcome.
Initial formatting check passes; focused tests and workspace clippy are running to reproduce the remaining review failure.
All 18 focused tests pass. Reproduced clippy::similar_names in shock conversion; renamed only the local stagnation-pressure binding, preserving ABI field names.
