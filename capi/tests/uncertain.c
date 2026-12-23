/* Given the uncertain header and a second header with the same guarded types, when they are
 * compiled together (C99 or C++), then they do not clash; the layout, a plain call and an
 * uncertain call behave as documented. */
#include "ricemath_combustion_uncertain.h"
#include "second_measured.h"
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#define CHECK(c) do { if (!(c)) { fprintf(stderr, "FAILED line %d: %s\n", __LINE__, #c); return 1; } } while (0)

int main(void) {
    rm_measured_out out;
    rm_measured_out marker = { 7.0, 8.0, 9 };
    rm_measured_out_f32 out32;
    double plain = 0.0;
    int32_t status;

    CHECK(sizeof(rm_measured) == 2 * sizeof(double));
    CHECK(offsetof(rm_measured, std_dev) == sizeof(double));
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);

    /* The plain call and the uncertain call, side by side. */
    status = rm_combustion_arrhenius_rate(1.0e10, 0.5, 8000.0, 1000.0, &plain, NULL);
    CHECK(status == 0);
    {
        rm_measured a = { 1.0e10, 0.0 }, b = { 0.5, 0.0 }, e = { 8000.0, 0.0 }, t = { 1000.0, 5.0 };
        status = rm_combustion_arrhenius_rate_u(a, b, e, t, &out, NULL);
    }
    CHECK(status == 0);
    CHECK(memcmp(&out.value, &plain, sizeof plain) == 0);
    CHECK(out.std_dev > 0.0 && out.note == 0);
    CHECK(strlen(rm_combustion_note_text(0)) > 0);

    /* A bad std_dev is an error that names the input; the output does not change. */
    {
        rm_measured kf = { 2.0, 0.0 }, ln_kc = { 1.0, -1.0 };
        RmCombustionErrorDetail d;
        out = marker;
        status = rm_combustion_reverse_rate_constant_u(kf, ln_kc, &out, &d);
        CHECK(status == RM_COMBUSTION_BAD_STD_DEV + 256 * 2);
        CHECK(strcmp(d.field, "ln_kc") == 0);
        CHECK(out.value == 7.0 && out.std_dev == 8.0 && out.note == 9);
    }

    /* near_limit: the status is 0 and the note names the input (position 2). */
    {
        rm_measured g = { 1.4, 0.0 }, m = { 1.05, 0.1 };
        RmCombustionShockU s;
        status = rm_combustion_normal_shock_u(g, m, &s, NULL);
        CHECK(status == 0);
        CHECK(s.p_ratio.note == RM_COMBUSTION_NOTE_NEAR_LIMIT + 256 * 2);
    }

    /* The lower-level form with a correlation matrix and the gradient. */
    {
        double x[2] = { 2.0, 1.0 }, sd[2] = { 0.1, 0.1 }, corr[4] = { 1.0, 0.5, 0.5, 1.0 };
        double v, s, g[2];
        int32_t note;
        status = rm_combustion_reverse_rate_constant_propagate(x, sd, corr, &v, &s, &note, g, NULL);
        CHECK(status == 0 && note == 0 && s > 0.0 && g[0] != 0.0);
        status = rm_combustion_reverse_rate_constant_propagate(x, sd, NULL, &v, &s, &note, NULL, NULL);
        CHECK(status == 0);
    }

    /* The f32 form. */
    {
        rm_measured_f32 a = { 1.0e10f, 0.0f }, b = { 0.5f, 0.0f }, e = { 8000.0f, 0.0f }, t = { 1000.0f, 5.0f };
        status = rm_combustion_arrhenius_rate_f32_u(a, b, e, t, &out32, NULL);
        CHECK(status == 0 && out32.std_dev > 0.0f);
    }
    return 0;
}
