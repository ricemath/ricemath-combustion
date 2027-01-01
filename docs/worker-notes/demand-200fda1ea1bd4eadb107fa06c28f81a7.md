I will inspect the 13 reported language gaps and the existing binding conventions.
I will add missing wrappers or document existing names and technical exclusions.
I will run focused language tests, coverage checks, and required generator checks.
The full gate is reserved for the factory by this session's explicit instructions.
Existing COBOL replay covers version; C# needs a native version wrapper. Excel/XLL need four scalar count wrappers. Ada can add a signed charge constraint to its existing generic TP solver.
The new C# version test failed before implementation (CS0117), as intended. Added scalar Excel/XLL helpers and version bindings; now implementing Ada signed charge validation and replay.
Added Ada ion package and synthetic cold/warm replay plus input checks. Updated binding registration and language documentation; building focused Ada, C# and wasm test prerequisites.
C# tests pass including native version. Coverage checker now excludes all 13 task gaps. Ada tests exposed type/style compilation issues, fixed before replay; checking every generated binding and page for drift.
Generator checks found pre-existing drift in the generated COBOL uncertain replay; regenerated it as required by the packet, without changing generator inputs. Running Excel tests and building the XLL target.
