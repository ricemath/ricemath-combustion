#include <stddef.h>
#include <math.h>
#include <float.h>
#include <string.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_combustion.h"
#include "ricemath_combustion_uncertain.h"
#include <stdio.h>
#include <libloaderapi.h>
#include <minwindef.h>
/* Bounded per-thread scratch; larger ranges return invalid input. */
#define CAPACITY 32768
#define SPECIES 1024
static Excel12vFn excel;
static _Thread_local XLOPER12 result, result_cells[CAPACITY];
static _Thread_local double values[8][CAPACITY];
static _Thread_local RmCombustionThermo species[SPECIES];
typedef struct { double c[17]; double t; double ln_t; } ThermoContext;
static _Thread_local ThermoContext coefficients[SPECIES];
static _Thread_local double formula[CAPACITY];
static XLOPER12 *error(int code) { result.xltype = xltypeErr; result.val.err = code; return &result; }
static XLOPER12 *finish(int32_t code, double value) {
    if (code != 0) { int kind = code & 255; return error(kind == RM_COMBUSTION_INVALID_INPUT || kind == RM_COMBUSTION_NO_SOLUTION ? xlerrNum : xlerrValue); }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
static int finite_number(double x) { return x >= -DBL_MAX && x <= DBL_MAX; }
static int integer(double x) { return finite_number(x) && x >= 0 && x <= UINT32_MAX && floor(x) == x; }
static XLOPER12 *row(size_t count) {
    result.xltype = xltypeMulti; result.val.array.lparray = result_cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
static void cell(size_t index, double x) { result_cells[index].xltype = xltypeNum; result_cells[index].val.num = x; }
static int read_range(XLOPER12 *input, double *out, size_t *length, size_t *columns) {
    XLOPER12 v = {0}; XLOPER12 type = {.xltype = xltypeInt}; type.val.integer = xltypeMulti; XLOPER12 *args[] = {input, &type};
    if (excel == NULL || input == NULL || excel(xlCoerce, &v, 2, args) != xlretSuccess) { return 0; }
    int ok = 0;
    if ((v.xltype & 0xFFFU) == xltypeMulti && v.val.array.rows > 0 && v.val.array.columns > 0 && v.val.array.lparray != NULL) {
        size_t n = (size_t)v.val.array.rows * (size_t)v.val.array.columns;
        if (n <= CAPACITY) {
            ok = 1; *length = n; *columns = (size_t)v.val.array.columns;
            for (size_t i = 0; i < n; ++i) { XLOPER12 *c = v.val.array.lparray + i; if (c->xltype != xltypeNum) { ok = 0; break; } out[i] = c->val.num; }
        }
    }
    XLOPER12 *free_args[] = {&v}; (void)excel(xlFree, NULL, 1, free_args); return ok;
}
static double zero_thermo(void *ctx, int32_t kind, double t) { (void)ctx; (void)kind; (void)t; return 0; }
/* The core entropy pressure term provides the same libm logarithm as Rust. */
static double core_log(double t) {
    RmCombustionThermo sp = {NULL, 1, 2, zero_thermo}; double n = 1; double out = 0;
    (void)rm_combustion_mixture_s_r(&sp, 1, &n, 1, 1, t, &out, NULL); return out == 0 ? 0 : -out;
}
static double thermo_eval(void *ctx, int32_t kind, double t) {
    ThermoContext *context = ctx; if (context->t != t) { context->t = t; context->ln_t = core_log(t); }
    const double *r = context->c; const double *a = r + (t <= r[1] ? 3 : 10);
    if (kind == 0) { return a[0] + t * (a[1] + t * (a[2] + t * (a[3] + t * a[4]))); }
    if (kind == 1) { return a[0] + t * (a[1]/2 + t * (a[2]/3 + t * (a[3]/4 + t * a[4]/5))) + a[5]/t; }
    if (kind == 2) { return a[0]*context->ln_t + t * (a[1] + t * (a[2]/2 + t * (a[3]/3 + t * a[4]/4))) + a[6]; }
    return a[0]*(1-context->ln_t) - t * (a[1]/2 + t * (a[2]/6 + t * (a[3]/12 + t * a[4]/20))) + a[5]/t - a[6];
}
static int thermo_rows(const double *data, size_t count, size_t width) {
    if (width < 17 || count > SPECIES) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        double *c = coefficients[i].c; (void)memcpy(c, data + i * width, 17 * sizeof(double));
        for (size_t j = 0; j < 17; ++j) { if (!finite_number(c[j])) { return 0; } }
        if (!(c[0] > 0 && c[0] < c[1] && c[1] < c[2])) { return 0; }
        species[i] = (RmCombustionThermo){coefficients+i, c[0], c[2], thermo_eval};
    } return 1;
}
static int system_rows(const double *data, size_t ns, size_t width, RmCombustionSystem *sys) {
    if (width <= 17 || ns/width < 2) { return 0; } size_t count = ns/width-1; size_t elements = width-17;
    if (!thermo_rows(data+width, count, width)) { return 0; }
    for (size_t e = 0; e < elements; ++e) { for (size_t s = 0; s < count; ++s) { formula[e*count+s] = data[(s+1)*width+17+e]; } }
    *sys = (RmCombustionSystem){species, count, formula, elements*count, data, elements}; return 1;
}
static XLOPER12 *version_text(const char *(*fn)(void), int unused) {
    (void)unused;
    static _Thread_local XCHAR text[256];
    const char *value = fn();
    size_t n = strlen(value);
    if (n > 255) { return error(xlerrValue); }
    text[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { text[i + 1] = (XCHAR)(unsigned char)value[i]; }
    result.xltype = xltypeStr; result.val.str = text; return &result;
}
static XLOPER12 *counts(int32_t (*fn)(size_t elements, size_t species, size_t *out, RmCombustionErrorDetail *detail), double a0, double a1) {
    if (!integer(a0)) { return error(xlerrNum); }
    if (!integer(a1)) { return error(xlerrNum); }
    size_t out = {0}; int32_t code = fn((size_t)a0, (size_t)a1, &out, NULL); return finish(code, (double)out);
}
static XLOPER12 *thermo_scalar(int32_t (*fn)(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double t, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, double a2) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    if (c0 != 17 || !thermo_rows(values[0], n0/17, 17)) { return error(xlerrNum); } size_t nt = n0/17; size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(species, nt, values[1], n1, a2, &out, NULL); return finish(code, out);
}
static XLOPER12 *thermo_two_scalars(int32_t (*fn)(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double t, double p_ratio, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    if (c0 != 17 || !thermo_rows(values[0], n0/17, 17)) { return error(xlerrNum); } size_t nt = n0/17; size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(species, nt, values[1], n1, a2, a3, &out, NULL); return finish(code, out);
}
static XLOPER12 *equilibrium_state(int32_t (*fn)(RmCombustionSystem system, double t, double p_ratio, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionEquilibrium *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4, XLOPER12 *a5) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); } size_t n3 = 0; size_t c3 = 0; if (!read_range(a3, values[3], &n3, &c3)) { return error(xlerrNum); }
    if (n3 != 2 || !integer(values[3][1])) { return error(xlerrNum); } RmCombustionOptions opt = {values[3][0], (uint32_t)values[3][1]}; size_t n4 = 0; size_t c4 = 0; if (!read_range(a4, values[4], &n4, &c4)) { return error(xlerrNum); } size_t n5 = 0; size_t c5 = 0; if (!read_range(a5, values[5], &n5, &c5)) { return error(xlerrNum); }
    RmCombustionEquilibrium out = {0}; int32_t code = fn(sys, a1, a2, opt, values[4], n4, values[5], n5, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (3+n4+n5 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.t); cell(1, out.n_total); cell(2, (double)out.iterations);
    for (size_t j = 0; j < n4; ++j) { cell(3+j, values[4][j]); }
    for (size_t j = 0; j < n5; ++j) { cell(3+n4+j, values[5][j]); } return row(3+n4+n5);
}
static XLOPER12 *linear_solve(int32_t (*fn)(size_t n, double *a, size_t a_len, double *b, size_t b_len, RmCombustionErrorDetail *detail), double a0, XLOPER12 *a1, XLOPER12 *a2) {
    if (!integer(a0)) { return error(xlerrNum); } size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n2 = 0; size_t c2 = 0; if (!read_range(a2, values[2], &n2, &c2)) { return error(xlerrNum); }
    int32_t code = fn((size_t)a0, values[1], n1, values[2], n2, NULL); if (code != 0) { return finish(code, 0); }
    if (n1+n2 > CAPACITY) { return error(xlerrNum); } for (size_t i = 0; i < n1; ++i) { cell(i, values[1][i]); } for (size_t i = 0; i < n2; ++i) { cell(n1+i, values[2][i]); } return row(n1+n2);
}
static XLOPER12 *flame(int32_t (*fn)(const RmCombustionThermo *thermo, size_t thermo_len, const double *reactants, size_t reactants_len, double t_reactants, const double *products, size_t products_len, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, double a2, XLOPER12 *a3) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    if (c0 != 17 || !thermo_rows(values[0], n0/17, 17)) { return error(xlerrNum); } size_t nt = n0/17; size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n3 = 0; size_t c3 = 0; if (!read_range(a3, values[3], &n3, &c3)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(species, nt, values[1], n1, a2, values[3], n3, &out, NULL); return finish(code, out);
}
static XLOPER12 *pressure(int32_t (*fn)(const double *reactants, size_t reactants_len, double t_reactants, const double *products, size_t products_len, double t_products, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, double a1, XLOPER12 *a2, double a3) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); } size_t n2 = 0; size_t c2 = 0; if (!read_range(a2, values[2], &n2, &c2)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(values[0], n0, a1, values[2], n2, a3, &out, NULL); return finish(code, out);
}
static XLOPER12 *flame_loss(int32_t (*fn)(const RmCombustionThermo *thermo, size_t thermo_len, const double *reactants, size_t reactants_len, double t_reactants, const double *products, size_t products_len, double heat_loss_r, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, double a2, XLOPER12 *a3, double a4) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    if (c0 != 17 || !thermo_rows(values[0], n0/17, 17)) { return error(xlerrNum); } size_t nt = n0/17; size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n3 = 0; size_t c3 = 0; if (!read_range(a3, values[3], &n3, &c3)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(species, nt, values[1], n1, a2, values[3], n3, a4, &out, NULL); return finish(code, out);
}
static XLOPER12 *thermo_two_slices(int32_t (*fn)(const RmCombustionThermo *thermo, size_t thermo_len, const double *reactants, size_t reactants_len, const double *products, size_t products_len, double t_flame, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    if (c0 != 17 || !thermo_rows(values[0], n0/17, 17)) { return error(xlerrNum); } size_t nt = n0/17; size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n2 = 0; size_t c2 = 0; if (!read_range(a2, values[2], &n2, &c2)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(species, nt, values[1], n1, values[2], n2, a3, &out, NULL); return finish(code, out);
}
static XLOPER12 *detonation(int32_t (*fn)(double gamma, double q_rt, RmCombustionDetonation *out, RmCombustionErrorDetail *detail), double a0, double a1) {
    RmCombustionDetonation out = {0}; int32_t code = fn(a0, a1, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (4 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.mach); cell(1, out.p_ratio); cell(2, out.rho_ratio); cell(3, out.t_ratio); return row(4);
}
static XLOPER12 *totals(int32_t (*fn)(const double *formula, size_t formula_len, const double *n, size_t n_len, double *b, size_t b_len, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); } size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n2 = 0; size_t c2 = 0; if (!read_range(a2, values[2], &n2, &c2)) { return error(xlerrNum); }
    int32_t code = fn(values[0], n0, values[1], n1, values[2], n2, NULL); if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < n2; ++i) { cell(i, values[2][i]); } return row(n2);
}
static XLOPER12 *three_slices(int32_t (*fn)(const double *valence, size_t valence_len, const double *fuel, size_t fuel_len, const double *oxidizer, size_t oxidizer_len, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); } size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n2 = 0; size_t c2 = 0; if (!read_range(a2, values[2], &n2, &c2)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(values[0], n0, values[1], n1, values[2], n2, &out, NULL); return finish(code, out);
}
static XLOPER12 *ratio(int32_t (*fn)(const double *valence, size_t valence_len, const double *fuel, size_t fuel_len, const double *oxidizer, size_t oxidizer_len, double ratio, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); } size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n2 = 0; size_t c2 = 0; if (!read_range(a2, values[2], &n2, &c2)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(values[0], n0, values[1], n1, values[2], n2, a3, &out, NULL); return finish(code, out);
}
static XLOPER12 *four_scalars(int32_t (*fn)(double a, double b, double ea_r, double t, double *out, RmCombustionErrorDetail *detail), double a0, double a1, double a2, double a3) {
    double out = {0}; int32_t code = fn(a0, a1, a2, a3, &out, NULL); return finish(code, out);
}
static XLOPER12 *two_scalars(int32_t (*fn)(double kf, double ln_kc, double *out, RmCombustionErrorDetail *detail), double a0, double a1) {
    double out = {0}; int32_t code = fn(a0, a1, &out, NULL); return finish(code, out);
}
static XLOPER12 *progress(int32_t (*fn)(double kf, double kr, const double *conc, size_t conc_len, const double *nu, size_t nu_len, double *out, RmCombustionErrorDetail *detail), double a0, double a1, XLOPER12 *a2, XLOPER12 *a3) { size_t n2 = 0; size_t c2 = 0; if (!read_range(a2, values[2], &n2, &c2)) { return error(xlerrNum); } size_t n3 = 0; size_t c3 = 0; if (!read_range(a3, values[3], &n3, &c3)) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(a0, a1, values[2], n2, values[3], n3, &out, NULL); return finish(code, out);
}
static XLOPER12 *frozen_rocket(int32_t (*fn)(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, const double *molar_mass, size_t molar_mass_len, double t_c, double pc_pe, RmCombustionRocket *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, XLOPER12 *a2, double a3, double a4) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    if (c0 != 17 || !thermo_rows(values[0], n0/17, 17)) { return error(xlerrNum); } size_t nt = n0/17; size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n2 = 0; size_t c2 = 0; if (!read_range(a2, values[2], &n2, &c2)) { return error(xlerrNum); }
    RmCombustionRocket out = {0}; int32_t code = fn(species, nt, values[1], n1, values[2], n2, a3, a4, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (9 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.t_chamber); cell(1, out.t_throat); cell(2, out.pt_pc); cell(3, out.t_exit); cell(4, out.velocity_exit); cell(5, out.area_ratio); cell(6, out.cstar); cell(7, out.cf); cell(8, out.isp_vacuum); return row(9);
}
static XLOPER12 *three_scalars(int32_t (*fn)(double gamma, double r_specific, double t_c, double *out, RmCombustionErrorDetail *detail), double a0, double a1, double a2) {
    double out = {0}; int32_t code = fn(a0, a1, a2, &out, NULL); return finish(code, out);
}
static XLOPER12 *mach_branch(int32_t (*fn)(double gamma, double area_ratio, int32_t supersonic, double *out, RmCombustionErrorDetail *detail), double a0, double a1, double a2) {
    if (!integer(a2) || a2 > 1) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(a0, a1, (int32_t)a2, &out, NULL); return finish(code, out);
}
static XLOPER12 *shock(int32_t (*fn)(double gamma, double mach, RmCombustionShock *out, RmCombustionErrorDetail *detail), double a0, double a1) {
    RmCombustionShock out = {0}; int32_t code = fn(a0, a1, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (5 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.mach); cell(1, out.p_ratio); cell(2, out.rho_ratio); cell(3, out.t_ratio); cell(4, out.p0_ratio); return row(5);
}
static XLOPER12 *shifting_rocket(int32_t (*fn)(RmCombustionSystem system, const double *molar_mass, size_t molar_mass_len, double h_r, double pc_ratio, double pc_pe, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionRocket *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, XLOPER12 *a5, XLOPER12 *a6, XLOPER12 *a7) { size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); } size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); } size_t n5 = 0; size_t c5 = 0; if (!read_range(a5, values[5], &n5, &c5)) { return error(xlerrNum); }
    if (n5 != 2 || !integer(values[5][1])) { return error(xlerrNum); } RmCombustionOptions opt = {values[5][0], (uint32_t)values[5][1]}; size_t n6 = 0; size_t c6 = 0; if (!read_range(a6, values[6], &n6, &c6)) { return error(xlerrNum); } size_t n7 = 0; size_t c7 = 0; if (!read_range(a7, values[7], &n7, &c7)) { return error(xlerrNum); }
    RmCombustionRocket out = {0}; int32_t code = fn(sys, values[1], n1, a2, a3, a4, opt, values[6], n6, values[7], n7, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (9+n6+n7 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.t_chamber); cell(1, out.t_throat); cell(2, out.pt_pc); cell(3, out.t_exit); cell(4, out.velocity_exit); cell(5, out.area_ratio); cell(6, out.cstar); cell(7, out.cf); cell(8, out.isp_vacuum);
    for (size_t j = 0; j < n6; ++j) { cell(9+j, values[6][j]); }
    for (size_t j = 0; j < n7; ++j) { cell(9+n6+j, values[7][j]); } return row(9+n6+n7);
}
static XLOPER12 *troe(int32_t (*fn)(double k0, double kinf, double m, double t, double a, double t3, double t1, double t2, int32_t has_t2, double *out, RmCombustionErrorDetail *detail), double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8) {
    if (!integer(a8) || a8 > 1) { return error(xlerrNum); }
    double out = {0}; int32_t code = fn(a0, a1, a2, a3, a4, a5, a6, a7, (int32_t)a8, &out, NULL); return finish(code, out);
}
static XLOPER12 *sri(int32_t (*fn)(double k0, double kinf, double m, double t, double a, double b, double c, double d, double e, double *out, RmCombustionErrorDetail *detail), double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7, double a8) {
    double out = {0}; int32_t code = fn(a0, a1, a2, a3, a4, a5, a6, a7, a8, &out, NULL); return finish(code, out);
}
/* Shapes of the added equilibrium, shock and finite-area functions. */
static int read_options(XLOPER12 *input, double *slot, RmCombustionOptions *opt) {
    size_t n = 0; size_t c = 0;
    if (!read_range(input, slot, &n, &c) || n != 2 || !integer(slot[1])) { return 0; }
    opt->tol = slot[0]; opt->max_iter = (uint32_t)slot[1]; return 1;
}
static XLOPER12 *equilibrium_start(int32_t (*fn)(RmCombustionSystem system, double target, double p_ratio, double t_start, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionEquilibrium *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, double a1, double a2, double a3, XLOPER12 *a4, XLOPER12 *a5, XLOPER12 *a6) {
    size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); }
    RmCombustionOptions opt = {0}; if (!read_options(a4, values[3], &opt)) { return error(xlerrNum); }
    size_t n5 = 0; size_t c5 = 0; if (!read_range(a5, values[5], &n5, &c5)) { return error(xlerrNum); } size_t n6 = 0; size_t c6 = 0; if (!read_range(a6, values[6], &n6, &c6)) { return error(xlerrNum); }
    RmCombustionEquilibrium out = {0}; int32_t code = fn(sys, a1, a2, a3, opt, values[5], n5, values[6], n6, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (3+n5+n6 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.t); cell(1, out.n_total); cell(2, (double)out.iterations);
    for (size_t j = 0; j < n5; ++j) { cell(3+j, values[5][j]); }
    for (size_t j = 0; j < n6; ++j) { cell(3+n5+j, values[6][j]); } return row(3+n5+n6);
}
static XLOPER12 *equilibrium_derivatives_shape(int32_t (*fn)(RmCombustionSystem system, double t, double p_ratio, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionEquilibriumDerivatives *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4, XLOPER12 *a5) {
    size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); }
    RmCombustionOptions opt = {0}; if (!read_options(a3, values[3], &opt)) { return error(xlerrNum); }
    size_t n4 = 0; size_t c4 = 0; if (!read_range(a4, values[4], &n4, &c4)) { return error(xlerrNum); } size_t n5 = 0; size_t c5 = 0; if (!read_range(a5, values[5], &n5, &c5)) { return error(xlerrNum); }
    RmCombustionEquilibriumDerivatives out = {{0, 0, 0}, 0, 0, 0, 0, 0, 0}; int32_t code = fn(sys, a1, a2, opt, values[4], n4, values[5], n5, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (9+n4+n5 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.equilibrium.t); cell(1, out.equilibrium.n_total); cell(2, (double)out.equilibrium.iterations);
    cell(3, out.cp_r); cell(4, out.cv_r); cell(5, out.dlnv_dlnt); cell(6, out.dlnv_dlnp); cell(7, out.gamma); cell(8, out.gamma_s);
    for (size_t j = 0; j < n4; ++j) { cell(9+j, values[4][j]); }
    for (size_t j = 0; j < n5; ++j) { cell(9+n4+j, values[5][j]); } return row(9+n4+n5);
}
static XLOPER12 *sound_speed_shape(int32_t (*fn)(RmCombustionSystem system, double t, double p_ratio, const double *molar_mass, size_t molar_mass_len, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, double *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, double a1, double a2, XLOPER12 *a3, XLOPER12 *a4, XLOPER12 *a5, XLOPER12 *a6) {
    size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); }
    size_t n3 = 0; size_t c3 = 0; if (!read_range(a3, values[1], &n3, &c3)) { return error(xlerrNum); }
    RmCombustionOptions opt = {0}; if (!read_options(a4, values[3], &opt)) { return error(xlerrNum); }
    size_t n5 = 0; size_t c5 = 0; if (!read_range(a5, values[5], &n5, &c5)) { return error(xlerrNum); } size_t n6 = 0; size_t c6 = 0; if (!read_range(a6, values[6], &n6, &c6)) { return error(xlerrNum); }
    double out = 0; int32_t code = fn(sys, a1, a2, values[1], n3, opt, values[5], n5, values[6], n6, &out, NULL); return finish(code, out);
}
static XLOPER12 *condensed_shape(int32_t (*fn)(RmCombustionSystem system, size_t gas_species, double t, double p_ratio, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionEquilibrium *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, double a1, double a2, double a3, XLOPER12 *a4, XLOPER12 *a5, XLOPER12 *a6) {
    if (!integer(a1)) { return error(xlerrNum); }
    size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); }
    RmCombustionOptions opt = {0}; if (!read_options(a4, values[3], &opt)) { return error(xlerrNum); }
    size_t n5 = 0; size_t c5 = 0; if (!read_range(a5, values[5], &n5, &c5)) { return error(xlerrNum); } size_t n6 = 0; size_t c6 = 0; if (!read_range(a6, values[6], &n6, &c6)) { return error(xlerrNum); }
    RmCombustionEquilibrium out = {0}; int32_t code = fn(sys, (size_t)a1, a2, a3, opt, values[5], n5, values[6], n6, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (3+n5+n6 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.t); cell(1, out.n_total); cell(2, (double)out.iterations);
    for (size_t j = 0; j < n5; ++j) { cell(3+j, values[5][j]); }
    for (size_t j = 0; j < n6; ++j) { cell(3+n5+j, values[6][j]); } return row(3+n5+n6);
}
static XLOPER12 *ions_shape(int32_t (*fn)(RmCombustionSystem system, const double *charges, size_t charges_len, size_t electron, double t, double p_ratio, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionEquilibrium *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, XLOPER12 *a5, XLOPER12 *a6, XLOPER12 *a7) {
    if (!integer(a2)) { return error(xlerrNum); }
    size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); }
    size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); }
    RmCombustionOptions opt = {0}; if (!read_options(a5, values[3], &opt)) { return error(xlerrNum); }
    size_t n6 = 0; size_t c6 = 0; if (!read_range(a6, values[6], &n6, &c6)) { return error(xlerrNum); } size_t n7 = 0; size_t c7 = 0; if (!read_range(a7, values[7], &n7, &c7)) { return error(xlerrNum); }
    RmCombustionEquilibrium out = {0}; int32_t code = fn(sys, values[1], n1, (size_t)a2, a3, a4, opt, values[6], n6, values[7], n7, &out, NULL);
    if (code != 0) { return finish(code, 0); } if (3+n6+n7 > CAPACITY) { return error(xlerrNum); }
    cell(0, out.t); cell(1, out.n_total); cell(2, (double)out.iterations);
    for (size_t j = 0; j < n6; ++j) { cell(3+j, values[6][j]); }
    for (size_t j = 0; j < n7; ++j) { cell(3+n6+j, values[7][j]); } return row(3+n6+n7);
}
static XLOPER12 *reflected(int32_t (*fn)(double gamma, double mach, RmCombustionReflectedShock *out, RmCombustionErrorDetail *detail), double a0, double a1) {
    RmCombustionReflectedShock out = {0}; int32_t code = fn(a0, a1, &out, NULL);
    if (code != 0) { return finish(code, 0); }
    cell(0, out.mach); cell(1, out.p_ratio); cell(2, out.rho_ratio); cell(3, out.t_ratio); return row(4);
}
static size_t finite_cells(const RmCombustionFiniteAreaRocket *o) {
    cell(0, o->injector.t); cell(1, o->injector.p_ratio); cell(2, o->injector.velocity); cell(3, o->injector.n_total);
    cell(4, o->combustor.t); cell(5, o->combustor.p_ratio); cell(6, o->combustor.velocity); cell(7, o->combustor.n_total);
    cell(8, o->p_inf_ratio);
    cell(9, o->rocket.t_chamber); cell(10, o->rocket.t_throat); cell(11, o->rocket.pt_pc); cell(12, o->rocket.t_exit); cell(13, o->rocket.velocity_exit);
    cell(14, o->rocket.area_ratio); cell(15, o->rocket.cstar); cell(16, o->rocket.cf); cell(17, o->rocket.isp_vacuum); return 18;
}
/* Order of the result row: injector, combustor, p_inf_ratio, rocket fields, then the three mole ranges and the workspace. */
static XLOPER12 *finite_tail(int32_t code, const RmCombustionFiniteAreaRocket *o, size_t n1, size_t n2, size_t n3, size_t n4) {
    if (code != 0) { return finish(code, 0); } if (18+n1+n2+n3+n4 > CAPACITY) { return error(xlerrNum); }
    size_t at = finite_cells(o);
    for (size_t j = 0; j < n1; ++j) { cell(at++, values[2][j]); } for (size_t j = 0; j < n2; ++j) { cell(at++, values[3][j]); }
    for (size_t j = 0; j < n3; ++j) { cell(at++, values[4][j]); } for (size_t j = 0; j < n4; ++j) { cell(at++, values[5][j]); } return row(at);
}
static int finite_ranges(XLOPER12 **in, size_t *len) {
    for (size_t i = 0; i < 4; ++i) { size_t c = 0; if (!read_range(in[i], values[2+i], len+i, &c)) { return 0; } } return 1;
}
static XLOPER12 *finite_area(int32_t (*fn)(RmCombustionSystem system, const double *molar_mass, size_t molar_mass_len, double h_r, double pinj_ratio, double pinj_pe, double ac_at, double *n_injector, size_t n_injector_len, double *n_combustor, size_t n_combustor_len, double *n_exit, size_t n_exit_len, double *work, size_t work_len, RmCombustionFiniteAreaRocket *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5, XLOPER12 *a6, XLOPER12 *a7, XLOPER12 *a8, XLOPER12 *a9) {
    size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); }
    size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); }
    XLOPER12 *in[] = {a6, a7, a8, a9}; size_t len[4] = {0}; if (!finite_ranges(in, len)) { return error(xlerrNum); }
    RmCombustionFiniteAreaRocket out = {{0, 0, 0, 0}, {0, 0, 0, 0}, 0, {0, 0, 0, 0, 0, 0, 0, 0, 0}};
    int32_t code = fn(sys, values[1], n1, a2, a3, a4, a5, values[2], len[0], values[3], len[1], values[4], len[2], values[5], len[3], &out, NULL);
    return finite_tail(code, &out, len[0], len[1], len[2], len[3]);
}
static XLOPER12 *finite_area_options(int32_t (*fn)(RmCombustionSystem system, const double *molar_mass, size_t molar_mass_len, double h_r, double pinj_ratio, double pinj_pe, double ac_at, RmCombustionOptions options, double *n_injector, size_t n_injector_len, double *n_combustor, size_t n_combustor_len, double *n_exit, size_t n_exit_len, double *work, size_t work_len, RmCombustionFiniteAreaRocket *out, RmCombustionErrorDetail *detail), XLOPER12 *a0, XLOPER12 *a1, double a2, double a3, double a4, double a5, XLOPER12 *a6, XLOPER12 *a7, XLOPER12 *a8, XLOPER12 *a9, XLOPER12 *a10) {
    size_t n0 = 0; size_t c0 = 0; if (!read_range(a0, values[0], &n0, &c0)) { return error(xlerrNum); }
    RmCombustionSystem sys; if (!system_rows(values[0], n0, c0, &sys)) { return error(xlerrNum); }
    size_t n1 = 0; size_t c1 = 0; if (!read_range(a1, values[1], &n1, &c1)) { return error(xlerrNum); }
    RmCombustionOptions opt = {0}; if (!read_options(a6, values[6], &opt)) { return error(xlerrNum); }
    XLOPER12 *in[] = {a7, a8, a9, a10}; size_t len[4] = {0}; if (!finite_ranges(in, len)) { return error(xlerrNum); }
    RmCombustionFiniteAreaRocket out = {{0, 0, 0, 0}, {0, 0, 0, 0}, 0, {0, 0, 0, 0, 0, 0, 0, 0, 0}};
    int32_t code = fn(sys, values[1], n1, a2, a3, a4, a5, opt, values[2], len[0], values[3], len[1], values[4], len[2], values[5], len[3], &out, NULL);
    return finite_tail(code, &out, len[0], len[1], len[2], len[3]);
}
/* Numbers with a standard deviation: the _U functions. Each takes the inputs, then one standard
 * deviation for each input (an empty cell is 0), and gives a result of 3 columns for each output:
 * value, std_dev, note. An output that is unavailable has #N/A in the first two cells. */
static _Thread_local XCHAR note_text[8][256];
static void text_cell(size_t index, XCHAR *buffer, const char *text) {
    size_t n = strlen(text); if (n > 255) { n = 255; } buffer[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buffer[i+1] = (XCHAR)(unsigned char)text[i]; }
    result_cells[index].xltype = xltypeStr; result_cells[index].val.str = buffer;
}
static void error_cell(size_t index, int code) { result_cells[index].xltype = xltypeErr; result_cells[index].val.err = code; }
static XLOPER12 *measured_error(int32_t code) {
    int kind = code & 255;
    if (kind == RM_COMBUSTION_UNAVAILABLE) { return error(xlerrNA); }
    if (kind == RM_COMBUSTION_BAD_STD_DEV || kind == RM_COMBUSTION_BAD_CORRELATION) { return error(xlerrNum); }
    return finish(code, 0);
}
static XLOPER12 *measured_rows(const rm_measured_out *out, size_t count, const char *const *names, size_t inputs) {
    for (size_t k = 0; k < count; ++k) {
        char text[256] = ""; int kind = out[k].note & 255; uint32_t position = (uint32_t)out[k].note >> 8;
        const char *input = position >= 1 && position <= inputs ? names[position - 1] : "an input";
        if (kind == RM_COMBUSTION_NOTE_NEAR_LIMIT) { (void)snprintf(text, sizeof text, "near_limit: %s", input); }
        if (kind == RM_COMBUSTION_NOTE_UNAVAILABLE) {
            (void)snprintf(text, sizeof text, "unavailable: no correct std_dev for this output (%s)", input);
            error_cell(3*k, xlerrNA); error_cell(3*k+1, xlerrNA);
        } else { cell(3*k, out[k].value); cell(3*k+1, out[k].std_dev); }
        text_cell(3*k+2, note_text[k], text);
    }
    result.xltype = xltypeMulti; result.val.array.lparray = result_cells; result.val.array.rows = (int32_t)count; result.val.array.columns = 3; return &result;
}
static rm_measured pair(double value, double std_dev) { rm_measured m = {value, std_dev}; return m; }
typedef int32_t (*Measured2)(rm_measured, rm_measured, rm_measured_out *, RmCombustionErrorDetail *);
typedef int32_t (*Measured3)(rm_measured, rm_measured, rm_measured, rm_measured_out *, RmCombustionErrorDetail *);
typedef int32_t (*Measured4)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, RmCombustionErrorDetail *);
static XLOPER12 *measured2_run(Measured2 fn, const char *const *names, double a0, double a1, double a2, double a3) {
    rm_measured_out out = {0, 0, 0}; int32_t code = fn(pair(a0, a2), pair(a1, a3), &out, NULL);
    return code != 0 ? measured_error(code) : measured_rows(&out, 1, names, 2);
}
static XLOPER12 *measured3_run(Measured3 fn, const char *const *names, double a0, double a1, double a2, double a3, double a4, double a5) {
    rm_measured_out out = {0, 0, 0}; int32_t code = fn(pair(a0, a3), pair(a1, a4), pair(a2, a5), &out, NULL);
    return code != 0 ? measured_error(code) : measured_rows(&out, 1, names, 3);
}
static XLOPER12 *measured4_run(Measured4 fn, const char *const *names, double a0, double a1, double a2, double a3, double a4, double a5, double a6, double a7) {
    rm_measured_out out = {0, 0, 0}; int32_t code = fn(pair(a0, a4), pair(a1, a5), pair(a2, a6), pair(a3, a7), &out, NULL);
    return code != 0 ? measured_error(code) : measured_rows(&out, 1, names, 4);
}
/* The flag is the third argument and has no std_dev: the std_dev cells follow it. */
static XLOPER12 *measured_branch_run(int32_t (*fn)(rm_measured, rm_measured, int32_t, rm_measured_out *, RmCombustionErrorDetail *), const char *const *names, double a0, double a1, double a2, double a3, double a4) {
    rm_measured_out out = {0, 0, 0}; int32_t code = fn(pair(a0, a3), pair(a1, a4), a2 != 0 ? 1 : 0, &out, NULL);
    return code != 0 ? measured_error(code) : measured_rows(&out, 1, names, 2);
}
static XLOPER12 *measured_detonation_run(int32_t (*fn)(rm_measured, rm_measured, RmCombustionDetonationU *, RmCombustionErrorDetail *), const char *const *names, double a0, double a1, double a2, double a3) {
    RmCombustionDetonationU out; int32_t code = fn(pair(a0, a2), pair(a1, a3), &out, NULL);
    if (code != 0) { return measured_error(code); }
    rm_measured_out all[4] = {out.mach, out.p_ratio, out.rho_ratio, out.t_ratio}; return measured_rows(all, 4, names, 2);
}
static XLOPER12 *measured_reflected_run(int32_t (*fn)(rm_measured, rm_measured, RmCombustionReflectedShockU *, RmCombustionErrorDetail *), const char *const *names, double a0, double a1, double a2, double a3) {
    RmCombustionReflectedShockU out; int32_t code = fn(pair(a0, a2), pair(a1, a3), &out, NULL);
    if (code != 0) { return measured_error(code); }
    rm_measured_out all[4] = {out.mach, out.p_ratio, out.rho_ratio, out.t_ratio}; return measured_rows(all, 4, names, 2);
}
static XLOPER12 *measured_shock_run(int32_t (*fn)(rm_measured, rm_measured, RmCombustionShockU *, RmCombustionErrorDetail *), const char *const *names, double a0, double a1, double a2, double a3) {
    RmCombustionShockU out; int32_t code = fn(pair(a0, a2), pair(a1, a3), &out, NULL);
    if (code != 0) { return measured_error(code); }
    rm_measured_out all[5] = {out.mach, out.p_ratio, out.rho_ratio, out.t_ratio, out.p0_ratio}; return measured_rows(all, 5, names, 2);
}
#define measured2(f, ...) measured2_run(f, names_of_##f, __VA_ARGS__)
#define measured3(f, ...) measured3_run(f, names_of_##f, __VA_ARGS__)
#define measured4(f, ...) measured4_run(f, names_of_##f, __VA_ARGS__)
#define measured_branch(f, ...) measured_branch_run(f, names_of_##f, __VA_ARGS__)
#define measured_detonation(f, ...) measured_detonation_run(f, names_of_##f, __VA_ARGS__)
#define measured_reflected(f, ...) measured_reflected_run(f, names_of_##f, __VA_ARGS__)
#define measured_shock(f, ...) measured_shock_run(f, names_of_##f, __VA_ARGS__)
static const char *const names_of_rm_combustion_arrhenius_rate_u[] = {"a", "b", "ea_r", "t"};
static const char *const names_of_rm_combustion_reverse_rate_constant_u[] = {"kf", "ln_kc"};
static const char *const names_of_rm_combustion_falloff_rate_lindemann_u[] = {"k0", "kinf", "m"};
static const char *const names_of_rm_combustion_characteristic_velocity_u[] = {"gamma", "r_specific", "t_c"};
static const char *const names_of_rm_combustion_thrust_coefficient_u[] = {"gamma", "pe_pc", "pa_pc", "area_ratio"};
static const char *const names_of_rm_combustion_exhaust_velocity_u[] = {"gamma", "r_specific", "t_c", "pe_pc"};
static const char *const names_of_rm_combustion_area_ratio_from_mach_u[] = {"gamma", "mach"};
static const char *const names_of_rm_combustion_pressure_ratio_from_mach_u[] = {"gamma", "mach"};
static const char *const names_of_rm_combustion_mach_from_area_ratio_u[] = {"gamma", "area_ratio"};
static const char *const names_of_rm_combustion_mach_from_shock_pressure_ratio_u[] = {"gamma", "p2_p1"};
static const char *const names_of_rm_combustion_cj_detonation_u[] = {"gamma", "q_rt"};
static const char *const names_of_rm_combustion_reflected_shock_u[] = {"gamma", "mach"};
static const char *const names_of_rm_combustion_normal_shock_u[] = {"gamma", "mach"};
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn DECL_##shape; __declspec(dllexport) XLOPER12 *WINAPI xll_##fn DECL_##shape { return shape(rm_combustion_##fn, ARGS_##shape); }
#include "udf_list.h"
#undef UDF
static XLOPER12 string(XCHAR *buffer, const char *text) {
    size_t n = strlen(text); if (n > 255) { n = 255; } buffer[0] = (XCHAR)n; for (size_t i = 0; i < n; ++i) { buffer[i+1] = (XCHAR)(unsigned char)text[i]; } XLOPER12 out = {.xltype = xltypeStr}; out.val.str = buffer; return out;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); if (proc == NULL) { return 0; } (void)memcpy((void *)&excel, (const void *)&proc, sizeof excel);
    XLOPER12 name = {0}; if (excel(xlGetName, &name, 0, NULL) != xlretSuccess) { return 0; }
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPES_##shape, "COMBUSTION." #id, help},
    static const char *const rows[][4] = {
#include "udf_list.h"
    };
#undef UDF
    int ok = 1;
    for (size_t i = 0; i < sizeof rows/sizeof rows[0]; ++i) {
        XCHAR buffers[8][256]; XLOPER12 v[10] = {0}; v[0] = name;
        v[1] = string(buffers[0], rows[i][0]); v[2] = string(buffers[1], rows[i][1]); v[3] = string(buffers[2], rows[i][2]); v[4] = string(buffers[3], ""); v[5].xltype = xltypeNum; v[5].val.num = 1;
        v[6] = string(buffers[4], "ricemath combustion"); v[7] = string(buffers[5], ""); v[8] = string(buffers[6], ""); v[9] = string(buffers[7], rows[i][3]); XLOPER12 *args[10]; for (size_t j = 0; j < 10; ++j) { args[j] = &v[j]; }
        XLOPER12 registered = {0}; if (excel(xlfRegister, &registered, 10, args) != xlretSuccess || registered.xltype != xltypeNum) { ok = 0; }
    }
    XLOPER12 *args[] = {&name}; (void)excel(xlFree, NULL, 1, args); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR title[256]; if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(xlerrValue); } result = string(title, "ricemath combustion"); return &result;
}
