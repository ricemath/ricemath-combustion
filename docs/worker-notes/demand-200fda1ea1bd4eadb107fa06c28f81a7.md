I will inspect the 13 reported language gaps and the existing binding conventions.
I will add missing wrappers or document existing names and technical exclusions.
I will run focused language tests, coverage checks, and required generator checks.
The full gate is reserved for the factory by this session's explicit instructions.
Existing COBOL replay covers version; C# needs a native version wrapper. Excel/XLL need four scalar count wrappers. Ada can add a signed charge constraint to its existing generic TP solver.
The new C# version test failed before implementation (CS0117), as intended. Added scalar Excel/XLL helpers and version bindings; now implementing Ada signed charge validation and replay.
Added Ada ion package and synthetic cold/warm replay plus input checks. Updated binding registration and language documentation; building focused Ada, C# and wasm test prerequisites.
C# tests pass including native version. Coverage checker now excludes all 13 task gaps. Ada tests exposed type/style compilation issues, fixed before replay; checking every generated binding and page for drift.
Generator checks found pre-existing drift in the generated COBOL uncertain replay; regenerated it as required by the packet, without changing generator inputs. Running Excel tests and building the XLL target.
- 2027-01-01T05:04:37Z launcher: no commit for 60 s; 413 s elapsed. Files changed so far: CHANGELOG.d/last-functions.md, ada/src/ricemath_combustion_equilibrium_ions.adb, ada/src/ricemath_combustion_equilibrium_ions.ads, ada/src/ricemath_combustion_uncertain.adb, ada/src/ricemath_combustion_uncertain.ads, ada/tests/combustion_tests.adb, ada/tests/ions_tests.adb, ada/tests/ions_tests.ads, ada/tests/uncertain_tests.adb, cobol/README.md, cobol/test/check_uncertain.cob, csharp/README.md.
Excel tests found that wasm exposes only the original workspace helper. Implemented the four scalar counts from their existing core bounds and compare them through independent equivalent wasm dimensions. XLL needs Rust's full native linker flags; retrieving those for the focused harness.
XLL cross build and Wine harness pass: 1105 f64 rows, no differences and no failures. Language parity Rust tests pass (10 tests). Finishing Excel replay bookkeeping and Ada compilation.
Ada AUnit suite passes all 7 groups including ion cold/warm replay and validation. COBOL focused run exits 0 with no replay failures. Excel count tests pass; rebuilding the native replay producer in an isolated target because its cached output omitted existing later solvers.
All generator checks are being rerun after retaining the COBOL success reset in its generator. Added the wasm32 saturation edge case for each Excel workspace helper. No changes to Rust results or C headers.
Corrected the replay invocation: Excel requires fixture_results --all; the default intentionally omits six solver functions. Earlier failure was a prerequisite invocation error, not a binding error. Ada, C#, COBOL, XLL and parity tests pass.
