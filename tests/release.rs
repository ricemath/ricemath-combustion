//! Checks release version and crate-root function documentation.

use std::fs;
use std::path::Path;

#[test]
fn release_version_is_011_and_readme_lists_root_functions() {
    assert_eq!(ricemath_combustion::VERSION, "0.1.1");

    let readme = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
        .expect("README.md must be readable");
    let functions = [
        "solve_dense",
        "mixture_cp_r",
        "mixture_h_r",
        "mixture_s_r",
        "temperature_from_enthalpy",
        "temperature_from_entropy",
        "equilibrium_hp",
        "equilibrium_sp",
        "equilibrium_tp",
        "equilibrium_work_len",
        "mixture_u_r",
        "flame_temperature_hp",
        "flame_temperature_uv",
        "explosion_pressure_ratio",
        "element_totals",
        "equivalence_ratio",
        "reaction_h_r",
        "reaction_ln_kp",
        "stoichiometric_ratio",
        "frozen_gamma",
        "frozen_sound_speed",
        "rocket_frozen",
        "area_ratio_from_mach",
        "characteristic_velocity",
        "exhaust_velocity",
        "mach_from_area_ratio",
        "pressure_ratio_from_mach",
        "thrust_coefficient",
        "rocket_shifting",
    ];

    let table = readme
        .split("## Functions")
        .nth(1)
        .expect("Functions section");
    for function in functions {
        assert!(
            table
                .lines()
                .any(|line| (line.starts_with('|') || line.starts_with("- ["))
                    && line.contains(&format!("`{function}`"))),
            "README function table lacks {function}"
        );
    }
}
