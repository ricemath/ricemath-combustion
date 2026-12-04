static int32_t call_equilibrium_work_len(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t result;
        int32_t code = rm_combustion_equilibrium_work_len_f32((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        size_t result;
        int32_t code = rm_combustion_equilibrium_work_len((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_cj_detonation(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        RmCombustionDetonation_f32 result;
        int32_t code = rm_combustion_cj_detonation_f32((float)(a[0]), (float)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result.mach;
        v[1] = (double)result.p_ratio;
        v[2] = (double)result.rho_ratio;
        v[3] = (double)result.t_ratio;
        return code;
    } else {
        RmCombustionDetonation result;
        int32_t code = rm_combustion_cj_detonation((double)(a[0]), (double)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result.mach;
        v[1] = (double)result.p_ratio;
        v[2] = (double)result.rho_ratio;
        v[3] = (double)result.t_ratio;
        return code;
    }
}
static int32_t call_arrhenius_rate(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_arrhenius_rate_f32((float)(a[0]), (float)(a[1]), (float)(a[2]), (float)(a[3]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_arrhenius_rate((double)(a[0]), (double)(a[1]), (double)(a[2]), (double)(a[3]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_reverse_rate_constant(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_reverse_rate_constant_f32((float)(a[0]), (float)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_reverse_rate_constant((double)(a[0]), (double)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_characteristic_velocity(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_characteristic_velocity_f32((float)(a[0]), (float)(a[1]), (float)(a[2]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_characteristic_velocity((double)(a[0]), (double)(a[1]), (double)(a[2]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_thrust_coefficient(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_thrust_coefficient_f32((float)(a[0]), (float)(a[1]), (float)(a[2]), (float)(a[3]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_thrust_coefficient((double)(a[0]), (double)(a[1]), (double)(a[2]), (double)(a[3]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_exhaust_velocity(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_exhaust_velocity_f32((float)(a[0]), (float)(a[1]), (float)(a[2]), (float)(a[3]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_exhaust_velocity((double)(a[0]), (double)(a[1]), (double)(a[2]), (double)(a[3]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_area_ratio_from_mach(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_area_ratio_from_mach_f32((float)(a[0]), (float)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_area_ratio_from_mach((double)(a[0]), (double)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_pressure_ratio_from_mach(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_pressure_ratio_from_mach_f32((float)(a[0]), (float)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_pressure_ratio_from_mach((double)(a[0]), (double)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_mach_from_area_ratio(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_mach_from_area_ratio_f32((float)(a[0]), (float)(a[1]), (int32_t)(checked_integer(a[2], false)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_mach_from_area_ratio((double)(a[0]), (double)(a[1]), (int32_t)(checked_integer(a[2], false)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_normal_shock(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        RmCombustionShock_f32 result;
        int32_t code = rm_combustion_normal_shock_f32((float)(a[0]), (float)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result.mach;
        v[1] = (double)result.p_ratio;
        v[2] = (double)result.rho_ratio;
        v[3] = (double)result.t_ratio;
        v[4] = (double)result.p0_ratio;
        return code;
    } else {
        RmCombustionShock result;
        int32_t code = rm_combustion_normal_shock((double)(a[0]), (double)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result.mach;
        v[1] = (double)result.p_ratio;
        v[2] = (double)result.rho_ratio;
        v[3] = (double)result.t_ratio;
        v[4] = (double)result.p0_ratio;
        return code;
    }
}
static int32_t call_mach_from_shock_pressure_ratio(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_mach_from_shock_pressure_ratio_f32((float)(a[0]), (float)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_mach_from_shock_pressure_ratio((double)(a[0]), (double)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static const Binding bindings[] = {
    {"equilibrium_work_len", 2, 1, {NULL}, call_equilibrium_work_len},
    {"cj_detonation", 2, 4, {"mach", "p_ratio", "rho_ratio", "t_ratio"}, call_cj_detonation},
    {"arrhenius_rate", 4, 1, {NULL}, call_arrhenius_rate},
    {"reverse_rate_constant", 2, 1, {NULL}, call_reverse_rate_constant},
    {"characteristic_velocity", 3, 1, {NULL}, call_characteristic_velocity},
    {"thrust_coefficient", 4, 1, {NULL}, call_thrust_coefficient},
    {"exhaust_velocity", 4, 1, {NULL}, call_exhaust_velocity},
    {"area_ratio_from_mach", 2, 1, {NULL}, call_area_ratio_from_mach},
    {"pressure_ratio_from_mach", 2, 1, {NULL}, call_pressure_ratio_from_mach},
    {"mach_from_area_ratio", 3, 1, {NULL}, call_mach_from_area_ratio},
    {"normal_shock", 2, 5, {"mach", "p_ratio", "rho_ratio", "t_ratio", "p0_ratio"}, call_normal_shock},
    {"mach_from_shock_pressure_ratio", 2, 1, {NULL}, call_mach_from_shock_pressure_ratio},
};
