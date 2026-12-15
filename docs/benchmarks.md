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
| nasa7_cp_r_batch | f32 | 64 | 14.201 | 11.869 | 39.432 |
| nasa7_h_rt_batch | f32 | 64 | 20.443 | 19.482 | 53.847 |
| nasa7_cp_r_batch | f32 | 1000 | 20.061 | 21.761 | 54.539 |
| nasa7_h_rt_batch | f32 | 1000 | 18.017 | 16.446 | 44.632 |
| nasa7_cp_r_batch | f32 | 100000 | 13.763 | 10.897 | 42.883 |
| nasa7_h_rt_batch | f32 | 100000 | 18.182 | 16.208 | 29.766 |
| nasa7_cp_r_batch | f64 | 64 | 28.145 | 22.117 | 66.253 |
| nasa7_h_rt_batch | f64 | 64 | 25.359 | 25.795 | 52.067 |
| nasa7_cp_r_batch | f64 | 1000 | 14.861 | 12.405 | 26.777 |
| nasa7_h_rt_batch | f64 | 1000 | 24.652 | 18.910 | 29.678 |
| nasa7_cp_r_batch | f64 | 100000 | 14.903 | 12.690 | 26.869 |
| nasa7_h_rt_batch | f64 | 100000 | 20.775 | 19.274 | 23.484 |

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
