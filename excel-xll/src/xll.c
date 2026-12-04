#include "xll_abi.h"
#include "ricemath_combustion.h"
#include <corecrt.h>
#include <libloaderapi.h>
#include <math.h>
#include <float.h>
#include <minwindef.h>
#include <string.h>
#include <stdint.h>
#include <stddef.h>
/* Bounded per-thread scratch; larger ranges return invalid input. */
#define CAPACITY 32768
#define SPECIES 1024
static Excel12vFn excel;
static _Thread_local XLOPER12 result, result_cells[CAPACITY];
static _Thread_local double values[6][CAPACITY];
static _Thread_local RmCombustionThermo species[SPECIES];
static _Thread_local double coefficients[SPECIES][17], formula[CAPACITY];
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
static double thermo_eval(void *ctx, int32_t kind, double t) {
    const double *r = ctx; const double *a = r + (t <= r[1] ? 3 : 10);
    if (kind == 0) { return a[0] + t * (a[1] + t * (a[2] + t * (a[3] + t * a[4]))); }
    if (kind == 1) { return a[0] + t * (a[1]/2 + t * (a[2]/3 + t * (a[3]/4 + t * a[4]/5))) + a[5]/t; }
    if (kind == 2) { return a[0]*log(t) + t * (a[1] + t * (a[2]/2 + t * (a[3]/3 + t * a[4]/4))) + a[6]; }
    return a[0]*(1-log(t)) - t * (a[1]/2 + t * (a[2]/6 + t * (a[3]/12 + t * a[4]/20))) + a[5]/t - a[6];
}
static int thermo_rows(const double *data, size_t count, size_t width) {
    if (width < 17 || count > SPECIES) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        double *c = coefficients[i]; (void)memcpy(c, data + i * width, 17 * sizeof(double));
        for (size_t j = 0; j < 17; ++j) { if (!finite_number(c[j])) { return 0; } }
        if (!(c[0] > 0 && c[0] < c[1] && c[1] < c[2])) { return 0; }
        species[i] = (RmCombustionThermo){c, c[0], c[2], thermo_eval};
    } return 1;
}
static XLOPER12 *dense(double order, XLOPER12 *a, XLOPER12 *b) {
    size_t na = 0; size_t nb = 0; size_t cols = 0; if (!integer(order)) { return error(xlerrNum); }
    if (!read_range(a, values[0], &na, &cols) || !read_range(b, values[1], &nb, &cols)) { return error(xlerrNum); }
    if (na + nb > CAPACITY) { return error(xlerrNum); }
    int32_t code = rm_combustion_solve_dense((size_t)order, values[0], na, values[1], nb, NULL); if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < na; ++i) { cell(i, values[0][i]); } for (size_t i = 0; i < nb; ++i) { cell(na+i, values[1][i]); } return row(na+nb);
}
static XLOPER12 *length(double elements, double count) {
    if (!integer(elements) || !integer(count)) { return error(xlerrNum); } size_t n = 0;
    int32_t code = rm_combustion_equilibrium_work_len((size_t)elements, (size_t)count, &n, NULL); return finish(code, (double)n);
}
static XLOPER12 *mixture(XLOPER12 *thermo, XLOPER12 *n, double t) {
    size_t nt = 0; size_t nn = 0; size_t width = 0; size_t cols = 0;
    if (!read_range(thermo, values[0], &nt, &width) || width != 17 || !thermo_rows(values[0], nt/width, width) || !read_range(n, values[1], &nn, &cols)) { return error(xlerrNum); }
    double out = 0; int32_t code = rm_combustion_mixture_cp_r(species, nt/width, values[1], nn, t, &out, NULL); return finish(code, out);
}
static XLOPER12 *equilibrium(XLOPER12 *system, double t, double pressure, XLOPER12 *options, XLOPER12 *n, XLOPER12 *work) {
    size_t ns = 0; size_t width = 0; size_t no = 0; size_t cols = 0; size_t nn = 0; size_t nw = 0;
    if (!read_range(system, values[0], &ns, &width) || width <= 17 || ns/width < 2) { return error(xlerrNum); }
    size_t count = ns/width-1; size_t elements = width-17;
    if (!thermo_rows(values[0]+width, count, width) || !read_range(options, values[1], &no, &cols) || no != 2 || !integer(values[1][1]) || !read_range(n, values[2], &nn, &cols) || !read_range(work, values[3], &nw, &cols) || nn+nw+3 > CAPACITY) { return error(xlerrNum); }
    for (size_t e = 0; e < elements; ++e) { for (size_t s = 0; s < count; ++s) { formula[e*count+s] = values[0][(s+1)*width+17+e]; } }
    RmCombustionSystem sys = {species, count, formula, elements*count, values[0], elements}; RmCombustionOptions opt = {values[1][0], (uint32_t)values[1][1]}; RmCombustionEquilibrium out = {0};
    int32_t code = rm_combustion_equilibrium_tp(sys, t, pressure, opt, values[2], nn, values[3], nw, &out, NULL); if (code != 0) { return finish(code, 0); }
    cell(0, out.t); cell(1, out.n_total); cell(2, (double)out.iterations); for (size_t i = 0; i < nn; ++i) { cell(i+3, values[2][i]); } for (size_t i = 0; i < nw; ++i) { cell(i+3+nn, values[3][i]); } return row(3+nn+nw);
}
#define DECL_dense (double order, XLOPER12 *a, XLOPER12 *b)
#define ARGS_dense (order, a, b)
#define DECL_length (double elements, double count)
#define ARGS_length (elements, count)
#define DECL_mixture (XLOPER12 *thermo, XLOPER12 *n, double t)
#define ARGS_mixture (thermo, n, t)
#define DECL_equilibrium (XLOPER12 *system, double t, double pressure, XLOPER12 *options, XLOPER12 *n, XLOPER12 *work)
#define ARGS_equilibrium (system, t, pressure, options, n, work)
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn DECL_##shape; __declspec(dllexport) XLOPER12 *WINAPI xll_##fn DECL_##shape { return shape ARGS_##shape; }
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
