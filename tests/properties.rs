//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_combustion::falloff::falloff_rate_lindemann;
use ricemath_combustion::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Three species with constant `cp` and different enthalpy and entropy constants.
fn species() -> [Nasa7<f64>; 3] {
    let make = |cp: f64, h: f64, s: f64| {
        let c = [cp, 0.0, 0.0, 0.0, 0.0, h, s];
        Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap()
    };
    [
        make(3.5, -1000.0, 5.0),
        make(2.5, 20000.0, 3.0),
        make(4.5, -8000.0, 6.0),
    ]
}

#[test]
fn temperature_is_the_inverse_of_enthalpy() {
    let thermo = species();
    law(
        21,
        [(0.1, 3.0), (0.1, 3.0), (0.1, 3.0), (300.0, 3000.0)],
        |[a, b, c, t]| {
            let n = [a, b, c];
            let h = mixture_h_r(&thermo, &n, t).unwrap();
            let got = temperature_from_enthalpy(&thermo, &n, h).unwrap();
            close("temperature", got, t, 1e-8);
        },
    );
}

#[test]
fn heat_capacity_and_enthalpy_scale_with_the_moles() {
    let thermo = species();
    law(
        22,
        [
            (0.1, 3.0),
            (0.1, 3.0),
            (0.1, 3.0),
            (300.0, 3000.0),
            (0.5, 8.0),
        ],
        |[a, b, c, t, k]| {
            let n = [a, b, c];
            let scaled = [k * a, k * b, k * c];
            close(
                "cp",
                mixture_cp_r(&thermo, &scaled, t).unwrap(),
                k * mixture_cp_r(&thermo, &n, t).unwrap(),
                1e-12,
            );
            close(
                "h",
                mixture_h_r(&thermo, &scaled, t).unwrap(),
                k * mixture_h_r(&thermo, &n, t).unwrap(),
                1e-9,
            );
        },
    );
}

#[test]
fn dense_solution_has_a_small_residual() {
    law(
        23,
        [
            (-1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, 1.0),
        ],
        |[p, q, r, x, y, z]| {
            // A diagonally dominant matrix is never singular.
            let a = [4.0 + p, q, r, q, 4.0 + r, p, r, p, 4.0 + q];
            let want = [x, y, z];
            let mut b = [0.0; 3];
            for i in 0..3 {
                b[i] = (0..3).map(|j| a[3 * i + j] * want[j]).sum();
            }
            let mut m = a;
            solve_dense(3, &mut m, &mut b).unwrap();
            for i in 0..3 {
                assert!(
                    (b[i] - want[i]).abs() <= 1e-12,
                    "x[{i}]: {:e}, not {:e}",
                    b[i],
                    want[i]
                );
            }
        },
    );
}

#[test]
fn lindemann_rate_stays_below_both_limits() {
    law(
        24,
        [(1.0e-3, 1.0e3), (1.0e-3, 1.0e3), (1.0e-3, 1.0e3)],
        |[k0, kinf, m]| {
            let k = falloff_rate_lindemann(k0, kinf, m).unwrap();
            assert!(k > 0.0, "rate {k:e} is not positive");
            assert!(k <= kinf * (1.0 + 1e-12), "rate {k:e} above k_inf {kinf:e}");
            assert!(k <= k0 * m * (1.0 + 1e-12), "rate {k:e} above k0 m");
        },
    );
}
