//! Validation of elementary reaction kinetic functions.
use ricemath_combustion::reaction::{arrhenius_rate, rate_of_progress, reverse_rate_constant};
use ricemath_combustion::{Error, Float};

fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse::<f64>().unwrap())
}
fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9, "{line}");
        let inputs: Vec<_> = f[2]
            .split(';')
            .map(|s| s.split_once('=').unwrap())
            .collect();
        let get = |key| inputs.iter().find(|(k, _)| *k == key).unwrap().1;
        let actual = match f[0] {
            "arrhenius_rate" => arrhenius_rate(
                number(get("a")),
                number(get("b")),
                number(get("ea_r")),
                number(get("t")),
            ),
            "reverse_rate_constant" => {
                reverse_rate_constant(number(get("kf")), number(get("ln_kc")))
            }
            "rate_of_progress" => rate_of_progress(
                number(get("kf")),
                number(get("kr")),
                &get("conc").split(',').map(number).collect::<Vec<T>>(),
                &get("nu").split(',').map(number).collect::<Vec<T>>(),
            ),
            _ => panic!("unknown function {}", f[0]),
        };
        if f[3] == "-" {
            let value = actual.unwrap().to_f64();
            let scale = number::<f64>(f[6]);
            let bound = number::<f64>(f[7]) * T::EPSILON.to_f64() * scale;
            assert!(
                (value - number::<f64>(f[4])).abs() <= bound,
                "{line}: {value}"
            );
        } else {
            assert!(matches!(actual, Err(Error::InvalidInput { .. })), "{line}");
        }
        rows += 1;
    }
    assert!(rows >= 40);
}
#[test]
fn replay_f64_and_f32() {
    replay::<f64>(include_str!("data/kinetics.tsv"));
    replay::<f32>(include_str!("data/kinetics_f32.tsv"));
}
#[test]
fn route_p_identities() {
    assert_eq!(
        arrhenius_rate(2.0_f64, 0.0, 0.0, 300.0).unwrap().to_bits(),
        2.0_f64.to_bits()
    );
    let kf = 2.0;
    let ln_kc = 0.7;
    let kr = reverse_rate_constant(kf, ln_kc).unwrap();
    let c = [1.0, 0.4];
    let nu = [-1.0, 1.0];
    let equilibrium = [1.0, ln_kc.exp()];
    let q = rate_of_progress(kf, kr, &equilibrium, &nu).unwrap();
    assert!(q.abs() <= 64.0 * f64::EPSILON * (kf + kr));
    assert_eq!(
        rate_of_progress(kf, kr, &c, &nu).unwrap(),
        -rate_of_progress(kr, kf, &c, &[1.0, -1.0]).unwrap()
    );
    assert!(
        arrhenius_rate(1.0, 1.0, 1000.0, 1200.0).unwrap()
            > arrhenius_rate(1.0, 1.0, 1000.0, 1000.0).unwrap()
    );
}
