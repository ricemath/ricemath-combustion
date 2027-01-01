# Exact numbers in Rust

An exact number contains no measurement: an integer, a fraction of two integers
in a formula, a number defined by a standard, or a mathematical constant.
Round it to the float type once only.

The owner's rule is:

a. Write a fraction as two integers and one division in the float type:
   `1.0 / 3.0`, never `0.3333333333333333`.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and
   `cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one constant.
e. Get mathematical constants from `core::f64::consts` (or `f32`), or use one
   constant with 17 significant digits and its exact formula in a comment.
   A number defined by a standard retains all its digits.
f. Write powers of ten as `1eN`, with `N >= 0`. Divide rather than use negative
   powers of ten: `x / 1e7`.
g. Measured, fitted or chosen numbers are not exact. Write them as their source
   prints them, and mark them `cited`.

## Gate check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regressions and `python3 -I tools/check_exact_numbers.py` for the scope check.
The gate runs both through `tools/gate.d/15-exact-numbers.sh`.

The checker reads paths relative to the repository root from
`tools/exact_scope.txt`; blank lines are ignored and a missing file fails.
It checks Rust code before a line `#[cfg(test)]`. Comments (including nested
block comments), strings, raw strings and character literals are ignored;
lifetimes remain code. Integers, base-prefixed integers, tuple indices,
ranges and method calls on integers are not decimal literals.

The decimal value is evaluated as an exact rational, without conversion to a
binary float. An integer or a fraction whose denominator is a power of two
passes. Other decimal literals require one of these marks at the start of a
real `//` comment, after optional whitespace:

- `// cited: <source>` exempts that line for rule g.
- `// cited-begin: <source>` through `// cited-end` exempts a region for rule g.
- `// exact-ok: <reason>` exempts a tolerance or algorithm limit on that line.
  It must never exempt a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` exempts only a table
  of constants under rule e. Give the exact formula or generator in the reason.

A source or reason must contain text after the colon. The checker validates
mark syntax; review must verify the cited source and permitted use of the mark.
It does not prove algebraic simplification, exponent choice or a mark's meaning.
A rejected literal reports its path, line and original spelling and exits 1.
Successful runs print `check_exact_numbers: ok`.

## Initial scope and deferred files

The scope contains **28** tracked, handwritten Rust files. Generated folders
and files whose first comment identifies a tool-generated file are excluded.
A task adding a source file with new functions must add its path to the scope.
No library source or result is changed by this task.

These eight handwritten source files are excluded because their current code
has the following refused decimal literals (28 in total). Correction belongs
to a later task; this check does not grandfather literals inside scoped files.

| Source file outside the scope | Refused literals |
| --- | ---: |
| `src/equilibrium_hs.rs` | 1 |
| `src/equilibrium_newton.rs` | 4 |
| `src/equilibrium_tp.rs` | 4 |
| `src/falloff.rs` | 4 |
| `src/rocket_frozen.rs` | 2 |
| `src/thermo.rs` | 1 |
| `src/uncertain.rs` | 6 |
| `src/uncertain/falloff.rs` | 6 |
