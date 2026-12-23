# Batch benchmarks

Measured on 2026-12-14.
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
| nasa7_cp_r_batch | f32 | 64 | 16.288 | 8.646 | 29.012 |
| nasa7_h_rt_batch | f32 | 64 | 12.201 | 14.577 | 43.026 |
| nasa7_cp_r_batch | f32 | 1000 | 9.669 | 10.495 | 50.331 |
| nasa7_h_rt_batch | f32 | 1000 | 17.986 | 16.234 | 31.822 |
| nasa7_cp_r_batch | f32 | 100000 | 13.173 | 6.469 | 32.811 |
| nasa7_h_rt_batch | f32 | 100000 | 16.350 | 9.127 | 30.652 |
| nasa7_cp_r_batch | f64 | 64 | 13.346 | 11.815 | 27.449 |
| nasa7_h_rt_batch | f64 | 64 | 11.683 | 10.470 | 19.880 |
| nasa7_cp_r_batch | f64 | 1000 | 11.140 | 12.198 | 24.844 |
| nasa7_h_rt_batch | f64 | 1000 | 10.956 | 12.873 | 30.223 |
| nasa7_cp_r_batch | f64 | 100000 | 10.464 | 12.216 | 23.644 |
| nasa7_h_rt_batch | f64 | 100000 | 15.178 | 11.138 | 22.256 |

AVX2 gives no speed gain in this run. It is slower than both scalar paths in every row.
This is less gain than expected. These measurements do not support a speed claim for this workload.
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
