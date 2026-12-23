# Worker notes COMBUST-UNCERTAIN-03-C-ABI
- Plan: new module capi/src/uncertain.rs (types, _u, _propagate, note_text) wrapping the Rust `_u`/`_propagate` fns in src/uncertain/*.
- New header capi/include/ricemath_combustion_uncertain.h; plain header unchanged; gate export check reads both headers.
- Rust has _u only for lindemann (not troe/sri); those two cannot be wrapped until row 02 lands.
- Tests: capi/tests/uncertain.rs replaying tests/data/uncertain_reference.tsv; C test for header/layout.
