//! Tests of the batch API: each lane has the bits or the error of the scalar function.

mod common;

use common::Case;
use ricemath_combustion::batch::{BatchError, batch_kernel, nasa7_cp_r_batch, nasa7_h_rt_batch};
use ricemath_combustion::{Error, Float, Nasa7, Thermo};

/// Lane counts that cross the chunk size of 64.
const COUNTS: [usize; 6] = [0, 1, 63, 64, 65, 200];

/// A batch function of the species form.
type Batch<T> = fn(&Nasa7<T>, &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

/// Checks one batch function against the scalar one for the inputs `t`.
fn check<T: Float>(
    sp: &Nasa7<T>,
    t: &[T],
    batch: Batch<T>,
    scalar: fn(&Nasa7<T>, T) -> Result<T, Error>,
) {
    let mut out = vec![Ok(T::ZERO); t.len()];
    batch(sp, t, &mut out).unwrap();
    for (x, y) in t.iter().zip(&out) {
        match (scalar(sp, *x), y) {
            (Ok(a), Ok(b)) => assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits()),
            (a, b) => assert_eq!(a, *b),
        }
    }
}

/// One fixture row: the temperature of the row in lanes with a NaN, an infinity and a bad
/// input in single lanes, for every lane count.
fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp: Nasa7<T> = common::nasa7(common::raw(c.text("species")));
    let t = c.num::<T>("t");
    for n in COUNTS {
        let mut ts = vec![t; n];
        for (i, bad) in [(0, T::NAN), (1, (T::ONE / T::ZERO)), (2, -T::ONE)] {
            if let Some(x) = ts.get_mut(i) {
                *x = bad;
            }
        }
        check(&sp, &ts, nasa7_cp_r_batch, Thermo::cp_r);
        check(&sp, &ts, nasa7_h_rt_batch, Thermo::h_rt);
    }
    let v = if c.function == "nasa7_cp_r" {
        sp.cp_r(t)?
    } else {
        sp.h_rt(t)?
    };
    Ok(vec![("value".to_string(), v)])
}

#[test]
fn lanes_equal_scalar_f64() {
    let _g = KERNEL_LOCK.lock().unwrap();
    for f in ["nasa7_cp_r", "nasa7_h_rt"] {
        assert_eq!(common::replay::<f64, _>(f, row).rows, 76);
    }
}

#[test]
fn lanes_equal_scalar_f32() {
    let _g = KERNEL_LOCK.lock().unwrap();
    for f in ["nasa7_cp_r", "nasa7_h_rt"] {
        assert_eq!(common::replay::<f32, _>(f, row).rows, 76);
    }
}

#[test]
fn length_errors_write_nothing() {
    let sp: Nasa7<f64> = common::nasa7(common::raw("X2"));
    let t = [300.0, 400.0, 500.0];
    for out_len in [0, 2, 4] {
        let mut out = vec![Err(Error::NoSolution { reason: "x" }); out_len];
        let e = nasa7_cp_r_batch(&sp, &t, &mut out).unwrap_err();
        assert_eq!(
            e,
            BatchError::LengthMismatch {
                input: 3,
                output: out_len
            }
        );
        assert!(
            out.iter()
                .all(|r| *r == Err(Error::NoSolution { reason: "x" }))
        );
        assert!(nasa7_h_rt_batch(&sp, &t, &mut out).is_err());
    }
}

/// The name that `batch_kernel` must return on this machine with this build.
fn expected_kernel() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        return "avx2";
    }
    if cfg!(all(
        feature = "simd",
        feature = "std",
        target_arch = "aarch64"
    )) {
        return "neon";
    }
    "scalar"
}

/// Serializes the tests that read the kernel name or change the force switch.
static KERNEL_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn kernel_name() {
    let _g = KERNEL_LOCK.lock().unwrap();
    assert_eq!(batch_kernel(), expected_kernel());
}

/// With the forced scalar kernel, the same cases pass and the name is "scalar".
#[cfg(feature = "simd")]
#[test]
fn forced_scalar_kernel_passes() {
    let _g = KERNEL_LOCK.lock().unwrap();
    ricemath_combustion::batch::force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    for f in ["nasa7_cp_r", "nasa7_h_rt"] {
        assert_eq!(common::replay::<f64, _>(f, row).rows, 76);
        assert_eq!(common::replay::<f32, _>(f, row).rows, 76);
    }
    ricemath_combustion::batch::force_scalar_kernel(false);
}
