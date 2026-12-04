//! C-visible error names, packed codes, range boundaries and unchanged error outputs.
use core::ffi::CStr;
use ricemath_combustion::{Error, Nasa7, Thermo};
use ricemath_combustion_capi as capi;

#[test]
fn every_kind_has_its_exact_exported_name() {
    // Given every defined kind and unknown bytes, when packed codes are decoded,
    // then both exported helpers preserve the low byte and its exact name.
    let names = [
        c"ok",
        c"invalid_input",
        c"out_of_range",
        c"no_solution",
        c"no_convergence",
        c"singular",
        c"null_pointer",
        c"panic",
        c"unknown_error",
    ];
    for (kind, name) in (0_i32..).zip(names) {
        for position in [0, 256, 1536, 0x7fff_ff00, -256] {
            let code = position | kind;
            assert_eq!(capi::rm_combustion_error_kind(code), kind);
            // SAFETY: the exported helper returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(capi::rm_combustion_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
    for code in [9, 255, 265, -1] {
        assert_eq!(capi::rm_combustion_error_kind(code), code & 255);
        // SAFETY: the exported helper returns a static nul-terminated string.
        let actual = unsafe { CStr::from_ptr(capi::rm_combustion_error_kind_name(code)) };
        assert_eq!(actual, c"unknown");
    }
}

macro_rules! boundary_tests {
    ($name:ident, $t:ty, $call:ident) => {
        #[test]
        fn $name() {
            // Given inclusive species bounds, when temperatures straddle them,
            // then C matches the core result and reports exact positioned errors.
            unsafe extern "C" fn eval(_: *mut core::ffi::c_void, _: i32, _: $t) -> $t {
                3.5
            }
            let coefficients = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let species =
                [Nasa7::new(200.0 as $t, 500.0, 1000.0, coefficients, coefficients).unwrap()];
            let thermo = [capi::RmCombustionThermo {
                ctx: core::ptr::null_mut(),
                t_low: 200.0,
                t_high: 1000.0,
                eval: Some(eval),
            }];
            let n = [2.0 as $t];
            for t in [
                199.0,
                200.0,
                500.0,
                1000.0,
                1001.0,
                0.0,
                -1.0,
                <$t>::INFINITY,
                <$t>::NAN,
            ] {
                let expected = ricemath_combustion::mixture_cp_r(&species, &n, t);
                let mut out: $t = -17.0;
                let mut detail = capi::RmCombustionErrorDetail::default();
                // SAFETY: live aligned input slices and disjoint writable outputs.
                let code = unsafe {
                    capi::$call(
                        thermo.as_ptr(),
                        1,
                        n.as_ptr(),
                        1,
                        t,
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                match expected {
                    Ok(value) => {
                        assert_eq!(code, 0);
                        assert_eq!(out.to_bits(), value.to_bits());
                        assert_eq!(detail, capi::RmCombustionErrorDetail::default());
                    }
                    Err(error) => {
                        let (expected_code, reason) = match error {
                            Error::OutOfRange { .. } => {
                                (1282, "is outside the temperature range of the species data")
                            }
                            Error::InvalidInput { reason, .. } => (1281, reason),
                            other => panic!("unexpected core error: {other:?}"),
                        };
                        assert_eq!(code, expected_code);
                        assert_eq!(capi::rm_combustion_error_kind(code), expected_code & 255);
                        assert_eq!(detail.code, code);
                        assert_eq!(detail.set, 0);
                        assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                        assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
                        assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
                        assert!(
                            detail.field.iter().map(|c| c.to_ne_bytes()[0]).eq(b"t\0"
                                .iter()
                                .copied()
                                .chain(core::iter::repeat(0))
                                .take(32))
                        );
                        let mut expected_reason = [0_u8; 128];
                        for (slot, byte) in expected_reason.iter_mut().zip(reason.bytes()) {
                            *slot = byte;
                        }
                        assert!(
                            detail
                                .reason
                                .iter()
                                .map(|c| c.to_ne_bytes()[0])
                                .eq(expected_reason)
                        );
                        assert_eq!(out.to_bits(), (-17.0 as $t).to_bits());
                    }
                }
            }
            assert_eq!(species[0].t_range(), (200.0, 1000.0));
        }
    };
}
boundary_tests!(callback_boundaries_f64, f64, rm_combustion_mixture_cp_r);
boundary_tests!(callback_boundaries_f32, f32, rm_combustion_mixture_cp_r_f32);
