//! Given the falloff fixture rows, the C exports return the Rust core bits (f64 and f32).
#![expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "a malformed fixture row must fail the test"
)]
use ricemath_combustion::falloff;
use ricemath_combustion_capi::*;

trait Cast {
    fn cast(x: f64) -> Self;
}
impl Cast for f64 {
    fn cast(x: f64) -> Self {
        x
    }
}
impl Cast for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "fixture values are rounded to single precision on purpose"
    )]
    fn cast(x: f64) -> Self {
        x as f32
    }
}

/// Row layout: name (ends in the kind), k0, kinf, m, t, then the parameter list.
/// Gives the kind (0 Lindemann, 1 Troe, 2 SRI) and the numbers in that order.
fn rows() -> Vec<(u8, Vec<f64>)> {
    include_str!("../../tests/data/falloff.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("name"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let kind = if c[0].ends_with("lindemann") {
                0
            } else if c[0].ends_with("troe") {
                1
            } else {
                2
            };
            let mut v: Vec<f64> = c[1..5].iter().map(|x| x.parse().unwrap()).collect();
            if c[5] != "-" {
                v.extend(c[5].split(',').map(|x| x.parse::<f64>().unwrap()));
            }
            (kind, v)
        })
        .collect()
}

macro_rules! agree {
    ($m:ident, $t:ty, $lin:ident, $troe:ident, $sri:ident) => {
        #[test]
        fn $m() {
            let rows = rows();
            assert!(rows.len() >= 10);
            for (kind, row) in rows {
                let v: Vec<$t> = row.iter().map(|x| Cast::cast(*x)).collect();
                let (mut out, mut d) = (<$t>::default(), RmCombustionErrorDetail::default());
                let (code, want) = match kind {
                    0 => (
                        // SAFETY: both pointers come from live, distinct locals.
                        unsafe { $lin(v[0], v[1], v[2], &raw mut out, &raw mut d) },
                        falloff::falloff_rate_lindemann(v[0], v[1], v[2]),
                    ),
                    1 => {
                        let t2 = v.get(7).copied();
                        // SAFETY: both pointers come from live, distinct locals.
                        let code = unsafe {
                            $troe(
                                v[0],
                                v[1],
                                v[2],
                                v[3],
                                v[4],
                                v[5],
                                v[6],
                                t2.unwrap_or(0.0),
                                i32::from(t2.is_some()),
                                &raw mut out,
                                &raw mut d,
                            )
                        };
                        let want = falloff::falloff_rate_troe(
                            v[0],
                            v[1],
                            v[2],
                            v[3],
                            [v[4], v[5], v[6]],
                            t2,
                        );
                        (code, want)
                    }
                    _ => {
                        // SAFETY: both pointers come from live, distinct locals.
                        let code = unsafe {
                            $sri(
                                v[0],
                                v[1],
                                v[2],
                                v[3],
                                v[4],
                                v[5],
                                v[6],
                                v[7],
                                v[8],
                                &raw mut out,
                                &raw mut d,
                            )
                        };
                        let want = falloff::falloff_rate_sri(
                            v[0],
                            v[1],
                            v[2],
                            v[3],
                            [v[4], v[5], v[6], v[7], v[8]],
                        );
                        (code, want)
                    }
                };
                assert_eq!(code, 0);
                assert_eq!(out.to_bits(), want.unwrap().to_bits());
            }
        }
    };
}
agree!(
    f64_bits,
    f64,
    rm_combustion_falloff_rate_lindemann,
    rm_combustion_falloff_rate_troe,
    rm_combustion_falloff_rate_sri
);
agree!(
    f32_bits,
    f32,
    rm_combustion_falloff_rate_lindemann_f32,
    rm_combustion_falloff_rate_troe_f32,
    rm_combustion_falloff_rate_sri_f32
);

#[test]
fn bad_input_gives_error_codes() {
    let (mut out, mut d) = (0.0, RmCombustionErrorDetail::default());
    // SAFETY: both pointers come from live, distinct locals.
    let code =
        unsafe { rm_combustion_falloff_rate_lindemann(-1.0, 1.0, 1.0, &raw mut out, &raw mut d) };
    assert_eq!(code & 255, 1);
    // SAFETY: both pointers come from live, distinct locals.
    let code = unsafe {
        rm_combustion_falloff_rate_troe(
            1.0,
            1.0,
            1.0,
            1000.0,
            0.6,
            100.0,
            2000.0,
            0.0,
            2,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_ne!(code, 0);
    // SAFETY: the null output is the case under test; the export checks it before use.
    let code = unsafe {
        rm_combustion_falloff_rate_sri(
            1.0,
            1.0,
            1.0,
            1000.0,
            0.5,
            100.0,
            1000.0,
            1.0,
            0.0,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_ne!(code, 0);
}
