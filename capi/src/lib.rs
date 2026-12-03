#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! dense_tests {
        ($test:ident, $t:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixture).lines().find(|r| r.starts_with("solve_dense\tm3\t-\t")).unwrap();
                let inputs = row.split(t).nth(3).unwrap();
                let values = |key| inputs.split(
