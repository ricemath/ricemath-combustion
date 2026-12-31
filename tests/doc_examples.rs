//! Executable README examples and documentation acceptance checks.
use core::cell::RefCell;
use ricemath_combustion::Error;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// This macro takes the place of `println!`, so that a test can read the text that an example prints.
macro_rules! println {
    ($($arg:tt)*) => {
        {
            let text = format!($($arg)*);
            $crate::OUT.with(|out| {
                out.borrow_mut().push_str(&text);
                out.borrow_mut().push('\n');
            })
        }
    };
}

// Each example below is a copy of one block of README.md. The test `readme_examples_run` checks the
// copy against the README and compares the printed text with the text block after the example.
mod quick_start_result {
    use ricemath_combustion::{Error, Nasa7, mixture_h_r, temperature_from_enthalpy};

    fn main() -> Result<(), Error> {
        let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
        let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
        let moles = [1.0];
        let h_r = mixture_h_r(&species, &moles, 1800.0)?;
        let temperature = temperature_from_enthalpy(&species, &moles, h_r)?;
        println!("H/R = {h_r:.2} mol K, T = {temperature:.3} K");
        Ok(())
    }
    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

#[rustfmt::skip] // the README copy keeps the block in the match arm
mod quick_start_error {
    use ricemath_combustion::{Error, Nasa7};

    fn main() -> Result<(), Error> {
        let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
        // The middle temperature is below the low temperature.
        match Nasa7::new(1000.0_f64, 200.0, 6000.0, c, c) {
            Ok(_) => println!("species made"),
            Err(Error::InvalidInput { name, .. }) => {
                println!("bad input: {name}");
            }
            Err(other) => return Err(other),
        }
        Ok(())
    }
    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

fn ex_nasa7_new() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, Thermo};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let (low, high) = species[0].t_range();
    println!("valid from {low} K to {high} K");
    Ok::<(), Error>(())
}

fn ex_nasa9_new() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa9, Thermo};
    let c = [0.0, 0.0, 3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let species = Nasa9::new(&[200.0_f64, 6000.0], &[c])?;
    println!("cp/R at 1000 K = {:.3}", species.cp_r(1000.0)?);
    Ok::<(), Error>(())
}

fn ex_system_new() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, System};
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
    let formula = [2.0, 1.0];
    let b = [2.0];
    let system = System::new(&species, &formula, &b)?;
    println!(
        "{} elements, {} species",
        system.elements(),
        system.species()
    );
    Ok::<(), Error>(())
}

fn ex_options_validate() -> Result<(), Error> {
    use ricemath_combustion::{Error, Options};
    let mut options = Options::<f64>::default();
    options.validate()?;
    println!("default settings: valid");
    options.max_iter = 0;
    println!("max_iter = 0: {}", options.validate().unwrap_err());
    Ok::<(), Error>(())
}

fn ex_mixture_cp_r() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, mixture_cp_r};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    println!("Cp/R = {:.4} mol", mixture_cp_r(&species, &n, 1500.0)?);
    Ok::<(), Error>(())
}

fn ex_mixture_h_r() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, mixture_h_r};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    println!("H/R = {:.2} mol K", mixture_h_r(&species, &n, 1500.0)?);
    Ok::<(), Error>(())
}

fn ex_mixture_s_r() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, mixture_s_r};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    println!("S/R = {:.4} mol", mixture_s_r(&species, &n, 1500.0, 1.0)?);
    Ok::<(), Error>(())
}

fn ex_temperature_from_enthalpy() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, temperature_from_enthalpy};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    let t = temperature_from_enthalpy(&species, &n, 3500.0)?;
    println!("T = {t:.3} K");
    Ok::<(), Error>(())
}

fn ex_temperature_from_entropy() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, temperature_from_entropy};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    let t = temperature_from_entropy(&species, &n, 30.0, 1.0)?;
    println!("T = {t:.3} K");
    Ok::<(), Error>(())
}

fn ex_element_totals() -> Result<(), Error> {
    use ricemath_combustion::{Error, element_totals};
    let formula = [2.0, 1.0, 0.0, 1.0, 1.0, 1.0]; // 2 elements x 3 species
    let n = [1.0, 2.0, 0.5];
    let mut b = [0.0; 2];
    element_totals(&formula, &n, &mut b)?;
    println!("element moles = {b:?}");
    Ok::<(), Error>(())
}

fn ex_stoichiometric_ratio() -> Result<(), Error> {
    use ricemath_combustion::{Error, stoichiometric_ratio};
    let valence = [4.0, 1.0, -2.0]; // C, H, O
    let fuel = [1.0, 4.0, 0.0]; // CH4
    let oxidizer = [0.0, 0.0, 2.0]; // O2
    println!(
        "{} mol O2 for 1 mol CH4",
        stoichiometric_ratio(&valence, &fuel, &oxidizer)?
    );
    Ok::<(), Error>(())
}

fn ex_equivalence_ratio() -> Result<(), Error> {
    use ricemath_combustion::{Error, equivalence_ratio};
    let valence = [4.0, 1.0, -2.0]; // C, H, O
    let fuel = [1.0, 4.0, 0.0]; // CH4
    let oxidizer = [0.0, 0.0, 2.0]; // O2
    println!(
        "phi = {}",
        equivalence_ratio(&valence, &fuel, &oxidizer, 4.0)?
    );
    Ok::<(), Error>(())
}

fn ex_reaction_h_r() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, reaction_h_r};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    println!(
        "dH/R = {:.1} K",
        reaction_h_r(&species, &[-1.0, 1.0], 1000.0)?
    );
    Ok::<(), Error>(())
}

fn ex_reaction_ln_kp() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, reaction_ln_kp};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    println!(
        "ln Kp = {:.4}",
        reaction_ln_kp(&species, &[-1.0, 1.0], 1000.0)?
    );
    Ok::<(), Error>(())
}

fn ex_mixture_u_r() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, mixture_u_r};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    println!("U/R = {:.2} mol K", mixture_u_r(&species, &n, 1500.0)?);
    Ok::<(), Error>(())
}

fn ex_flame_temperature_hp() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, flame_temperature_hp};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    let reactants = [1.0, 0.0];
    let products = [0.0, 1.0];
    let t = flame_temperature_hp(&species, &reactants, 300.0, &products)?;
    println!("T = {t:.2} K");
    Ok::<(), Error>(())
}

fn ex_flame_temperature_uv() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, flame_temperature_uv};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    let reactants = [1.0, 0.0];
    let products = [0.0, 1.0];
    let t = flame_temperature_uv(&species, &reactants, 300.0, &products)?;
    println!("T = {t:.2} K");
    Ok::<(), Error>(())
}

fn ex_explosion_pressure_ratio() -> Result<(), Error> {
    use ricemath_combustion::{Error, explosion_pressure_ratio};
    let ratio = explosion_pressure_ratio(&[1.0, 2.0], 300.0, &[2.0, 1.0], 2400.0)?;
    println!("p2/p1 = {ratio:.3}");
    Ok::<(), Error>(())
}

fn ex_flame_temperature_hp_loss() -> Result<(), Error> {
    use ricemath_combustion::flame::flame_temperature_hp_loss;
    use ricemath_combustion::{Error, Nasa7};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    let reactants = [1.0, 0.0];
    let products = [0.0, 1.0];
    let t = flame_temperature_hp_loss(&species, &reactants, 300.0, &products, 500.0)?;
    println!("T = {t:.2} K");
    Ok::<(), Error>(())
}

fn ex_preheat_temperature_hp() -> Result<(), Error> {
    use ricemath_combustion::flame::preheat_temperature_hp;
    use ricemath_combustion::{Error, Nasa7};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    let reactants = [1.0, 0.0];
    let products = [0.0, 1.0];
    let t = preheat_temperature_hp(&species, &reactants, &products, 1200.0)?;
    println!("preheat = {t:.2} K");
    Ok::<(), Error>(())
}

fn ex_cj_detonation() -> Result<(), Error> {
    use ricemath_combustion::Error;
    use ricemath_combustion::flame::cj_detonation;
    let r = cj_detonation(1.2_f64, 5.0)?;
    println!("{r:.4?}");
    Ok::<(), Error>(())
}

fn ex_equilibrium_work_len() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, System, equilibrium_work_len};
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
    let system = System::new(&species, &[2.0, 1.0], &[2.0])?;
    println!(
        "{} values",
        equilibrium_work_len(system.elements(), system.species())
    );
    Ok::<(), Error>(())
}

fn ex_equilibrium_tp() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, Options, System, equilibrium_tp};
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
    let formula = [2.0, 1.0];
    let b = [2.0];
    let system = System::new(&species, &formula, &b)?;
    let mut n = [0.0; 2];
    let mut work = [0.0; 10];
    let r = equilibrium_tp(&system, 1000.0, 1.0, &Options::default(), &mut n, &mut work)?;
    println!("T = {} K, total = {} mol, n = {n:?}", r.t, r.n_total);
    Ok::<(), Error>(())
}

fn ex_equilibrium_hp() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, Options, System, equilibrium_hp, mixture_h_r};
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
    let formula = [2.0, 1.0];
    let b = [2.0];
    let system = System::new(&species, &formula, &b)?;
    let mut n = [0.0; 2];
    let mut work = [0.0; 10];
    let h_r = mixture_h_r(&species, &[1.0, 0.0], 1500.0)?;
    let r = equilibrium_hp(&system, h_r, 1.0, &Options::default(), &mut n, &mut work)?;
    println!("T = {:.3} K, total = {:.4} mol", r.t, r.n_total);
    Ok::<(), Error>(())
}

fn ex_equilibrium_sp() -> Result<(), Error> {
    use ricemath_combustion::{
        Error, Nasa7, Options, System, equilibrium_sp, equilibrium_tp, mixture_s_r,
    };
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
    let formula = [2.0, 1.0];
    let b = [2.0];
    let system = System::new(&species, &formula, &b)?;
    let mut n = [0.0; 2];
    let mut work = [0.0; 10];
    let options = Options::default();
    equilibrium_tp(&system, 1500.0, 1.0, &options, &mut n, &mut work)?;
    let s_r = mixture_s_r(&species, &n, 1500.0, 1.0)?;
    let r = equilibrium_sp(&system, s_r, 1.0, &Options::default(), &mut n, &mut work)?;
    println!("T = {:.3} K, total = {:.4} mol", r.t, r.n_total);
    Ok::<(), Error>(())
}

fn ex_solve_dense() -> Result<(), Error> {
    use ricemath_combustion::{Error, solve_dense};
    let mut a = [2.0_f64, 1.0, 1.0, 3.0]; // row by row
    let mut b = [3.0, 5.0];
    solve_dense(2, &mut a, &mut b)?;
    println!("x = {b:.4?}");
    Ok::<(), Error>(())
}

fn ex_characteristic_velocity() -> Result<(), Error> {
    use ricemath_combustion::{Error, characteristic_velocity};
    let c = characteristic_velocity(1.2_f64, 350.0, 3200.0)?;
    println!("c* = {c:.2} m/s");
    Ok::<(), Error>(())
}

fn ex_thrust_coefficient() -> Result<(), Error> {
    use ricemath_combustion::{Error, thrust_coefficient};
    let cf = thrust_coefficient(1.2_f64, 0.02, 0.01, 10.0)?;
    println!("Cf = {cf:.4}");
    Ok::<(), Error>(())
}

fn ex_exhaust_velocity() -> Result<(), Error> {
    use ricemath_combustion::{Error, exhaust_velocity};
    let v = exhaust_velocity(1.2_f64, 350.0, 3200.0, 0.02)?;
    println!("ve = {v:.2} m/s");
    Ok::<(), Error>(())
}

fn ex_area_ratio_from_mach() -> Result<(), Error> {
    use ricemath_combustion::{Error, area_ratio_from_mach};
    let a = area_ratio_from_mach(1.2_f64, 2.5)?;
    println!("A/At = {a:.4}");
    Ok::<(), Error>(())
}

fn ex_pressure_ratio_from_mach() -> Result<(), Error> {
    use ricemath_combustion::{Error, pressure_ratio_from_mach};
    let p = pressure_ratio_from_mach(1.2_f64, 2.5)?;
    println!("p/pc = {p:.5}");
    Ok::<(), Error>(())
}

fn ex_mach_from_area_ratio() -> Result<(), Error> {
    use ricemath_combustion::{Error, mach_from_area_ratio};
    let m = mach_from_area_ratio(1.2_f64, 4.0, true)?;
    println!("Mach = {m:.4}");
    Ok::<(), Error>(())
}

fn ex_normal_shock() -> Result<(), Error> {
    use ricemath_combustion::Error;
    use ricemath_combustion::rocket_gamma::normal_shock;
    let s = normal_shock(1.4_f64, 2.0)?;
    println!("{s:.4?}");
    Ok::<(), Error>(())
}

fn ex_mach_from_shock_pressure_ratio() -> Result<(), Error> {
    use ricemath_combustion::Error;
    use ricemath_combustion::rocket_gamma::mach_from_shock_pressure_ratio;
    let m = mach_from_shock_pressure_ratio(1.4_f64, 4.5)?;
    println!("Mach = {m:.4}");
    Ok::<(), Error>(())
}

fn ex_frozen_gamma() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, frozen_gamma};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    println!("gamma = {:.4}", frozen_gamma(&species, &n, 1500.0)?);
    Ok::<(), Error>(())
}

fn ex_frozen_sound_speed() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, frozen_sound_speed};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    println!(
        "a = {:.2} m/s",
        frozen_sound_speed(&species, &n, &[0.02], 1500.0)?
    );
    Ok::<(), Error>(())
}

fn ex_rocket_frozen() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, rocket_frozen};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let n = [1.0];
    let r = rocket_frozen(&species, &n, &[0.02], 3000.0, 50.0)?;
    println!(
        "exit T = {:.1} K, exit velocity = {:.1} m/s, area ratio = {:.3}",
        r.t_exit, r.velocity_exit, r.area_ratio
    );
    Ok::<(), Error>(())
}

fn ex_rocket_shifting() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, Options, System, mixture_h_r, rocket_shifting};
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
    let formula = [2.0, 1.0];
    let b = [2.0];
    let system = System::new(&species, &formula, &b)?;
    let mut n = [0.0; 2];
    let mut work = [0.0; 10];
    let h_r = mixture_h_r(&species, &[1.0, 0.0], 3000.0)?;
    let r = rocket_shifting(
        &system,
        &[0.032, 0.016],
        h_r,
        50.0,
        50.0,
        &Options::default(),
        &mut n,
        &mut work,
    )?;
    println!(
        "exit T = {:.1} K, exit velocity = {:.1} m/s",
        r.t_exit, r.velocity_exit
    );
    Ok::<(), Error>(())
}

fn ex_reaction_s_r() -> Result<(), Error> {
    use ricemath_combustion::reaction::reaction_s_r;
    use ricemath_combustion::{Error, Nasa7};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    println!(
        "dS/R = {:.4}",
        reaction_s_r(&species, &[-1.0, 1.0], 1000.0)?
    );
    Ok::<(), Error>(())
}

fn ex_reaction_cp_r() -> Result<(), Error> {
    use ricemath_combustion::reaction::reaction_cp_r;
    use ricemath_combustion::{Error, Nasa7};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    println!(
        "dCp/R = {:.4}",
        reaction_cp_r(&species, &[-1.0, 1.0], 1000.0)?
    );
    Ok::<(), Error>(())
}

fn ex_reaction_ln_kc() -> Result<(), Error> {
    use ricemath_combustion::reaction::reaction_ln_kc;
    use ricemath_combustion::{Error, Nasa7};
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    println!(
        "ln Kc = {:.4}",
        reaction_ln_kc(&species, &[-1.0, 1.0], 1000.0, 1.0)?
    );
    Ok::<(), Error>(())
}

fn ex_arrhenius_rate() -> Result<(), Error> {
    use ricemath_combustion::Error;
    use ricemath_combustion::reaction::arrhenius_rate;
    let k = arrhenius_rate(1.0e10_f64, 0.5, 15000.0, 1500.0)?;
    println!("kf = {k:.6e}");
    Ok::<(), Error>(())
}

fn ex_reverse_rate_constant() -> Result<(), Error> {
    use ricemath_combustion::Error;
    use ricemath_combustion::reaction::reverse_rate_constant;
    let kr = reverse_rate_constant(2.0e6_f64, 3.0)?;
    println!("kr = {kr:.6e}");
    Ok::<(), Error>(())
}

fn ex_rate_of_progress() -> Result<(), Error> {
    use ricemath_combustion::Error;
    use ricemath_combustion::reaction::rate_of_progress;
    let q = rate_of_progress(2.0_f64, 0.5, &[1.0, 0.2], &[-1.0, 1.0])?;
    println!("q = {q:.4}");
    Ok::<(), Error>(())
}

type Example = fn() -> Result<(), Error>;

const EXAMPLES: &[(&str, Example)] = &[
    ("quick start result", quick_start_result::run),
    ("quick start error", quick_start_error::run),
    ("Nasa7::new", ex_nasa7_new),
    ("Nasa9::new", ex_nasa9_new),
    ("System::new", ex_system_new),
    ("Options::validate", ex_options_validate),
    ("mixture_cp_r", ex_mixture_cp_r),
    ("mixture_h_r", ex_mixture_h_r),
    ("mixture_s_r", ex_mixture_s_r),
    ("temperature_from_enthalpy", ex_temperature_from_enthalpy),
    ("temperature_from_entropy", ex_temperature_from_entropy),
    ("element_totals", ex_element_totals),
    ("stoichiometric_ratio", ex_stoichiometric_ratio),
    ("equivalence_ratio", ex_equivalence_ratio),
    ("reaction_h_r", ex_reaction_h_r),
    ("reaction_ln_kp", ex_reaction_ln_kp),
    ("mixture_u_r", ex_mixture_u_r),
    ("flame_temperature_hp", ex_flame_temperature_hp),
    ("flame_temperature_uv", ex_flame_temperature_uv),
    ("explosion_pressure_ratio", ex_explosion_pressure_ratio),
    ("flame_temperature_hp_loss", ex_flame_temperature_hp_loss),
    ("preheat_temperature_hp", ex_preheat_temperature_hp),
    ("cj_detonation", ex_cj_detonation),
    ("equilibrium_work_len", ex_equilibrium_work_len),
    ("equilibrium_tp", ex_equilibrium_tp),
    ("equilibrium_hp", ex_equilibrium_hp),
    ("equilibrium_sp", ex_equilibrium_sp),
    ("solve_dense", ex_solve_dense),
    ("characteristic_velocity", ex_characteristic_velocity),
    ("thrust_coefficient", ex_thrust_coefficient),
    ("exhaust_velocity", ex_exhaust_velocity),
    ("area_ratio_from_mach", ex_area_ratio_from_mach),
    ("pressure_ratio_from_mach", ex_pressure_ratio_from_mach),
    ("mach_from_area_ratio", ex_mach_from_area_ratio),
    ("normal_shock", ex_normal_shock),
    (
        "mach_from_shock_pressure_ratio",
        ex_mach_from_shock_pressure_ratio,
    ),
    ("frozen_gamma", ex_frozen_gamma),
    ("frozen_sound_speed", ex_frozen_sound_speed),
    ("rocket_frozen", ex_rocket_frozen),
    ("rocket_shifting", ex_rocket_shifting),
    ("reaction_s_r", ex_reaction_s_r),
    ("reaction_cp_r", ex_reaction_cp_r),
    ("reaction_ln_kc", ex_reaction_ln_kc),
    ("arrhenius_rate", ex_arrhenius_rate),
    ("reverse_rate_constant", ex_reverse_rate_constant),
    ("rate_of_progress", ex_rate_of_progress),
];

// The README breaks its lines at 72 characters, so it has trailing commas that this file does not.
fn compact(s: &str) -> String {
    let joined: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    joined.replace(",)", ")").replace(",}", "}")
}

fn printed(run: fn() -> Result<(), Error>) -> String {
    OUT.with(|out| out.borrow_mut().clear());
    run().unwrap();
    OUT.with(|out| out.borrow().clone())
}

// Given the README examples, when each one runs, then it prints the text of the block after it.
#[test]
fn readme_examples_run() {
    let readme = include_str!("../README.md");
    let source = compact(include_str!("doc_examples.rs"));
    let chunks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(chunks.len(), EXAMPLES.len());
    for (chunk, (name, run)) in chunks.iter().zip(EXAMPLES) {
        let (code, after) = chunk.split_once("```\n").unwrap();
        let shown = after.split_once("```text\n").unwrap().1;
        let shown = shown.split("```").next().unwrap();
        assert!(source.contains(&compact(code)), "example drift: {name}");
        assert_eq!(printed(*run), shown, "printed result differs: {name}");
    }
}

// Given the examples, when this test is run with --ignored, then it prints each result for the README.
#[test]
#[ignore = "prints the results that the README shows"]
fn dump_example_outputs() {
    for (name, run) in EXAMPLES {
        print!("@@@ {name}\n{}", printed(*run));
    }
}

// The text after `key =`; an array that cargo wrote over several lines is returned whole.
fn value<'a>(source: &'a str, key: &str) -> &'a str {
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let Some((name, rest)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != key {
            continue;
        }
        let rest = rest.trim();
        if rest.starts_with('[') && !rest.ends_with(']') {
            let end = source[start..].find(']').unwrap() + start + 1;
            let from = source[start..].find('=').unwrap() + start + 1;
            return source[from..end].trim();
        }
        return rest;
    }
    panic!("key {key} not found");
}

fn strings(value: &str) -> Vec<&str> {
    value
        .trim_matches(['[', ']'])
        .split(',')
        .map(|item| item.trim().trim_matches('"'))
        .filter(|s| !s.is_empty())
        .collect()
}

// Given package and repository metadata, when parsed, then search fields meet their limits.
#[test]
fn metadata_search_fields_meet_limits() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = std::fs::read_to_string("docs/metadata.toml").unwrap();
    assert!(value(cargo, "description").trim_matches('"').len() <= 200);
    assert!(value(&metadata, "description").trim_matches('"').len() <= 350);
    for (source, key, limit) in [(cargo, "keywords", 5), (&metadata, "topics", 20)] {
        let entries = strings(value(source, key));
        assert!(!entries.is_empty() && entries.len() <= limit);
        assert!(entries.iter().all(|entry| {
            entry
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        }));
    }
    let categories = strings(value(cargo, "categories"));
    assert_ne!(categories.len(), 0);
    assert!(
        categories
            .iter()
            .all(|c| ["science", "mathematics", "no-std"].contains(c))
    );
    assert!((10..=20).contains(&strings(value(&metadata, "search_phrases")).len()));
}

// Given the first four guide pages, when read, then each has task sections and tested Rust.
#[test]
fn guide_pages_have_sections_and_matching_examples() {
    let source = include_str!("doc_examples.rs");
    let compact = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    for page in [
        "nasa-species-polynomials",
        "mixture-properties-and-temperature",
        "reaction-enthalpy-and-stoichiometry",
        "gas-phase-chemical-equilibrium",
        "adiabatic-flame-temperature",
        "ideal-rocket-performance",
    ] {
        let guide = std::fs::read_to_string(format!("docs/guide/{page}.md")).unwrap();
        assert!(guide.lines().count() <= 70, "page too long: {page}");
        for section in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(section), "missing {section}: {page}");
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "expected one complete example: {page}");
        for block in blocks {
            let body = block.split("```").next().unwrap();
            assert!(
                compact(source).contains(&compact(body)),
                "example drift: {page}"
            );
        }
    }
}

// Given the synthetic nasa-species-polynomials inputs, when evaluated, then the example succeeds.
#[test]
fn nasa_species_polynomials_block_1() -> Result<(), Error> {
    use ricemath_combustion::{Error, GAS_CONSTANT, Nasa7, Nasa9, Thermo};
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let seven = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?;
    let a = [0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let nine = Nasa9::new(&[200.0, 6000.0], &[a])?;
    let t = 1000.0; // K
    println!("cp = {} J/(mol K)", seven.cp_r(t)? * GAS_CONSTANT);
    println!("h = {} J/mol", seven.h_rt(t)? * GAS_CONSTANT * t);
    println!("s = {} J/(mol K)", seven.s_r(t)? * GAS_CONSTANT);
    println!("g = {} J/mol", seven.g_rt(t)? * GAS_CONSTANT * t);
    println!("NASA9 cp/R = {}", nine.cp_r(t)?);
    assert_eq!(nine.cp_r(t)?, 2.5);
    assert!(matches!(
        seven.cp_r(0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    Ok::<(), Error>(())
}

// Given the synthetic mixture-properties-and-temperature inputs, when evaluated, then the example succeeds.
#[test]
fn mixture_properties_and_temperature_block_1() -> Result<(), Error> {
    use ricemath_combustion::{
        Error, GAS_CONSTANT, Nasa7, mixture_cp_r, mixture_h_r, mixture_s_r,
        temperature_from_enthalpy, temperature_from_entropy,
    };
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
    let n = [1.0, 3.0]; // mol
    let t = 1800.0; // K
    let p_ratio = 1.0; // p / reference pressure
    let h_r = mixture_h_r(&species, &n, t)?;
    let s_r = mixture_s_r(&species, &n, t, p_ratio)?;
    let from_h = temperature_from_enthalpy(&species, &n, h_r)?;
    let from_s = temperature_from_entropy(&species, &n, s_r, p_ratio)?;
    println!(
        "Cp = {} J/K, H = {} J, S = {} J/K",
        mixture_cp_r(&species, &n, t)? * GAS_CONSTANT,
        h_r * GAS_CONSTANT,
        s_r * GAS_CONSTANT
    );
    println!("T from H = {from_h} K; T from S = {from_s} K");
    assert!((from_h - t).abs() < 1e-9 && (from_s - t).abs() < 1e-9);
    Ok::<(), Error>(())
}

// Given the synthetic reaction-enthalpy-and-stoichiometry inputs, when evaluated, then the example succeeds.
#[test]
fn reaction_enthalpy_and_stoichiometry_block_1() -> Result<(), Error> {
    use ricemath_combustion::{
        Error, GAS_CONSTANT, Nasa7, element_totals, equivalence_ratio, reaction_h_r,
        reaction_ln_kp, stoichiometric_ratio,
    };
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let d = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?,
        Nasa7::new(200.0, 1000.0, 6000.0, d, d)?,
    ];
    let nu = [-1.0, 1.0]; // reactant negative, product positive
    let t = 1000.0; // K
    println!(
        "reaction enthalpy = {} J/mol of reaction; ln Kp = {}",
        reaction_h_r(&species, &nu, t)? * GAS_CONSTANT,
        reaction_ln_kp(&species, &nu, t)?
    );
    let mut b = [0.0];
    element_totals(&[2.0, 2.0], &[1.0, 3.0], &mut b)?;
    println!("element totals = {b:?} mol of atoms");
    let (v, fuel, oxidizer) = ([1.0, -2.0], [2.0, 0.0], [0.0, 2.0]);
    let ratio = stoichiometric_ratio(&v, &fuel, &oxidizer)?;
    let phi = equivalence_ratio(&v, &fuel, &oxidizer, ratio)?;
    println!("stoichiometric oxidizer/fuel = {ratio}; equivalence ratio = {phi}");
    assert_eq!(phi, 1.0);
    Ok::<(), Error>(())
}

// Given the synthetic gas-phase-chemical-equilibrium inputs, when evaluated, then the example succeeds.
#[test]
fn gas_phase_chemical_equilibrium_block_1() -> Result<(), Error> {
    use ricemath_combustion::{
        Error, Nasa7, Options, System, element_totals, equilibrium_tp, equilibrium_work_len,
    };
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
    let formula = [2.0, 1.0]; // one element row; molecule then atom
    let b = [2.0]; // mol of atoms
    let system = System::new(&species, &formula, &b)?;
    let mut n = [0.0; 2]; // cold start; overwritten with mol of species
    let mut work = [0.0; 10]; // (elements + 1)(elements + 2) + 2 * species
    assert_eq!(
        work.len(),
        equilibrium_work_len(system.elements(), system.species())
    );
    let state = equilibrium_tp(&system, 1000.0, 1.0, &Options::default(), &mut n, &mut work)?;
    println!(
        "T = {} K, total = {} mol, species = {n:?} mol",
        state.t, state.n_total
    );
    let mut balanced = [0.0];
    element_totals(&formula, &n, &mut balanced)?;
    assert!((balanced[0] - b[0]).abs() < 1e-9);
    Ok::<(), Error>(())
}

// Given the synthetic adiabatic-flame-temperature inputs, when evaluated, then the example succeeds.
#[test]
fn adiabatic_flame_temperature_block_1() -> Result<(), Error> {
    use ricemath_combustion::{
        Error, Nasa7, explosion_pressure_ratio, flame_temperature_hp, flame_temperature_uv,
    };
    let a = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3500.0, 10.0];
    let species = [
        Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
        Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
    ];
    let (reactants, products) = ([1.0, 0.0], [0.0, 1.0]); // mol
    let t_reactants = 300.0; // K
    let t_hp = flame_temperature_hp(&species, &reactants, t_reactants, &products)?;
    let t_uv = flame_temperature_uv(&species, &reactants, t_reactants, &products)?;
    let ratio = explosion_pressure_ratio(&reactants, t_reactants, &products, t_uv)?;
    println!("T(HP) = {t_hp} K, T(UV) = {t_uv} K, p2/p1 = {ratio}");
    assert!((t_hp - 1300.0).abs() < 1e-6 && (t_uv - 1700.0).abs() < 1e-6);
    assert!((ratio - t_uv / t_reactants).abs() < 1e-9);
    Ok::<(), Error>(())
}

// Given the synthetic ideal-rocket-performance inputs, when evaluated, then frozen equals constant gamma.
#[test]
fn ideal_rocket_performance_block_1() -> Result<(), Error> {
    use ricemath_combustion::{
        Error, GAS_CONSTANT, Nasa7, characteristic_velocity, exhaust_velocity, frozen_gamma,
        rocket_frozen, thrust_coefficient,
    };
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let (n, molar_mass) = ([1.0], [0.028]); // mol; kg/mol
    let (t_c, pc_pe) = (3000.0, 20.0); // K; chamber / exit pressure
    let gamma = frozen_gamma(&species, &n, t_c)?;
    let r_specific = GAS_CONSTANT / molar_mass[0]; // J/(kg K)
    let cstar = characteristic_velocity(gamma, r_specific, t_c)?;
    let u_e = exhaust_velocity(gamma, r_specific, t_c, 1.0 / pc_pe)?;
    let rocket = rocket_frozen(&species, &n, &molar_mass, t_c, pc_pe)?;
    println!(
        "c* = {cstar} m/s, exit velocity = {u_e} m/s, Cf = {}",
        rocket.cf
    );
    let area_ratio = rocket.area_ratio;
    let cf = thrust_coefficient(gamma, 1.0 / pc_pe, 1.0 / pc_pe, area_ratio)?;
    assert!((rocket.velocity_exit - u_e).abs() < 1e-6 * u_e);
    assert!((rocket.cstar - cstar).abs() < 1e-6 * cstar);
    assert!((cf - rocket.cf).abs() < 1e-6 * cf);
    Ok::<(), Error>(())
}

// Given worked examples, when their displayed outputs are checked, then each result matches the API.
#[test]
fn worked_examples_outputs_match() {
    use ricemath_combustion::{
        characteristic_velocity, pressure_ratio_from_mach, stoichiometric_ratio,
    };
    let Ok(page) = std::fs::read_to_string("docs/pages/examples.md") else {
        // The Cargo package omits this repository page; the repository gate checks it.
        return;
    };
    let oxygen =
        stoichiometric_ratio(&[4.0_f64, 1.0, -2.0], &[1.0, 4.0, 0.0], &[0.0, 0.0, 2.0]).unwrap();
    let cstar = characteristic_velocity(1.2_f64, 350.0, 3200.0).unwrap();
    let pressure = pressure_ratio_from_mach(1.2_f64, 2.5).unwrap();
    assert!(page.contains(&format!("oxygen = {oxygen} mol O2")));
    assert!(page.contains(&format!("c* = {cstar:.2} m/s")));
    assert!(page.contains(&format!("p/pc = {pressure:.5}")));
    assert_eq!(page.matches("```rust\n").count(), 3);
    assert_eq!(page.matches("```python\n").count(), 3);
}

mod worked_ratio {
    use ricemath_combustion::{Error, stoichiometric_ratio};
    fn main() -> Result<(), Error> {
        let valence = [4.0, 1.0, -2.0];
        let fuel = [1.0, 4.0, 0.0];
        let oxygen = [0.0, 0.0, 2.0];
        println!(
            "oxygen = {} mol O2",
            stoichiometric_ratio(&valence, &fuel, &oxygen)?
        );
        Ok(())
    }
    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod worked_cstar {
    use ricemath_combustion::{Error, characteristic_velocity};
    fn main() -> Result<(), Error> {
        let c = characteristic_velocity(1.2_f64, 350.0, 3200.0)?;
        println!("c* = {c:.2} m/s");
        Ok(())
    }
    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod worked_pressure {
    use ricemath_combustion::{Error, pressure_ratio_from_mach};
    fn main() -> Result<(), Error> {
        let p = pressure_ratio_from_mach(1.2_f64, 2.5)?;
        println!("p/pc = {p:.5}");
        Ok(())
    }
    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

#[test]
fn worked_examples_rust_blocks_run_and_match() {
    let Ok(page) = std::fs::read_to_string("docs/pages/examples.md") else {
        // The Cargo package omits this repository page; the repository gate checks it.
        return;
    };
    let source = compact(include_str!("doc_examples.rs"));
    let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
    let examples = [worked_ratio::run, worked_cstar::run, worked_pressure::run];
    assert_eq!(blocks.len(), examples.len());
    for (block, run) in blocks.iter().zip(examples) {
        let (code, after) = block.split_once("```").unwrap();
        let shown = after.split_once("Printed result: `").unwrap().1;
        let shown = shown.split('`').next().unwrap();
        assert!(source.contains(&compact(code)), "worked example code drift");
        assert_eq!(printed(run).trim(), shown);
    }
}
