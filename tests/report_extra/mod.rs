//! Report entries of the functions whose reference rows are in `tests/data/` (not in
//! `tests/fixtures/cases.tsv`). Each runner reads the rows of the test of the function, with the
//! tolerance of that test, and counts like `common::replay`: `rows` are the data lines (value
//! rows and error rows), `error_rows` the lines that must give an error, `x_rows` the values
//! with a route X value. `worst` is the largest error in units of `eps * scale` of its row for
//! the rows of unit `eps`, in units of `scale` for unit `tol` rows, in units of the row tolerance
//! (times the element total) for the phase rows and in units of `rtol * max(1, |o|)` for the
//! finite-area rows. The bound of a row is `k` of these units.
use crate::common::Report;
use crate::data_common::{Row, rows, system_data};
use ricemath_combustion::equilibrium_condensed::{
    equilibrium_condensed_tp, equilibrium_condensed_work_len,
};
use ricemath_combustion::equilibrium_derivatives::{
    equilibrium_derivatives, equilibrium_derivatives_work_len, equilibrium_sound_speed,
};
use ricemath_combustion::equilibrium_ions::{equilibrium_ions_tp, equilibrium_ions_work_len};
use ricemath_combustion::equilibrium_newton::{
    equilibrium_newton_hp, equilibrium_newton_sp, equilibrium_newton_tp,
    equilibrium_newton_work_len,
};
use ricemath_combustion::flame::{
    cj_detonation, flame_temperature_hp_loss, preheat_temperature_hp,
};
use ricemath_combustion::reaction::{
    arrhenius_rate, rate_of_progress, reaction_cp_r, reaction_ln_kc, reaction_s_r,
    reverse_rate_constant,
};
use ricemath_combustion::reflected_shock::reflected_shock;
use ricemath_combustion::rocket_finite_area::{
    FiniteAreaInput, FiniteAreaRocket, rocket_finite_area, rocket_finite_area_with_options,
};
use ricemath_combustion::rocket_gamma::{mach_from_shock_pressure_ratio, normal_shock};
use ricemath_combustion::{Error, Float, Nasa7, Options, System, Thermo};
use std::collections::HashMap;

/// The report of one function and float type.
pub(crate) type Entry = (&'static str, &'static str, Report);

/// Collects the checks of one function.
#[derive(Default)]
struct Acc {
    report: Report,
    failures: Vec<String>,
}
impl Acc {
    /// Checks a value against its reference. `unit` turns the error into the unit of `worst`.
    fn value(&mut self, at: &str, got: f64, o: f64, bound: f64, unit: f64) {
        let err = (got - o).abs();
        self.report.worst = self.report.worst.max(err / unit);
        if err > bound || got.is_nan() {
            self.failures.push(format!(
                "{at}: got {got:e}, oracle {o:e}, error {err:e}, bound {bound:e}"
            ));
        }
    }
    /// Counts a route X value; it must be near the oracle.
    fn x(&mut self, at: &str, x: &str, o: f64, tol: f64) {
        if x != "-" {
            self.report.x_rows += 1;
            if (x.parse::<f64>().unwrap() - o).abs() > tol {
                self.failures
                    .push(format!("{at}: route X {x} is far from {o:e}"));
            }
        }
    }
    /// An error row.
    fn error(&mut self, at: &str, want: &str, got: Result<(), Error>) {
        self.report.error_rows += 1;
        let name = match got {
            Ok(()) => "no error".to_string(),
            Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
            Err(Error::OutOfRange { name }) => format!("OutOfRange:{name}"),
            Err(Error::NoSolution { .. }) => "NoSolution".to_string(),
            Err(other) => format!("{other:?}"),
        };
        if name != want && name != format!("InvalidInput:{want}") {
            self.failures
                .push(format!("{at}: expected {want}, got {name}"));
        }
    }
    fn finish(self, function: &str, kind: &str) -> Report {
        assert!(self.report.rows > 0, "{function} {kind}: no rows");
        assert!(
            self.failures.is_empty(),
            "{function} {kind}: {} failed rows:\n{}",
            self.failures.len(),
            self.failures.join("\n")
        );
        self.report
    }
}

fn lines(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
}
fn num(s: &str) -> f64 {
    s.parse().unwrap()
}
fn t<T: Float>(s: &str) -> T {
    T::from_f64(num(s))
}
fn list<T: Float>(s: &str) -> Vec<T> {
    s.split(',').map(t).collect()
}
fn inputs(s: &str) -> HashMap<&str, &str> {
    s.split(';').map(|p| p.split_once('=').unwrap()).collect()
}
fn species<T: Float>(names: &str) -> Vec<Nasa7<T>> {
    names
        .split(',')
        .map(|name| {
            let fields: Vec<_> = include_str!("../fixtures/species.tsv")
                .lines()
                .find(|l| l.starts_with(&format!("{name}\t")))
                .unwrap()
                .split('\t')
                .collect();
            let [lo, mid, hi]: [T; 3] = list::<T>(fields[4]).try_into().unwrap();
            let (low, high) = fields[5].split_once('|').unwrap();
            Nasa7::new(
                lo,
                mid,
                hi,
                list::<T>(low).try_into().unwrap(),
                list::<T>(high).try_into().unwrap(),
            )
            .unwrap()
        })
        .collect()
}

/// Rows of the layout `function case variant inputs index error o o_dec unit scale k x`: the
/// bound is `k * unit * scale`, the unit is `eps` or 1 (`tol`).
fn eps_bound<T: Float>(c: &[&str]) -> (f64, f64) {
    let unit = if c[8] == "eps" {
        T::EPSILON.to_f64()
    } else {
        1.0
    };
    (num(c[10]) * unit * num(c[9]), unit * num(c[9]))
}

fn cj<T: Float>(text: &str) -> Report {
    let mut a = Acc::default();
    for c in lines(text) {
        a.report.rows += 1;
        let f = inputs(c[3]);
        let r = cj_detonation(t::<T>(f["gamma"]), t::<T>(f["q_rt"]));
        if c[5] != "-" {
            a.error(c[3], c[5], r.map(|_| ()));
            continue;
        }
        let i = ["m", "p", "rho", "t"]
            .iter()
            .position(|n| *n == c[4])
            .unwrap();
        let o = num(c[6]);
        let (bound, unit) = eps_bound::<T>(&c);
        a.value(c[3], r.unwrap().get(i).unwrap().to_f64(), o, bound, unit);
        a.x(c[3], c[11], o, 1e-8 * o.abs());
    }
    a.finish("cj_detonation", T::NAME).clone_report()
}

fn flameloss<T: Float>(text: &str, function: &str) -> Report {
    let mut a = Acc::default();
    for c in lines(text).filter(|c| c[0] == function) {
        a.report.rows += 1;
        let f = inputs(c[3]);
        let sp = species::<T>(f["species"]);
        let (r, p) = (list::<T>(f["reactants"]), list::<T>(f["products"]));
        let got = if function == "preheat_temperature_hp" {
            preheat_temperature_hp(&sp, &r, &p, t(f["t_flame"]))
        } else {
            flame_temperature_hp_loss(&sp, &r, t(f["t_reactants"]), &p, t(f["heat_loss_r"]))
        };
        if c[5] != "-" {
            a.error(c[3], c[5], got.map(|_| ()));
            continue;
        }
        let o = num(c[6]);
        let (bound, unit) = eps_bound::<T>(&c);
        a.value(c[3], got.unwrap().to_f64(), o, bound, unit);
        a.x(c[3], c[11], o, 1e-6 * o.abs());
    }
    a.finish(function, T::NAME).clone_report()
}

fn kinetics<T: Float>(text: &str, function: &str) -> Report {
    let mut a = Acc::default();
    for c in lines(text).filter(|c| c[0] == function) {
        a.report.rows += 1;
        let f = inputs(c[2]);
        let got = match function {
            "arrhenius_rate" => arrhenius_rate(t(f["a"]), t(f["b"]), t(f["ea_r"]), t(f["t"])),
            "reverse_rate_constant" => reverse_rate_constant(t(f["kf"]), t(f["ln_kc"])),
            _ => rate_of_progress(
                t(f["kf"]),
                t(f["kr"]),
                &list::<T>(f["conc"]),
                &list::<T>(f["nu"]),
            ),
        };
        if c[3] != "-" {
            a.error(c[2], c[3], got.map(|_| ()));
            continue;
        }
        let o = num(c[4]);
        let unit = T::EPSILON.to_f64() * num(c[6]);
        a.value(c[2], got.unwrap().to_f64(), o, num(c[7]) * unit, unit);
        if c[8] != "-" {
            a.x(c[2], c[8], o, 1e-6 * o.abs());
        }
    }
    a.finish(function, T::NAME).clone_report()
}

fn rxthermo<T: Float>(text: &str, function: &str) -> Report {
    let mut a = Acc::default();
    for c in lines(text).filter(|c| c[0] == function) {
        a.report.rows += 1;
        let f = inputs(c[3]);
        let (sp, nu, tk) = (
            species::<T>(f["species"]),
            list::<T>(f["nu"]),
            t::<T>(f["t"]),
        );
        let got = match function {
            "reaction_s_r" => reaction_s_r(&sp, &nu, tk),
            "reaction_cp_r" => reaction_cp_r(&sp, &nu, tk),
            _ => reaction_ln_kc(&sp, &nu, tk, t(f["p_ref"])),
        };
        if c[5] != "-" {
            a.error(c[3], c[5], got.map(|_| ()));
            continue;
        }
        let (bound, unit) = eps_bound::<T>(&c);
        let y = got.unwrap().to_f64();
        a.value(c[3], y, num(c[6]), bound, unit);
        if c[11] != "-" {
            a.x(c[3], c[11], num(c[6]), bound);
        }
    }
    a.finish(function, T::NAME).clone_report()
}

/// Rows of the shock files: oracle, scale and route X as comma lists, bound `32 eps scale`.
fn shock_values<T: Float>(a: &mut Acc, at: &str, got: &[T], cols: &[&str], xtol: f64) {
    for (((y, o), scale), x) in got
        .iter()
        .zip(cols[0].split(','))
        .zip(cols[1].split(','))
        .zip(cols[2].split(','))
    {
        let (o, unit) = (num(o), T::EPSILON.to_f64() * num(scale));
        a.value(at, y.to_f64(), o, 32.0 * unit, unit);
        a.x(at, x, o, xtol * o.abs());
    }
}

fn normalshock<T: Float>(text: &str, function: &str) -> Report {
    let mut a = Acc::default();
    for c in lines(text).filter(|c| c[0] == function) {
        a.report.rows += 1;
        let (g, input) = (t::<T>(c[1]), t::<T>(c[2]));
        let got: Result<Vec<T>, Error> = if function == "normal_shock" {
            normal_shock(g, input).map(Vec::from)
        } else {
            mach_from_shock_pressure_ratio(g, input).map(|v| vec![v])
        };
        if c[3] != "-" {
            a.error(c[1], c[3], got.map(|_| ()));
            continue;
        }
        shock_values(&mut a, c[1], &got.unwrap(), &c[4..7], 1e-9);
    }
    a.finish(function, T::NAME).clone_report()
}

fn reflected<T: Float>(text: &str) -> Report {
    let mut a = Acc::default();
    for c in lines(text) {
        a.report.rows += 1;
        let got = reflected_shock(t::<T>(c[1]), t::<T>(c[2])).unwrap();
        shock_values(&mut a, c[1], &got, &[c[3], c[4], c[6]], 1e-9);
    }
    a.finish("reflected_shock", T::NAME).clone_report()
}

fn finite_values<T: Float>(r: FiniteAreaRocket<T>, ni: &[T], nc: &[T], ne: &[T]) -> Vec<T> {
    let mut v = vec![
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
    v.extend([ni.get(1), nc.get(1), ne.get(1)].map(|x| x.copied().unwrap_or(T::ZERO)));
    v
}

fn finite_area<T: Float>(text: &str, with_options: bool) -> Report {
    let mut a = Acc::default();
    for c in lines(text) {
        a.report.rows += 1;
        let mut sp: Vec<Nasa7<T>> = Vec::new();
        let cs: Vec<[T; 7]> = if c[1] == "1" {
            vec![
                [3.5, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0],
                [4.0, 0.0002, 0.0, 0.0, 0.0, 1000.0, -3.0],
            ]
        } else {
            vec![[3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]]
        }
        .into_iter()
        .map(|v| v.map(T::from_f64))
        .collect();
        for k in cs {
            let (lo, mid, hi) = (T::from_f64(100.0), T::from_f64(1000.0), T::from_f64(6000.0));
            sp.push(Nasa7::new(lo, mid, hi, k, k).unwrap());
        }
        let (formula, totals) = (vec![T::ONE; sp.len()], [T::ONE]);
        let system = System::new(&sp, &formula, &totals).unwrap();
        let mass = vec![T::from_f64(0.028); sp.len()];
        let args = FiniteAreaInput {
            ac_at: t(c[2]),
            h_r: t(c[3]),
            pinj_ratio: t(c[4]),
            pinj_pe: t(c[5]),
        };
        let n = sp.len();
        let (mut ni, mut nc, mut ne) = (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
        let mut work = vec![T::ZERO; ricemath_combustion::equilibrium_work_len(1, n)];
        let r = if with_options {
            let o = Options::default();
            rocket_finite_area_with_options(
                &system, &mass, args, &o, &mut ni, &mut nc, &mut ne, &mut work,
            )
        } else {
            rocket_finite_area(&system, &mass, args, &mut ni, &mut nc, &mut ne, &mut work)
        };
        let got = finite_values(r.unwrap(), &ni, &nc, &ne);
        let rtol = num(c[8]);
        let want: Vec<f64> = c[6].split(',').map(num).collect();
        assert_eq!(got.len(), want.len());
        for (y, &o) in got.iter().zip(&want) {
            let unit = rtol * o.abs().max(1.0);
            a.value(c[2], y.to_f64(), o, unit, unit);
        }
        if c[7] != "-" {
            for (x, &o) in c[7].split(',').zip(&want) {
                a.x(c[2], x, o, 1e-7 * o.abs().max(1.0));
            }
        }
    }
    a.finish(
        if with_options {
            "rocket_finite_area_with_options"
        } else {
            "rocket_finite_area"
        },
        T::NAME,
    )
    .clone_report()
}

/// Synthetic species with a constant `g/(RT)`.
#[derive(Clone, Copy)]
struct Constant<T>(T);
impl<T: Float> Thermo<T> for Constant<T> {
    fn t_range(&self) -> (T, T) {
        (T::from_f64(200.0), T::from_f64(6000.0))
    }
    fn cp_r(&self, _: T) -> Result<T, Error> {
        Ok(T::ZERO)
    }
    fn h_rt(&self, _: T) -> Result<T, Error> {
        Ok(T::ZERO)
    }
    fn s_r(&self, _: T) -> Result<T, Error> {
        Ok(-self.0)
    }
    fn g_rt(&self, _: T) -> Result<T, Error> {
        Ok(self.0)
    }
}

fn condensed<T: Float>(text: &str) -> Report {
    let mut a = Acc::default();
    for c in lines(text) {
        a.report.rows += 1;
        let (p, gc, bx, by) = (num(c[1]), num(c[2]), num(c[3]), num(c[4]));
        let cv = T::from_f64;
        let sp = [Constant(cv(0.0)), Constant(cv(0.0)), Constant(cv(gc))];
        let formula = [cv(1.0), cv(0.0), cv(1.0), cv(0.0), cv(1.0), cv(0.0)];
        let totals = [cv(bx), cv(by)];
        let sys = System::new(&sp, &formula, &totals).unwrap();
        let mut w = vec![cv(0.0); equilibrium_condensed_work_len(2, 3)];
        let tol = num(c[if T::MANTISSA_DIGITS == 24 { 8 } else { 7 }]);
        let unit = tol * (bx + by);
        for mut n in [[cv(0.0); 3], [cv(bx), cv(by), cv(10.0 * bx)]] {
            let opts = Options::default();
            equilibrium_condensed_tp(&sys, 2, cv(1000.0), cv(p), &opts, &mut n, &mut w).unwrap();
            for (v, o) in n.iter().zip([num(c[5]), by, num(c[6])]) {
                a.value(c[0], v.to_f64(), o, unit, unit);
            }
        }
    }
    a.finish("equilibrium_condensed_tp", T::NAME).clone_report()
}

fn ions<T: Float>(text: &str) -> Report {
    let mut a = Acc::default();
    for c in lines(text) {
        a.report.rows += 1;
        let (p, gi, ge, b) = (num(c[1]), num(c[2]), num(c[3]), num(c[4]));
        let cv = T::from_f64;
        let sp = [Constant(cv(0.0)), Constant(cv(gi)), Constant(cv(ge))];
        let (formula, totals) = ([cv(1.0), cv(1.0), cv(0.0)], [cv(b)]);
        let sys = System::new(&sp, &formula, &totals).unwrap();
        let mut w = vec![cv(0.0); equilibrium_ions_work_len(1, 3)];
        let mut n = [cv(0.0); 3];
        let q = [cv(0.0), cv(1.0), cv(-1.0)];
        let opts = Options::default();
        equilibrium_ions_tp(&sys, &q, 2, cv(1000.0), cv(p), &opts, &mut n, &mut w).unwrap();
        let tol = num(c[if T::MANTISSA_DIGITS == 24 { 8 } else { 7 }]);
        a.value(c[0], n[0].to_f64(), num(c[5]), tol * b, tol * b);
        a.value(
            c[0],
            n[1].to_f64(),
            num(c[6]),
            tol * num(c[6]),
            tol * num(c[6]),
        );
    }
    a.finish("equilibrium_ions_tp", T::NAME).clone_report()
}

/// The rows of a layout-`function case variant inputs index error o ...` file with their cells.
fn system_rows(text: &str, keep: impl Fn(&Row) -> bool) -> Vec<(Row, Vec<String>)> {
    let cells = lines(text).map(|c| c.iter().map(|s| (*s).to_string()).collect::<Vec<_>>());
    rows(text)
        .into_iter()
        .zip(cells)
        .filter(|(r, _)| keep(r))
        .collect()
}

fn derivatives(text: &str, function: &str) -> Report {
    let mut a = Acc::default();
    let sound = function == "equilibrium_sound_speed";
    for (row, c) in system_rows(text, |r| (r.index == "sound_speed") == sound) {
        a.report.rows += 1;
        let (thermo, formula, masses) = system_data(&row);
        let b = row.list("b");
        let system = System::new(&thermo, &formula, &b).unwrap();
        let mut n = vec![0.0; thermo.len()];
        let mut work =
            vec![0.0; equilibrium_derivatives_work_len(system.elements(), system.species())];
        let (tk, p, o) = (row.num("t"), row.num("p_ratio"), &Options::default());
        let d = equilibrium_derivatives(&system, tk, p, o, &mut n, &mut work).unwrap();
        let got = match row.index.as_str() {
            "cp_r" => d.cp_r,
            "cv_r" => d.cv_r,
            "dlnv_dlnt" => d.dlnv_dlnt,
            "dlnv_dlnp" => d.dlnv_dlnp,
            "gamma_s" => d.gamma_s,
            _ => equilibrium_sound_speed(&system, tk, p, &masses, o, &mut n, &mut work).unwrap(),
        };
        let at = format!("{} {}", row.function, row.index);
        a.value(&at, got, row.o, row.bound, num(&c[9]));
        a.x(&at, &c[11], row.o, 1e-6 * row.o.abs());
    }
    a.finish(
        if sound {
            "equilibrium_sound_speed"
        } else {
            "equilibrium_derivatives"
        },
        "f64",
    )
    .clone_report()
}

fn newton(text: &str, function: &str) -> Report {
    let mut a = Acc::default();
    let mut cache: Option<(String, f64, Vec<f64>)> = None;
    for (row, c) in system_rows(text, |r| r.function == function) {
        a.report.rows += 1;
        let key = format!(
            "{:?}",
            row.inputs
                .iter()
                .collect::<std::collections::BTreeMap<_, _>>()
        );
        if cache.as_ref().is_none_or(|k| k.0 != key) {
            let (thermo, formula, _) = system_data(&row);
            let b = row.list("b");
            let system = System::new(&thermo, &formula, &b).unwrap();
            let mut n = vec![0.0; thermo.len()];
            let mut work =
                vec![0.0; equilibrium_newton_work_len(system.elements(), system.species())];
            let (o, p) = (&Options::default(), row.num("p_ratio"));
            let r = match function {
                "equilibrium_newton_tp" => {
                    equilibrium_newton_tp(&system, row.num("t"), p, o, &mut n, &mut work)
                }
                "equilibrium_newton_hp" => equilibrium_newton_hp(
                    &system,
                    row.num("h_r"),
                    p,
                    row.num("t_start"),
                    o,
                    &mut n,
                    &mut work,
                ),
                _ => equilibrium_newton_sp(
                    &system,
                    row.num("s_r"),
                    p,
                    row.num("t_start"),
                    o,
                    &mut n,
                    &mut work,
                ),
            }
            .unwrap();
            n.push(r.n_total);
            cache = Some((key, r.t, n));
        }
        let (_, tk, n) = cache.as_ref().unwrap();
        let names = row.names("species");
        let got = match row.index.as_str() {
            "t" => *tk,
            "n_total" => n[names.len()],
            idx => n[names.iter().position(|s| format!("n:{s}") == idx).unwrap()],
        };
        a.value(
            &format!("{function} {}", row.index),
            got,
            row.o,
            row.bound,
            num(&c[9]),
        );
        a.x(&row.index, &c[11], row.o, 1e-6 * row.o.abs());
    }
    a.finish(function, "f64").clone_report()
}

trait CloneReport {
    fn clone_report(self) -> Report;
}
impl CloneReport for Report {
    fn clone_report(self) -> Report {
        self
    }
}
trait Name {
    const NAME: &'static str;
}
impl<T: Float> Name for T {
    const NAME: &'static str = if T::MANTISSA_DIGITS == 24 {
        "f32"
    } else {
        "f64"
    };
}

/// The new entries, all f64 first and then all f32 (the order of the old entries).
pub(crate) fn extra_reports() -> Vec<Entry> {
    macro_rules! both {
        ($out:ident, $kind:literal, $ty:ty, $dir:literal, $suffix:literal) => {{
            let cj_text = include_str!(concat!("../data/cjdetonation", $suffix, ".tsv"));
            let loss = include_str!(concat!("../data/flameloss", $suffix, ".tsv"));
            let kin = include_str!(concat!("../data/kinetics", $suffix, ".tsv"));
            let rx = include_str!(concat!("../data/rxthermo", $suffix, ".tsv"));
            let ns = include_str!(concat!("../data/normalshock", $suffix, ".tsv"));
            let rs = include_str!(concat!("../data/reflected_shock", $suffix, ".tsv"));
            let fa = include_str!(concat!("../data/rocket_finite_area", $suffix, ".tsv"));
            $out.push(("cj_detonation", $kind, cj::<$ty>(cj_text)));
            $out.push((
                "flame_temperature_hp_loss",
                $kind,
                flameloss::<$ty>(loss, "flame_temperature_hp_loss"),
            ));
            $out.push((
                "preheat_temperature_hp",
                $kind,
                flameloss::<$ty>(loss, "preheat_temperature_hp"),
            ));
            for f in [
                "arrhenius_rate",
                "rate_of_progress",
                "reverse_rate_constant",
            ] {
                $out.push((f, $kind, kinetics::<$ty>(kin, f)));
            }
            for f in ["reaction_cp_r", "reaction_ln_kc", "reaction_s_r"] {
                $out.push((f, $kind, rxthermo::<$ty>(rx, f)));
            }
            $out.push(("reflected_shock", $kind, reflected::<$ty>(rs)));
            $out.push(("rocket_finite_area", $kind, finite_area::<$ty>(fa, false)));
            $out.push((
                "rocket_finite_area_with_options",
                $kind,
                finite_area::<$ty>(fa, true),
            ));
            for f in ["mach_from_shock_pressure_ratio", "normal_shock"] {
                $out.push((f, $kind, normalshock::<$ty>(ns, f)));
            }
            $out.push((
                "equilibrium_condensed_tp",
                $kind,
                condensed::<$ty>(include_str!("../data/equilibrium_condensed.tsv")),
            ));
            $out.push((
                "equilibrium_ions_tp",
                $kind,
                ions::<$ty>(include_str!("../data/equilibrium_ions.tsv")),
            ));
        }};
    }
    let mut out: Vec<Entry> = Vec::new();
    both!(out, "f64", f64, "", "");
    let d = include_str!("../data/equilibrium_derivatives.tsv");
    out.push((
        "equilibrium_derivatives",
        "f64",
        derivatives(d, "equilibrium_derivatives"),
    ));
    out.push((
        "equilibrium_sound_speed",
        "f64",
        derivatives(d, "equilibrium_sound_speed"),
    ));
    let n = include_str!("../data/equilibrium_newton.tsv");
    for f in [
        "equilibrium_newton_hp",
        "equilibrium_newton_sp",
        "equilibrium_newton_tp",
    ] {
        out.push((f, "f64", newton(n, f)));
    }
    both!(out, "f32", f32, "", "_f32");
    out
}
