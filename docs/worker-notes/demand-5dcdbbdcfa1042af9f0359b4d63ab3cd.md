Plan: add src/simd/aarch64.rs (NEON, separate vmulq/vaddq), wire it in lib.rs and batch/kernel.rs, add two gate steps.
Done: clippy for aarch64 clean; batch tests pass under qemu-aarch64 with the feature; host batch tests pass.
Gate steps print one SKIPPED line when the target, qemu or the cross compiler is missing.
Full tools/gate.sh was not run here.
