# C library

## Number types

The plain functions take `double`. The `_f32` functions take and return `float`
through caller-owned output pointers. For example,
`rm_combustion_area_ratio_from_mach_f32(1.4f, 1.0f, &out, NULL)`
returns status 0 and writes `1.0f`. A value above the range of `float` cannot be
passed as a finite float; an infinite input is rejected by the same checks as
the plain call.

The `_ratio` form takes `rm_ratio { int64_t num; int64_t den; }` for each real
input. For example,
`rm_combustion_area_ratio_from_mach_ratio((rm_ratio){7,5}, (rm_ratio){1,1}, &out, NULL)`
returns status 0 and writes the double `1.0`. These are rounded forms: fractions
are rounded once to double before the plain computation. A zero denominator
is an error. An integer that double cannot hold exactly is also an error,
including `{9007199254740993,1}` and equivalent reduced fractions. The index
currently has no exact-result function carried by this scalar C ABI.

The `_i64` form takes `int64_t` inputs and has the same result type as `_ratio`.
For example, `rm_combustion_area_ratio_from_mach_i64(2, 1, &out, NULL)`
returns status 0 and writes `1.0`. This form is necessary because C silently
converts an int64_t to double, including integers above 2^53. An `int32_t`
can enter `_i64` without loss. The integer `9007199254740993` is rejected.
All errors leave the output unchanged and may write caller-owned error detail.

[The generated C number-form table](../docs/c-number-forms.tsv) lists every
indexed function, each available form, and the reason for each omission.
Forms marked `-` in the shared index are absent. Lists, callback descriptors,
systems and workspaces keep their native float and double forms; integer
and ratio input buffers need a separate caller-owned conversion ABI. Fixed-size
shock output structures keep the plain double structure in rounded forms.
