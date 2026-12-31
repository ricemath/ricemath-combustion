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
#[test]
fn hang2() {
    let th = sp();
    let f = [2.0, 0.0, 1.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0];
    let s = System::new(&th, &f, &[2.0, 2.0]).unwrap();
    let mut n = [0.0; 5];
    let mut w = vec![0.0; 100];
    let o = Options::default();
    let r = equilibrium_hp(&s, 1.0, 1.0, &o, &mut n, &mut w).unwrap();
    let sc = mixture_s_r(&th, &n, r.t, 1.0).unwrap();
    std::println!("sc {sc} {n:?}");
    for p in [0.25, 0.4, 0.5, 0.6, 0.8, 0.95] {
        let t0 = std::time::Instant::now();
        let r = equilibrium_sp(&s, sc, p, &o, &mut n, &mut w);
        std::println!("p {p} {r:?} {:?}", t0.elapsed());
    }
}
#[test]
fn hang3() {
    let th = sp();
    let f = [2.0, 0.0, 1.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0];
    let s = System::new(&th, &f, &[2.0, 2.0]).unwrap();
    let mut n = [0.0; 5];
    let mut w = vec![0.0; 100];
    let o = Options::default();
    let r = rocket_shifting(&s, &[0.032, 0.002, 0.017, 0.016, 0.001], 1.0, 1.0, 20.0, &o, &mut n, &mut w);
    std::println!("RS {r:?}");
}
