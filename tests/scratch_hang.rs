//! scratch
use ricemath_combustion::*;
fn sp() -> [Nasa7<f64>; 5] {
    let make = |cp: f64, h: f64, s: f64| { let c = [cp, 0.0, 0.0, 0.0, 0.0, h, s]; Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap() };
    [make(3.5, -1000.0, 5.0), make(3.5, -500.0, 4.0), make(3.5, -8000.0, 6.0), make(2.5, 20000.0, 3.0), make(2.5, 15000.0, 2.0)]
}
#[test]
fn hang() {
    let th = sp();
    let f = [2.0, 0.0, 1.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0];
    let s = System::new(&th, &f, &[2.0, 2.0]).unwrap();
    let mut n = [0.0; 5];
    let mut w = vec![0.0; 100];
    let r = equilibrium_hp(&s, 1.0, 1.0, &Options::default(), &mut n, &mut w);
    std::println!("HP {r:?}");
    let r = equilibrium_sp(&s, 1.0, 1.0, &Options::default(), &mut n, &mut w);
    std::println!("SP {r:?}");
    let r = equilibrium_hp(&s, 1.0, 1.0, &Options::default(), &mut n, &mut w);
    std::println!("HP {r:?}");
}
