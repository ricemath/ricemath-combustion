//! Given the uncertain C exports, when they replay `tests/data/uncertain_reference.tsv`, then the
//! value bits equal the Rust result and the `std_dev` and the gradient agree; errors, notes,
//! `NULL` pointers, layout and threads behave as the header says.
use core::mem::{offset_of, size_of};
use ricemath_combustion::flame::cj_detonation_propagate;
use ricemath_combustion::rocket_gamma as rg;
use ricemath_combustion::{falloff as fo, reaction as rx, reflected_shock as rsh};
use ricemath_combustion_capi::*;

type Out = (Vec<f64>, Vec<f64>, Vec<i32>, Vec<f64>);
const NULL: *mut RmCombustionErrorDetail = core::ptr::null_mut();

macro_rules! cp {
    ($f:ident, $x:expr, $sd:expr, $m:expr $(, $fl:expr)?) => {{
        let n = $x.len();
        let (mut v, mut s, mut no, mut g) = (vec![0.0; $m], vec![0.0; $m], vec![0_i32; $m], vec![0.0; $m * n]);
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        let code = unsafe {
            $f($x.as_ptr(), $sd.as_ptr(), core::ptr::null() $(, $fl)?, v.as_mut_ptr(),
               s.as_mut_ptr(), no.as_mut_ptr(), g.as_mut_ptr(), NULL)
        };
        assert_eq!(code, 0, stringify!($f));
        (v, s, no, g)
    }};
}

fn c_propagate(name: &str, x: &[f64], sd: &[f64], sup: i32) -> Out {
    match name {
        "arrhenius_rate" => cp!(rm_combustion_arrhenius_rate_propagate, x, sd, 1),
        "reverse_rate_constant" => cp!(rm_combustion_reverse_rate_constant_propagate, x, sd, 1),
        "falloff_rate_lindemann" => cp!(rm_combustion_falloff_rate_lindemann_propagate, x, sd, 1),
        "characteristic_velocity" => cp!(rm_combustion_characteristic_velocity_propagate, x, sd, 1),
        "thrust_coefficient" => cp!(rm_combustion_thrust_coefficient_propagate, x, sd, 1),
        "exhaust_velocity" => cp!(rm_combustion_exhaust_velocity_propagate, x, sd, 1),
        "area_ratio_from_mach" => cp!(rm_combustion_area_ratio_from_mach_propagate, x, sd, 1),
        "pressure_ratio_from_mach" => {
            cp!(rm_combustion_pressure_ratio_from_mach_propagate, x, sd, 1)
        }
        "mach_from_area_ratio" => cp!(rm_combustion_mach_from_area_ratio_propagate, x, sd, 1, sup),
        "mach_from_shock_pressure_ratio" => cp!(
            rm_combustion_mach_from_shock_pressure_ratio_propagate,
            x,
            sd,
            1
        ),
        "cj_detonation" => cp!(rm_combustion_cj_detonation_propagate, x, sd, 4),
        "reflected_shock" => cp!(rm_combustion_reflected_shock_propagate, x, sd, 4),
        "normal_shock" => cp!(rm_combustion_normal_shock_propagate, x, sd, 5),
        _ => std::process::abort(),
    }
}

macro_rules! rust1 {
    ($f:path, $n:literal, $x:expr, $sd:expr $(, $fl:expr)?) => {{
        let r = $f(<[f64; $n]>::try_from($x).unwrap(), <[f64; $n]>::try_from($sd).unwrap() $(, $fl)?, None).unwrap();
        (vec![r.output.value], vec![r.output.std_dev], vec![r.gradient.to_vec()])
    }};
}
macro_rules! rustm {
    ($f:path, $x:expr, $sd:expr) => {{
        let rows = $f(
            <[f64; 2]>::try_from($x).unwrap(),
            <[f64; 2]>::try_from($sd).unwrap(),
            None,
        )
        .unwrap();
        let ok: Vec<_> = rows.iter().map(|r| r.as_ref().unwrap()).collect();
        (
            ok.iter().map(|p| p.output.value).collect::<Vec<_>>(),
            ok.iter().map(|p| p.output.std_dev).collect::<Vec<_>>(),
            ok.iter().map(|p| p.gradient.to_vec()).collect::<Vec<_>>(),
        )
    }};
}

fn rust_side(name: &str, x: &[f64], sd: &[f64], sup: bool) -> (Vec<f64>, Vec<f64>, Vec<Vec<f64>>) {
    match name {
        "arrhenius_rate" => rust1!(rx::arrhenius_rate_propagate, 4, x, sd),
        "reverse_rate_constant" => rust1!(rx::reverse_rate_constant_propagate, 2, x, sd),
        "falloff_rate_lindemann" => rust1!(fo::falloff_rate_lindemann_propagate, 3, x, sd),
        "characteristic_velocity" => rust1!(rg::characteristic_velocity_propagate, 3, x, sd),
        "thrust_coefficient" => rust1!(rg::thrust_coefficient_propagate, 4, x, sd),
        "exhaust_velocity" => rust1!(rg::exhaust_velocity_propagate, 4, x, sd),
        "area_ratio_from_mach" => rust1!(rg::area_ratio_from_mach_propagate, 2, x, sd),
        "pressure_ratio_from_mach" => rust1!(rg::pressure_ratio_from_mach_propagate, 2, x, sd),
        "mach_from_area_ratio" => rust1!(rg::mach_from_area_ratio_propagate, 2, x, sd, sup),
        "mach_from_shock_pressure_ratio" => {
            rust1!(rg::mach_from_shock_pressure_ratio_propagate, 2, x, sd)
        }
        "cj_detonation" => rustm!(cj_detonation_propagate, x, sd),
        "reflected_shock" => rustm!(rsh::reflected_shock_propagate, x, sd),
        "normal_shock" => rustm!(rg::normal_shock_propagate, x, sd),
        _ => std::process::abort(),
    }
}

macro_rules! cu1 {
    ($f:ident, $x:expr, $sd:expr; $($i:literal),+ $(; $fl:expr)?) => {{
        let mut o = RmMeasuredOut { value: 0.0, std_dev: 0.0, note: 0 };
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        let code = unsafe { $f($(RmMeasured { value: $x.get($i).copied().unwrap_or(f64::NAN), std_dev: $sd.get($i).copied().unwrap_or(f64::NAN) },)+ $($fl,)? &raw mut o, NULL) };
        assert_eq!(code, 0, stringify!($f));
        vec![o]
    }};
}
macro_rules! cum {
    ($f:ident, $st:ident, $x:expr, $sd:expr; $($fld:ident),+) => {{
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        let mut o: $st<f64> = unsafe { core::mem::zeroed() };
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        let code = unsafe { $f(RmMeasured { value: $x.get(0).copied().unwrap_or(f64::NAN), std_dev: $sd.get(0).copied().unwrap_or(f64::NAN) }, RmMeasured { value: $x.get(1).copied().unwrap_or(f64::NAN), std_dev: $sd.get(1).copied().unwrap_or(f64::NAN) }, &raw mut o, NULL) };
        assert_eq!(code, 0, stringify!($f));
        vec![$(o.$fld),+]
    }};
}

fn c_u(name: &str, x: &[f64], sd: &[f64], sup: i32) -> Vec<RmMeasuredOut<f64>> {
    match name {
        "arrhenius_rate" => cu1!(rm_combustion_arrhenius_rate_u, x, sd; 0, 1, 2, 3),
        "reverse_rate_constant" => cu1!(rm_combustion_reverse_rate_constant_u, x, sd; 0, 1),
        "falloff_rate_lindemann" => cu1!(rm_combustion_falloff_rate_lindemann_u, x, sd; 0, 1, 2),
        "characteristic_velocity" => cu1!(rm_combustion_characteristic_velocity_u, x, sd; 0, 1, 2),
        "thrust_coefficient" => cu1!(rm_combustion_thrust_coefficient_u, x, sd; 0, 1, 2, 3),
        "exhaust_velocity" => cu1!(rm_combustion_exhaust_velocity_u, x, sd; 0, 1, 2, 3),
        "area_ratio_from_mach" => cu1!(rm_combustion_area_ratio_from_mach_u, x, sd; 0, 1),
        "pressure_ratio_from_mach" => cu1!(rm_combustion_pressure_ratio_from_mach_u, x, sd; 0, 1),
        "mach_from_area_ratio" => cu1!(rm_combustion_mach_from_area_ratio_u, x, sd; 0, 1; sup),
        "mach_from_shock_pressure_ratio" => {
            cu1!(rm_combustion_mach_from_shock_pressure_ratio_u, x, sd; 0, 1)
        }
        "cj_detonation" => {
            cum!(rm_combustion_cj_detonation_u, RmCombustionDetonationU, x, sd; mach, p_ratio, rho_ratio, t_ratio)
        }
        "reflected_shock" => {
            cum!(rm_combustion_reflected_shock_u, RmCombustionReflectedShockU, x, sd; mach, p_ratio, rho_ratio, t_ratio)
        }
        "normal_shock" => {
            cum!(rm_combustion_normal_shock_u, RmCombustionShockU, x, sd; mach, p_ratio, rho_ratio, t_ratio, p0_ratio)
        }
        _ => std::process::abort(),
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-300)
}

#[test]
fn replay_reference_rows_in_both_forms() {
    let mut seen = std::collections::BTreeSet::new();
    let mut rows = 0;
    for line in include_str!("../../tests/data/uncertain_reference.tsv").lines() {
        if line.starts_with('#') || line.starts_with("name") || line.is_empty() {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        let x: Vec<f64> = c[3].split(',').map(|v| v.parse().unwrap()).collect();
        let sd: Vec<f64> = x.iter().map(|v| v.abs() * 0.01).collect();
        let sup = i32::from(c[2] == "supersonic");
        let out: usize = c[4].parse().unwrap();
        let want_grad: Vec<f64> = c[6].split(',').map(|v| v.parse().unwrap()).collect();
        let n = x.len();
        let (v, s, note, g) = c_propagate(c[0], &x, &sd, sup);
        let (rv, rs, rg_) = rust_side(c[0], &x, &sd, sup == 1);
        assert_eq!(v.len(), rv.len());
        for m in 0..v.len() {
            assert_eq!(v[m].to_bits(), rv[m].to_bits(), "value bits {line}");
            assert_eq!(s[m].to_bits(), rs[m].to_bits(), "std_dev bits {line}");
            for j in 0..n {
                assert_eq!(
                    g[m * n + j].to_bits(),
                    rg_[m][j].to_bits(),
                    "gradient bits {line}"
                );
            }
        }
        for j in 0..n {
            assert!(
                close(g[out * n + j], want_grad[j]),
                "gradient {line} input {j}"
            );
        }
        if note[out] == 0 {
            let var: f64 = (0..n).map(|j| (g[out * n + j] * sd[j]).powi(2)).sum();
            assert!(close(s[out], var.sqrt()), "std_dev {line}");
        }
        let u = c_u(c[0], &x, &sd, sup);
        assert_eq!(u.len(), v.len());
        for m in 0..u.len() {
            assert_eq!(u[m].value.to_bits(), v[m].to_bits(), "u value {line}");
            assert_eq!(u[m].std_dev.to_bits(), s[m].to_bits(), "u std_dev {line}");
            assert_eq!(u[m].note, note[m], "u note {line}");
        }
        seen.insert(c[0].to_string());
        rows += 1;
    }
    assert!(rows >= 40);
    assert_eq!(seen.len(), 13);
}

#[test]
fn layout_is_frozen() {
    assert_eq!(size_of::<RmMeasured<f64>>(), 16);
    assert_eq!(offset_of!(RmMeasured<f64>, std_dev), 8);
    assert_eq!(size_of::<RmMeasuredOut<f64>>(), 24);
    assert_eq!(offset_of!(RmMeasuredOut<f64>, note), 16);
    assert_eq!(size_of::<RmMeasured<f32>>(), 8);
    assert_eq!(size_of::<RmMeasuredOut<f32>>(), 12);
    assert_eq!(offset_of!(RmMeasuredOut<f32>, note), 8);
}

fn m(value: f64, std_dev: f64) -> RmMeasured<f64> {
    RmMeasured { value, std_dev }
}

#[test]
fn errors_name_the_reason_and_write_nothing() {
    let mark = RmMeasuredOut {
        value: 7.0,
        std_dev: 8.0,
        note: 9,
    };
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let mut out = mark;
        let mut d = RmCombustionErrorDetail::default();
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        let code = unsafe {
            rm_combustion_reverse_rate_constant_u(
                m(2.0, 0.0),
                m(1.0, bad),
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(code, RM_COMBUSTION_BAD_STD_DEV + 256 * 2);
        assert_eq!(out, mark);
        let field: Vec<u8> = d
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_le_bytes()[0])
            .collect();
        assert_eq!(field, b"ln_kc");
    }
    // A nominal value outside the range is an error, as in the plain call.
    let mut out = mark;
    // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
    let code = unsafe {
        rm_combustion_arrhenius_rate_u(
            m(-1.0, 0.0),
            m(0.0, 0.0),
            m(1.0, 0.0),
            m(300.0, 1.0),
            &raw mut out,
            NULL,
        )
    };
    assert_eq!(code & 255, RM_COMBUSTION_INVALID_INPUT);
    assert_eq!(out, mark);
}

#[test]
fn null_and_invalid_inputs_write_nothing() {
    let mark = RmMeasuredOut {
        value: 7.0,
        std_dev: 8.0,
        note: 9,
    };
    // NULL output, NULL input arrays.
    // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
    let code = unsafe {
        rm_combustion_arrhenius_rate_u(
            m(1.0, 0.0),
            m(0.0, 0.0),
            m(1.0, 0.0),
            m(300.0, 1.0),
            core::ptr::null_mut(),
            NULL,
        )
    };
    assert_eq!(code & 255, RM_COMBUSTION_NULL_POINTER);
    let mut v = [mark.value];
    // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
    let code = unsafe {
        rm_combustion_reverse_rate_constant_propagate(
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            v.as_mut_ptr(),
            v.as_mut_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            NULL,
        )
    };
    assert_eq!(code & 255, RM_COMBUSTION_NULL_POINTER);
    assert_eq!(v, [7.0]);
    // A correlation matrix that is not valid.
    let (x, sd, bad) = ([2.0, 1.0], [0.1, 0.1], [1.0, 0.5, 0.2, 1.0]);
    let (mut ov, mut os, mut on) = ([mark.value], [mark.value], [5_i32]);
    // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
    let code = unsafe {
        rm_combustion_reverse_rate_constant_propagate(
            x.as_ptr(),
            sd.as_ptr(),
            bad.as_ptr(),
            ov.as_mut_ptr(),
            os.as_mut_ptr(),
            on.as_mut_ptr(),
            core::ptr::null_mut(),
            NULL,
        )
    };
    assert_eq!(code & 255, RM_COMBUSTION_BAD_CORRELATION);
    assert_eq!((ov, os, on), ([7.0], [7.0], [5]));
}

#[test]
fn near_limit_gives_status_zero_and_a_note() {
    let mut out = RmCombustionShockU::<f64> {
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        ..unsafe { core::mem::zeroed() }
    };
    let code =
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        unsafe { rm_combustion_normal_shock_u(m(1.4, 0.0), m(1.05, 0.1), &raw mut out, NULL) };
    assert_eq!(code, 0);
    assert_eq!(out.p_ratio.note, RM_COMBUSTION_NOTE_NEAR_LIMIT + 256 * 2);
    let plain: [f64; 5] =
        ricemath_combustion::rocket_gamma::normal_shock(1.4_f64, 1.05_f64).unwrap();
    assert_eq!(out.p_ratio.value.to_bits(), plain[1].to_bits());
    // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
    let text = unsafe { std::ffi::CStr::from_ptr(rm_combustion_note_text(out.p_ratio.note)) };
    assert!(text.to_str().unwrap().starts_with("near_limit"));
    // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
    let none = unsafe { std::ffi::CStr::from_ptr(rm_combustion_note_text(0)) };
    assert!(none.to_str().unwrap().starts_with("nothing"));
    // An exact input far from the limit has no note.
    let code =
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        unsafe { rm_combustion_normal_shock_u(m(1.4, 0.0), m(2.0, 0.0), &raw mut out, NULL) };
    assert_eq!((code, out.p_ratio.note, out.p_ratio.std_dev), (0, 0, 0.0));
}

#[test]
fn no_output_left_is_an_error_and_writes_nothing() {
    // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
    let mut out: RmCombustionDetonationU<f64> = unsafe { core::mem::zeroed() };
    out.mach.value = 5.0;
    let before = out;
    let code =
        // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
        unsafe { rm_combustion_cj_detonation_u(m(1.4, 0.0), m(0.0, 0.1), &raw mut out, NULL) };
    assert_eq!(code & 255, RM_COMBUSTION_UNAVAILABLE);
    assert_eq!(out, before);
}

#[test]
fn four_threads_agree() {
    let want = c_u(
        "arrhenius_rate",
        &[1.0e10, 0.5, 8000.0, 1000.0],
        &[1.0e8, 0.01, 50.0, 5.0],
        0,
    );
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..200 {
                    let got = c_u(
                        "arrhenius_rate",
                        &[1.0e10, 0.5, 8000.0, 1000.0],
                        &[1.0e8, 0.01, 50.0, 5.0],
                        0,
                    );
                    assert_eq!(got, want);
                }
            });
        }
    });
}

#[test]
fn f32_form_matches_f32_plain_bits() {
    let mut out = RmMeasuredOut::<f32> {
        value: 0.0,
        std_dev: 0.0,
        note: 0,
    };
    let a = RmMeasured::<f32> {
        value: 1.0e10,
        std_dev: 0.0,
    };
    let (b, e, t) = (
        RmMeasured::<f32> {
            value: 0.5,
            std_dev: 0.0,
        },
        RmMeasured::<f32> {
            value: 8000.0,
            std_dev: 0.0,
        },
        RmMeasured::<f32> {
            value: 1000.0,
            std_dev: 5.0,
        },
    );
    // SAFETY: every pointer passed is valid for the call; zeroed is a valid bit pattern for these plain structs.
    let code = unsafe { rm_combustion_arrhenius_rate_f32_u(a, b, e, t, &raw mut out, NULL) };
    assert_eq!(code, 0);
    let plain = rx::arrhenius_rate(1.0e10_f32, 0.5, 8000.0, 1000.0).unwrap();
    assert_eq!(out.value.to_bits(), plain.to_bits());
    assert!(out.std_dev > 0.0);
}
