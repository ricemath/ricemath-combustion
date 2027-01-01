//! Shared code of `plain_api_unchanged.rs` and `plain_api_write.rs`: reads the public signatures
//! from `src/` and `capi/include/ricemath_combustion.h`, and computes the result bits of the
//! public scalar functions at three normal points, in `f64` and in `f32`.

use ricemath_combustion::Error;
use ricemath_combustion::Float;
use ricemath_combustion::falloff::{falloff_rate_lindemann, falloff_rate_sri, falloff_rate_troe};
use ricemath_combustion::flame::cj_detonation;
use ricemath_combustion::reaction::{arrhenius_rate, reverse_rate_constant};
use ricemath_combustion::reflected_shock::reflected_shock;
use ricemath_combustion::rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity, mach_from_area_ratio,
    mach_from_shock_pressure_ratio, normal_shock, pressure_ratio_from_mach, thrust_coefficient,
};
use std::fs;
use std::path::Path;

/// Bit pattern of a float as lower-case hex.
pub(crate) trait Bits: Float {
    /// Hex of the bits.
    fn hex(self) -> String;
}

impl Bits for f64 {
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}

impl Bits for f32 {
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

fn one<T: Bits>(r: Result<T, Error>) -> String {
    r.map_or_else(|_| "err".to_string(), Bits::hex)
}

fn many<T: Bits, const N: usize>(r: Result<[T; N], Error>) -> String {
    r.map_or_else(
        |_| "err".to_string(),
        |a| a.iter().map(|v| v.hex()).collect::<Vec<_>>().join(","),
    )
}

/// Normalised text of a Rust signature: one line, no trailing comma, no body.
fn normalise(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let flat = flat.trim_end_matches(['{', ';']).trim().to_string();
    flat.replace(", )", ")").replace("( ", "(")
}

/// Lines `sig<TAB>file<TAB>name<TAB>signature` for each `pub fn` of `src/*.rs`.
///
/// # Errors
/// Returns the I/O error of a read.
pub(crate) fn rust_signatures(root: &Path) -> Result<Vec<String>, std::io::Error> {
    let mut files: Vec<_> = fs::read_dir(root.join("src"))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for path in files {
        let file = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let text = fs::read_to_string(&path)?;
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            let t = line.trim_start();
            if t.starts_with("//") || !(t.starts_with("pub fn ") || t.starts_with("pub const fn "))
            {
                continue;
            }
            let mut sig = t.to_string();
            while !(sig.ends_with('{') || sig.ends_with(';')) {
                match lines.next() {
                    Some(next) => {
                        sig.push(' ');
                        sig.push_str(next.trim());
                    }
                    None => break,
                }
            }
            let sig = normalise(&sig);
            let name = sig
                .split("fn ")
                .nth(1)
                .and_then(|r| r.split(['<', '(']).next())
                .unwrap_or("")
                .to_string();
            out.push(format!("sig\t{file}\t{name}\t{sig}"));
        }
    }
    Ok(out)
}

/// Lines `c<TAB>name<TAB>declaration` for each function of the C header.
///
/// # Errors
/// Returns the I/O error of the read.
pub(crate) fn c_signatures(root: &Path) -> Result<Vec<String>, std::io::Error> {
    let text = fs::read_to_string(root.join("capi/include/ricemath_combustion.h"))?;
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("typedef") || line.starts_with('#') || !line.ends_with(");") {
            continue;
        }
        // The number forms have generated tests; preserve the pins of the plain ABI.
        let name = line
            .split('(')
            .next()
            .unwrap_or("")
            .split_whitespace()
            .last()
            .unwrap_or("");
        if ["_ratio", "_i64"].iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|base| text.contains(&format!(" {base}(")))
        }) {
            continue;
        }
        let Some((head, _)) = line.split_once('(') else {
            continue;
        };
        let name = head.rsplit([' ', '*']).next().unwrap_or("");
        if name.starts_with("rm_combustion_") {
            out.push(format!("c\t{name}\t{line}"));
        }
    }
    Ok(out)
}

fn push(out: &mut Vec<String>, kind: &str, name: &str, point: usize, value: &str) {
    out.push(format!("res\t{kind}\t{name}\t{point}\t{value}"));
}

/// Result lines `res<TAB>kind<TAB>name<TAB>point<TAB>hex` of one float type.
#[must_use]
pub(crate) fn results<T: Bits>(kind: &str) -> Vec<String> {
    let v = T::from_f64;
    let mut out = Vec::new();
    let gammas = [1.2, 1.4, 1.67];
    let machs = [1.5, 2.5, 4.0];
    let rgs = [287.0, 520.0, 378.0];
    let tcs = [3200.0, 2800.0, 3600.0];
    let pes = [0.01, 0.02, 0.05];
    let ars = [5.0, 12.0, 40.0];
    for i in 0..3 {
        let pick = |a: [f64; 3]| a.get(i).copied().map_or_else(|| v(1.0), v);
        let (g, m, r, t, pe, ar) = (
            pick(gammas),
            pick(machs),
            pick(rgs),
            pick(tcs),
            pick(pes),
            pick(ars),
        );
        push(
            &mut out,
            kind,
            "characteristic_velocity",
            i,
            &one(characteristic_velocity(g, r, t)),
        );
        push(
            &mut out,
            kind,
            "thrust_coefficient",
            i,
            &one(thrust_coefficient(g, pe, v(0.005), ar)),
        );
        push(
            &mut out,
            kind,
            "exhaust_velocity",
            i,
            &one(exhaust_velocity(g, r, t, pe)),
        );
        push(
            &mut out,
            kind,
            "area_ratio_from_mach",
            i,
            &one(area_ratio_from_mach(g, m)),
        );
        push(
            &mut out,
            kind,
            "pressure_ratio_from_mach",
            i,
            &one(pressure_ratio_from_mach(g, m)),
        );
        push(
            &mut out,
            kind,
            "mach_from_area_ratio_supersonic",
            i,
            &one(mach_from_area_ratio(g, ar, true)),
        );
        push(
            &mut out,
            kind,
            "mach_from_area_ratio_subsonic",
            i,
            &one(mach_from_area_ratio(g, ar, false)),
        );
        shock_results(&mut out, kind, i, g, m, ar);
        rate_results::<T>(&mut out, kind, i);
    }
    out
}

fn shock_results<T: Bits>(out: &mut Vec<String>, kind: &str, i: usize, g: T, m: T, ar: T) {
    push(out, kind, "normal_shock", i, &many(normal_shock(g, m)));
    push(
        out,
        kind,
        "mach_from_shock_pressure_ratio",
        i,
        &one(mach_from_shock_pressure_ratio(g, ar)),
    );
    push(
        out,
        kind,
        "reflected_shock",
        i,
        &many(reflected_shock(g, m)),
    );
    push(out, kind, "cj_detonation", i, &many(cj_detonation(g, ar)));
}

fn rate_results<T: Bits>(out: &mut Vec<String>, kind: &str, i: usize) {
    let v = T::from_f64;
    let pick = |a: [f64; 3]| a.get(i).copied().map_or_else(|| v(1.0), v);
    let kk = [1.5e3, 3.0e2, 2.0e1];
    let ki = [2.0e6, 5.0e5, 1.0e4];
    let mm = [40.0, 0.5, 1.0e3];
    let tt = [1000.0, 700.0, 1500.0];
    let lnkc = [2.0, 1.0, 0.0];
    let (k0, ki, mm, tt, lnkc) = (pick(kk), pick(ki), pick(mm), pick(tt), pick(lnkc));
    push(
        out,
        kind,
        "falloff_rate_lindemann",
        i,
        &one(falloff_rate_lindemann(k0, ki, mm)),
    );
    let troe = [v(0.6), v(100.0), v(2000.0)];
    let t2 = if i == 1 { Some(v(5000.0)) } else { None };
    push(
        out,
        kind,
        "falloff_rate_troe",
        i,
        &one(falloff_rate_troe(k0, ki, mm, tt, troe, t2)),
    );
    let sri = [v(0.5), v(300.0), v(1200.0), v(1.0), v(0.1)];
    push(
        out,
        kind,
        "falloff_rate_sri",
        i,
        &one(falloff_rate_sri(k0, ki, mm, tt, sri)),
    );
    push(
        out,
        kind,
        "arrhenius_rate",
        i,
        &one(arrhenius_rate(k0, v(0.5), v(5000.0), tt)),
    );
    push(
        out,
        kind,
        "reverse_rate_constant",
        i,
        &one(reverse_rate_constant(k0, lnkc)),
    );
}

/// All lines of the data file, in order.
///
/// # Errors
/// Returns the I/O error of a read.
pub(crate) fn all_lines(root: &Path) -> Result<Vec<String>, std::io::Error> {
    let mut out = rust_signatures(root)?;
    out.extend(c_signatures(root)?);
    out.extend(results::<f64>("f64"));
    out.extend(results::<f32>("f32"));
    Ok(out)
}
