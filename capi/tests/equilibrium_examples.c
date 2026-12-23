/* Given synthetic species, when the extended C API runs, then examples and errors hold. */
#include "ricemath_combustion.h"
#include <assert.h>
#include <float.h>
#include <math.h>
#include <stdio.h>

static double gas(void *ctx, int32_t kind, double t) {
    (void)ctx;
    if (kind < 2) { return 3.5; }
    return kind == 2 ? 3.5 * log(t) : 3.5 * (1 - log(t));
}

struct Phase { double g; unsigned calls; };

static double phase(void *ctx, int32_t kind, double t) {
    struct Phase *model = ctx;
    ++model->calls;
    double g = model->g;
    (void)t;
    if (kind < 2) { return 0; }
    return kind == 2 ? -g : g;
}

static void success(int32_t status) { assert(status == 0); }
static void rejected(int32_t status, int32_t expected) { assert(status % 256 == expected); }

int main(void) {
    const RmCombustionThermo sp = {NULL, 200, 6000, gas};
    const double formula = 1;
    const double total = 1;
    const double mass = .028;
    const RmCombustionSystem system = {&sp, 1, &formula, 1, &total, 1};
    const RmCombustionOptions options = {sqrt(DBL_EPSILON), 200};
    RmCombustionEquilibrium eq = {0};
    RmCombustionEquilibriumDerivatives derivatives = {0};
    RmCombustionErrorDetail detail = {0};
    double n[3] = {0};
    double work[68] = {0};
    double speed = 0;
    size_t len = 0;
    success(rm_combustion_equilibrium_newton_work_len(1, 1, &len, &detail));
    printf("Newton workspace: %zu\n", len);
    success(rm_combustion_equilibrium_derivatives_work_len(1, 1, &len, &detail));
    printf("Derivative workspace: %zu\n", len);
    success(rm_combustion_equilibrium_condensed_work_len(2, 3, &len, &detail));
    printf("Phase workspace: %zu\n", len);
    success(rm_combustion_equilibrium_ions_work_len(1, 3, &len, &detail));
    printf("Ion workspace: %zu\n", len);
    success(rm_combustion_equilibrium_newton_tp(system, 1500, 1, options, n, 1, work, 14, &eq, &detail));
    printf("TP temperature: %.0f K\n", eq.t);
    success(rm_combustion_equilibrium_newton_hp(system, 5250, 1, 1000, options, n, 1, work, 14, &eq, &detail));
    printf("HP temperature: %.0f K\n", eq.t);
    success(rm_combustion_equilibrium_newton_sp(system, 3.5 * log(1500), 1, 1000, options, n, 1, work, 14, &eq, &detail));
    printf("SP temperature: %.0f K\n", eq.t);
    success(rm_combustion_equilibrium_derivatives(system, 1500, 1, options, n, 1, work, 14, &derivatives, &detail));
    printf("cp/R: %.1f mol; cv/R: %.1f mol; gamma_s: %.1f\n", derivatives.cp_r, derivatives.cv_r, derivatives.gamma_s);
    success(rm_combustion_equilibrium_sound_speed(system, 1500, 1, &mass, 1, options, n, 1, work, 14, &speed, &detail));
    printf("Sound speed: %.4f m/s\n", speed);
    struct Phase g[3] = {{0, 0}, {0, 0}, {-1, 0}};
    const RmCombustionThermo phases[3] = {{&g[0], 200, 6000, phase}, {&g[1], 200, 6000, phase}, {&g[2], 200, 6000, phase}};
    const double atoms[6] = {1, 0, 1, 0, 1, 0};
    const double totals[2] = {2, 1};
    const RmCombustionSystem condensed = {phases, 3, atoms, 6, totals, 2};
    success(rm_combustion_equilibrium_condensed_tp(condensed, 2, 1000, 1, options, n, 3, work, 68, &eq, &detail));
    printf("Condensed amount: %.6f mol\n", n[2]);
    const double ion_atoms[3] = {1, 1, 0};
    const double charges[3] = {0, 1, -1};
    g[1].g = 1;
    g[2].g = 0;
    const RmCombustionSystem ions = {phases, 3, ion_atoms, 3, totals, 1};
    success(rm_combustion_equilibrium_ions_tp(ions, charges, 3, 2, 1000, 1, options, n, 3, work, 54, &eq, &detail));
    printf("Ion amount: %.6f mol\n", n[1]);
    rejected(rm_combustion_equilibrium_newton_tp(system, 1500, 1, options, n, 1, work, 14, NULL, &detail), RM_COMBUSTION_NULL_POINTER);
    rejected(rm_combustion_equilibrium_newton_hp(system, 5250, 0, 1000, options, n, 1, work, 14, &eq, &detail), RM_COMBUSTION_INVALID_INPUT);
    rejected(rm_combustion_equilibrium_newton_sp(system, 0, 0, 1000, options, n, 1, work, 14, &eq, &detail), RM_COMBUSTION_INVALID_INPUT);
    rejected(rm_combustion_equilibrium_derivatives(system, 1500, 0, options, n, 1, work, 14, &derivatives, &detail), RM_COMBUSTION_INVALID_INPUT);
    rejected(rm_combustion_equilibrium_sound_speed(system, 1500, 1, &mass, 0, options, n, 1, work, 14, &speed, &detail), RM_COMBUSTION_INVALID_INPUT);
    rejected(rm_combustion_equilibrium_condensed_tp(condensed, 0, 1000, 1, options, n, 3, work, 68, &eq, &detail), RM_COMBUSTION_INVALID_INPUT);
    rejected(rm_combustion_equilibrium_ions_tp(ions, charges, 3, 0, 1000, 1, options, n, 3, work, 54, &eq, &detail), RM_COMBUSTION_INVALID_INPUT);
    rejected(rm_combustion_equilibrium_newton_work_len(1, 1, NULL, &detail), RM_COMBUSTION_NULL_POINTER);
    rejected(rm_combustion_equilibrium_derivatives_work_len(1, 1, NULL, &detail), RM_COMBUSTION_NULL_POINTER);
    rejected(rm_combustion_equilibrium_condensed_work_len(2, 3, NULL, &detail), RM_COMBUSTION_NULL_POINTER);
    rejected(rm_combustion_equilibrium_ions_work_len(1, 3, NULL, &detail), RM_COMBUSTION_NULL_POINTER);
    assert(g[0].calls > 0 && g[1].calls > 0 && g[2].calls > 0);
    return 0;
}
