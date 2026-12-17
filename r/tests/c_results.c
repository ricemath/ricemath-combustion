/* Prints the C results for the functions that have no fixture rows: name, then the values.
 * test-functions.R calls the R functions with the same inputs. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include "ricemath_combustion.h"

typedef struct { double cp; double h; double s; } Species;

static double eval(void *ctx, int32_t kind, double t) {
    const Species *x = (const Species *)ctx;
    double cp = x->cp, h = x->cp + x->h / t, s = x->cp * log(t) + x->s;
    return kind == 0 ? cp : kind == 1 ? h : kind == 2 ? s : h - s;
}

static void must_at(int32_t code, int line) {
    if (code != 0) { fprintf(stderr, "c_results: line %d: code %d\n", line, (int)code); exit(EXIT_FAILURE); }
}

#define must(x) must_at((x), __LINE__)
static void one(const char *name, double value) { printf("%s %.17g\n", name, value); }

int main(void) {
    Species data[] = {{3.5, -1000.0, 2.0}, {4.5, -30000.0, 1.0}};
    RmCombustionThermo th[] = {{&data[0], 200.0, 6000.0, eval}, {&data[1], 200.0, 6000.0, eval}};
    const double reactants[] = {1.0, 0.0}, products[] = {0.0, 1.0};
    const double nu[] = {-1.0, 1.0}, conc[] = {2.0, 0.5};
    RmCombustionErrorDetail d = {0};
    RmCombustionDetonation cj = {0};
    RmCombustionShock shock = {0};
    double v = 0.0;
    must(rm_combustion_flame_temperature_hp_loss(th, 2, reactants, 2, 300.0, products, 2, 20000.0, &v, &d));
    one("flame_temperature_hp_loss", v);
    must(rm_combustion_preheat_temperature_hp(th, 2, reactants, 2, products, 2, 4000.0, &v, &d));
    one("preheat_temperature_hp", v);
    must(rm_combustion_reaction_s_r(th, 2, nu, 2, 1000.0, &v, &d));
    one("reaction_s_r", v);
    must(rm_combustion_reaction_cp_r(th, 2, nu, 2, 1000.0, &v, &d));
    one("reaction_cp_r", v);
    must(rm_combustion_reaction_ln_kc(th, 2, nu, 2, 1000.0, 100000.0, &v, &d));
    one("reaction_ln_kc", v);
    must(rm_combustion_arrhenius_rate(1.0e6, 0.5, 1000.0, 800.0, &v, &d));
    one("arrhenius_rate", v);
    must(rm_combustion_reverse_rate_constant(10.0, 2.0, &v, &d));
    one("reverse_rate_constant", v);
    must(rm_combustion_rate_of_progress(3.0, 0.25, conc, 2, nu, 2, &v, &d));
    one("rate_of_progress", v);
    must(rm_combustion_mach_from_shock_pressure_ratio(1.4, 4.5, &v, &d));
    one("mach_from_shock_pressure_ratio", v);
    must(rm_combustion_falloff_rate_lindemann(2.0, 5.0, 3.0, &v, &d));
    one("falloff_rate_lindemann", v);
    must(rm_combustion_falloff_rate_troe(2.0, 5.0, 3.0, 1000.0, 0.6, 100.0, 1500.0, 5000.0, 1, &v, &d));
    one("falloff_rate_troe", v);
    must(rm_combustion_falloff_rate_sri(2.0, 5.0, 3.0, 1000.0, 0.5, 100.0, 1500.0, 1.0, 0.0, &v, &d));
    one("falloff_rate_sri", v);
    must(rm_combustion_cj_detonation(1.4, 10.0, &cj, &d));
    printf("cj_detonation %.17g %.17g %.17g %.17g\n", cj.mach, cj.p_ratio, cj.rho_ratio, cj.t_ratio);
    must(rm_combustion_normal_shock(1.4, 2.0, &shock, &d));
    printf("normal_shock %.17g %.17g %.17g %.17g %.17g\n", shock.mach, shock.p_ratio, shock.rho_ratio,
           shock.t_ratio, shock.p0_ratio);
    return EXIT_SUCCESS;
}
