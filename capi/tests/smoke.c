/* C99 smoke test of the static library: layouts, values, full error codes, detail struct. */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include "ricemath_combustion.h"

static int g_checks;
static int g_failed;

/* One check: a failed check prints one line that names it and sets the exit code. */
static void check(int condition, const char *name, int line)
{
    g_checks++;
    if (!condition) {
        g_failed = 1;
        printf("FAIL line %d: %s\n", line, name);
    }
}
#define CK(cond) check((cond), #cond, __LINE__)

#define CAT_(a, b) a##b
#define CAT(a, b) CAT_(a, b)
#define FN(name, S) CAT(rm_combustion_, CAT(name, S))
#define TY(name, S) CAT(name, S)

/* The full code, the copy in detail, field, reason and set flags of one error. */
#define ERR(want, text_field, text_reason, flags) \
    CK(c == (want) && d.code == c && strcmp(d.field, text_field) == 0 && \
       strcmp(d.reason, text_reason) == 0 && d.set == (uint32_t)(flags))
/* A null out pointer: the null pointer kind at the argument position, field out. */
#define NULLOUT(pos, ...) \
    (memset(&d, 0, sizeof d), c = (__VA_ARGS__), \
     ERR(256 * (pos) + RM_COMBUSTION_NULL_POINTER, "out", "the pointer is null", 0))
#define SIZE_OFF(type, member, off) CK(offsetof(type, member) == (size_t)(off))

/* Checks of one float type; S is empty for double and _f32 for float. */
#define SUITE(T, S) \
static T CAT(eval, S)(void *ctx, int32_t kind, T t) \
{ \
    (void)ctx; \
    (void)t; \
    return (T)(kind == 0 ? 3 : (kind == 1 ? 2 : (kind == 2 ? 4 : -2))); \
} \
static void CAT(layouts, S)(void) \
{ \
    const size_t sz = sizeof(T); \
    const size_t ptr = sizeof(void *); \
    /* layouts */ \
    CK(sizeof(TY(RmCombustionEquilibrium, S)) == 2 * sz + sz); \
    CK(sizeof(TY(RmCombustionDetonation, S)) == 4 * sz); \
    CK(sizeof(TY(RmCombustionRocket, S)) == 9 * sz); \
    CK(sizeof(TY(RmCombustionShock, S)) == 5 * sz); \
    CK(sizeof(TY(RmCombustionOptions, S)) == 2 * sz); \
    CK(sizeof(TY(RmCombustionSystem, S)) == 6 * ptr); \
    SIZE_OFF(TY(RmCombustionThermo, S), t_low, ptr); \
    SIZE_OFF(TY(RmCombustionThermo, S), t_high, ptr + sz); \
    SIZE_OFF(TY(RmCombustionThermo, S), eval, ptr + (2 * sz <= ptr ? ptr : 2 * sz)); \
    SIZE_OFF(TY(RmCombustionSystem, S), thermo_len, ptr); \
    SIZE_OFF(TY(RmCombustionSystem, S), formula, 2 * ptr); \
    SIZE_OFF(TY(RmCombustionSystem, S), b_len, 5 * ptr); \
    SIZE_OFF(TY(RmCombustionOptions, S), max_iter, sz); \
    SIZE_OFF(TY(RmCombustionEquilibrium, S), n_total, sz); \
    SIZE_OFF(TY(RmCombustionEquilibrium, S), iterations, 2 * sz); \
    SIZE_OFF(TY(RmCombustionDetonation, S), t_ratio, 3 * sz); \
    SIZE_OFF(TY(RmCombustionRocket, S), t_throat, sz); \
    SIZE_OFF(TY(RmCombustionRocket, S), t_exit, 3 * sz); \
    SIZE_OFF(TY(RmCombustionRocket, S), cf, 7 * sz); \
    SIZE_OFF(TY(RmCombustionRocket, S), isp_vacuum, 8 * sz); \
    SIZE_OFF(TY(RmCombustionShock, S), p_ratio, sz); \
    SIZE_OFF(TY(RmCombustionShock, S), p0_ratio, 4 * sz); \
} \
static void CAT(values, S)(void) \
{ \
    TY(RmCombustionThermo, S) th[1] = {{0, (T)100, (T)1000, CAT(eval, S)}}; \
    const T n[1] = {(T)1}; \
    T b[2] = {(T)1, (T)1}; \
    T sol[2] = {(T)2, (T)8}; \
    T mat[4] = {(T)2, (T)0, (T)0, (T)4}; \
    T out = (T)-1; \
    size_t len = 7; \
    int32_t c; \
    RmCombustionErrorDetail d; \
    TY(RmCombustionDetonation, S) det; \
    TY(RmCombustionShock, S) sh; \
    /* exact values */ \
    c = FN(mixture_cp_r, S)(th, 1, n, 1, (T)400, &out, &d); \
    CK(c == 0 && out == (T)3 && d.code == 0 && d.set == 0); \
    c = FN(mixture_h_r, S)(th, 1, n, 1, (T)400, &out, &d); \
    CK(c == 0 && out == (T)800); \
    c = FN(mixture_u_r, S)(th, 1, n, 1, (T)400, &out, &d); \
    CK(c == 0 && out == (T)400); \
    c = FN(mixture_s_r, S)(th, 1, n, 1, (T)400, (T)1, &out, &d); \
    CK(c == 0 && out == (T)4); \
    c = FN(frozen_gamma, S)(th, 1, n, 1, (T)400, &out, &d); \
    CK(c == 0 && out == (T)1.5); \
    c = FN(solve_dense, S)(2, mat, 4, sol, 2, &d); \
    CK(c == 0 && sol[0] == (T)1 && sol[1] == (T)2 && mat[0] == (T)2 && mat[3] == (T)4); \
    c = FN(element_totals, S)(mat, 4, sol, 2, b, 2, &d); \
    CK(c == 0 && b[0] == (T)2 && b[1] == (T)8); \
    c = FN(arrhenius_rate, S)((T)1, (T)0, (T)0, (T)500, &out, &d); \
    CK(c == 0 && out == (T)1); \
    c = FN(reverse_rate_constant, S)((T)4, (T)0, &out, &d); \
    CK(c == 0 && out == (T)4); \
    c = FN(falloff_rate_lindemann, S)((T)1, (T)1, (T)1, &out, &d); \
    CK(c == 0 && out == (T)0.5); \
    c = FN(falloff_rate_troe, S)((T)1, (T)1, (T)1, (T)1000, (T)0.6, (T)100, (T)2000, (T)0, 0, &out, &d); \
    CK(c == 0 && out > (T)0 && out < (T)0.5); \
    c = FN(falloff_rate_troe, S)((T)1, (T)1, (T)1, (T)1000, (T)0.6, (T)100, (T)2000, (T)0, 2, &out, &d); \
    CK(c != 0); \
    c = FN(falloff_rate_sri, S)((T)1, (T)1, (T)1, (T)1000, (T)0.5, (T)100, (T)1000, (T)1, (T)0, &out, &d); \
    CK(c == 0 && out > (T)0); \
    c = FN(area_ratio_from_mach, S)((T)3, (T)1, &out, &d); \
    CK(c == 0 && out == (T)1); \
    c = FN(pressure_ratio_from_mach, S)((T)1.5, (T)2, &out, &d); \
    /* The exact ratio is 1/8; log1p and exp can round. Allow four eps relative. */ \
    CK(c == 0 && fabs((double)out - 0.125) <= \
       4.0 * (sizeof(T) == sizeof(float) ? 0x1p-23 : 0x1p-52) * 0.125); \
    c = FN(normal_shock, S)((T)3, (T)1, &sh, &d); \
    CK(c == 0 && sh.mach == (T)1 && sh.p_ratio == (T)1 && sh.rho_ratio == (T)1 && sh.t_ratio == (T)1 && \
       sh.p0_ratio == (T)1); \
    c = FN(equilibrium_work_len, S)(2, 3, &len, &d); \
    CK(c == 0 && len > 0 && len != 7); \
    c = FN(cj_detonation, S)((T)1.4, (T)10, &det, &d); \
    CK(c == 0 && det.mach > (T)1 && det.p_ratio > (T)1); \
    c = FN(characteristic_velocity, S)((T)1.4, (T)287, (T)3000, &out, &d); \
    CK(c == 0 && out > (T)1000); \
} \
static void CAT(errors, S)(void) \
{ \
    TY(RmCombustionThermo, S) th[1] = {{0, (T)100, (T)1000, CAT(eval, S)}}; \
    T n[1] = {(T)1}; \
    const T nu[1] = {(T)-1}; \
    T f[2] = {(T)1, (T)1}; \
    T b[2] = {(T)1, (T)1}; \
    T work[8] = {(T)0}; \
    T sol[2] = {(T)2, (T)8}; \
    T mat[4] = {(T)2, (T)0, (T)0, (T)4}; \
    T out = (T)-1; \
    size_t len = 7; \
    int32_t c; \
    RmCombustionErrorDetail d; \
    TY(RmCombustionSystem, S) sys = {th, 1, f, 2, b, 2}; \
    TY(RmCombustionOptions, S) opt = {(T)1e-6, 50}; \
    TY(RmCombustionEquilibrium, S) eq; \
    /* one error of each module with its full code, field, reason and set */ \
    out = (T)-1; \
    c = FN(mixture_cp_r, S)(th, 1, n, 1, (T)0, &out, &d); \
    ERR(1281, "t", "must be finite and greater than 0", 0); \
    CK(out == (T)-1); \
    c = FN(mixture_cp_r, S)(th, 1, n, 1, (T)0, &out, 0); \
    CK(c == 1281); \
    c = FN(mixture_cp_r, S)(th, 1, n, 0, (T)400, &out, &d); \
    ERR(769, "n", "must have one value for each species", 0); \
    c = FN(equilibrium_work_len, S)((size_t)-1, 3, &len, &d); \
    ERR(257, "elements", "workspace dimensions overflow", 0); \
    CK(len != (size_t)-1); \
    c = FN(equilibrium_tp, S)(sys, (T)1000, (T)0, opt, n, 1, work, 8, &eq, &d); \
    ERR(769, "p_ratio", "must be finite and greater than 0", 0); \
    c = FN(solve_dense, S)(2, mat, 4, sol, 0, &d); \
    CK(c != 0 && d.code == c && strcmp(d.field, "b") == 0); \
    mat[0] = (T)0; \
    mat[3] = (T)0; \
    c = FN(solve_dense, S)(2, mat, 4, sol, 2, &d); \
    ERR(RM_COMBUSTION_SINGULAR, "", "the linear system is singular", 0); \
    c = FN(reaction_cp_r, S)(th, 1, nu, 1, (T)0, &out, &d); \
    ERR(1281, "t", "must be finite and greater than 0", 0); \
    c = FN(characteristic_velocity, S)((T)0, (T)287, (T)3000, &out, &d); \
    CK(c != 0 && d.code == c && d.field[0] != 0 && d.reason[0] != 0); \
} \
static void CAT(nulls, S)(void) \
{ \
    TY(RmCombustionThermo, S) th[1] = {{0, (T)100, (T)1000, CAT(eval, S)}}; \
    T n[1] = {(T)1}; \
    const T nu[1] = {(T)-1}; \
    T f[2] = {(T)1, (T)1}; \
    T b[2] = {(T)1, (T)1}; \
    T work[8] = {(T)0}; \
    int32_t c; \
    RmCombustionErrorDetail d; \
    TY(RmCombustionSystem, S) sys = {th, 1, f, 2, b, 2}; \
    TY(RmCombustionOptions, S) opt = {(T)1e-6, 50}; \
    NULLOUT(3, FN(equilibrium_work_len, S)(2, 3, 0, &d)); \
    NULLOUT(6, FN(mixture_cp_r, S)(th, 1, n, 1, (T)400, 0, &d)); \
    NULLOUT(6, FN(mixture_h_r, S)(th, 1, n, 1, (T)400, 0, &d)); \
    NULLOUT(7, FN(mixture_s_r, S)(th, 1, n, 1, (T)400, (T)1, 0, &d)); \
    NULLOUT(6, FN(temperature_from_enthalpy, S)(th, 1, n, 1, (T)1, 0, &d)); \
    NULLOUT(7, FN(temperature_from_entropy, S)(th, 1, n, 1, (T)1, (T)1, 0, &d)); \
    NULLOUT(9, FN(equilibrium_tp, S)(sys, (T)1000, (T)1, opt, n, 1, work, 8, 0, &d)); \
    NULLOUT(9, FN(equilibrium_hp, S)(sys, (T)1, (T)1, opt, n, 1, work, 8, 0, &d)); \
    NULLOUT(9, FN(equilibrium_sp, S)(sys, (T)1, (T)1, opt, n, 1, work, 8, 0, &d)); \
    NULLOUT(6, FN(mixture_u_r, S)(th, 1, n, 1, (T)400, 0, &d)); \
    NULLOUT(8, FN(flame_temperature_hp, S)(th, 1, n, 1, (T)300, n, 1, 0, &d)); \
    NULLOUT(8, FN(flame_temperature_uv, S)(th, 1, n, 1, (T)300, n, 1, 0, &d)); \
    NULLOUT(7, FN(explosion_pressure_ratio, S)(n, 1, (T)300, n, 1, (T)3000, 0, &d)); \
    NULLOUT(9, FN(flame_temperature_hp_loss, S)(th, 1, n, 1, (T)300, n, 1, (T)1, 0, &d)); \
    NULLOUT(8, FN(preheat_temperature_hp, S)(th, 1, n, 1, n, 1, (T)2000, 0, &d)); \
    NULLOUT(3, FN(cj_detonation, S)((T)1.4, (T)10, 0, &d)); \
    NULLOUT(7, FN(stoichiometric_ratio, S)(n, 1, n, 1, n, 1, 0, &d)); \
    NULLOUT(8, FN(equivalence_ratio, S)(n, 1, n, 1, n, 1, (T)1, 0, &d)); \
    NULLOUT(6, FN(reaction_h_r, S)(th, 1, nu, 1, (T)400, 0, &d)); \
} \
static void CAT(nulls_more, S)(void) \
{ \
    TY(RmCombustionThermo, S) th[1] = {{0, (T)100, (T)1000, CAT(eval, S)}}; \
    T n[1] = {(T)1}; \
    const T mm[1] = {(T)2}; \
    const T nu[1] = {(T)-1}; \
    T f[2] = {(T)1, (T)1}; \
    T b[2] = {(T)1, (T)1}; \
    T work[8] = {(T)0}; \
    int32_t c; \
    RmCombustionErrorDetail d; \
    TY(RmCombustionSystem, S) sys = {th, 1, f, 2, b, 2}; \
    TY(RmCombustionOptions, S) opt = {(T)1e-6, 50}; \
    NULLOUT(6, FN(reaction_ln_kp, S)(th, 1, nu, 1, (T)400, 0, &d)); \
    NULLOUT(6, FN(reaction_s_r, S)(th, 1, nu, 1, (T)400, 0, &d)); \
    NULLOUT(6, FN(reaction_cp_r, S)(th, 1, nu, 1, (T)400, 0, &d)); \
    NULLOUT(7, FN(reaction_ln_kc, S)(th, 1, nu, 1, (T)400, (T)1, 0, &d)); \
    NULLOUT(5, FN(arrhenius_rate, S)((T)3, (T)0, (T)0, (T)500, 0, &d)); \
    NULLOUT(3, FN(reverse_rate_constant, S)((T)4, (T)0, 0, &d)); \
    NULLOUT(7, FN(rate_of_progress, S)((T)1, (T)1, n, 1, nu, 1, 0, &d)); \
    NULLOUT(6, FN(frozen_gamma, S)(th, 1, n, 1, (T)400, 0, &d)); \
    NULLOUT(8, FN(frozen_sound_speed, S)(th, 1, n, 1, mm, 1, (T)400, 0, &d)); \
    NULLOUT(9, FN(rocket_frozen, S)(th, 1, n, 1, mm, 1, (T)3000, (T)50, 0, &d)); \
    NULLOUT(4, FN(characteristic_velocity, S)((T)1.4, (T)287, (T)3000, 0, &d)); \
    NULLOUT(5, FN(thrust_coefficient, S)((T)1.4, (T)0.01, (T)0, (T)10, 0, &d)); \
    NULLOUT(5, FN(exhaust_velocity, S)((T)1.4, (T)287, (T)3000, (T)0.01, 0, &d)); \
    NULLOUT(3, FN(area_ratio_from_mach, S)((T)1.4, (T)2, 0, &d)); \
    NULLOUT(3, FN(pressure_ratio_from_mach, S)((T)1.4, (T)2, 0, &d)); \
    NULLOUT(4, FN(mach_from_area_ratio, S)((T)1.4, (T)2, 1, 0, &d)); \
    NULLOUT(3, FN(normal_shock, S)((T)1.4, (T)2, 0, &d)); \
    NULLOUT(3, FN(mach_from_shock_pressure_ratio, S)((T)1.4, (T)2, 0, &d)); \
    NULLOUT(12, FN(rocket_shifting, S)(sys, mm, 1, (T)0, (T)1, (T)50, opt, n, 1, work, 8, 0, &d)); \
} \
static void CAT(pointers, S)(void) \
{ \
    TY(RmCombustionThermo, S) th[1] = {{0, (T)100, (T)1000, CAT(eval, S)}}; \
    T n[1] = {(T)1}; \
    T f[2] = {(T)1, (T)1}; \
    T b[2] = {(T)1, (T)1}; \
    T work[8] = {(T)0}; \
    const T sol[2] = {(T)2, (T)8}; \
    T mat[4] = {(T)2, (T)0, (T)0, (T)4}; \
    T out = (T)-1; \
    int32_t c; \
    RmCombustionErrorDetail d; \
    TY(RmCombustionSystem, S) sys = {th, 1, f, 2, b, 2}; \
    TY(RmCombustionOptions, S) opt = {(T)1e-6, 50}; \
    TY(RmCombustionEquilibrium, S) eq; \
    /* nested null pointer in the system and a null pointer at another position */ \
    sys.b = 0; \
    c = FN(equilibrium_tp, S)(sys, (T)1000, (T)1, opt, n, 1, work, 8, &eq, &d); \
    CK(c == 256 + RM_COMBUSTION_NULL_POINTER && strcmp(d.field, "system") == 0); \
    memset(&d, 0, sizeof d); \
    c = FN(solve_dense, S)(2, mat, 4, 0, 2, &d); \
    ERR(4 * 256 + RM_COMBUSTION_NULL_POINTER, "b", "the pointer is null", 0); \
    c = FN(element_totals, S)(mat, 4, sol, 2, 0, 2, &d); \
    ERR(5 * 256 + RM_COMBUSTION_NULL_POINTER, "b", "the pointer is null", 0); \
    /* a null detail pointer is allowed */ \
    c = FN(mixture_cp_r, S)(th, 1, n, 1, (T)400, &out, 0); \
    CK(c == 0 && out == (T)3); \
    c = FN(arrhenius_rate, S)((T)3, (T)0, (T)0, (T)500, 0, 0); \
    CK(c == 5 * 256 + RM_COMBUSTION_NULL_POINTER); \
}

SUITE(double, )
SUITE(float, _f32)

static void detail_layout(void)
{
    CK(sizeof(RmCombustionErrorDetail) == 208);
    SIZE_OFF(RmCombustionErrorDetail, code, 0);
    SIZE_OFF(RmCombustionErrorDetail, set, 4);
    SIZE_OFF(RmCombustionErrorDetail, expected, 8);
    SIZE_OFF(RmCombustionErrorDetail, found, 16);
    SIZE_OFF(RmCombustionErrorDetail, index, 24);
    SIZE_OFF(RmCombustionErrorDetail, expected_value, 32);
    SIZE_OFF(RmCombustionErrorDetail, found_value, 40);
    SIZE_OFF(RmCombustionErrorDetail, field, 48);
    SIZE_OFF(RmCombustionErrorDetail, reason, 80);
    CK(sizeof(((RmCombustionErrorDetail *)0)->field) == 32);
    CK(sizeof(((RmCombustionErrorDetail *)0)->reason) == 128);
    CK(sizeof(RmCombustionThermo) == 32 && sizeof(RmCombustionThermo_f32) == 24);
    CK(sizeof(RmCombustionEquilibrium) == 24 && sizeof(RmCombustionEquilibrium_f32) == 12);
    CK(sizeof(RmCombustionOptions) == 16 && sizeof(RmCombustionOptions_f32) == 8);
}

static void kinds(void)
{
    CK(RM_COMBUSTION_DETAIL_EXPECTED == 1 && RM_COMBUSTION_DETAIL_FOUND == 2);
    CK(RM_COMBUSTION_DETAIL_INDEX == 4 && RM_COMBUSTION_DETAIL_EXPECTED_VALUE == 8);
    CK(RM_COMBUSTION_DETAIL_FOUND_VALUE == 16);
    CK(rm_combustion_error_kind(0) == RM_COMBUSTION_OK);
    CK(rm_combustion_error_kind(513) == RM_COMBUSTION_INVALID_INPUT);
    CK(rm_combustion_error_kind(1281) == RM_COMBUSTION_INVALID_INPUT);
    CK(rm_combustion_error_kind(2310) == RM_COMBUSTION_NULL_POINTER);
    CK(strcmp(rm_combustion_error_kind_name(0), "ok") == 0);
    CK(strcmp(rm_combustion_error_kind_name(513), "invalid_input") == 0);
    CK(strcmp(rm_combustion_error_kind_name(2), "out_of_range") == 0);
    CK(strcmp(rm_combustion_error_kind_name(3), "no_solution") == 0);
    CK(strcmp(rm_combustion_error_kind_name(4), "no_convergence") == 0);
    CK(strcmp(rm_combustion_error_kind_name(5), "singular") == 0);
    CK(strcmp(rm_combustion_error_kind_name(6 + 256), "null_pointer") == 0);
    CK(strcmp(rm_combustion_error_kind_name(7), "panic") == 0);
    CK(strcmp(rm_combustion_error_kind_name(8), "unknown_error") == 0);
    CK(strcmp(rm_combustion_error_kind_name(255), "unknown") == 0);
    CK(rm_combustion_version() != NULL && strlen(rm_combustion_version()) > 0);
}

int main(void)
{
    detail_layout();
    layouts();
    layouts_f32();
    values();
    values_f32();
    errors();
    errors_f32();
    nulls();
    nulls_f32();
    nulls_more();
    nulls_more_f32();
    pointers();
    pointers_f32();
    kinds();
    printf("checks: %d\n", g_checks);
    return g_failed;
}
