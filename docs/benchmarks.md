# Batch benchmarks

Measured on 2026-12-27 (the before column: 2026-12-14).
Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Profile: Cargo release, with the default target options and `std`.
Selected SIMD kernel: `avx2`.

Run from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch measure -- --ignored --nocapture
```

The program uses the Rust test harness. It needs no new dependency.
The timing test runs only when requested with `--ignored`.
It stops with an error if no SIMD kernel is available.
On ARM64, the same command measures NEON. NEON was not measured here.

Each value is the median of seven samples in ns per element.
Each sample repeats complete calls for at least 10 ms.
The scalar loop writes the result of one scalar call per element.
The scalar batch uses `force_scalar_kernel(true)`.
The SIMD batch uses `force_scalar_kernel(false)`.
The program checks batch results against the scalar bits before timing.
Input and output allocation is outside the timed region.
Inputs and outputs pass through `black_box`.
These times include input checks and output writes.

The workload uses one species with synthetic coefficients on two intervals.
Temperatures are `250 + (i % 5500)` K, where `i` starts at zero.
The interval boundary is 1000 K. The valid range is 200 to 6000 K.
All temperatures are valid. Larger batches use both intervals.
The program measures `f32` and `f64` separately.

| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |
|---|---|---|---|---|---|
| nasa7_cp_r_batch | f32 | 64 | 9.778 | 6.877 | 2.191 |
| nasa7_h_rt_batch | f32 | 64 | 11.809 | 10.025 | 2.631 |
| nasa7_cp_r_batch | f32 | 1000 | 6.080 | 6.680 | 1.630 |
| nasa7_h_rt_batch | f32 | 1000 | 10.668 | 8.972 | 1.998 |
| nasa7_cp_r_batch | f32 | 100000 | 9.177 | 7.033 | 2.036 |
| nasa7_h_rt_batch | f32 | 100000 | 11.117 | 9.489 | 2.278 |
| nasa7_cp_r_batch | f64 | 64 | 9.774 | 7.986 | 2.754 |
| nasa7_h_rt_batch | f64 | 64 | 12.873 | 11.063 | 4.064 |
| nasa7_cp_r_batch | f64 | 1000 | 9.282 | 7.332 | 2.231 |
| nasa7_h_rt_batch | f64 | 1000 | 12.734 | 10.821 | 3.319 |
| nasa7_cp_r_batch | f64 | 100000 | 9.407 | 7.383 | 2.291 |
| nasa7_h_rt_batch | f64 | 100000 | 13.278 | 10.617 | 3.141 |

The cause was a mix of causes a and b. Each lane went through `coefficients`, `to_f64`, small
arrays and an `Option<Error>`, and each vector passed through memory between small functions. The
`f32` result also went through the software conversion `from_f64`. Now one kernel for `f32` and
one for `f64` holds the full loop under `#[target_feature(enable = "avx2")]`. It loads the
slice directly, checks a group with one vector compare, picks the interval with a blend, and
writes the result in the output type. A group with an invalid lane (NaN, or outside the range)
runs the scalar function for each lane, so the errors are the same. The arithmetic order is
unchanged: no fused multiply-add, same bits. Both kernels (`f32` and `f64`, for cp/R and h/RT)
keep the AVX2 path, and each is faster than the scalar loop at 1000 elements in every run made
here. The NEON kernel was not changed or measured.

Before the repair (2026-12-14), the SIMD batch column, in ns per element, for the same rows in
the same order (cp f32 64, h f32 64, cp f32 1000, h f32 1000, cp f32 100000, h f32 100000, then
the same for f64):

| Kernel | Elements | SIMD batch before (ns/element) |
|---|---|---|
| cp_r f32 | 64 | 29.012 |
| h_rt f32 | 64 | 43.026 |
| cp_r f32 | 1000 | 50.331 |
| h_rt f32 | 1000 | 31.822 |
| cp_r f32 | 100000 | 32.811 |
| h_rt f32 | 100000 | 30.652 |
| cp_r f64 | 64 | 27.449 |
| h_rt f64 | 64 | 19.880 |
| cp_r f64 | 1000 | 24.844 |
| h_rt f64 | 1000 | 30.223 |
| cp_r f64 | 100000 | 23.644 |
| h_rt f64 | 100000 | 22.256 |

Times can change with processor load, compiler version and input distribution.
They describe the complete batch API on this processor family.
They do not measure the vector arithmetic alone.

The format test is `benchmark_document_has_all_measurements` in `benches/batch.rs`.
It checks one row per function, type and size, and three positive timing values per row.
The test `readme_describes_simd_feature` checks the feature example and bit equality text.
The gate runs both checks. Run them alone with:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

## Plain calls

These numbers are the time of one plain scalar call (no uncertainty) at the head of this change.
They are the base line for any later change that adds uncertain numbers: a caller who does not
ask for uncertainty must see no slowdown.

Measured on 2026-12-23.
Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Profile: Cargo release, with the default target options and `std`.

Run from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench plain_calls measure -- --ignored --nocapture
```

The program uses the Rust test harness and needs no new dependency.
Each value is the median of seven samples in ns per call.
Each sample repeats the call for at least 10 ms.
Inputs pass through `black_box`, and the sum of the results passes through `black_box`.
The inputs are one normal point per function, the same each time.
The three functions are the most used scalar functions: a rate constant, a falloff rate and a
rocket characteristic velocity.

| Function | Type | ns per call |
|---|---|---|
| arrhenius_rate | f64 | 129.3 |
| falloff_rate_troe | f64 | 235.0 |
| characteristic_velocity | f64 | 50.9 |

The format test is `benchmark_document_names_the_plain_calls` in `benches/plain_calls.rs`.
