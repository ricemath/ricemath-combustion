# Worker notes COMBUST-EQUILIBRIUM-C-BINDINGS
- Plan: C exports first (capi/src/lib.rs, tools/gen_capi.py header), then Java, then other languages as time allows; commit after each.
- Functions: equilibrium_newton_{tp,hp,sp,work_len}, equilibrium_derivatives(+work_len), equilibrium_sound_speed, condensed_tp(+work_len), ions_tp(+work_len).
- 2026-12-23T00:12:33Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/include/ricemath_combustion.h, capi/src/lib.rs, docs/worker-notes/demand-eee2de681a2d47bba6c5f43c1f5da3ff.md.
