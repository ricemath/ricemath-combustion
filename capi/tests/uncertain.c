/* Given the uncertain header and a second header with the same guarded types, when they are
 * compiled together (C99 or C++), then they do not clash; the layout, a plain call and an
 * uncertain call behave as documented. */
#include "ricemath_combustion_uncertain.h"
#include "second_measured.h"
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#define CHECK(c) do { if (!(c)) { fprintf(stderr, "FAILED line %d: %s\n", __LINE__, #c); return 1; } } while (0)

static int check_layout(void) {
    CHECK(sizeof(rm_measured) == 2 * sizeof(double));
    CHECK(offsetof(rm_measured, std_dev) == sizeof(double));
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
    return 0;
}

/* The plain call and the uncertain call, side by side. */
static int check_side_by_side(void) {
    rm_measured_out out;
    double plain = 0.0;
    int32_t status = rm_combustion_arrhenius_rate(1.0e10, 0.5, 8000.0, 1000.0, &plain, NULL);
    rm_measured a = { 1.0e10, 0.0 };
    rm_measured b = { 0.5, 0.0 };
    rm_measured e = { 8000.0, 0.0 };
    rm_measured t = { 1000.0, 5.0 };
    CHECK(status == 0);
    status = rm_combustion_arrhenius_rate_u(a, b, e, t, &out, NULL);
    CHECK(status == 0);
    CHECK(out.value == plain);
    CHECK(out.std_dev > 0.0 && out.note == 0);
    CHECK(strlen(rm_combustion_note_text(0)) > 0);
    return 0;
}

/* A bad std_dev is an error that names the input; the output does not change. */
static int check_bad_std_dev(void) {
    rm_measured_out out = { 7.0, 8.0, 9 };
    rm_measured kf = { 2.0, 0.0 };
    rm_measured ln_kc = { 1.0, -1.0 };
    RmCombustionErrorDetail d;
    int32_t status = rm_combustion_reverse_rate_constant_u(kf, ln_kc, &out, &d);
    CHECK(status == RM_COMBUSTION_BAD_STD_DEV + 256 * 2);
    CHECK(strcmp(d.field, "ln_kc") == 0);
    CHECK(out.value == 7.0 && out.std_dev == 8.0 && out.note == 9);
    return 0;
}

/* near_limit: the status is 0 and the note names the input (position 2). */
static int check_near_limit(void) {
    rm_measured g = { 1.4, 0.0 };
    rm_measured m = { 1.05, 0.1 };
    RmCombustionShockU s;
    int32_t status = rm_combustion_normal_shock_u(g, m, &s, NULL);
    CHECK(status == 0);
    CHECK(s.p_ratio.note == RM_COMBUSTION_NOTE_NEAR_LIMIT + 256 * 2);
    return 0;
}

/* The lower-level form with a correlation matrix and the gradient. */
static int check_propagate(void) {
    const double x[2] = { 2.0, 1.0 };
    const double sd[2] = { 0.1, 0.1 };
    const double corr[4] = { 1.0, 0.5, 0.5, 1.0 };
    double v = 0.0;
    double s = 0.0;
    double g[2] = { 0.0, 0.0 };
    int32_t note = 0;
    int32_t status = rm_combustion_reverse_rate_constant_propagate(x, sd, corr, &v, &s, &note, g, NULL);
    CHECK(status == 0 && note == 0 && s > 0.0 && g[0] != 0.0);
    status = rm_combustion_reverse_rate_constant_propagate(x, sd, NULL, &v, &s, &note, NULL, NULL);
    CHECK(status == 0);
    return 0;
}

/* The f32 form. */
static int check_f32(void) {
    rm_measured_out_f32 out32;
    rm_measured_f32 a = { 1.0e10f, 0.0f };
    rm_measured_f32 b = { 0.5f, 0.0f };
    rm_measured_f32 e = { 8000.0f, 0.0f };
    rm_measured_f32 t = { 1000.0f, 5.0f };
    int32_t status = rm_combustion_arrhenius_rate_f32_u(a, b, e, t, &out32, NULL);
    CHECK(status == 0 && out32.std_dev > 0.0f);
    return 0;
}

/* Troe and SRI: the value equals the plain call; a correlated pair changes the std_dev; m near 0
 * gives a near_limit note (kind 1, input position 3); has_t2 = 0 ignores t2. */
static int check_falloff(void) {
    rm_measured_out out, out2;
    double plain = 0.0, v[8] = { 1.5e3, 2.0e6, 40.0, 1000.0, 0.6, 100.0, 2000.0, 0.0 };
    double sd[8] = { 0.0, 0.0, 2.0, 5.0, 0.0, 0.0, 0.0, 0.0 };
    double corr[64], ov, os, g[8];
    int32_t note = 0;
    int i;
    rm_measured_out_f32 outf;
    rm_measured_f32 f1 = { 1.5e3f, 0.0f }, f2 = { 2.0e6f, 0.0f }, f3 = { 40.0f, 2.0f }, f4 = { 1000.0f, 0.0f };
    rm_measured_f32 f5 = { 0.54f, 0.0f }, f6 = { 201.0f, 0.0f }, f7 = { 1024.0f, 0.0f }, f8 = { 1.0f, 0.0f }, f9 = { 0.0f, 0.0f };
    rm_measured k0 = { 1.5e3, 0.0 }, kinf = { 2.0e6, 0.0 }, m = { 40.0, 2.0 }, t = { 1000.0, 5.0 };
    rm_measured a = { 0.6, 0.0 }, t3 = { 100.0, 0.0 }, t1 = { 2000.0, 0.0 }, t2 = { 7.0, 0.0 };
    rm_measured sa = { 0.54, 0.0 }, sb = { 201.0, 0.0 }, sc = { 1024.0, 0.0 }, sd_ = { 1.0, 0.0 }, se = { 0.0, 0.0 };
    CHECK(rm_combustion_falloff_rate_troe(1.5e3, 2.0e6, 40.0, 1000.0, 0.6, 100.0, 2000.0, 0.0, 0, &plain, NULL) == 0);
    CHECK(rm_combustion_falloff_rate_troe_u(k0, kinf, m, t, a, t3, t1, t2, 0, &out, NULL) == 0);
    CHECK(out.value == plain && out.std_dev > 0.0 && out.note == 0);
    for (i = 0; i < 64; i++) corr[i] = (i % 9 == 0) ? 1.0 : 0.0;
    CHECK(rm_combustion_falloff_rate_troe_propagate(v, sd, corr, 0, &ov, &os, &note, g, NULL) == 0);
    CHECK(ov == plain && os == out.std_dev && g[2] != 0.0);
    corr[2 * 8 + 3] = corr[3 * 8 + 2] = 0.9;
    CHECK(rm_combustion_falloff_rate_troe_propagate(v, sd, corr, 0, &ov, &os, &note, NULL, NULL) == 0);
    CHECK(os != out.std_dev);
    m.value = 1.0;
    CHECK(rm_combustion_falloff_rate_troe_u(k0, kinf, m, t, a, t3, t1, t2, 1, &out2, NULL) == 0);
    CHECK(out2.note == 1 + 256 * 3);
    CHECK(rm_combustion_falloff_rate_sri(1.5e3, 2.0e6, 40.0, 1000.0, 0.54, 201.0, 1024.0, 1.0, 0.0, &plain, NULL) == 0);
    m.value = 40.0;
    CHECK(rm_combustion_falloff_rate_sri_u(k0, kinf, m, t, sa, sb, sc, sd_, se, &out, NULL) == 0);
    CHECK(out.value == plain && out.std_dev > 0.0);
    CHECK(rm_combustion_falloff_rate_sri_f32_u(f1, f2, f3, f4, f5, f6, f7, f8, f9, &outf, NULL) == 0);
    CHECK(outf.std_dev > 0.0f);
    return 0;
}

int main(void) {
    if (check_layout() != 0 || check_side_by_side() != 0 || check_bad_std_dev() != 0) {
        return 1;
    }
    if (check_near_limit() != 0 || check_propagate() != 0 || check_f32() != 0 || check_falloff() != 0) {
        return 1;
    }
    return 0;
}
