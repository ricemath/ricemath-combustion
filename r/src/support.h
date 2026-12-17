/* Shared helpers of the .Call wrappers. Included once, by wrappers.c. */
#ifndef RICEMATH_R_SUPPORT_H
#define RICEMATH_R_SUPPORT_H
#define R_NO_REMAP_RMATH
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_combustion.h"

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

static SEXP w_version(void) { return mkString(rm_combustion_version()); }
#endif
