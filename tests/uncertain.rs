//! Tests of the uncertain forms (`_u` and `_propagate`) of the functions of `falloff`, `flame`,
//! `reaction`, `reflected_shock` and `rocket_gamma`.

use ricemath_combustion::falloff::*;
use ricemath_combustion::flame::*;
use ricemath_combustion::reaction::*;
use ricemath_combustion::reflected_shock::*;
use ricemath_combustion::rocket_gamma::*;
use ricemath_combustion::uncertain::{Measured, UncertainError, WarningKind};
use core::error::Error;

type R = Result<(), Box<dyn Error>>;
type Rows = Vec<(f64, Vec<f64>)>;

fn ex(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

fn me(v: f64, s: f64) -> Result<Measured<f64>, UncertainError> {
    Measured::new(v, s)
}

fn arr<const N: usize>(x: &[f64]) -> Result<[f64; N], Box<dyn Error>> {
    Ok(x.try_into()?)
}

/// The value and the full gradient of each output, by function name.
fn replay(name: &str, flag: &str, x: &[f64]) -> Result<Rows, Box<dyn Error>> {
    fn one<const N: usize>(
        p: Result<ricemath_combustion::uncertain::Propagated<f64, N>, UncertainError>,
    ) -> Result<Rows, Box<dyn Error>> {
        let p = p?;
        Ok(vec![(p.output.value, p.gradient.to_vec())])
    }
    fn many<const N: usize, const M: usize>(
        p: Result<[ricemath_combustion::uncertain::PropagatedField<f64, N>; M], UncertainError>,
    ) -> Result<Rows, Box<dyn Error>> {
        let mut out = Vec::new();
        for f in p? {
            let f = f?;
            out.push((f.output.value, f.gradient.to_vec()));
        }
        Ok(out)
    }
    match name {
        "arrhenius_rate" => one(arrhenius_rate_propagate(arr::<4>(x)?, [0.0; 4], None)),
        "reverse_rate_constant" => one(reverse_rate_constant_propagate(
            arr::<2>(x)?,
            [0.0; 2],
            None,
        )),
        "falloff_rate_lindemann" => one(falloff_rate_lindemann_propagate(
            arr::<3>(x)?,
            [0.0; 3],
            None,
        )),
        "cj_detonation" => many(cj_detonation_propagate(arr::<2>(x)?, [0.0; 2], None)),
        "reflected_shock" => many(reflected_shock_propagate(arr::<2>(x)?, [0.0; 2], None)),
        "characteristic_velocity" => one(characteristic_velocity_propagate(
            arr::<3>(x)?,
            [0.0; 3],
            None,
        )),
        "thrust_coefficient" => one(thrust_coefficient_propagate(arr::<4>(x)?, [0.0; 4], None)),
        "exhaust_velocity" => one(exhaust_velocity_propagate(arr::<4>(x)?, [0.0; 4], None)),
        "area_ratio_from_mach" => one(area_ratio_from_mach_propagate(arr::<2>(x)?, [0.0; 2], None)),
        "pressure_ratio_from_mach" => one(pressure_ratio_from_mach_propagate(
            arr::<2>(x)?,
            [0.0; 2],
            None,
        )),
        "mach_from_area_ratio" => one(mach_from_area_ratio_propagate(
            arr::<2>(x)?,
            [0.0; 2],
            flag == "supersonic",
            None,
        )),
        "normal_shock" => many(normal_shock_propagate(arr::<2>(x)?, [0.0; 2], None)),
        "mach_from_shock_pressure_ratio" => one(mach_from_shock_pressure_ratio_propagate(
            arr::<2>(x)?,
            [0.0; 2],
            None,
        )),
        _ => Err(format!("unknown function {name}").into()),
    }
}

#[test]
fn derivatives_agree_with_the_mpmath_reference() -> R {
    // Given each function in scope, when tests/data/uncertain_reference.tsv is replayed, then
    // each value and derivative agrees with the 50-digit value at relative tolerance 1e-9
    // (scaled by the largest derivative of the row for a derivative that is nearly 0).
    let text = std::fs::read_to_string("tests/data/uncertain_reference.tsv")?;
    let mut rows = 0;
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [name, _point, flag, inputs, k, value, grad] = f[..] else {
            return Err(format!("bad row: {line}").into());
        };
        let x = inputs
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<f64>, _>>()?;
        let want_v: f64 = value.parse()?;
        let want_g = grad
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<f64>, _>>()?;
        let outs = replay(name, flag, &x)?;
        let (got_v, got_g) = outs.get(k.parse::<usize>()?).ok_or("no output")?;
        assert!(
            (got_v - want_v).abs() <= 1e-9 * want_v.abs(),
            "{name} value {got_v} {want_v}"
        );
        let scale = want_g.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        for (g, w) in got_g.iter().zip(&want_g) {
            assert!(
                (g - w).abs() <= 1e-9 * w.abs().max(1e-3 * scale),
                "{name} {k}: {g} vs {w}"
            );
        }
        rows += 1;
    }
    assert!(rows >= 40);
    Ok(())
}

#[test]
#[expect(clippy::too_many_lines, reason = "one scenario checks every function in turn")]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero() -> R {
    // Given a test point, when the _u function runs, then the value bits equal the plain result
    // and std_dev 0 for all inputs gives std_dev 0.
    let a = arrhenius_rate_u(ex(1e10), ex(0.5), ex(8000.0), ex(1000.0))?;
    assert_eq!(
        a.value.to_bits(),
        arrhenius_rate(1e10_f64, 0.5, 8000.0, 1000.0)?.to_bits()
    );
    assert_eq!(a.std_dev.to_bits(), 0.0_f64.to_bits());
    let a = arrhenius_rate_u(me(1e10, 1e9)?, ex(0.5), ex(8000.0), me(1000.0, 5.0)?)?;
    assert_eq!(
        a.value.to_bits(),
        arrhenius_rate(1e10_f64, 0.5, 8000.0, 1000.0)?.to_bits()
    );
    assert!(a.std_dev > 0.0 && a.warning.is_none());
    let s = normal_shock_u(me(1.4, 0.01)?, me(2.0, 0.05)?)?;
    let plain = normal_shock(1.4_f64, 2.0)?;
    for (f, p) in [
        s.mach_downstream,
        s.pressure_ratio,
        s.density_ratio,
        s.temperature_ratio,
        s.stagnation_pressure_ratio,
    ]
    .into_iter()
    .zip(plain)
    {
        assert_eq!(f?.value.to_bits(), p.to_bits());
    }
    let c = cj_detonation_u(ex(1.4), ex(10.0))?;
    assert_eq!(c.mach?.std_dev.to_bits(), 0.0_f64.to_bits());
    let f32v = characteristic_velocity_u(
        Measured::new(1.2_f32, 0.01)?,
        Measured::exact(300.0_f32),
        Measured::exact(3500.0_f32),
    )?;
    assert_eq!(
        f32v.value.to_bits(),
        characteristic_velocity(1.2_f32, 300.0, 3500.0)?.to_bits()
    );
    assert!(f32v.std_dev > 0.0);
    let k = falloff_rate_lindemann_u(ex(1e3), ex(1e9), ex(0.0))?;
    assert_eq!(k.value.to_bits(), 0.0_f64.to_bits());
    let r = reverse_rate_constant_u(me(2.0, 0.1)?, ex(1.0))?;
    assert_eq!(
        r.value.to_bits(),
        reverse_rate_constant(2.0_f64, 1.0)?.to_bits()
    );
    let t = thrust_coefficient_u(ex(1.2), me(0.02, 0.001)?, ex(0.01), ex(10.0))?;
    assert_eq!(
        t.value.to_bits(),
        thrust_coefficient(1.2_f64, 0.02, 0.01, 10.0)?.to_bits()
    );
    let e = exhaust_velocity_u(ex(1.2), ex(300.0), me(3500.0, 20.0)?, ex(0.02))?;
    assert_eq!(
        e.value.to_bits(),
        exhaust_velocity(1.2_f64, 300.0, 3500.0, 0.02)?.to_bits()
    );
    let m = mach_from_area_ratio_u(ex(1.2), me(5.0, 0.1)?, true)?;
    assert_eq!(
        m.value.to_bits(),
        mach_from_area_ratio(1.2_f64, 5.0, true)?.to_bits()
    );
    let q = mach_from_shock_pressure_ratio_u(ex(1.4), me(4.0, 0.1)?)?;
    assert_eq!(
        q.value.to_bits(),
        mach_from_shock_pressure_ratio(1.4_f64, 4.0)?.to_bits()
    );
    let ar = area_ratio_from_mach_u(ex(1.2), me(3.0, 0.1)?)?;
    let pr = pressure_ratio_from_mach_u(ex(1.2), me(3.0, 0.1)?)?;
    assert_eq!(
        ar.value.to_bits(),
        area_ratio_from_mach(1.2_f64, 3.0)?.to_bits()
    );
    assert_eq!(
        pr.value.to_bits(),
        pressure_ratio_from_mach(1.2_f64, 3.0)?.to_bits()
    );
    let rs = reflected_shock_u(ex(1.4), me(2.0, 0.05)?)?;
    assert_eq!(
        rs.mach_reflected?.value.to_bits(),
        reflected_shock(1.4_f64, 2.0)?[0].to_bits()
    );
    Ok(())
}

#[test]
fn near_limit_names_the_input() -> R {
    // Given a nominal point within 2 standard deviations of an input limit, when the _u function
    // runs, then the full result carries a near_limit warning that names the input.
    let a = arrhenius_rate_u(ex(1e10), ex(0.5), ex(8000.0), me(1000.0, 400.0)?)?;
    let w = a.warning.ok_or("no warning")?;
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "t"));
    assert!(format!("{a}").contains("(warning: near_limit: t)"));
    let r = reflected_shock_u(ex(1.4), me(1.05, 0.05)?)?;
    assert_eq!(r.pressure_ratio?.warning.ok_or("no warning")?.input, "mach");
    let g = cj_detonation_u(me(1.05, 0.04)?, ex(5.0))?;
    assert_eq!(g.mach?.warning.ok_or("no warning")?.input, "gamma");
    let m = falloff_rate_lindemann_u(ex(1e3), ex(1e9), me(1.0, 0.4)?)?;
    assert_eq!(m.warning.ok_or("no warning")?.input, "m");
    let p = thrust_coefficient_u(ex(1.2), me(0.99, 0.01)?, ex(0.01), ex(10.0))?;
    assert_eq!(p.warning.ok_or("no warning")?.input, "pe_pc");
    // A nominal value outside the range is an error, as in the plain call.
    assert!(matches!(
        reflected_shock_u(ex(1.4), me(0.9, 0.01)?),
        Err(UncertainError::Plain(_))
    ));
    Ok(())
}

#[test]
fn no_slope_points_are_unavailable_and_name_the_input() -> R {
    // Given a point where an output has an infinite slope with respect to an input with a
    // standard deviation above 0, when the _u function runs, then that output is unavailable;
    // with exact inputs the plain value comes with std_dev 0.
    let c = cj_detonation_u(ex(1.4), me(0.0, 0.1)?)?;
    let e = c.mach.err().ok_or("mach should be unavailable")?;
    assert!(e.reason.contains("q_rt"));
    let exact = cj_detonation_u(ex(1.4), ex(0.0))?;
    assert_eq!(exact.mach?.std_dev.to_bits(), 0.0_f64.to_bits());
    // gamma alone has the slope 0 of the Mach number at q_rt = 0.
    let g = cj_detonation_u(me(1.4, 0.01)?, ex(0.0))?;
    assert_eq!(g.mach?.std_dev.to_bits(), 0.0_f64.to_bits());
    // A function with one output gives an error.
    let t = thrust_coefficient_u(ex(1.2), me(1.0, 0.0)?, ex(0.0), ex(10.0))?;
    assert_eq!(t.std_dev.to_bits(), 0.0_f64.to_bits());
    let err = thrust_coefficient_u(me(1.2, 0.01)?, ex(1.0), ex(0.0), ex(10.0));
    assert!(matches!(err, Err(UncertainError::Unavailable(u)) if u.reason.contains("gamma")));
    let err = mach_from_area_ratio_u(ex(1.2), me(1.0, 0.01)?, true);
    assert!(matches!(err, Err(UncertainError::Unavailable(u)) if u.reason.contains("area_ratio")));
    // _propagate promises the full gradient: unavailable also for exact inputs.
    assert!(cj_detonation_propagate([1.4, 0.0], [0.0, 0.0], None)?[0].is_err());
    assert!(mach_from_area_ratio_propagate([1.2, 1.0], [0.0; 2], true, None).is_err());
    Ok(())
}

#[test]
fn bad_std_dev_and_bad_correlation_are_errors() {
    // Given a std_dev that is negative, infinite or NaN, or a bad matrix, then an error.
    for s in [-1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            Measured::new(1.0, s),
            Err(UncertainError::BadStdDev { input: "" })
        );
    }
    let e = arrhenius_rate_propagate([1e10, 0.5, 8000.0, 1000.0], [0.0, 0.0, 0.0, -1.0], None);
    assert_eq!(e.err(), Some(UncertainError::BadStdDev { input: "t" }));
    assert!(
        UncertainError::BadStdDev { input: "t" }
            .to_string()
            .contains("`t`")
    );
    let x = [1.4, 2.0];
    let s = [0.1, 0.1];
    let bad = [
        [[1.0, 0.5], [0.4, 1.0]],
        [[1.0, 0.5], [0.5, 0.9]],
        [[1.0, 1.1], [1.1, 1.0]],
    ];
    for m in bad {
        assert!(matches!(
            normal_shock_propagate(x, s, Some(&m)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    let m3 = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    assert!(matches!(
        falloff_rate_lindemann_propagate([1e3, 1e9, 40.0], [1.0, 1.0, 1.0], Some(&m3)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    // Perfect correlation is positive semidefinite.
    let ok = [[1.0, 1.0], [1.0, 1.0]];
    assert!(normal_shock_propagate(x, s, Some(&ok)).is_ok());
    Ok(())
}

/// A fixed-seed generator of normal numbers (xorshift and Box-Muller).
struct Normal(u64);

impl Normal {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from_bits(0x3FF0_0000_0000_0000 | (self.0 >> 12)) - 1.0 + 0.5 / 4_503_599_627_370_496.0)
    }
    fn next(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (core::f64::consts::TAU * v).cos()
    }
}

fn mc_std(
    n: usize,
    mut f: impl FnMut(&mut Normal) -> Result<f64, Box<dyn Error>>,
) -> Result<f64, Box<dyn Error>> {
    let count = f64::from(u32::try_from(n)?);
    let mut rng = Normal(0x9E37_79B9_7F4A_7C15);
    let mut sum = 0.0;
    let mut sq = 0.0;
    for _ in 0..n {
        let v = f(&mut rng)?;
        sum += v;
        sq += v * v;
    }
    let mean = sum / count;
    Ok((sq / count - mean * mean).sqrt())
}

#[test]
fn std_dev_agrees_with_a_fixed_seed_monte_carlo_run() -> R {
    // Given five functions, one with linked inputs, when the std_dev of the _u or _propagate
    // form is compared with a fixed-seed Monte Carlo run through the plain function, then it is
    // not less than 0.99 times the Monte Carlo value (small std_dev: the two agree to 3 %).
    let n = 40_000;
    let tol = 0.03;
    let check = |name: &str, got: f64, mc: f64| {
        assert!(
            got >= 0.99 * mc && (got - mc).abs() <= tol * mc,
            "{name}: {got} vs {mc}"
        );
    };
    let u = arrhenius_rate_u(
        me(1e10, 1e8)?,
        ex(0.5),
        me(8000.0, 100.0)?,
        me(1000.0, 10.0)?,
    )?;
    let mc = mc_std(n, |r| {
        Ok(arrhenius_rate(
            1e10 + 1e8 * r.next(),
            0.5,
            8000.0 + 100.0 * r.next(),
            1000.0 + 10.0 * r.next(),
        )?)
    })?;
    check("arrhenius", u.std_dev, mc);
    let u = normal_shock_u(me(1.4, 0.01)?, me(2.0, 0.02)?)?;
    let mc = mc_std(n, |r| {
        Ok(normal_shock(1.4 + 0.01 * r.next(), 2.0 + 0.02 * r.next())?[1])
    })?;
    check("normal_shock", u.pressure_ratio?.std_dev, mc);
    let u = reflected_shock_u(me(1.4, 0.01)?, me(2.0, 0.02)?)?;
    let mc = mc_std(n, |r| {
        Ok(reflected_shock(1.4 + 0.01 * r.next(), 2.0 + 0.02 * r.next())?[2])
    })?;
    check("reflected_shock", u.density_ratio?.std_dev, mc);
    let u = mach_from_area_ratio_u(me(1.2, 0.01)?, me(5.0, 0.1)?, true)?;
    let mc = mc_std(n, |r| {
        Ok(mach_from_area_ratio(
            1.2 + 0.01 * r.next(),
            5.0 + 0.1 * r.next(),
            true,
        )?)
    })?;
    check("mach_from_area_ratio", u.std_dev, mc);
    // Linked inputs: kf and ln_kc with the correlation 0.8.
    let rho = 0.8_f64;
    let corr = [[1.0, rho], [rho, 1.0]];
    let p = reverse_rate_constant_propagate([2.0, 1.0], [0.2, 0.1], Some(&corr))?;
    let mc = mc_std(n, |r| {
        let (z0, z1) = (r.next(), r.next());
        let kf = 2.0 + 0.2 * z0;
        let ln_kc = 1.0 + 0.1 * (rho * z0 + (1.0 - rho * rho).sqrt() * z1);
        Ok(reverse_rate_constant(kf, ln_kc)?)
    })?;
    check("reverse_rate_constant linked", p.output.std_dev, mc);
    let independent = reverse_rate_constant_propagate([2.0, 1.0], [0.2, 0.1], None)?;
    assert!((independent.output.std_dev - p.output.std_dev).abs() > 0.01);
    Ok(())
}

#[test]
fn the_corner_at_m_zero_keeps_the_slope_of_the_lindemann_formula() -> R {
    // Given m = 0 (the branch of the plain call), when the gradient is asked, then only m has
    // the slope k0 and the two sides of the branch join.
    let at0 = falloff_rate_lindemann_propagate([1e3, 1e9, 0.0], [0.0; 3], None)?;
    assert_eq!(at0.gradient, [0.0, 0.0, 1e3]);
    let near = falloff_rate_lindemann_propagate([1e3, 1e9, 1e-9], [0.0; 3], None)?;
    assert!((near.gradient[2] - 1e3_f64).abs() < 1e-3);
    Ok(())
}
