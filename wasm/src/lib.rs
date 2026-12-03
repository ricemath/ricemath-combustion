//! Numbered WebAssembly ABI for combustion thermochemistry.
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    #[test]
    fn given_bad_calls_when_run_then_empty_results() {
        for function in [0, 40, u32::MAX] {
            STATE.with(|s| s.borrow_mut().out.push(1.0));
            assert_eq!(run::<f64>(function), 100);
            STATE.with(|s| assert!(s.borrow().out.is_empty()));
        }
    }
    #[test]
    fn given_c_exports_when_counted_then_names_match() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = source.lines().filter(|s| s.starts_with("export!(")).map(|s| s.split(", ").nth(1).unwrap_or("").trim_start_matches("rm_combustion_")).collect();
        assert_eq!(names.len(), FUNCTION_NAMES.len());
        for (name, actual) in names.iter().zip(FUNCTION_NAMES) { assert_eq!(name.as_bytes(), actual.to_bytes()); }
    }
}
