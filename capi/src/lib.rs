#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! dense_tests {
        ($test:ident, $t:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixture).lines().find(|r| r.starts_with("solve_dense\tm3\t-\t")).unwrap();
                let inputs = row.split('\t').nth(3).unwrap();
                let values = |key| inputs.split(';').find_map(|p| p.strip_prefix(key)).unwrap().split(',').map(|v| v.parse::<$t>().unwrap()).collect::<std::vec::Vec<_>>();
                let mut a = values("a="); let mut b = values("b=");
                let mut ca = a.clone(); let mut cb = b.clone();
                ricemath_combustion::solve_dense(3, &mut ca, &mut cb).unwrap();
                let mut detail = RmCombustionErrorDetail::default();
                // SAFETY: disjoint vectors have the stated lengths and detail is writable.
                let code = unsafe { $call(3, a.as_mut_ptr(), a.len(), b.as_mut_ptr(), b.len(), &raw mut detail) };
                assert_eq!(code, 0); assert_eq!(detail, RmCombustionErrorDetail::default());
                assert!(a.iter().zip(ca).all(|(x,y)| x.to_bits() == y.to_bits()));
                assert!(b.iter().zip(cb).all(|(x,y)| x.to_bits() == y.to_bits()));
                let before = b.clone();
                // SAFETY: buffers are valid; zero n fails validation before mutation.
                let code = unsafe { $call(0, a.as_mut_ptr(), a.len(), b.as_mut_ptr(), b.len(), &raw mut detail) };
                assert_eq!(code, RM_COMBUSTION_INVALID_INPUT + 512);
                assert_eq!(detail.field, text("a"));
                assert_eq!(detail.reason, text("must hold n * n finite values, n at least 1"));
                assert!(b.iter().zip(&before).all(|(x,y)| x.to_bits() == y.to_bits()));
                // SAFETY: null pointers are checked before buffers are borrowed.
                let code = unsafe { $call(0, a.as_mut_ptr(), a.len(), core::ptr::null_mut(), b.len(), &raw mut detail) };
                assert_eq!(code, RM_COMBUSTION_NULL_POINTER + 1024);
                assert_eq!(detail.field, text("b")); assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: null detail is permitted; the null buffer is rejected.
                assert_eq!(unsafe { $call(0, a.as_mut_ptr(), a.len(), core::ptr::null_mut(), b.len(), core::ptr::null_mut()) }, code);
            }
        };
    }
    dense_tests!(dense_f64, f64, rm_combustion_solve_dense, "../../tests/fixtures/cases.tsv");
    dense_tests!(dense_f32, f32, rm_combustion_solve_dense_f32, "../../tests/fixtures/cases_f32.tsv");
    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmCombustionErrorDetail>(), 208);
        assert_eq!([offset_of!(RmCombustionErrorDetail, code), offset_of!(RmCombustionErrorDetail, set), offset_of!(RmCombustionErrorDetail, expected), offset_of!(RmCombustionErrorDetail, found), offset_of!(RmCombustionErrorDetail, index), offset_of!(RmCombustionErrorDetail, expected_value), offset_of!(RmCombustionErrorDetail, found_value), offset_of!(RmCombustionErrorDetail, field), offset_of!(RmCombustionErrorDetail, reason)], [0,4,8,16,24,32,40,48,80]);
    }
}
