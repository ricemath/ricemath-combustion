//! Dependency-free batch timings and documentation checks. See docs/benchmarks.md.

#[test]
fn benchmark_document_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    // Given the document, when parsed, then each function, type and size has three timings.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |"));
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch measure -- --ignored --nocapture"));
    assert!(doc.contains("Processor family:") && doc.contains("Compiler: rustc "));
    let rows: Vec<_> = doc
        .lines()
        .filter(|line| line.starts_with("| nasa7_"))
        .collect();
    assert_eq!(rows.len(), 12);
    for function in ["nasa7_cp_r_batch", "nasa7_h_rt_batch"] {
        for kind in ["f32", "f64"] {
            for count in ["64", "1000", "100000"] {
                let prefix = format!("| {function} | {kind} | {count} |");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "{prefix}");
                let cells: Vec<_> = matches
                    .first()
                    .ok_or("missing row")?
                    .split('|')
                    .map(str::trim)
                    .collect();
                assert_eq!(cells.len(), 8);
                for cell in cells.iter().skip(4).take(3) {
                    let value: f64 = cell.parse()?;
                    assert!(value.is_finite() && value > 0.0);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn readme_describes_simd_feature() -> Result<(), std::io::Error> {
    // Given the README, when read, then it shows feature use and bit equality.
    let readme = std::fs::read_to_string("README.md")?;
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("Batch results have the same bits as the scalar results."));
    assert!(readme.contains("AVX2") && readme.contains("NEON"));
    Ok(())
}

#[cfg(feature = "simd")]
mod timings {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_combustion::batch::{
        batch_kernel, force_scalar_kernel, nasa7_cp_r_batch, nasa7_h_rt_batch,
    };
    use ricemath_combustion::{Float, Nasa7, Thermo};
    use std::io::{self, Write};
    use std::time::Instant;

    fn median_ns(mut run: impl FnMut(), count: u32) -> f64 {
        let mut samples = [0.0; 7];
        for sample in &mut samples {
            let start = Instant::now();
            let mut repeats = 0_u32;
            while start.elapsed() < Duration::from_millis(10) {
                run();
                repeats += 1;
            }
            *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(count);
        }
        samples.sort_by(f64::total_cmp);
        samples.into_iter().nth(3).unwrap_or_default()
    }

    fn measure_type<T: Float>(writer: &mut impl Write, kind: &str) -> io::Result<()> {
        // Synthetic coefficients are workload inputs, not reference results or species data.
        let low = [3.5, 5e-4, -2e-8, 3e-12, -4e-17, -1200.0, 4.0].map(T::from_f64);
        let high = [3.8, 4e-4, -1e-8, 2e-12, -3e-17, -1100.0, 4.2].map(T::from_f64);
        let species = Nasa7::new(
            T::from_f64(200.0),
            T::from_f64(1000.0),
            T::from_f64(6000.0),
            low,
            high,
        )
        .map_err(io::Error::other)?;
        for count in [64_u32, 1000, 100_000] {
            let input: Vec<T> = (0..count)
                .map(|i| T::from_f64(250.0 + f64::from(i % 5500)))
                .collect();
            let mut output = vec![Ok(T::from_f64(0.0)); input.len()];
            let mut reference = output.clone();
            for enthalpy in [false, true] {
                let scalar = |t| {
                    if enthalpy {
                        species.h_rt(t)
                    } else {
                        species.cp_r(t)
                    }
                };
                let batch = if enthalpy {
                    nasa7_h_rt_batch::<T>
                } else {
                    nasa7_cp_r_batch::<T>
                };
                let function = if enthalpy {
                    "nasa7_h_rt_batch"
                } else {
                    "nasa7_cp_r_batch"
                };
                for (t, out) in input.iter().zip(&mut reference) {
                    *out = scalar(*t);
                }
                let scalar_ns = median_ns(
                    || {
                        for (t, out) in black_box(&input).iter().zip(&mut output) {
                            *out = scalar(*t);
                        }
                        black_box(&output);
                    },
                    count,
                );
                let mut batch_ns = [0.0; 2];
                for (forced, time) in [true, false].into_iter().zip(&mut batch_ns) {
                    force_scalar_kernel(forced);
                    batch(black_box(&species), black_box(&input), &mut output)
                        .map_err(|error| io::Error::other(format!("{error:?}")))?;
                    for (actual, expected) in output.iter().zip(&reference) {
                        // Both supported float types convert exactly to f64.
                        assert_eq!(
                            actual.map(Float::to_f64).map(f64::to_bits),
                            expected.map(Float::to_f64).map(f64::to_bits)
                        );
                    }
                    *time = median_ns(
                        || {
                            let result = batch(black_box(&species), black_box(&input), &mut output);
                            black_box(result).ok();
                            black_box(&output);
                        },
                        count,
                    );
                }
                let [scalar_batch, simd_batch] = batch_ns;
                writeln!(
                    writer,
                    "| {function} | {kind} | {count} | {scalar_ns:.3} | {scalar_batch:.3} | {simd_batch:.3} |"
                )?;
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "explicit release benchmark; see docs/benchmarks.md"]
    fn measure() -> io::Result<()> {
        force_scalar_kernel(false);
        let kernel = batch_kernel();
        if kernel == "scalar" {
            return Err(io::Error::other(
                "no SIMD kernel available; cannot measure SIMD",
            ));
        }
        let mut writer = io::stdout().lock();
        writeln!(writer, "Kernel: {kernel}")?;
        measure_type::<f32>(&mut writer, "f32")?;
        measure_type::<f64>(&mut writer, "f64")?;
        Ok(())
    }
}
