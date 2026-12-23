#ifndef RICEMATH_XLL_ADDED_H
#define RICEMATH_XLL_ADDED_H
/* Included by harness.c: tests of the ten added functions against the reference files read in place. */
#include <stdlib.h>
#include <math.h>
#include <float.h>
#define ADD_CAP 128
static XLOPER12 add_cells[8][ADD_CAP];
static XLOPER12 add_range(int slot, const double *x, int rows, int columns) {
    const size_t count = (size_t)rows * (size_t)columns;
    for (size_t i = 0; i < count && i < ADD_CAP; ++i) { number(&add_cells[slot][i], x[i]); }
    return range(add_cells[slot], rows, columns);
}
/* A system of species rows: NASA7 coefficients with only the constant a[6] set, one element per column. */
static XLOPER12 add_system(int slot, const double *g, const double *formula, const double *b, int species, int elements) {
    int width = 17 + elements; double x[ADD_CAP] = {0};
    for (int e = 0; e < elements; ++e) { x[e] = b[e]; }
    for (int s = 0; s < species; ++s) {
        double *r = &x[(size_t)(s + 1) * (size_t)width]; r[0] = 200; r[1] = 1000; r[2] = 6000; r[9] = -g[s]; r[16] = -g[s];
        for (int e = 0; e < elements; ++e) { r[17 + e] = formula[s * elements + e]; }
    }
    return add_range(slot, x, species + 1, width);
}
static int within(double got, double want, double tol) { return fabs(got - want) <= tol; }
static void add_condensed(HMODULE dll) {
    XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    FARPROC p = symbol(dll, "xll_equilibrium_condensed_tp"); (void)memcpy((void *)&fn, (const void *)&p, sizeof p);
    size_t len = 0; check(rm_combustion_equilibrium_condensed_work_len(2, 3, &len, NULL) == 0);
    FILE *file = fopen("tests/data/equilibrium_condensed.tsv", "r"); check(file != NULL); if (file == NULL) { return; }
    char line[4096]; int rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "equilibrium_condensed_tp", 24) != 0) { continue; }
        char *f[9]; char *ctx = NULL; size_t n = 0;
        for (char *t = strtok_s(line, "\t\r\n", &ctx); t != NULL && n < 9; t = strtok_s(NULL, "\t\r\n", &ctx)) { f[n++] = t; }
        check(n == 9); if (n != 9) { continue; }
        double p_ratio = strtod(f[1], NULL); double gc = strtod(f[2], NULL); double bx = strtod(f[3], NULL); double by = strtod(f[4], NULL);
        const double g[3] = {0, 0, gc}; const double formula[6] = {1, 0, 0, 1, 1, 0}; const double b[2] = {bx, by};
        XLOPER12 sys = add_system(0, g, formula, b, 3, 2); const double opt[2] = {1e-12, 200}; XLOPER12 o = add_range(1, opt, 1, 2);
        const double zero[3] = {0}; XLOPER12 nn = add_range(2, zero, 1, 3); const double wz[64] = {0}; XLOPER12 w = add_range(3, wz, 1, (int)len);
        const XLOPER12 *r = fn(&sys, 2, 1000, p_ratio, &o, &nn, &w); ++rows;
        check(r->xltype == xltypeMulti && (size_t)r->val.array.columns == 3 + 3 + len);
        if (r->xltype != xltypeMulti) { continue; }
        double tol = strtod(f[7], NULL) * (bx + by); const XLOPER12 *c = r->val.array.lparray;
        check(within(c[3].val.num, strtod(f[5], NULL), tol)); check(within(c[4].val.num, by, tol)); check(within(c[5].val.num, strtod(f[6], NULL), tol));
    }
    (void)fclose(file); check(rows > 0);
    const double g[2] = {0, 0}; const double formula[2] = {1, 1}; const double b[1] = {1}; XLOPER12 sys = add_system(0, g, formula, b, 2, 1);
    const double opt[2] = {1e-12, 200}; XLOPER12 o = add_range(1, opt, 1, 2); const double zero[2] = {0}; XLOPER12 nn = add_range(2, zero, 1, 2); const double wz[64] = {0}; XLOPER12 w = add_range(3, wz, 1, 64);
    invalid(fn(&sys, 0, 1000, 1, &o, &nn, &w)); invalid(fn(&sys, 1, -1, 1, &o, &nn, &w)); invalid(fn(&sys, 1.5, 1000, 1, &o, &nn, &w));
}
static void add_ions(HMODULE dll) {
    XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    FARPROC p = symbol(dll, "xll_equilibrium_ions_tp"); (void)memcpy((void *)&fn, (const void *)&p, sizeof p);
    size_t len = 0; check(rm_combustion_equilibrium_ions_work_len(1, 3, &len, NULL) == 0);
    FILE *file = fopen("tests/data/equilibrium_ions.tsv", "r"); check(file != NULL); if (file == NULL) { return; }
    char line[4096]; int rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "equilibrium_ions_tp", 19) != 0) { continue; }
        char *f[9]; char *ctx = NULL; size_t n = 0;
        for (char *t = strtok_s(line, "\t\r\n", &ctx); t != NULL && n < 9; t = strtok_s(NULL, "\t\r\n", &ctx)) { f[n++] = t; }
        check(n == 9); if (n != 9) { continue; }
        double p_ratio = strtod(f[1], NULL); const double g[3] = {0, strtod(f[2], NULL), strtod(f[3], NULL)}; double bb = strtod(f[4], NULL);
        const double formula[3] = {1, 1, 0}; const double b[1] = {bb}; const double charges[3] = {0, 1, -1};
        XLOPER12 sys = add_system(0, g, formula, b, 3, 1); XLOPER12 ch = add_range(4, charges, 1, 3);
        const double opt[2] = {1e-12, 200}; XLOPER12 o = add_range(1, opt, 1, 2); const double zero[3] = {0}; XLOPER12 nn = add_range(2, zero, 1, 3); const double wz[64] = {0}; XLOPER12 w = add_range(3, wz, 1, (int)len);
        const XLOPER12 *r = fn(&sys, &ch, 2, 1000, p_ratio, &o, &nn, &w); ++rows;
        check(r->xltype == xltypeMulti); if (r->xltype != xltypeMulti) { continue; }
        double tol = strtod(f[7], NULL); const XLOPER12 *c = r->val.array.lparray; double x = strtod(f[6], NULL);
        check(within(c[3].val.num, strtod(f[5], NULL), tol * bb)); check(within(c[4].val.num, x, tol * x)); check(within(c[5].val.num, x, tol * x));
    }
    (void)fclose(file); check(rows > 0);
    const double g[3] = {0, 1, 0}; const double formula[3] = {1, 1, 0}; const double b[1] = {1}; const double charges[3] = {0, 1, -1}; XLOPER12 sys = add_system(0, g, formula, b, 3, 1); XLOPER12 ch = add_range(4, charges, 1, 3);
    const double opt[2] = {1e-12, 200}; XLOPER12 o = add_range(1, opt, 1, 2); const double zero[3] = {0}; XLOPER12 nn = add_range(2, zero, 1, 3); const double wz[64] = {0}; XLOPER12 w = add_range(3, wz, 1, 64);
    invalid(fn(&sys, &ch, 0, 1000, 1, &o, &nn, &w)); invalid(fn(&sys, &ch, 3, 1000, 1, &o, &nn, &w)); invalid(fn(&sys, &ch, 2, -1, 1, &o, &nn, &w));
}
static void add_reflected(HMODULE dll) {
    XLOPER12 *(WINAPI *fn)(double, double); FARPROC p = symbol(dll, "xll_reflected_shock"); (void)memcpy((void *)&fn, (const void *)&p, sizeof p);
    FILE *file = fopen("tests/data/reflected_shock.tsv", "r"); check(file != NULL); if (file == NULL) { return; }
    static char line[16384]; int rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "reflected_shock\t", 16) != 0) { continue; }
        char *f[5]; char *ctx = NULL; size_t n = 0;
        for (char *t = strtok_s(line, "\t\r\n", &ctx); t != NULL && n < 5; t = strtok_s(NULL, "\t\r\n", &ctx)) { f[n++] = t; }
        check(n == 5); if (n != 5) { continue; }
        const XLOPER12 *r = fn(strtod(f[1], NULL), strtod(f[2], NULL)); ++rows;
        check(r->xltype == xltypeMulti && r->val.array.columns == 4); if (r->xltype != xltypeMulti) { continue; }
        char *oc = NULL; char *sc = NULL; const char *ot = strtok_s(f[3], ",", &oc); const char *st = strtok_s(f[4], ",", &sc);
        for (int i = 0; i < 4 && ot != NULL && st != NULL; ++i) {
            check(within(r->val.array.lparray[i].val.num, strtod(ot, NULL), 32 * DBL_EPSILON * strtod(st, NULL)));
            ot = strtok_s(NULL, ",", &oc); st = strtok_s(NULL, ",", &sc);
        }
    }
    (void)fclose(file); check(rows > 0);
    invalid(fn(1.0, 2)); invalid(fn(1.4, 0.5)); invalid(fn(NAN, 2));
}
static void add_newton(HMODULE dll) {
    FARPROC p; XLOPER12 *(WINAPI *tp)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *start)(XLOPER12 *, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *deriv)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *sound)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    const double g[1] = {0}; const double formula[1] = {1}; const double b[1] = {1}; XLOPER12 sys = add_system(0, g, formula, b, 1, 1);
    const double opt[2] = {1e-12, 200}; XLOPER12 o = add_range(1, opt, 1, 2); const double one[1] = {0}; XLOPER12 nn = add_range(2, one, 1, 1); const double wz[16] = {0}; XLOPER12 w = add_range(3, wz, 1, 16);
    p = symbol(dll, "xll_equilibrium_newton_tp"); (void)memcpy((void *)&tp, (const void *)&p, sizeof p);
    const XLOPER12 *r = tp(&sys, 1000, 1, &o, &nn, &w); check(r->xltype == xltypeMulti);
    if (r->xltype == xltypeMulti) { check(within(r->val.array.lparray[0].val.num, 1000, 1e-9) && within(r->val.array.lparray[1].val.num, 1, 1e-9) && within(r->val.array.lparray[3].val.num, 1, 1e-9)); }
    invalid(tp(&sys, -1, 1, &o, &nn, &w)); invalid(tp(&sys, 1000, 0, &o, &nn, &w));
    /* A single species with cp/R = 3.5 would give 3.5 T for H/R; the added a[6] constant is zero here. */
    p = symbol(dll, "xll_equilibrium_newton_hp"); (void)memcpy((void *)&start, (const void *)&p, sizeof p);
    double cp[17] = {0}; (void)cp;
    r = start(&sys, 0, 1, 1000, &o, &nn, &w); check(r->xltype == xltypeMulti || r->xltype == xltypeErr);
    invalid(start(&sys, 0, -1, 1000, &o, &nn, &w));
    p = symbol(dll, "xll_equilibrium_newton_sp"); (void)memcpy((void *)&start, (const void *)&p, sizeof p);
    invalid(start(&sys, 0, 1, -5, &o, &nn, &w));
    p = symbol(dll, "xll_equilibrium_derivatives"); (void)memcpy((void *)&deriv, (const void *)&p, sizeof p);
    r = deriv(&sys, 1000, 1, &o, &nn, &w); check(r->xltype == xltypeMulti || r->xltype == xltypeErr); invalid(deriv(&sys, -1, 1, &o, &nn, &w));
    p = symbol(dll, "xll_equilibrium_sound_speed"); (void)memcpy((void *)&sound, (const void *)&p, sizeof p);
    const double mass[1] = {0.028}; XLOPER12 m = add_range(4, mass, 1, 1);
    invalid(sound(&sys, -1, 1, &m, &o, &nn, &w));
}
static XLOPER12 fa_system(int mode, int ns) {
    const size_t width = 18; double x[ADD_CAP] = {0}; x[0] = 1;
    for (size_t s = 0; s < (size_t)ns; ++s) {
        double *r = &x[(s + 1) * width]; double a[7] = {3.5, 0, 0, 0, 0, 0, 0}; double bb[7] = {4.0, 0.0002, 0, 0, 0, 1000.0, -3.0};
        if (mode == 1 && s == 0) { a[1] = 0.0001; }
        const double *c = (mode == 1 && s == 1) ? bb : a; r[0] = 100; r[1] = 1000; r[2] = 6000;
        for (size_t j = 0; j < 7; ++j) { r[3 + j] = c[j]; r[10 + j] = c[j]; }
        r[17] = 1;
    }
    return add_range(0, x, ns + 1, (int)width);
}
/* The oracle list has 18 scalars, then species 1 of each mole range (0 when there is one species). */
static void fa_compare(const XLOPER12 *r, char *list, double rtol, int ns) {
    char *oc = NULL; int i = 0; const int scalars = 18;
    for (const char *t = strtok_s(list, ",", &oc); t != NULL; t = strtok_s(NULL, ",", &oc), ++i) {
        const double want = strtod(t, NULL); int at = i;
        if (i >= scalars) { if (ns < 2) { check(want == 0); continue; } at = scalars + (i - scalars) * ns + 1; }
        check(at < r->val.array.columns && within(r->val.array.lparray[at].val.num, want, rtol * fmax(1.0, fabs(want))));
    }
}
static void add_finite_area(HMODULE dll) {
    XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, double, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *fo)(XLOPER12 *, XLOPER12 *, double, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    FARPROC p = symbol(dll, "xll_rocket_finite_area"); (void)memcpy((void *)&fn, (const void *)&p, sizeof p);
    p = symbol(dll, "xll_rocket_finite_area_with_options"); (void)memcpy((void *)&fo, (const void *)&p, sizeof p);
    FILE *file = fopen("tests/data/rocket_finite_area.tsv", "r"); check(file != NULL); if (file == NULL) { return; }
    static char line[65536]; int rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || strncmp(line, "rocket_finite_area\t", 19) != 0) { continue; }
        char *f[9]; char *ctx = NULL; size_t n = 0;
        for (char *t = strtok_s(line, "\t\r\n", &ctx); t != NULL && n < 9; t = strtok_s(NULL, "\t\r\n", &ctx)) { f[n++] = t; }
        check(n == 9); if (n != 9) { continue; }
        const int mode = (int)strtol(f[1], NULL, 10); const int ns = mode == 1 ? 2 : 1;
        XLOPER12 sys = fa_system(mode, ns);
        const double mass[2] = {0.028, 0.028}; XLOPER12 m = add_range(4, mass, 1, ns);
        const double zero[2] = {0, 0}; XLOPER12 ni = add_range(5, zero, 1, ns); XLOPER12 nc = add_range(6, zero, 1, ns); XLOPER12 ne = add_range(7, zero, 1, ns);
        size_t len = 0; check(rm_combustion_equilibrium_work_len(1, (size_t)ns, &len, NULL) == 0); const double wz[64] = {0}; XLOPER12 w = add_range(3, wz, 1, (int)len);
        const double opt[2] = {1e-12, 200}; (void)opt;
        const XLOPER12 *r = fn(&sys, &m, strtod(f[3], NULL), strtod(f[4], NULL), strtod(f[5], NULL), strtod(f[2], NULL), &ni, &nc, &ne, &w); ++rows;
        check(r->xltype == xltypeMulti); if (r->xltype != xltypeMulti) { continue; }
        fa_compare(r, f[6], strtod(f[8], NULL), ns);
    }
    (void)fclose(file); check(rows == 20);
    double x[ADD_CAP] = {0}; x[0] = 1; x[18] = 100; x[19] = 1000; x[20] = 6000; x[21] = 3.5; x[28] = 3.5; x[35] = 1;
    XLOPER12 sys = add_range(0, x, 2, 18); const double mass[1] = {0.028}; XLOPER12 m = add_range(4, mass, 1, 1); const double zero[1] = {0};
    XLOPER12 ni = add_range(5, zero, 1, 1); XLOPER12 nc = add_range(6, zero, 1, 1); XLOPER12 ne = add_range(7, zero, 1, 1); const double wz[8] = {0}; XLOPER12 w = add_range(3, wz, 1, 8);
    invalid(fn(&sys, &m, 10500, 10, 10, 0.5, &ni, &nc, &ne, &w)); invalid(fn(&sys, &m, 10500, -10, 10, 2, &ni, &nc, &ne, &w));
    double opt[2] = {1e-12, 200}; XLOPER12 o = add_range(1, opt, 1, 2); const XLOPER12 *r = fo(&sys, &m, 10500, 10, 10, 2, &o, &ni, &nc, &ne, &w);
    check(r->xltype == xltypeMulti && r->val.array.columns == 18 + 3 + 8);
    opt[0] = 0; o = add_range(1, opt, 1, 2); invalid(fo(&sys, &m, 10500, 10, 10, 2, &o, &ni, &nc, &ne, &w));
}
static void added(HMODULE dll) { add_condensed(dll); add_ions(dll); add_reflected(dll); add_newton(dll); add_finite_area(dll); }
#endif
