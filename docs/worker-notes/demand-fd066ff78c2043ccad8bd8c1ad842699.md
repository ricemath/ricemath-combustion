Implement the frozen-composition rocket row using the module contract and existing helpers.
Write fixture replay and physical property tests first, and verify they fail before implementation.
Keep the row changes limited to its module, test, and spec, plus this required worker record.
Run focused tests and the declared gate; record any fixture discrepancy without changing fixtures.
Wrote fixture replay and sonic/expansion tests first; checking the expected missing-item failure before implementing the specified equations.
Confirmed the tests fail on missing public items, then implemented the prescribed formulas and golden-section search; all focused f64/f32 replay and flow-property tests now pass in 0.13 s. Running the full gate next.
The full gate reached GATE GREEN, including no_std host tests and the microcontroller build. Added explicit invalid-input ordering and domain-edge tests to complement fixture errors; rerunning the gate for the final files.
