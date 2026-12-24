/* Pointer shim for GnuCOBOL. Nine functions of the C library take the struct RmCombustionSystem
 * (and some take RmCombustionOptions) by value, which a COBOL CALL cannot do. Each function here
 * takes the same arguments with those structs passed by pointer, and calls the library function
 * of the same name (rm_combustion_X becomes rm_cobol_X). Doubles and sizes stay by value, arrays
 * and result structs by pointer, as in the library. The shim holds no state and no callback. */
#include <stddef.h>
#include <stdint.h>
#include "ricemath_combustion.h"

typedef RmCombustionSystem Sys;
typedef RmCombustionOptions Opt;
typedef RmCombustionErrorDetail Det;

int32_t rm_cobol_equilibrium_newton_tp(const Sys *s, double t, double p, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d);
int32_t rm_cobol_equilibrium_newton_hp(const Sys *s, double h_r, double p, double t0, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d);
int32_t rm_cobol_equilibrium_newton_sp(const Sys *s, double s_r, double p, double t0, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d);
int32_t rm_cobol_equilibrium_derivatives(const Sys *s, double t, double p, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibriumDerivatives *out, Det *d);
int32_t rm_cobol_equilibrium_sound_speed(const Sys *s, double t, double p, const double *mm, size_t ml, const Opt *o, double *n, size_t nl, double *w, size_t wl, double *out, Det *d);
int32_t rm_cobol_equilibrium_condensed_tp(const Sys *s, size_t gas, double t, double p, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d);
int32_t rm_cobol_equilibrium_ions_tp(const Sys *s, const double *charges, size_t cl, size_t electron, double t, double p, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d);
int32_t rm_cobol_rocket_finite_area(const Sys *s, const double *mm, size_t ml, double h_r, double pinj_ratio, double pinj_pe, double ac_at, double *ni, size_t nil, double *nc, size_t ncl, double *ne, size_t nel, double *w, size_t wl, RmCombustionFiniteAreaRocket *out, Det *d);
int32_t rm_cobol_rocket_finite_area_with_options(const Sys *s, const double *mm, size_t ml, double h_r, double pinj_ratio, double pinj_pe, double ac_at, const Opt *o, double *ni, size_t nil, double *nc, size_t ncl, double *ne, size_t nel, double *w, size_t wl, RmCombustionFiniteAreaRocket *out, Det *d);

int32_t rm_cobol_equilibrium_newton_tp(const Sys *s, double t, double p, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d) {
    return rm_combustion_equilibrium_newton_tp(*s, t, p, *o, n, nl, w, wl, out, d);
}
int32_t rm_cobol_equilibrium_newton_hp(const Sys *s, double h_r, double p, double t0, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d) {
    return rm_combustion_equilibrium_newton_hp(*s, h_r, p, t0, *o, n, nl, w, wl, out, d);
}
int32_t rm_cobol_equilibrium_newton_sp(const Sys *s, double s_r, double p, double t0, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d) {
    return rm_combustion_equilibrium_newton_sp(*s, s_r, p, t0, *o, n, nl, w, wl, out, d);
}
int32_t rm_cobol_equilibrium_derivatives(const Sys *s, double t, double p, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibriumDerivatives *out, Det *d) {
    return rm_combustion_equilibrium_derivatives(*s, t, p, *o, n, nl, w, wl, out, d);
}
int32_t rm_cobol_equilibrium_sound_speed(const Sys *s, double t, double p, const double *mm, size_t ml, const Opt *o, double *n, size_t nl, double *w, size_t wl, double *out, Det *d) {
    return rm_combustion_equilibrium_sound_speed(*s, t, p, mm, ml, *o, n, nl, w, wl, out, d);
}
int32_t rm_cobol_equilibrium_condensed_tp(const Sys *s, size_t gas, double t, double p, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d) {
    return rm_combustion_equilibrium_condensed_tp(*s, gas, t, p, *o, n, nl, w, wl, out, d);
}
int32_t rm_cobol_equilibrium_ions_tp(const Sys *s, const double *charges, size_t cl, size_t electron, double t, double p, const Opt *o, double *n, size_t nl, double *w, size_t wl, RmCombustionEquilibrium *out, Det *d) {
    return rm_combustion_equilibrium_ions_tp(*s, charges, cl, electron, t, p, *o, n, nl, w, wl, out, d);
}
int32_t rm_cobol_rocket_finite_area(const Sys *s, const double *mm, size_t ml, double h_r, double pinj_ratio, double pinj_pe, double ac_at, double *ni, size_t nil, double *nc, size_t ncl, double *ne, size_t nel, double *w, size_t wl, RmCombustionFiniteAreaRocket *out, Det *d) {
    return rm_combustion_rocket_finite_area(*s, mm, ml, h_r, pinj_ratio, pinj_pe, ac_at, ni, nil, nc, ncl, ne, nel, w, wl, out, d);
}
int32_t rm_cobol_rocket_finite_area_with_options(const Sys *s, const double *mm, size_t ml, double h_r, double pinj_ratio, double pinj_pe, double ac_at, const Opt *o, double *ni, size_t nil, double *nc, size_t ncl, double *ne, size_t nel, double *w, size_t wl, RmCombustionFiniteAreaRocket *out, Det *d) {
    return rm_combustion_rocket_finite_area_with_options(*s, mm, ml, h_r, pinj_ratio, pinj_pe, ac_at, *o, ni, nil, nc, ncl, ne, nel, w, wl, out, d);
}
