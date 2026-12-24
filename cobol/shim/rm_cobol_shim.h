/* Prototypes of the pointer shim for GnuCOBOL (see rm_cobol_shim.c). */
#ifndef RM_COBOL_SHIM_H
#define RM_COBOL_SHIM_H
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
void rm_cobol_note_text(int32_t note, char *buf, size_t len);

#endif
