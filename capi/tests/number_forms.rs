//! Coverage of the C number forms against the shared index.
use std::{collections::BTreeMap, fs, path::Path};

#[test]
fn every_index_form_has_a_binding_or_a_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let coverage = fs::read_to_string(root.join("docs/c-number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_combustion.h")).unwrap();
    let rows: BTreeMap<_, _> = coverage
        .lines()
        .skip(1)
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            ((fields[0], fields[1]), fields)
        })
        .collect();
    for line in index.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let row = rows.get(&(fields[0], fields[1])).unwrap();
        for (source, target) in [(3, 2), (5, 3), (6, 4)] {
            if fields[source] == "-" {
                assert_eq!(row[target], "-");
            } else if row[target] == "-" {
                assert!(!row[5].is_empty(), "{} has no reason", fields[1]);
            } else {
                assert!(header.contains(&format!(" {}(", row[target])));
            }
        }
    }
    for page in ["docs/c-api.md", "capi/README.md"] {
        assert!(
            fs::read_to_string(root.join(page))
                .unwrap()
                .contains("c-number-forms.tsv")
        );
    }
}

#[test]
fn errors_preserve_output_and_report_the_c_argument() {
    use ricemath_combustion_capi::{
        RmCombustionErrorDetail, RmRatio, rm_combustion_area_ratio_from_mach_ratio,
    };
    let mut out = 123.0;
    let mut detail = RmCombustionErrorDetail::default();
    let good = RmRatio { num: 7, den: 5 };
    let invalid = RmRatio { num: 1, den: 0 };
    // SAFETY: the output and detail are live, aligned, disjoint locals.
    let code = unsafe {
        rm_combustion_area_ratio_from_mach_ratio(good, invalid, &raw mut out, &raw mut detail)
    };
    assert_eq!(code, 513);
    assert_eq!(detail.code, code);
    assert_eq!(out.to_bits(), 123.0_f64.to_bits());
    // SAFETY: null output is rejected before the invalid numbers are converted.
    let code = unsafe {
        rm_combustion_area_ratio_from_mach_ratio(
            invalid,
            invalid,
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(code, 774);
    assert_eq!(detail.code, code);
}

#[test]
fn reduced_integer_ratios_cannot_bypass_precision_checks() {
    use ricemath_combustion_capi::{RmRatio, rm_combustion_reverse_rate_constant_ratio};
    let mut out = 123.0;
    // SAFETY: the output is live and aligned; detail is optional.
    let code = unsafe {
        rm_combustion_reverse_rate_constant_ratio(
            RmRatio {
                num: 18_014_398_509_481_986,
                den: 2,
            },
            RmRatio { num: 0, den: 1 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 257);
    assert_eq!(out.to_bits(), 123.0_f64.to_bits());
    // SAFETY: the output is live and aligned; detail is optional.
    let code = unsafe {
        rm_combustion_reverse_rate_constant_ratio(
            RmRatio {
                num: i64::MIN,
                den: -1,
            },
            RmRatio { num: 0, den: 1 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out.to_bits(), f64::from_bits((1023 + 63) << 52).to_bits());
}
