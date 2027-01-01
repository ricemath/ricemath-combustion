/* The console host supplies Excel callbacks; no Excel installation is needed. */
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include "xll_abi.h"
#include "ricemath_combustion.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <windows.h>
#include <winnt.h>
#include <winnls.h>
#include <stddef.h>
static int failures;
static unsigned registrations[71];
static int frees;
static unsigned registered_rows;
static int fail_coerce;
static int fail_register;
static const char *const expected[][3] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, "COMBUSTION." #id, TYPES_##shape},
#include "udf_list.h"
#undef UDF
};
static void check_at(int ok, int line) { if (!ok) { ++failures; (void)printf("FAILED assertion at line %d\n", line); } }
#define check(ok) check_at((ok), __LINE__)
static int equals(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s); if (v->xltype != xltypeStr || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (XCHAR)(unsigned char)s[i]) { return 0; } } return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, XLOPER12 *out, int count, XLOPER12 **args);
int WINAPI MdCallBack12(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = name; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { if (fail_coerce) { return 1; } check(args[1]->xltype == xltypeInt && args[1]->val.integer == xltypeMulti); *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { return 1; }
    ++registered_rows;
    for (size_t i = 0; i < 71; ++i) {
        if (equals(args[1], expected[i][0])) { ++registrations[i]; check(equals(args[2], expected[i][2])); check(equals(args[3], expected[i][1])); check(equals(args[6], "ricemath combustion")); }
    }
    out->xltype = fail_register ? xltypeErr : xltypeNum; out->val.num = 1; return xlretSuccess;
}
static XLOPER12 range(XLOPER12 *v, int rows, int columns) {
    XLOPER12 out = {.xltype = xltypeMulti}; out.val.array.lparray = v; out.val.array.rows = rows; out.val.array.columns = columns; return out;
}
static void number(XLOPER12 *v, double x) { v->xltype = xltypeNum; v->val.num = x; }
static void same(const XLOPER12 *v, double x) { uint64_t actual = 0; uint64_t expected_bits = 0; (void)memcpy(&actual, &v->val.num, sizeof actual); (void)memcpy(&expected_bits, &x, sizeof expected_bits); if (v->xltype != xltypeNum || actual != expected_bits) { (void)printf("number: type %u actual %.17g expected %.17g\n", v->xltype, v->val.num, x); } check(v->xltype == xltypeNum && actual == expected_bits); }
static void invalid(const XLOPER12 *v) { check(v->xltype == xltypeErr && v->val.err == xlerrNum); }
static double constant_thermo(void *ctx, int32_t kind, double t) { (void)ctx; (void)t; return kind == 0 ? 3.5 : 0; }
static FARPROC symbol(HMODULE dll, const char *name) { FARPROC p = GetProcAddress(dll, name); check(p != NULL); return p; }
#include "replay.h"
#include "falloff.h"
#include "added.h"
#include "uncertain.h"
int docs_check(HMODULE dll, const unsigned *registrations, size_t count);
int main(int argc, char **argv) {
    if (argc < 3) { return 1; } WCHAR path[1024]; if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; } HMODULE dll = LoadLibraryW(path); if (dll == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    int (WINAPI *open_addin)(void); FARPROC p = symbol(dll, "xlAutoOpen"); (void)memcpy((void *)&open_addin, (const void *)&p, sizeof p); check(open_addin() == 1);
    check(docs_check(dll, registrations, sizeof registrations / sizeof registrations[0]));
    check(replay(dll, argv[2]) == 0);
    falloff(dll);
    added(dll);
    uncertain(dll);
    check(registered_rows == 71); for (size_t i = 0; i < 71; ++i) { check(registrations[i] == 1); }
    XLOPER12 * (WINAPI *length)(double, double); p = symbol(dll, "xll_equilibrium_work_len"); (void)memcpy((void *)&length, (const void *)&p, sizeof p);
    size_t len = 0; check(rm_combustion_equilibrium_work_len(1, 1, &len, NULL) == 0); same(length(1, 1), (double)len); invalid(length(-1, 1)); invalid(length(1.5, 1));
    const char *const work_names[] = {"xll_equilibrium_condensed_work_len", "xll_equilibrium_derivatives_work_len", "xll_equilibrium_ions_work_len", "xll_equilibrium_newton_work_len"};
    int32_t (*const work_functions[])(size_t, size_t, size_t *, RmCombustionErrorDetail *) = {rm_combustion_equilibrium_condensed_work_len, rm_combustion_equilibrium_derivatives_work_len, rm_combustion_equilibrium_ions_work_len, rm_combustion_equilibrium_newton_work_len};
    for (size_t i = 0; i < 4; ++i) {
        p = symbol(dll, work_names[i]); (void)memcpy((void *)&length, (const void *)&p, sizeof p);
        for (size_t e = 0; e < 4; ++e) {
            check(work_functions[i](e, 3, &len, NULL) == 0); same(length((double)e, 3), (double)len);
        }
        invalid(length(-1, 3)); invalid(length(1, 0.5)); invalid(length(1, 4294967296.0));
    }
    XLOPER12 *(WINAPI *version)(void); p = symbol(dll, "xll_version"); (void)memcpy((void *)&version, (const void *)&p, sizeof p);
    check(equals(version(), rm_combustion_version()));
    XLOPER12 cells[20] = {0}; for (size_t i = 0; i < 20; ++i) { number(&cells[i], 0); }
    number(&cells[0], 2); number(&cells[1], 6); XLOPER12 a = range(cells, 1, 1); XLOPER12 b = range(cells + 1, 1, 1);
    XLOPER12 *(WINAPI *solve)(double, XLOPER12 *, XLOPER12 *); p = symbol(dll, "xll_solve_dense"); (void)memcpy((void *)&solve, (const void *)&p, sizeof p);
    double matrix = 2; double rhs = 6; check(rm_combustion_solve_dense(1, &matrix, 1, &rhs, 1, NULL) == 0); const XLOPER12 *r = solve(1, &a, &b); check(r->xltype == xltypeMulti); same(r->val.array.lparray, matrix); same(r->val.array.lparray + 1, rhs); invalid(solve(-1, &a, &b)); invalid(solve(2, &a, &b)); number(cells, 0); r = solve(1, &a, &b); check(r->xltype == xltypeErr && r->val.err == xlerrValue); number(cells, 2); fail_coerce = 1; invalid(solve(1, &a, &b)); fail_coerce = 0;
    number(&cells[0], 200); number(&cells[1], 1000); number(&cells[2], 6000); number(&cells[3], 3.5); number(&cells[10], 3.5);
    XLOPER12 thermo = range(cells, 1, 17); XLOPER12 mole; number(&mole, 1); XLOPER12 n = range(&mole, 1, 1);
    XLOPER12 *(WINAPI *cp)(XLOPER12 *, XLOPER12 *, double); p = symbol(dll, "xll_mixture_cp_r"); (void)memcpy((void *)&cp, (const void *)&p, sizeof p);
    RmCombustionThermo sp = {NULL, 200, 6000, constant_thermo}; double moles = 1; double value = 0; check(rm_combustion_mixture_cp_r(&sp, 1, &moles, 1, 300, &value, NULL) == 0); same(cp(&thermo, &n, 300), value); invalid(cp(&thermo, &n, -1));
    XLOPER12 syscells[36] = {0}; for (size_t i = 0; i < 36; ++i) { number(&syscells[i], 0); } number(syscells, 1); (void)memcpy(syscells + 18, cells, 17 * sizeof *cells); number(syscells + 35, 1);
    XLOPER12 system = range(syscells, 2, 18); XLOPER12 optcells[2]; number(optcells, 1e-8); number(optcells + 1, 200); XLOPER12 options = range(optcells, 1, 2);
    XLOPER12 wcells[8]; for (size_t i = 0; i < 8; ++i) { number(wcells + i, 0); } XLOPER12 work = range(wcells, 1, 8);
    XLOPER12 *(WINAPI *eq)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *); p = symbol(dll, "xll_equilibrium_tp"); (void)memcpy((void *)&eq, (const void *)&p, sizeof p);
    /* At t=1 the zero NASA7 coefficients give an exactly zero Gibbs value. */
    sp.t_low = 1; number(syscells + 18, 1); number(syscells + 19, 2); double atoms = 1; double totals = 1; RmCombustionSystem sys = {&sp, 1, &atoms, 1, &totals, 1}; RmCombustionOptions opts = {1e-8, 200}; RmCombustionEquilibrium state; double w[8] = {0};
    /* Use zero coefficients for an exactly zero Gibbs callback in both routes. */
    number(syscells + 21, 0); number(syscells + 28, 0); check(rm_combustion_equilibrium_tp(sys, 1, 1, opts, &moles, 1, w, 8, &state, NULL) == 0);
    r = eq(&system, 1, 1, &options, &n, &work); check(r->xltype == xltypeMulti); same(r->val.array.lparray, state.t); same(r->val.array.lparray + 1, state.n_total); same(r->val.array.lparray + 2, (double)state.iterations); same(r->val.array.lparray + 3, moles); for (size_t i = 0; i < 8; ++i) { same(r->val.array.lparray + 4 + i, w[i]); } invalid(eq(&system, -1, 1, &options, &n, &work));
    r = cp(&thermo, &n, 30000); check(r->xltype == xltypeErr && r->val.err == xlerrValue);
    XLOPER12 malformed = range(cells, 1, 16); invalid(cp(&malformed, &n, 300)); malformed = range(cells, 0, 17); invalid(cp(&malformed, &n, 300));
    number(optcells + 1, 0.5); invalid(eq(&system, 1, 1, &options, &n, &work)); number(optcells + 1, 200);
    XLOPER12 *(WINAPI *manager)(const XLOPER12 *); p = symbol(dll, "xlAddInManagerInfo12"); (void)memcpy((void *)&manager, (const void *)&p, sizeof p); XLOPER12 action; number(&action, 1); check(equals(manager(&action), "ricemath combustion")); number(&action, 2); r = manager(&action); check(r->xltype == xltypeErr && r->val.err == xlerrValue);
    fail_register = 1; check(open_addin() == 0); check(frees > 1); int (WINAPI *close_addin)(void); p = symbol(dll, "xlAutoClose"); (void)memcpy((void *)&close_addin, (const void *)&p, sizeof p); check(close_addin() == 1); check(FreeLibrary(dll) != 0); (void)printf("XLL: 71 registrations, 71 UDFs, %d failures\n", failures); return failures == 0 ? 0 : 1;
}
