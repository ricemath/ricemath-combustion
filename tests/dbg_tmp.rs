//! tmp
use ricemath_combustion::rocket_gamma::*;
use ricemath_combustion::reflected_shock::*;
use ricemath_combustion::flame::*;
use ricemath_combustion::falloff::*;
use ricemath_combustion::reaction::*;
use ricemath_combustion::uncertain::Measured;
fn m(v:f64,s:f64)->Measured<f64>{Measured::new(v,s).unwrap()}
fn e(v:f64)->Measured<f64>{Measured::exact(v)}
#[test] fn t(){
 println!("A {:?}", thrust_coefficient_u(m(1.2,0.01), e(1.0), e(0.0), e(10.0)));
 println!("B {:?}", arrhenius_rate_u(e(1e10), e(0.5), e(8000.0), m(1000.0,400.0)));
 println!("C {:?}", reflected_shock_u(e(1.4), m(1.05,0.05)));
 println!("D {:?}", cj_detonation_u(m(1.05,0.04), e(5.0)));
 println!("E {:?}", falloff_rate_lindemann_u(e(1e3), e(1e9), m(1.0,0.4)));
 println!("F {:?}", thrust_coefficient_u(e(1.2), m(0.99,0.01), e(0.01), e(10.0)));
}
