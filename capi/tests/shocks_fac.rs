//! C reflected-shock reference replay and error checks.
use ricemath_combustion_capi::*;

macro_rules! replay {
    ($name:ident, $t:ty, $call:ident, $data:literal) => {
        #[test]
        fn $name() {
            for line in include_str!($data)
                .lines()
                .filter(|s| !s.starts_with('#'))
                .skip(1)
            {
                let c: Vec<_> = line.split('\t').collect();
                let gamma: $t = c[1].parse().unwrap();
                let mach: $t = c[2].parse().unwrap();
                let mut out = RmCombustionReflectedShock {
                    mach: 0.0,
                    p_ratio: 0.0,
                    rho_ratio: 0.0,
                    t_ratio: 0.0,
                };
                // SAFETY: writable output and optional null detail satisfy the ABI.
                assert_eq!(
                    unsafe { $call(gamma, mach, &raw mut out, core::ptr::null_mut()) },
                    0
                );
                for ((value, oracle), scale) in [out.mach, out.p_ratio, out.rho_ratio, out.t_ratio]
                    .into_iter()
                    .zip(c[3].split(','))
                    .zip(c[4].split(','))
                {
                    assert!(
                        (f64::from(value) - oracle.parse::<f64>().unwrap()).abs()
                            <= 32.0 * f64::from(<$t>::EPSILON) * scale.parse::<f64>().unwrap()
                    );
                }
            }
            let mut d = RmCombustionErrorDetail::default();
            // SAFETY: null output is checked before invalid scalar arguments.
            let code = unsafe { $call(0.0, 0.0, core::ptr::null_mut(), &raw mut d) };
            assert_eq!(code & 255, RM_COMBUSTION_NULL_POINTER);
            let mut out = RmCombustionReflectedShock {
                mach: -1.0,
                p_ratio: -1.0,
                rho_ratio: -1.0,
                t_ratio: -1.0,
            };
            // SAFETY: disjoint live local outputs.
            let code = unsafe { $call(1.4, 0.0, &raw mut out, &raw mut d) };
            assert_eq!(code & 255, RM_COMBUSTION_INVALID_INPUT);
            assert_eq!(out.mach, -1.0);
        }
    };
}
replay!(
    reference_f64,
    f64,
    rm_combustion_reflected_shock,
    "../../tests/data/reflected_shock.tsv"
);
replay!(
    reference_f32,
    f32,
    rm_combustion_reflected_shock_f32,
    "../../tests/data/reflected_shock_f32.tsv"
);

macro_rules! fac_replay {
    ($name:ident, $t:ty, $plain:ident, $opts:ident, $data:literal) => {
        #[test]
        fn $name() {
            use ricemath_combustion::{Nasa7, Thermo};
            unsafe extern "C" fn evaluate(ctx: *mut core::ffi::c_void, kind: i32, t: $t) -> $t {
                // SAFETY: the context points to a live species for this synchronous call.
                let sp = unsafe { &*ctx.cast::<Nasa7<$t>>() };
                match kind {
                    0 => sp.cp_r(t),
                    1 => sp.h_rt(t),
                    2 => sp.s_r(t),
                    _ => sp.g_rt(t),
                }
                .unwrap_or(<$t>::NAN)
            }
            let mut count = 0;
            for line in include_str!($data)
                .lines()
                .filter(|s| !s.starts_with('#'))
                .skip(1)
            {
                let c: Vec<_> = line.split('\t').collect();
                let coefs: Vec<[$t; 7]> = if c[1] == "0" {
                    vec![[3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]]
                } else {
                    vec![
                        [3.5, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0],
                        [4.0, 0.0002, 0.0, 0.0, 0.0, 1000.0, -3.0],
                    ]
                };
                let sp: Vec<_> = coefs
                    .into_iter()
                    .map(|a| Nasa7::new(100.0, 1000.0, 6000.0, a, a).unwrap())
                    .collect();
                let th: Vec<_> = sp
                    .iter()
                    .map(|s| RmCombustionThermo {
                        t_low: 100.0,
                        t_high: 6000.0,
                        eval: Some(evaluate),
                        ctx: core::ptr::from_ref(s).cast_mut().cast(),
                    })
                    .collect();
                let f = vec![1.0; sp.len()];
                let b = [1.0];
                let masses = vec![0.028; sp.len()];
                let system = RmCombustionSystem {
                    thermo: th.as_ptr(),
                    thermo_len: th.len(),
                    formula: f.as_ptr(),
                    formula_len: f.len(),
                    b: b.as_ptr(),
                    b_len: b.len(),
                };
                let (area, h, pi, pe): ($t, $t, $t, $t) = (
                    c[2].parse().unwrap(),
                    c[3].parse().unwrap(),
                    c[4].parse().unwrap(),
                    c[5].parse().unwrap(),
                );
                let rtol: f64 = c[8].parse().unwrap();
                let mut first = None;
                for explicit in [false, true] {
                    let (mut ni, mut nc, mut ne) = (
                        vec![0.0; sp.len()],
                        vec![0.0; sp.len()],
                        vec![0.0; sp.len()],
                    );
                    let mut work =
                        vec![0.0; ricemath_combustion::equilibrium_work_len(1, sp.len())];
                    let mut out =
                        core::mem::MaybeUninit::<RmCombustionFiniteAreaRocket<$t>>::uninit();
                    let mut detail = RmCombustionErrorDetail::default();
                    // SAFETY: all pointers are live, aligned, sized and disjoint; callbacks cannot unwind.
                    let code = unsafe {
                        if explicit {
                            $opts(
                                system,
                                masses.as_ptr(),
                                masses.len(),
                                h,
                                pi,
                                pe,
                                area,
                                RmCombustionOptions {
                                    tol: (<$t>::EPSILON).sqrt(),
                                    max_iter: 200,
                                },
                                ni.as_mut_ptr(),
                                ni.len(),
                                nc.as_mut_ptr(),
                                nc.len(),
                                ne.as_mut_ptr(),
                                ne.len(),
                                work.as_mut_ptr(),
                                work.len(),
                                out.as_mut_ptr(),
                                &raw mut detail,
                            )
                        } else {
                            $plain(
                                system,
                                masses.as_ptr(),
                                masses.len(),
                                h,
                                pi,
                                pe,
                                area,
                                ni.as_mut_ptr(),
                                ni.len(),
                                nc.as_mut_ptr(),
                                nc.len(),
                                ne.as_mut_ptr(),
                                ne.len(),
                                work.as_mut_ptr(),
                                work.len(),
                                out.as_mut_ptr(),
                                &raw mut detail,
                            )
                        }
                    };
                    assert_eq!(code, 0, "{detail:?}");
                    // SAFETY: successful export initialized the entire result.
                    let r = unsafe { out.assume_init() };
                    let mut actual = vec![
                        r.injector.t,
                        r.injector.p_ratio,
                        r.injector.velocity,
                        r.injector.n_total,
                        r.combustor.t,
                        r.combustor.p_ratio,
                        r.combustor.velocity,
                        r.combustor.n_total,
                        r.p_inf_ratio,
                        r.rocket.t_chamber,
                        r.rocket.t_throat,
                        r.rocket.pt_pc,
                        r.rocket.t_exit,
                        r.rocket.velocity_exit,
                        r.rocket.area_ratio,
                        r.rocket.cstar,
                        r.rocket.cf,
                        r.rocket.isp_vacuum,
                    ];
                    actual.extend([&ni, &nc, &ne].map(|n| n.get(1).copied().unwrap_or(0.0)));
                    for (value, oracle) in actual.iter().zip(c[6].split(',')) {
                        let oracle: f64 = oracle.parse().unwrap();
                        assert!((f64::from(*value) - oracle).abs() <= rtol * oracle.abs().max(1.0));
                    }
                    let bits: Vec<_> = actual.iter().map(|v| v.to_bits()).collect();
                    if let Some(want) = &first {
                        assert_eq!(&bits, want);
                    } else {
                        first = Some(bits);
                    }
                    // SAFETY: buffers still satisfy the ABI; invalid area exercises the core check.
                    let code = unsafe {
                        $plain(
                            system,
                            masses.as_ptr(),
                            masses.len(),
                            h,
                            pi,
                            pe,
                            0.0,
                            ni.as_mut_ptr(),
                            ni.len(),
                            nc.as_mut_ptr(),
                            nc.len(),
                            ne.as_mut_ptr(),
                            ne.len(),
                            work.as_mut_ptr(),
                            work.len(),
                            out.as_mut_ptr(),
                            &raw mut detail,
                        )
                    };
                    assert_eq!(code & 255, RM_COMBUSTION_INVALID_INPUT);
                }
                count += 1;
            }
            assert_eq!(count, 20);
        }
    };
}
fac_replay!(
    fac_f64,
    f64,
    rm_combustion_rocket_finite_area,
    rm_combustion_rocket_finite_area_with_options,
    "../../tests/data/rocket_finite_area.tsv"
);
fac_replay!(
    fac_f32,
    f32,
    rm_combustion_rocket_finite_area_f32,
    rm_combustion_rocket_finite_area_with_options_f32,
    "../../tests/data/rocket_finite_area_f32.tsv"
);
