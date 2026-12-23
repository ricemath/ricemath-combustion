/* Shared helpers of the .Call wrappers. Included once, by wrappers.c. */
#ifndef RICEMATH_R_SUPPORT_H
#define RICEMATH_R_SUPPORT_H
#define R_NO_REMAP_RMATH
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_combustion.h"
#include "ricemath_combustion_uncertain.h"

/* The callback must not unwind: R_tryEval keeps R errors here, and NaN goes to the library. */
static double evaluate(void *ctx, int32_t kind, double t) {
    int failed = 0;
    double value = R_NaN;
    SEXP call = PROTECT(lang3((SEXP)ctx, PROTECT(ScalarInteger(kind)), PROTECT(ScalarReal(t))));
    SEXP got = PROTECT(R_tryEval(call, R_GlobalEnv, &failed));
    if (!failed && (isReal(got) || isInteger(got)) && XLENGTH(got) == 1) value = asReal(got);
    UNPROTECT(4);
    return value;
}

static float evaluate_f32(void *ctx, int32_t kind, float t) {
    return (float)evaluate(ctx, kind, (double)t);
}

/* species is a list of list(t_low, t_high, eval); R checks the shape first. */
static RmCombustionThermo *thermo_of(SEXP species) {
    R_xlen_t len = XLENGTH(species);
    RmCombustionThermo *out = (RmCombustionThermo *)R_alloc((size_t)len + 1, sizeof *out);
    for (R_xlen_t i = 0; i < len; i++) {
        SEXP one = VECTOR_ELT(species, i);
        out[i].t_low = asReal(VECTOR_ELT(one, 0));
        out[i].t_high = asReal(VECTOR_ELT(one, 1));
        out[i].ctx = VECTOR_ELT(one, 2);
        out[i].eval = evaluate;
    }
    return out;
}

static RmCombustionThermo_f32 *thermo_of_f32(SEXP species) {
    R_xlen_t len = XLENGTH(species);
    RmCombustionThermo_f32 *out = (RmCombustionThermo_f32 *)R_alloc((size_t)len + 1, sizeof *out);
    for (R_xlen_t i = 0; i < len; i++) {
        SEXP one = VECTOR_ELT(species, i);
        out[i].t_low = (float)asReal(VECTOR_ELT(one, 0));
        out[i].t_high = (float)asReal(VECTOR_ELT(one, 1));
        out[i].ctx = VECTOR_ELT(one, 2);
        out[i].eval = evaluate_f32;
    }
    return out;
}

/* A private copy, so the library never writes into an R object. */
static double *array(SEXP x) {
    size_t len = (size_t)XLENGTH(x);
    double *out = (double *)R_alloc(len + 1, sizeof *out);
    if (len > 0) memcpy(out, REAL(x), len * sizeof *out);
    return out;
}

static float *array_f32(SEXP x) {
    size_t len = (size_t)XLENGTH(x);
    float *out = (float *)R_alloc(len + 1, sizeof *out);
    for (size_t i = 0; i < len; i++) out[i] = (float)REAL(x)[i];
    return out;
}

static SEXP vector(const double *x, size_t len) {
    SEXP out = allocVector(REALSXP, (R_xlen_t)len);
    for (size_t i = 0; i < len; i++) REAL(out)[i] = x[i];
    return out;
}

static SEXP vector_f32(const float *x, size_t len) {
    SEXP out = allocVector(REALSXP, (R_xlen_t)len);
    for (size_t i = 0; i < len; i++) REAL(out)[i] = (double)x[i];
    return out;
}

/* A failed call returns list(error_code, kind, field, reason, index); R raises the condition. */
static SEXP failure(int32_t code, const RmCombustionErrorDetail *detail) {
    static const char *keys[] = {"error_code", "kind", "field", "reason", "index", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, keys));
    SET_VECTOR_ELT(out, 0, ScalarInteger(code));
    SET_VECTOR_ELT(out, 1, mkString(rm_combustion_error_kind_name(code)));
    SET_VECTOR_ELT(out, 2, mkString(detail->field));
    SET_VECTOR_ELT(out, 3, mkString(detail->reason));
    SET_VECTOR_ELT(out, 4, ScalarReal((detail->set & RM_COMBUSTION_DETAIL_INDEX) ? (double)detail->index + 1 : NA_REAL));
    UNPROTECT(1);
    return out;
}

/* Measured numbers: the functions that have a _propagate form in the C library. `flagged` is 1
   when an integer flag follows the corr array. */
typedef struct {
    const char *name;
    const void *f64;
    const void *f32;
    int flagged;
    int outputs;
} PropagateEntry;

#define PROP(n, flagged, outputs) \
    {#n, (const void *)&rm_combustion_##n##_propagate, \
     (const void *)&rm_combustion_##n##_f32_propagate, flagged, outputs}
static const PropagateEntry propagate_table[] = {
    PROP(arrhenius_rate, 0, 1), PROP(reverse_rate_constant, 0, 1),
    PROP(falloff_rate_lindemann, 0, 1), PROP(characteristic_velocity, 0, 1),
    PROP(thrust_coefficient, 0, 1), PROP(exhaust_velocity, 0, 1),
    PROP(area_ratio_from_mach, 0, 1), PROP(pressure_ratio_from_mach, 0, 1),
    PROP(mach_from_area_ratio, 1, 1), PROP(mach_from_shock_pressure_ratio, 0, 1),
    PROP(cj_detonation, 0, 4), PROP(normal_shock, 0, 5),
    {NULL, NULL, NULL, 0, 0}
};

typedef int32_t (*Prop64)(const double *, const double *, const double *, double *, double *,
                          int32_t *, double *, RmCombustionErrorDetail *);
typedef int32_t (*Prop64Flag)(const double *, const double *, const double *, int32_t, double *,
                              double *, int32_t *, double *, RmCombustionErrorDetail *);
typedef int32_t (*Prop32)(const float *, const float *, const float *, float *, float *, int32_t *,
                          float *, RmCombustionErrorDetail *);
typedef int32_t (*Prop32Flag)(const float *, const float *, const float *, int32_t, float *,
                              float *, int32_t *, float *, RmCombustionErrorDetail *);

/* name, single, value, std_dev, corr (NULL or n*n), flag -> list(value, std_dev, note, grad). */
static SEXP w_propagate(SEXP name, SEXP single, SEXP value, SEXP sd, SEXP corr, SEXP flag) {
    const char *wanted = CHAR(STRING_ELT(name, 0));
    const PropagateEntry *entry = propagate_table;
    while (entry->name != NULL && strcmp(entry->name, wanted) != 0) entry++;
    if (entry->name == NULL) error("no uncertain form for %s", wanted);
    size_t n = (size_t)XLENGTH(value), count = (size_t)entry->outputs;
    int is_single = asLogical(single) == 1, has_corr = corr != R_NilValue;
    int32_t flag_value = entry->flagged ? (int32_t)asInteger(flag) : 0;
    RmCombustionErrorDetail detail;
    memset(&detail, 0, sizeof detail);
    int32_t note[5] = {0, 0, 0, 0, 0};
    double out_v[5], out_s[5], out_g[25];
    float out_vf[5], out_sf[5], out_gf[25];
    int32_t code;
    if (!is_single) {
        const double *v = array(value), *s = array(sd), *c = has_corr ? array(corr) : NULL;
        code = entry->flagged
            ? ((Prop64Flag)entry->f64)(v, s, c, flag_value, out_v, out_s, note, out_g, &detail)
            : ((Prop64)entry->f64)(v, s, c, out_v, out_s, note, out_g, &detail);
    } else {
        const float *v = array_f32(value), *s = array_f32(sd);
        const float *c = has_corr ? array_f32(corr) : NULL;
        code = entry->flagged
            ? ((Prop32Flag)entry->f32)(v, s, c, flag_value, out_vf, out_sf, note, out_gf, &detail)
            : ((Prop32)entry->f32)(v, s, c, out_vf, out_sf, note, out_gf, &detail);
        for (size_t i = 0; i < count; i++) {
            out_v[i] = (double)out_vf[i];
            out_s[i] = (double)out_sf[i];
        }
        for (size_t i = 0; i < count * n; i++) out_g[i] = (double)out_gf[i];
    }
    if (code != 0) return failure(code, &detail);
    static const char *keys[] = {"value", "std_dev", "note", "grad", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, keys));
    SEXP vv = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    SEXP ss = PROTECT(allocVector(REALSXP, (R_xlen_t)count));
    SEXP nn = PROTECT(allocVector(INTSXP, (R_xlen_t)count));
    SEXP gg = PROTECT(allocVector(REALSXP, (R_xlen_t)(count * n)));
    for (size_t i = 0; i < count; i++) {
        REAL(vv)[i] = out_v[i];
        REAL(ss)[i] = out_s[i];
        INTEGER(nn)[i] = note[i];
    }
    for (size_t i = 0; i < count * n; i++) REAL(gg)[i] = out_g[i];
    SET_VECTOR_ELT(out, 0, vv);
    SET_VECTOR_ELT(out, 1, ss);
    SET_VECTOR_ELT(out, 2, nn);
    SET_VECTOR_ELT(out, 3, gg);
    UNPROTECT(5);
    return out;
}

static SEXP w_version(void) { return mkString(rm_combustion_version()); }
#endif
