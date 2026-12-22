//! Synthetic species: g/(RT) is the supplied constant, h/(RT)=cp/R=0, s/R=-g.
use ricemath_combustion::{Error, Float, Thermo};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Constant<T>(pub(crate) T);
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

pub(crate) fn fields(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
        .map(|line| line.split('\t').collect())
}
pub(crate) fn number(s: &str) -> f64 {
    s.parse().unwrap()
}
pub(crate) fn name(e: Error) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } | Error::OutOfRange { name } => name,
        other => panic!("{other:?}"),
    }
}
