//! Executable README examples and documentation acceptance checks.
use ricemath_combustion::Error;

// Given synthetic coefficients, when enthalpy is inverted, then temperature is recovered.
#[test]
fn readme_quick_start_block_1() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, mixture_h_r, temperature_from_enthalpy};

    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let moles = [1.0];
    let target_temperature = 1800.0;
    let h_r = mixture_h_r(&species, &moles, target_temperature)?;
    let temperature = temperature_from_enthalpy(&species, &moles, h_r)?;
    assert!((temperature - target_temperature).abs() < 1e-9);
    Ok::<(), Error>(())
}

// Given root re-exports, when the index is read, then every free function has a row.
#[test]
fn readme_indexes_every_root_function() {
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap();
        let names = if let Some((_, names)) = statement.split_once('{') {
            names.trim_end_matches('}')
        } else {
            statement.rsplit("::").next().unwrap()
        };
        for name in names.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

// Given the README, when rendered in order, then its sections and example match the contract.
#[test]
fn readme_sections_and_rust_blocks_match() {
    let readme = include_str!("../README.md");
    let mut previous = 0;
    for heading in [
        "# ricemath-combustion\n",
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Find a function",
        "## Errors and number types",
        "## Accuracy and validation",
        "## Other languages",
        "## Citations and licence",
    ] {
        let position = readme.find(heading).unwrap();
        assert!(position >= previous, "section out of order: {heading}");
        previous = position;
    }
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    let block = blocks.first().unwrap().split("```").next().unwrap();
    let source = include_str!("doc_examples.rs");
    let compact = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    assert!(compact(source).contains(&compact(block)), "example drift");
    assert_eq!(block.lines().count(), 10);
}

fn value<'a>(source: &'a str, key: &str) -> &'a str {
    source
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == key).then(|| value.trim())
        })
        .unwrap()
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

// Given README and guide pages, when links are followed, then each local target exists and the index lists every page.
#[test]
fn readme_and_guide_links_resolve() {
    let mut files = vec![std::path::PathBuf::from("README.md")];
    for entry in std::fs::read_dir("docs/guide").unwrap() {
        files.push(entry.unwrap().path());
    }
    let index = std::fs::read_to_string("docs/guide/index.md").unwrap();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let base = file.parent().unwrap().to_path_buf();
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap();
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let path = target.split('#').next().unwrap();
            assert!(base.join(path).exists(), "broken link {target} in {file:?}");
        }
        let name = file.file_name().unwrap().to_str().unwrap();
        if name != "index.md" && file.starts_with("docs/guide") {
            assert!(
                index.contains(&format!("]({name})")),
                "not in index: {name}"
            );
        }
    }
}
