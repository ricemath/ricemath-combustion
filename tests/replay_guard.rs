//! The replay helper accepts exact data and rejects wrong results. The accept tests feed the
//! helper the fixture values themselves (no function of the crate), so they prove that the
//! bounds of every function of the plan hold for exact data; each `should_panic` test gives
//! the helper a broken result and expects the panic with the list of failed rows.

mod common;

use common::{Case, PLAN};
use ricemath_combustion::{Error, Float};

/// A name that lives as long as the program (the error names are `&'static str`).
fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

/// The oracle itself: the row's value at its index, or the error that the row names.
fn oracle<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let e = c.error.as_str();
    if e == "-" {
        return Ok(vec![(c.index.clone(), T::from_f64(c.o))]);
    }
    if let Some(name) = e.strip_prefix("InvalidInput:") {
        return Err(Error::InvalidInput {
            name: leak(name),
            reason: "the oracle",
        });
    }
    if let Some(name) = e.strip_prefix("OutOfRange:") {
        return Err(Error::OutOfRange { name: leak(name) });
    }
    Err(match e {
        "NoSolution" => Error::NoSolution {
            reason: "the oracle",
        },
        "NoConvergence" => Error::NoConvergence { iterations: 1 },
        _ => Error::Singular,
    })
}

#[test]
fn exact_data_passes_every_function_f64() {
    for f in PLAN {
        let r = common::replay::<f64, _>(f, oracle);
        assert!(r.worst <= 1.0, "{f}: {r:?}");
    }
}

#[test]
fn exact_data_passes_every_function_f32() {
    for f in PLAN {
        let r = common::replay::<f32, _>(f, oracle);
        assert!(r.worst <= 1.0, "{f}: {r:?}");
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_by_its_bound_fails() {
    common::replay::<f64, _>("nasa7_h_rt", |c: &Case| {
        let mut out = oracle::<f64>(c)?;
        for (_, v) in &mut out {
            *v = *v * (1.0 + 1e-9) + 1e-9;
        }
        Ok(out)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_mole_number_fails() {
    common::replay::<f32, _>("equilibrium_tp", |c: &Case| {
        let mut out = oracle::<f32>(c)?;
        for (_, v) in &mut out {
            *v *= 1.01;
        }
        Ok(out)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_error_fails() {
    common::replay::<f64, _>("solve_dense", |c: &Case| match oracle::<f64>(c) {
        Err(Error::Singular) => Err(Error::NoSolution { reason: "x" }),
        other => other,
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_missing_output_fails() {
    common::replay::<f64, _>("rocket_frozen", |c: &Case| {
        oracle::<f64>(c).map(|v| {
            v.into_iter()
                .map(|(_, y)| ("other".to_string(), y))
                .collect()
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_for_an_error_row_fails() {
    common::replay::<f64, _>("mixture_s_r", |c: &Case| {
        Ok(vec![(
            c.index.clone(),
            if c.o.is_nan() { 1.0 } else { c.o },
        )])
    });
}
