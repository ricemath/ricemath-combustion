#include "ricemath_combustion.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    double a[] = {2.0, 0.0, 0.0, 4.0};
    double b[] = {6.0, 8.0};
    const double formula[] = {2.0, 1.0};
    const double n[] = {1.0, 2.0};
    const double products[] = {2.0, 2.0};
    double total = 0.0;
    double out = 0.0;
    float rate = 0.0F;
    RmCombustionErrorDetail detail = {0};
    int32_t code = 0;

    if (rm_combustion_solve_dense(2, a, 4, b, 2, &detail) != 0) {
        return EXIT_FAILURE;
    }
    printf("solve_dense = %.15g, %.15g\n", b[0], b[1]);
    if (rm_combustion_element_totals(formula, 2, n, 2, &total, 1, &detail) != 0) {
        return EXIT_FAILURE;
    }
    printf("element_totals = %.15g\n", total);
    if (rm_combustion_explosion_pressure_ratio(n, 2, 300.0, products, 2, 1200.0, &out, &detail) != 0) {
        return EXIT_FAILURE;
    }
    printf("explosion_pressure_ratio = %.15g\n", out);
    if (rm_combustion_characteristic_velocity(1.4, 287.0, 3000.0, &out, &detail) != 0) {
        return EXIT_FAILURE;
    }
    printf("characteristic_velocity = %.15g\n", out);
    if (rm_combustion_arrhenius_rate_f32(1.0e6F, 0.5F, 1000.0F, 800.0F, &rate, &detail) != 0) {
        return EXIT_FAILURE;
    }
    printf("arrhenius_rate_f32 = %.6g\n", (double)rate);
    code = rm_combustion_characteristic_velocity(1.0, 287.0, 3000.0, &out, &detail);
    if (rm_combustion_error_kind(code) != RM_COMBUSTION_INVALID_INPUT || detail.code != code) {
        return EXIT_FAILURE;
    }
    printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32 " field=%s reason=%s\n",
           code, rm_combustion_error_kind(code), rm_combustion_error_kind_name(code),
           code / 256 - 1, detail.field, detail.reason);
    return EXIT_SUCCESS;
}
