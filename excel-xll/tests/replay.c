#ifndef RICEMATH_XLL_REPLAY_C
#define RICEMATH_XLL_REPLAY_C
/* Included by harness.c so the fixed gate links the replay without another build rule. */
#include <stdlib.h>
#include <inttypes.h>
#define REPLAY_CAP 32768
static XLOPER12 replay_cells[REPLAY_CAP], packed[REPLAY_CAP];
static double replay_numbers[REPLAY_CAP];
typedef XLOPER12 *(*Invoke)(FARPROC, XLOPER12 *);
static XLOPER12 *invoke_counts(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, a[1].val.num); }
static XLOPER12 *invoke_thermo_scalar(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], a[2].val.num); }
static XLOPER12 *invoke_thermo_two_scalars(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], a[2].val.num, a[3].val.num); }
static XLOPER12 *invoke_equilibrium_state(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], a[1].val.num, a[2].val.num, &a[3], &a[4], &a[5]); }
static XLOPER12 *invoke_linear_solve(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, XLOPER12 *); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, &a[1], &a[2]); }
static XLOPER12 *invoke_flame(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], a[2].val.num, &a[3]); }
static XLOPER12 *invoke_pressure(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, XLOPER12 *, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], a[1].val.num, &a[2], a[3].val.num); }
static XLOPER12 *invoke_flame_loss(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], a[2].val.num, &a[3], a[4].val.num); }
static XLOPER12 *invoke_thermo_two_slices(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], &a[2], a[3].val.num); }
static XLOPER12 *invoke_detonation(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, a[1].val.num); }
static XLOPER12 *invoke_totals(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], &a[2]); }
static XLOPER12 *invoke_three_slices(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], &a[2]); }
static XLOPER12 *invoke_ratio(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], &a[2], a[3].val.num); }
static XLOPER12 *invoke_four_scalars(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, double, double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, a[1].val.num, a[2].val.num, a[3].val.num); }
static XLOPER12 *invoke_two_scalars(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, a[1].val.num); }
static XLOPER12 *invoke_progress(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, double, XLOPER12 *, XLOPER12 *); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, a[1].val.num, &a[2], &a[3]); }
static XLOPER12 *invoke_frozen_rocket(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], &a[2], a[3].val.num, a[4].val.num); }
static XLOPER12 *invoke_three_scalars(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, a[1].val.num, a[2].val.num); }
static XLOPER12 *invoke_mach_branch(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, a[1].val.num, a[2].val.num); }
static XLOPER12 *invoke_shock(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(double, double); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(a[0].val.num, a[1].val.num); }
static XLOPER12 *invoke_shifting_rocket(FARPROC p, XLOPER12 *a) { XLOPER12 *(WINAPI *fn)(XLOPER12 *, XLOPER12 *, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *); (void)memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(&a[0], &a[1], a[2].val.num, a[3].val.num, a[4].val.num, &a[5], &a[6], &a[7]); }
static const struct { const char *name; const char *layout; Invoke invoke; } replay_rows[] = {
    {"equilibrium_work_len", "CC", invoke_counts},
    {"mixture_cp_r", "TLN", invoke_thermo_scalar},
    {"mixture_h_r", "TLN", invoke_thermo_scalar},
    {"mixture_s_r", "TLNN", invoke_thermo_two_scalars},
    {"temperature_from_enthalpy", "TLN", invoke_thermo_scalar},
    {"temperature_from_entropy", "TLNN", invoke_thermo_two_scalars},
    {"equilibrium_tp", "SNNOZE", invoke_equilibrium_state},
    {"equilibrium_hp", "SNNOZE", invoke_equilibrium_state},
    {"equilibrium_sp", "SNNOZE", invoke_equilibrium_state},
    {"solve_dense", "CLE", invoke_linear_solve},
    {"mixture_u_r", "TLN", invoke_thermo_scalar},
    {"flame_temperature_hp", "TLNE", invoke_flame},
    {"flame_temperature_uv", "TLNE", invoke_flame},
    {"explosion_pressure_ratio", "LNLN", invoke_pressure},
    {"flame_temperature_hp_loss", "TLNLN", invoke_flame_loss},
    {"preheat_temperature_hp", "TLLN", invoke_thermo_two_slices},
    {"cj_detonation", "NN", invoke_detonation},
    {"element_totals", "FLY", invoke_totals},
    {"stoichiometric_ratio", "LLE", invoke_three_slices},
    {"equivalence_ratio", "LLLN", invoke_ratio},
    {"reaction_h_r", "TLN", invoke_thermo_scalar},
    {"reaction_ln_kp", "TLN", invoke_thermo_scalar},
    {"reaction_s_r", "TLN", invoke_thermo_scalar},
    {"reaction_cp_r", "TLN", invoke_thermo_scalar},
    {"reaction_ln_kc", "TLNN", invoke_thermo_two_scalars},
    {"arrhenius_rate", "NNNN", invoke_four_scalars},
    {"reverse_rate_constant", "NN", invoke_two_scalars},
    {"rate_of_progress", "NNLE", invoke_progress},
    {"frozen_gamma", "TLN", invoke_thermo_scalar},
    {"frozen_sound_speed", "TLLN", invoke_thermo_two_slices},
    {"rocket_frozen", "TLLNN", invoke_frozen_rocket},
    {"characteristic_velocity", "NNN", invoke_three_scalars},
    {"thrust_coefficient", "NNNN", invoke_four_scalars},
    {"exhaust_velocity", "NNNN", invoke_four_scalars},
    {"area_ratio_from_mach", "NN", invoke_two_scalars},
    {"pressure_ratio_from_mach", "NN", invoke_two_scalars},
    {"mach_from_area_ratio", "NNN", invoke_mach_branch},
    {"normal_shock", "NN", invoke_shock},
    {"mach_from_shock_pressure_ratio", "NN", invoke_two_scalars},
    {"rocket_shifting", "SLNNNOZE", invoke_shifting_rocket},
};
static int hex_list(char *text, double *out, size_t *count) {
    *count = 0; if (strcmp(text, "-") == 0) { return 1; }
    char *ctx = NULL;
    for (const char *token = strtok_s(text, ",", &ctx); token != NULL; token = strtok_s(NULL, ",", &ctx)) {
        char *end = NULL; uint64_t bits = strtoull(token, &end, 16);
        if (strlen(token) != 16 || end == NULL || *end != '\0' || *count == REPLAY_CAP) { return 0; }
        (void)memcpy(out + *count, &bits, sizeof bits); ++*count;
    } return *count != 0;
}
static int take_count(size_t *at, size_t count, size_t *n) {
    if (*at >= count) { return 0; } double x = replay_numbers[(*at)++];
    if (!(x >= 0 && x <= REPLAY_CAP) || x != (double)(size_t)x) { return 0; } *n = (size_t)x; return 1;
}
static int decode_system(size_t *at, size_t count, XLOPER12 *out) {
    size_t ns = 0; size_t nf = 0; size_t nb = 0;
    if (!take_count(at, count, &ns) || ns > (count-*at)/17) { return 0; } size_t start = *at; *at += 17*ns;
    if (!take_count(at, count, &nf) || nf > count-*at) { return 0; } size_t f = *at; *at += nf;
    if (!take_count(at, count, &nb) || nb > count-*at || (ns+1)*(17+nb) > REPLAY_CAP) { return 0; }
    /* A short formula cannot be represented by a rectangular system range. */
    if (nf != ns*nb) { *out = range(packed, 0, 0); *at += nb; return 1; }
    size_t width = 17+nb;
    for (size_t j = 0; j < (ns+1)*width; ++j) { number(packed+j, 0); }
    for (size_t e = 0; e < nb; ++e) { number(packed+e, replay_numbers[*at+e]); }
    for (size_t s = 0; s < ns; ++s) {
        for (size_t j = 0; j < 17; ++j) { number(packed+(s+1)*width+j, replay_numbers[start+17*s+j]); }
        for (size_t e = 0; e < nb; ++e) { number(packed+(s+1)*width+17+e, replay_numbers[f+e*ns+s]); }
    } *at += nb; *out = range(packed, (int)(ns+1), (int)width); return 1;
}
static int decode_one(char k, size_t *at, size_t count, XLOPER12 *arg) {
    if (k == 'S') { return decode_system(at, count, arg); }
    size_t n = 1; size_t width = 1;
    if (k == 'E' || k == 'Y') { n = count-*at; }
    if (k == 'O') { n = 2; }
    if (strchr("TLFZ", k) != NULL && !take_count(at, count, &n)) { return 0; }
    if (k == 'T') { width = 17; n *= width; }
    if (n > count-*at) { return 0; }
    for (size_t j = 0; j < n; ++j) { number(replay_cells+*at+j, replay_numbers[*at+j]); }
    if (k == 'N' || k == 'C') { number(arg, replay_numbers[*at]); }
    else { *arg = range(replay_cells+*at, (int)(n/width), (int)width); }
    *at += n; return 1;
}
static int decode(const char *layout, size_t count, XLOPER12 *args) {
    size_t at = 0; for (size_t i = 0; layout[i] != '\0'; ++i) { if (!decode_one(layout[i], &at, count, args+i)) { return 0; } } return at == count;
}
static int compare_result(const XLOPER12 *got, int status, char *expected_text) {
    if (status != 0) { return got->xltype == xltypeErr && got->val.err == (status == 1 || status == 3 ? xlerrNum : xlerrValue); }
    size_t n = 0; if (!hex_list(expected_text, replay_numbers, &n)) { return 0; }
    size_t actual = got->xltype == xltypeMulti ? (size_t)got->val.array.rows*(size_t)got->val.array.columns : 1;
    if (n != actual || (got->xltype != xltypeNum && got->xltype != xltypeMulti)) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *v = got->xltype == xltypeNum ? got : got->val.array.lparray+i;
        uint64_t bits = 0; uint64_t want = 0; (void)memcpy(&bits, &v->val.num, sizeof bits); (void)memcpy(&want, replay_numbers+i, sizeof want);
        if (v->xltype != xltypeNum || bits != want) { return 0; }
    } return 1;
}
static int replay_line(HMODULE dll, char **fields, unsigned *skipped, unsigned *seen) {
    if (strcmp(fields[1], "f64") != 0) { return 1; }
    for (size_t i = 0; i < sizeof replay_rows/sizeof replay_rows[0]; ++i) {
        if (strcmp(fields[2], replay_rows[i].name) != 0) { continue; }
        char export_name[128]; (void)snprintf(export_name, sizeof export_name, "xll_%s", fields[2]); FARPROC p = GetProcAddress(dll, export_name);
        if (p == NULL) { return 0; }
        size_t n = 0; XLOPER12 args[8] = {0};
        if (!hex_list(fields[4], replay_numbers, &n) || !decode(replay_rows[i].layout, n, args)) { return 0; }
        int status = (int)strtol(fields[6], NULL, 10); const XLOPER12 *got = replay_rows[i].invoke(p, args);
        if (status == 0) { ++seen[i]; } return compare_result(got, status, fields[5]);
    } ++*skipped; return 1;
}
static void difference(unsigned count, char **fields, size_t n) {
    (void)printf("replay difference row %u: %s %s\n", count, n > 2 ? fields[2] : "?", n > 3 ? fields[3] : "?");
}
static int replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "rb"); if (file == NULL) { (void)printf("missing results file %s\n", path); return 1; }
    static char line[2000000]; unsigned count = 0; unsigned skipped = 0; unsigned replayed = 0; unsigned differences = 0; unsigned seen[40] = {0}; unsigned end = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line+4, NULL, 10); continue; }
        char *fields[8]; char *ctx = NULL; size_t n = 0;
        for (char *p = strtok_s(line, "\t\r\n", &ctx); p != NULL && n < 8; p = strtok_s(NULL, "\t\r\n", &ctx)) { fields[n++] = p; }
        ++count; if (n == 8 && strcmp(fields[1], "f64") == 0) { ++replayed; }
        if (n != 8 || strcmp(fields[0], "R") != 0 || !replay_line(dll, fields, &skipped, seen)) { if (differences++ < 10) { difference(count, fields, n); } }
    }
    int bad = ferror(file); (void)fclose(file);
    for (size_t i = 0; i < sizeof replay_rows/sizeof replay_rows[0]; ++i) { if (seen[i] == 0) { (void)printf("no valid replay rm_combustion_%s\n", replay_rows[i].name); ++differences; } }
    (void)printf("XLL replay: %u f64 rows, %u total lines, %u unregistered, %u differences\n", replayed, count, skipped, differences);
    return bad || end != count || count == 0 || differences != 0;
}
#endif
