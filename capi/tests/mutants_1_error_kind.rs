//! C-visible error names, packed codes, range boundaries and unchanged error outputs.
use core::ffi::CStr;
use ricemath_combustion::{Error, Nasa7};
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

fn check_detail(detail: &capi::RmCombustionErrorDetail, code: i32, reason: &str) {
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
            let coefficients: [$t; 7] = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let species = [Nasa7::new(200.0, 500.0, 1000.0, coefficients, coefficients).unwrap()];
            let thermo = [capi::RmCombustionThermo {
                ctx: core::ptr::null_mut(),
                t_low: 200.0,
                t_high: 1000.0,
                eval: Some(eval),
            }];
            let n: [$t; 1] = [2.0];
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
                let before: $t = -17.0;
                let mut out = before;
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
                            _ => (0, "unexpected core error"),
                        };
                        assert_eq!(code, expected_code);
                        assert_eq!(capi::rm_combustion_error_kind(code), expected_code & 255);
                        check_detail(&detail, code, reason);
                        assert_eq!(out.to_bits(), before.to_bits());
                    }
                }
            }
        }
    };
}
boundary_tests!(callback_boundaries_f64, f64, rm_combustion_mixture_cp_r);
boundary_tests!(callback_boundaries_f32, f32, rm_combustion_mixture_cp_r_f32);

macro_rules! other_kind_tests {
    ($name:ident, $t:ty, $solve:ident, $temperature:ident) => {
        #[test]
        fn $name() {
            // Given a singular matrix and an unreachable enthalpy, when C calls fail,
            // then Singular is 5 and NoSolution is 3, with unchanged outputs.
            unsafe extern "C" fn eval(_: *mut core::ffi::c_void, _: i32, _: $t) -> $t {
                3.5
            }
            let mut matrix: [$t; 4] = [0.0; 4];
            let mut rhs: [$t; 2] = [1.0, 2.0];
            let mut detail = capi::RmCombustionErrorDetail::default();
            // SAFETY: live aligned buffers of the stated lengths and a writable detail.
            let code = unsafe {
                capi::$solve(
                    2,
                    matrix.as_mut_ptr(),
                    4,
                    rhs.as_mut_ptr(),
                    2,
                    &raw mut detail,
                )
            };
            assert_eq!(code, 5);
            assert_eq!(capi::rm_combustion_error_kind(code), 5);
            assert_eq!(detail.code, 5);
            assert_eq!(rhs, [1.0, 2.0]);
            // SAFETY: the exported helper returns a static nul-terminated string.
            let kind = unsafe { CStr::from_ptr(capi::rm_combustion_error_kind_name(code)) };
            assert_eq!(kind, c"singular");

            let thermo = [capi::RmCombustionThermo {
                ctx: core::ptr::null_mut(),
                t_low: 200.0,
                t_high: 1000.0,
                eval: Some(eval),
            }];
            let n: [$t; 1] = [2.0];
            let before: $t = -17.0;
            let mut out = before;
            let mut detail = capi::RmCombustionErrorDetail::default();
            // SAFETY: live aligned input slices and disjoint writable outputs.
            let code = unsafe {
                capi::$temperature(
                    thermo.as_ptr(),
                    1,
                    n.as_ptr(),
                    1,
                    <$t>::MAX,
                    &raw mut out,
                    &raw mut detail,
                )
            };
            assert_eq!(code, 3);
            assert_eq!(detail.code, 3);
            assert_eq!(out.to_bits(), before.to_bits());
            // SAFETY: the exported helper returns a static nul-terminated string.
            let kind = unsafe { CStr::from_ptr(capi::rm_combustion_error_kind_name(code)) };
            assert_eq!(kind, c"no_solution");
        }
    };
}
other_kind_tests!(
    singular_and_no_solution_f64,
    f64,
    rm_combustion_solve_dense,
    rm_combustion_temperature_from_enthalpy
);
other_kind_tests!(
    singular_and_no_solution_f32,
    f32,
    rm_combustion_solve_dense_f32,
    rm_combustion_temperature_from_enthalpy_f32
);

#[test]
fn no_convergence_and_argument_position_encoding() {
    // Given each core variant and a parameter list, when it is encoded, then the kind is
    // the low byte and the 1-based argument position of the first match is above it.
    let params: &[&[&str]] = &[&["a"], &["b", "t"]];
    let cases = [
        (
            Error::InvalidInput {
                name: "t",
                reason: "r",
            },
            2 * 256 + 1,
        ),
        (
            Error::InvalidInput {
                name: "zz",
                reason: "r",
            },
            1,
        ),
        (Error::OutOfRange { name: "b" }, 2 * 256 + 2),
        (Error::NoSolution { reason: "r" }, 3),
        (Error::NoConvergence { iterations: 200 }, 4),
        (Error::Singular, 5),
    ];
    for (error, code) in cases {
        assert_eq!(capi::error_code(&error, params), code);
        assert_eq!(capi::fault_of(&error, params).detail().code, code);
    }
    let detail = capi::fault_of(&Error::NoConvergence { iterations: 200 }, params).detail();
    assert_eq!(detail.set, capi::RM_COMBUSTION_DETAIL_INDEX);
    assert_eq!(detail.index, 200);
}

macro_rules! convergence_tests {
    ($name:ident, $t:ty, $call:ident) => {
        #[test]
        fn $name() {
            // Given a balanced one-species warm start, when only one iteration is allowed,
            // then the C ABI returns NoConvergence without an argument position.
            unsafe extern "C" fn eval(_: *mut core::ffi::c_void, _: i32, _: $t) -> $t {
                3.5
            }
            let thermo = [capi::RmCombustionThermo {
                ctx: core::ptr::null_mut(),
                t_low: 200.0,
                t_high: 1000.0,
                eval: Some(eval),
            }];
            let formula: [$t; 1] = [2.0];
            let totals: [$t; 1] = [2.0];
            let system = capi::RmCombustionSystem {
                thermo: thermo.as_ptr(),
                thermo_len: 1,
                formula: formula.as_ptr(),
                formula_len: 1,
                b: totals.as_ptr(),
                b_len: 1,
            };
            let mut n: [$t; 1] = [1.0];
            let mut work: [$t; 8] = [0.0; 8];
            let before = capi::RmCombustionEquilibrium {
                t: -17.0,
                n_total: -19.0,
                iterations: 23,
            };
            let mut out = before;
            let mut detail = capi::RmCombustionErrorDetail::default();
            let options = ricemath_combustion::Options::<$t>::default();
            // SAFETY: all descriptors and disjoint buffers live through the call.
            let code = unsafe {
                capi::$call(
                    system,
                    500.0,
                    1.0,
                    capi::RmCombustionOptions {
                        tol: options.tol,
                        max_iter: 1,
                    },
                    n.as_mut_ptr(),
                    n.len(),
                    work.as_mut_ptr(),
                    work.len(),
                    &raw mut out,
                    &raw mut detail,
                )
            };
            assert_eq!(code, 4);
            assert_eq!(code >> 8, 0);
            assert_eq!(capi::rm_combustion_error_kind(code), 4);
            assert_eq!(detail.code, code);
            assert_eq!(detail.set, capi::RM_COMBUSTION_DETAIL_INDEX);
            assert_eq!(detail.index, 1);
            assert!(detail.field.iter().all(|byte| *byte == 0));
            assert_eq!(out, before);
        }
    };
}
convergence_tests!(no_convergence_f64, f64, rm_combustion_equilibrium_tp);
convergence_tests!(no_convergence_f32, f32, rm_combustion_equilibrium_tp_f32);
