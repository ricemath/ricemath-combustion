# Methods: batch

## batch_kernel

Returns the name of the lane kernel in use: `"scalar"`, `"avx2"` or `"neon"`. No equation. The name comes from the build: the SIMD kernels need both the `simd` and `std` features and a supporting CPU; otherwise the scalar kernel runs. `force_scalar_kernel` can change the answer. No error.

## nasa7_cp_r_batch

Calculates `cp/R` of one `Nasa7` species at each temperature of the slice `t`. Definition: `out[i] = species.cp_r(t[i])`, the value or the error of that lane. Steps: if `t.len() != out.len()` return `BatchError::LengthMismatch` and write nothing; else split `t` and `out` into chunks of `MAX_LANES` and give each chunk to the kernel, which calls the scalar function on each lane. The result of each lane has the same bits as the scalar call. A bad temperature gives an error in its own lane only. The polynomial itself is in `docs/methods/nasa7.md`.

## nasa7_h_rt_batch

As `nasa7_cp_r_batch`, with `out[i] = species.h_rt(t[i])` (the dimensionless enthalpy `h/(R t)`). Same length check, same chunking, same per-lane errors.

## force_scalar_kernel

Sets a switch that makes the batch functions use the scalar kernel (`on = true`) or the kernel chosen by the build (`on = false`). It is for tests that compare the kernels. No equation and no error. Because the lane results have the same bits as the scalar call, the switch changes the speed only.
