//! Dependency-free timing of the plain scalar calls. See docs/benchmarks.md, section "Plain calls".

use core::hint::black_box;
use ricemath_combustion::falloff::falloff_rate_troe;
use ricemath_combustion::reaction::arrhenius_rate;
use ricemath_combustion::rocket_gamma::characteristic_velocity;
use std::io::{self, Write};
use std::time::Instant;

/// Median of seven samples, in ns per call. Each sample repeats the call for at least 10 ms.
fn median_ns(mut call: impl FnMut() -> f64) -> f64 {
    let mut samples = [0.0_f64; 7];
    for slot in &mut samples {
        let mut count = 1000_u32;
        loop {
            let start = Instant::now();
            let mut acc = 0.0;
            for _ in 0..count {
                acc += call();
            }
            black_box(acc);
            let elapsed = start.elapsed();
            if elapsed.as_millis() >= 10 {
                *slot = elapsed.as_secs_f64() * 1e9 / f64::from(count);
                break;
            }
            count = count.saturating_mul(2);
        }
    }
    samples.sort_by(f64::total_cmp);
    samples.get(3).copied().unwrap_or(0.0)
}

#[test]
fn benchmark_document_names_the_plain_calls() -> Result<(), io::Error> {
    // Given docs/benchmarks.md, when read, then it has the plain-call command and one row per function.
    let doc = std::fs::read_to_string("docs/benchmarks.md")?;
    assert!(doc.contains("## Plain calls"));
    assert!(doc.contains("--bench plain_calls measure -- --ignored --nocapture"));
    for name in [
        "arrhenius_rate",
        "falloff_rate_troe",
        "characteristic_velocity",
    ] {
        assert!(doc.contains(&format!("| {name} |")), "{name}");
    }
    Ok(())
}

#[test]
#[ignore = "timing run; start it by hand"]
fn measure() -> Result<(), io::Error> {
    let mut out = io::stdout().lock();
    let rows = [
        (
            "arrhenius_rate",
            median_ns(|| {
                arrhenius_rate(
                    black_box(1.5e3_f64),
                    black_box(0.5),
                    black_box(5000.0),
                    black_box(1000.0),
                )
                .unwrap_or(0.0)
            }),
        ),
        (
            "falloff_rate_troe",
            median_ns(|| {
                falloff_rate_troe(
                    black_box(1.5e3_f64),
                    black_box(2.0e6),
                    black_box(40.0),
                    black_box(1000.0),
                    black_box([0.6, 100.0, 2000.0]),
                    None,
                )
                .unwrap_or(0.0)
            }),
        ),
        (
            "characteristic_velocity",
            median_ns(|| {
                characteristic_velocity(black_box(1.2_f64), black_box(287.0), black_box(3200.0))
                    .unwrap_or(0.0)
            }),
        ),
    ];
    for (name, ns) in rows {
        writeln!(out, "| {name} | f64 | {ns:.1} |")?;
    }
    Ok(())
}
