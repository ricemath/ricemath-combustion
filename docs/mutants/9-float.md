4 previously missed; 0 killed by this row; 4 equivalent.

No line of `src/` is changed. cargo-mutants 27.1.0 on `src/float.rs` reports the same 4 MISSED
mutants at the same lines (88 mutants, 84 caught). All four are in `<impl Float for f32>::from_f64`.
The new test file `tests/mutants_9_float.rs` pins the boundary inputs of each place (the
binary64 exponent 897, a NaN with every payload bit set, negative values at the overflow edge)
so that a later change of these facts is seen.

## Equivalent mutations

| Location | Mutation | Code fact |
|---|---|---|
| float.rs:106 (from_f64) | `\|` to `^` | The payload `(fraction >> 29) \| 0x0040_0000` is at most `0x007f_ffff`, so it has no bit in common with `0x7f80_0000`, and OR equals XOR for operands with disjoint bits. |
| float.rs:118 (from_f64) | `<` to `<=` | The extra case `exponent == 897` gives `(926 - 897, 0) = (29, 0)` in the first branch and `(29, (897 - 897) << 23) = (29, 0)` in the second, so both branches give the same pair. |
| float.rs:123 (from_f64) | `\|` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so it is below `1 << 52` and has no bit in common with `1 << 52`. |
| float.rs:130 (from_f64) | `\|` to `^` | `sign` holds only bit 31, and `magnitude` is at most `0x7fff_ffff` (the largest value is `0x7fc0_0000 \| 0x003f_ffff` on the NaN path, and `base + retained + 1 <= 0x7f80_0000` on the finite path because `exponent <= 1150`), so the operands have no bit in common. |
