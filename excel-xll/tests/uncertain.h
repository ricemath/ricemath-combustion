#ifndef RICEMATH_XLL_UNCERTAIN_H
#define RICEMATH_XLL_UNCERTAIN_H
/* Included by harness.c. Replays tests/data/uncertain_reference.tsv through the _U functions:
 * with exact inputs the value has the bits of the plain function, std_dev is 0 and the note is
 * empty; the value agrees with the reference. Then a measured input, a refused std_dev and a
 * near_limit note. */
#include <stdlib.h>
#include <math.h>
typedef XLOPER12 *(WINAPI *Wide2)(double, double);
typedef XLOPER12 *(WINAPI *Wide3)(double, double, double);
typedef XLOPER12 *(WINAPI *Wide4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Wide5)(double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Wide6)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Wide8)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Wide10)(double, double, double, double, double, double, double, double, double, double);
static XLOPER12 *wide_call(HMODULE dll, const char *name, const double *a, size_t n) {
    FARPROC proc = symbol(dll, name); if (proc == NULL) { return NULL; }
    if (n == 2) { Wide2 f; (void)memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0], a[1]); }
    if (n == 3) { Wide3 f; (void)memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0], a[1], a[2]); }
    if (n == 4) { Wide4 f; (void)memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0], a[1], a[2], a[3]); }
    if (n == 5) { Wide5 f; (void)memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0], a[1], a[2], a[3], a[4]); }
    if (n == 6) { Wide6 f; (void)memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0], a[1], a[2], a[3], a[4], a[5]); }
    if (n == 8) { Wide8 f; (void)memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]); }
    if (n == 10) { Wide10 f; (void)memcpy((void *)&f, (const void *)&proc, sizeof f); return f(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]); }
    return NULL;
}
static int near_equal(double got, double want) { return fabs(got - want) <= 1e-9 * fabs(want); }
static int reject(const char *name, int line) { (void)printf("uncertain row %s: failed at line %d\n", name, line); return 0; }
static int uncertain_row(HMODULE dll, char **f) {
    double x[8] = {0}; size_t nx = 0; char *ctx = NULL;
    for (const char *s = strtok_s(f[3], ",", &ctx); s != NULL && nx < 4; s = strtok_s(NULL, ",", &ctx)) { x[nx++] = strtod(s, NULL); }
    size_t k = (size_t)strtoul(f[4], NULL, 10); double want = strtod(f[5], NULL);
    int flag = strcmp(f[2], "-") != 0; double plain_args[5] = {0}; double u_args[10] = {0};
    for (size_t i = 0; i < nx; ++i) { plain_args[i] = x[i]; u_args[i] = x[i]; }
    if (flag) { plain_args[nx] = strcmp(f[2], "supersonic") == 0 ? 1 : 0; u_args[nx] = plain_args[nx]; }
    size_t np = nx + (flag ? 1 : 0); /* the std_dev cells follow the inputs and the flag; they are 0 */
    char name[160]; (void)snprintf(name, sizeof name, "xll_%s", f[0]);
    const XLOPER12 *plain = wide_call(dll, name, plain_args, np); if (plain == NULL) { return reject(f[0], __LINE__); }
    double plain_value = plain->xltype == xltypeNum ? plain->val.num : plain->val.array.lparray[k].val.num;
    (void)snprintf(name, sizeof name, "xll_%s_u", f[0]);
    const XLOPER12 *got = wide_call(dll, name, u_args, np + nx); if (got == NULL || got->xltype != xltypeMulti) { return reject(f[0], __LINE__); }
    const XLOPER12 *cells = got->val.array.lparray + 3 * k;
    if (got->val.array.columns != 3 || !near_equal(cells[0].val.num, want)) { return reject(f[0], __LINE__); }
    if (cells[0].xltype != xltypeNum || cells[1].xltype != xltypeNum || cells[1].val.num != 0) { return reject(f[0], __LINE__); }
    if (!equals(&cells[2], "")) { return reject(f[0], __LINE__); }
    same(&cells[0], plain_value);
    return 1;
}
static void uncertain(HMODULE dll) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "rb"); check(file != NULL);
    if (file == NULL) { return; }
    char line[2048]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *fields[8]; char *ctx = NULL; size_t n = 0;
        for (char *s = strtok_s(line, "\t\r\n", &ctx); s != NULL && n < 8; s = strtok_s(NULL, "\t\r\n", &ctx)) { fields[n++] = s; }
        check(n == 7 && uncertain_row(dll, fields)); ++rows;
    }
    check(rows == 48); (void)fclose(file);
    /* One input measured: std_dev is |gradient| * u (arrhenius_rate, d/dt = 901702.0779 at the reference point). */
    const double rate[8] = {1e10, 0.5, 8000, 1000, 0, 0, 0, 10};
    const XLOPER12 *r = wide_call(dll, "xll_arrhenius_rate_u", rate, 8);
    check(r != NULL && r->xltype == xltypeMulti && near_equal(r->val.array.lparray[1].val.num, 9017020.77931867));
    /* A std_dev that is negative, infinite or NaN is refused with #NUM!. */
    double bad[4] = {2, 1, -1, 0};
    invalid(wide_call(dll, "xll_reverse_rate_constant_u", bad, 4));
    bad[2] = HUGE_VAL; invalid(wide_call(dll, "xll_reverse_rate_constant_u", bad, 4));
    bad[2] = NAN; invalid(wide_call(dll, "xll_reverse_rate_constant_u", bad, 4));
    /* Within 2 std_dev of a limit: the full result and a note that names the input. */
    const double inside[4] = {2, 1, 1.5, 0};
    r = wide_call(dll, "xll_reverse_rate_constant_u", inside, 4);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.lparray[0].xltype == xltypeNum && equals(&r->val.array.lparray[2], "near_limit: kf"));
    /* A nominal value out of range is an error, as in the plain call. */
    const double out[4] = {-2, 1, 0.1, 0};
    invalid(wide_call(dll, "xll_reverse_rate_constant_u", out, 4));
    (void)printf("XLL uncertain: %u rows\n", rows);
}
#endif
