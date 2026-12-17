#ifndef RICEMATH_XLL_FALLOFF_H
#define RICEMATH_XLL_FALLOFF_H
/* Included by harness.c. Replays tests/data/falloff.tsv: the XLL gives the bits of the C library
 * (the Rust core) and agrees with the reference values at the tolerance of tests/falloff.rs. */
#include <stdlib.h>
typedef XLOPER12 *(WINAPI *Falloff3)(double, double, double);
typedef XLOPER12 *(WINAPI *Falloff9)(double, double, double, double, double, double, double, double, double);
static int falloff_row(HMODULE dll, char **f) {
    double x[4]; for (size_t i = 0; i < 4; ++i) { x[i] = strtod(f[1 + i], NULL); }
    double p[5] = {0}; size_t np = 0; char *ctx = NULL;
    if (strcmp(f[5], "-") != 0) {
        for (const char *s = strtok_s(f[5], ",", &ctx); s != NULL && np < 5; s = strtok_s(NULL, ",", &ctx)) { p[np++] = strtod(s, NULL); }
    }
    char name[128]; (void)snprintf(name, sizeof name, "xll_%s", f[0]); FARPROC proc = symbol(dll, name);
    if (proc == NULL) { return 0; }
    double want = 0; const XLOPER12 *got = NULL; int32_t code = -1;
    if (strcmp(f[0], "falloff_rate_lindemann") == 0) {
        Falloff3 fn; (void)memcpy((void *)&fn, (const void *)&proc, sizeof fn); got = fn(x[0], x[1], x[2]);
        code = rm_combustion_falloff_rate_lindemann(x[0], x[1], x[2], &want, NULL);
    } else {
        Falloff9 fn; (void)memcpy((void *)&fn, (const void *)&proc, sizeof fn);
        if (strcmp(f[0], "falloff_rate_troe") == 0) {
            int has_t2 = np == 4;
            invalid(fn(x[0], x[1], x[2], x[3], p[0], p[1], p[2], p[3], 2)); /* before got: the result buffer is shared */
            got = fn(x[0], x[1], x[2], x[3], p[0], p[1], p[2], p[3], has_t2);
            code = rm_combustion_falloff_rate_troe(x[0], x[1], x[2], x[3], p[0], p[1], p[2], p[3], has_t2, &want, NULL);
        } else {
            got = fn(x[0], x[1], x[2], x[3], p[0], p[1], p[2], p[3], p[4]);
            code = rm_combustion_falloff_rate_sri(x[0], x[1], x[2], x[3], p[0], p[1], p[2], p[3], p[4], &want, NULL);
        }
    }
    if (code != 0 || got->xltype != xltypeNum) { return 0; }
    same(got, want);
    for (size_t i = 6; i < 8; ++i) {
        double reference = strtod(f[i], NULL); double delta = got->val.num - reference;
        if (!(delta <= 1e-13 * reference && -delta <= 1e-13 * reference)) { return 0; }
    }
    return 1;
}
static void falloff(HMODULE dll) {
    FILE *file = fopen("tests/data/falloff.tsv", "rb"); check(file != NULL);
    if (file == NULL) { return; }
    char line[512]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "falloff_", 8) != 0) { continue; }
        char *fields[8]; char *ctx = NULL; size_t n = 0;
        for (char *s = strtok_s(line, "\t\r\n", &ctx); s != NULL && n < 8; s = strtok_s(NULL, "\t\r\n", &ctx)) { fields[n++] = s; }
        check(n == 8 && falloff_row(dll, fields)); ++rows;
    }
    check(rows == 10); (void)fclose(file);
    Falloff3 lindemann; FARPROC proc = symbol(dll, "xll_falloff_rate_lindemann"); (void)memcpy((void *)&lindemann, (const void *)&proc, sizeof lindemann);
    invalid(lindemann(-1, 1, 1));
    (void)printf("XLL falloff: %u rows\n", rows);
}
#endif
