// Copyright (c) 2026 Kevin J. Rice
//! Say if this processor has an x86-64 level. Usage: `cpu <x86-64-v3|x86-64-v4>`.
//! Exit 0: the processor has the level. Exit 3: it has v3 but not the v4 asked for.
//! Exit 1: it lacks v3 (or the argument is wrong, or the processor is not x86-64).

#[cfg(target_arch = "x86_64")]
fn v3() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("avx")
        && has!("avx2")
        && has!("bmi1")
        && has!("bmi2")
        && has!("f16c")
        && has!("fma")
        && has!("lzcnt")
        && has!("movbe")
}

#[cfg(target_arch = "x86_64")]
fn v4() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("avx512f") && has!("avx512bw") && has!("avx512cd") && has!("avx512dq") && has!("avx512vl")
}

#[cfg(not(target_arch = "x86_64"))]
fn v3() -> bool {
    false
}

#[cfg(not(target_arch = "x86_64"))]
fn v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let code = match level.as_str() {
        "x86-64-v3" if v3() => 0,
        "x86-64-v4" if v3() && v4() => 0,
        "x86-64-v4" if v3() => 3,
        _ => 1,
    };
    std::process::exit(code);
}
