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
