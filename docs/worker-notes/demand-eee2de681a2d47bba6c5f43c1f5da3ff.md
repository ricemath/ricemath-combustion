# Worker notes COMBUST-EQUILIBRIUM-C-BINDINGS
- Plan: C exports first (capi/src/lib.rs, tools/gen_capi.py header), then Java, then other languages as time allows; commit after each.
- Functions: equilibrium_newton_{tp,hp,sp,work_len}, equilibrium_derivatives(+work_len), equilibrium_sound_speed, condensed_tp(+work_len), ions_tp(+work_len).
