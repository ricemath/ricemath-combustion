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
static mxArray *slice_mixture_cp_r(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_mixture_cp_r_f32(thermo, thermo_len, n, n_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_mixture_cp_r(thermo, thermo_len, n, n_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_mixture_h_r(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_mixture_h_r_f32(thermo, thermo_len, n, n_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_mixture_h_r(thermo, thermo_len, n, n_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_mixture_s_r(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_mixture_s_r_f32(thermo, thermo_len, n, n_len, (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_mixture_s_r(thermo, thermo_len, n, n_len, scalar_input(inputs[2]), scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_temperature_from_enthalpy(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_temperature_from_enthalpy_f32(thermo, thermo_len, n, n_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_temperature_from_enthalpy(thermo, thermo_len, n, n_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_temperature_from_entropy(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_temperature_from_entropy_f32(thermo, thermo_len, n, n_len, (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_temperature_from_entropy(thermo, thermo_len, n, n_len, scalar_input(inputs[2]), scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_equilibrium_tp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        float *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibrium_f32 out;
        int32_t code = rm_combustion_equilibrium_tp_f32(system, (float)scalar_input(inputs[1]), (float)scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result((double)out.t, narrow));
        set_result(result, "n_total", numeric_result((double)out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        double *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibrium out;
        int32_t code = rm_combustion_equilibrium_tp(system, scalar_input(inputs[1]), scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result(out.t, narrow));
        set_result(result, "n_total", numeric_result(out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_equilibrium_hp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        float *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibrium_f32 out;
        int32_t code = rm_combustion_equilibrium_hp_f32(system, (float)scalar_input(inputs[1]), (float)scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result((double)out.t, narrow));
        set_result(result, "n_total", numeric_result((double)out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        double *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibrium out;
        int32_t code = rm_combustion_equilibrium_hp(system, scalar_input(inputs[1]), scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result(out.t, narrow));
        set_result(result, "n_total", numeric_result(out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_equilibrium_sp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        float *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibrium_f32 out;
        int32_t code = rm_combustion_equilibrium_sp_f32(system, (float)scalar_input(inputs[1]), (float)scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result((double)out.t, narrow));
        set_result(result, "n_total", numeric_result((double)out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        double *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibrium out;
        int32_t code = rm_combustion_equilibrium_sp(system, scalar_input(inputs[1]), scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result(out.t, narrow));
        set_result(result, "n_total", numeric_result(out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static int32_t call_equilibrium_newton_work_len(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t result;
        int32_t code = rm_combustion_equilibrium_newton_work_len_f32((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        size_t result;
        int32_t code = rm_combustion_equilibrium_newton_work_len((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_equilibrium_derivatives_work_len(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t result;
        int32_t code = rm_combustion_equilibrium_derivatives_work_len_f32((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        size_t result;
        int32_t code = rm_combustion_equilibrium_derivatives_work_len((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_equilibrium_condensed_work_len(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t result;
        int32_t code = rm_combustion_equilibrium_condensed_work_len_f32((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        size_t result;
        int32_t code = rm_combustion_equilibrium_condensed_work_len((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static int32_t call_equilibrium_ions_work_len(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t result;
        int32_t code = rm_combustion_equilibrium_ions_work_len_f32((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        size_t result;
        int32_t code = rm_combustion_equilibrium_ions_work_len((size_t)(checked_integer(a[0], true)), (size_t)(checked_integer(a[1], true)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    }
}
static mxArray *slice_equilibrium_newton_tp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        float *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_newton_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibrium_f32 out;
        int32_t code = rm_combustion_equilibrium_newton_tp_f32(system, (float)scalar_input(inputs[1]), (float)scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result((double)out.t, narrow));
        set_result(result, "n_total", numeric_result((double)out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        double *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_newton_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibrium out;
        int32_t code = rm_combustion_equilibrium_newton_tp(system, scalar_input(inputs[1]), scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result(out.t, narrow));
        set_result(result, "n_total", numeric_result(out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_equilibrium_newton_hp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[4], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[4], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[5]);
        float *n = vector_input(inputs[5], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_newton_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibrium_f32 out;
        int32_t code = rm_combustion_equilibrium_newton_hp_f32(system, (float)scalar_input(inputs[1]), (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result((double)out.t, narrow));
        set_result(result, "n_total", numeric_result((double)out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[4], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[4], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[5]);
        double *n = vector_input(inputs[5], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_newton_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibrium out;
        int32_t code = rm_combustion_equilibrium_newton_hp(system, scalar_input(inputs[1]), scalar_input(inputs[2]), scalar_input(inputs[3]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result(out.t, narrow));
        set_result(result, "n_total", numeric_result(out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_equilibrium_newton_sp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[4], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[4], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[5]);
        float *n = vector_input(inputs[5], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_newton_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibrium_f32 out;
        int32_t code = rm_combustion_equilibrium_newton_sp_f32(system, (float)scalar_input(inputs[1]), (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result((double)out.t, narrow));
        set_result(result, "n_total", numeric_result((double)out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[4], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[4], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[5]);
        double *n = vector_input(inputs[5], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_newton_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibrium out;
        int32_t code = rm_combustion_equilibrium_newton_sp(system, scalar_input(inputs[1]), scalar_input(inputs[2]), scalar_input(inputs[3]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result(out.t, narrow));
        set_result(result, "n_total", numeric_result(out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_equilibrium_derivatives(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        float *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_derivatives_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibriumDerivatives_f32 out;
        int32_t code = rm_combustion_equilibrium_derivatives_f32(system, (float)scalar_input(inputs[1]), (float)scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        mxArray *equilibrium_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "equilibrium", equilibrium_result);
        set_result(equilibrium_result, "t", numeric_result((double)out.equilibrium.t, narrow));
        set_result(equilibrium_result, "n_total", numeric_result((double)out.equilibrium.n_total, narrow));
        set_result(equilibrium_result, "iterations", numeric_result((double)out.equilibrium.iterations, narrow));
        set_result(result, "cp_r", numeric_result((double)out.cp_r, narrow));
        set_result(result, "cv_r", numeric_result((double)out.cv_r, narrow));
        set_result(result, "dlnv_dlnt", numeric_result((double)out.dlnv_dlnt, narrow));
        set_result(result, "dlnv_dlnp", numeric_result((double)out.dlnv_dlnp, narrow));
        set_result(result, "gamma", numeric_result((double)out.gamma, narrow));
        set_result(result, "gamma_s", numeric_result((double)out.gamma_s, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[3], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[3], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[4]);
        double *n = vector_input(inputs[4], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_derivatives_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibriumDerivatives out;
        int32_t code = rm_combustion_equilibrium_derivatives(system, scalar_input(inputs[1]), scalar_input(inputs[2]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        mxArray *equilibrium_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "equilibrium", equilibrium_result);
        set_result(equilibrium_result, "t", numeric_result(out.equilibrium.t, narrow));
        set_result(equilibrium_result, "n_total", numeric_result(out.equilibrium.n_total, narrow));
        set_result(equilibrium_result, "iterations", numeric_result(out.equilibrium.iterations, narrow));
        set_result(result, "cp_r", numeric_result(out.cp_r, narrow));
        set_result(result, "cv_r", numeric_result(out.cv_r, narrow));
        set_result(result, "dlnv_dlnt", numeric_result(out.dlnv_dlnt, narrow));
        set_result(result, "dlnv_dlnp", numeric_result(out.dlnv_dlnp, narrow));
        set_result(result, "gamma", numeric_result(out.gamma, narrow));
        set_result(result, "gamma_s", numeric_result(out.gamma_s, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_equilibrium_sound_speed(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t molar_mass_len = mxGetNumberOfElements(inputs[3]);
        const float *molar_mass = vector_input(inputs[3], narrow);
        double limit = checked_integer(scalar_input(required_field(inputs[4], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[4], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[5]);
        float *n = vector_input(inputs[5], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_derivatives_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        float out;
        int32_t code = rm_combustion_equilibrium_sound_speed_f32(system, (float)scalar_input(inputs[1]), (float)scalar_input(inputs[2]), molar_mass, molar_mass_len, options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "value", numeric_result((double)out, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t molar_mass_len = mxGetNumberOfElements(inputs[3]);
        const double *molar_mass = vector_input(inputs[3], narrow);
        double limit = checked_integer(scalar_input(required_field(inputs[4], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[4], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[5]);
        double *n = vector_input(inputs[5], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_derivatives_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        double out;
        int32_t code = rm_combustion_equilibrium_sound_speed(system, scalar_input(inputs[1]), scalar_input(inputs[2]), molar_mass, molar_mass_len, options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "value", numeric_result(out, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_equilibrium_condensed_tp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[4], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[4], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[5]);
        float *n = vector_input(inputs[5], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_condensed_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibrium_f32 out;
        int32_t code = rm_combustion_equilibrium_condensed_tp_f32(system, (size_t)checked_integer(scalar_input(inputs[1]), true), (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result((double)out.t, narrow));
        set_result(result, "n_total", numeric_result((double)out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        double limit = checked_integer(scalar_input(required_field(inputs[4], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[4], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[5]);
        double *n = vector_input(inputs[5], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_condensed_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibrium out;
        int32_t code = rm_combustion_equilibrium_condensed_tp(system, (size_t)checked_integer(scalar_input(inputs[1]), true), scalar_input(inputs[2]), scalar_input(inputs[3]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result(out.t, narrow));
        set_result(result, "n_total", numeric_result(out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_equilibrium_ions_tp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t charges_len = mxGetNumberOfElements(inputs[1]);
        const float *charges = vector_input(inputs[1], narrow);
        double limit = checked_integer(scalar_input(required_field(inputs[5], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[5], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[6]);
        float *n = vector_input(inputs[6], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_ions_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionEquilibrium_f32 out;
        int32_t code = rm_combustion_equilibrium_ions_tp_f32(system, charges, charges_len, (size_t)checked_integer(scalar_input(inputs[2]), true), (float)scalar_input(inputs[3]), (float)scalar_input(inputs[4]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result((double)out.t, narrow));
        set_result(result, "n_total", numeric_result((double)out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t charges_len = mxGetNumberOfElements(inputs[1]);
        const double *charges = vector_input(inputs[1], narrow);
        double limit = checked_integer(scalar_input(required_field(inputs[5], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[5], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[6]);
        double *n = vector_input(inputs[6], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_ions_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionEquilibrium out;
        int32_t code = rm_combustion_equilibrium_ions_tp(system, charges, charges_len, (size_t)checked_integer(scalar_input(inputs[2]), true), scalar_input(inputs[3]), scalar_input(inputs[4]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t", numeric_result(out.t, narrow));
        set_result(result, "n_total", numeric_result(out.n_total, narrow));
        set_result(result, "iterations", numeric_result((double)out.iterations, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static mxArray *slice_solve_dense(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t a_len = mxGetNumberOfElements(inputs[1]);
        float *a = vector_input(inputs[1], narrow);
        size_t b_len = mxGetNumberOfElements(inputs[2]);
        float *b = vector_input(inputs[2], narrow);
        int32_t code = rm_combustion_solve_dense_f32((size_t)checked_integer(scalar_input(inputs[0]), true), a, a_len, b, b_len, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = vector_result(b, b_len, narrow);
        return result;
    }
    else {
        size_t a_len = mxGetNumberOfElements(inputs[1]);
        double *a = vector_input(inputs[1], narrow);
        size_t b_len = mxGetNumberOfElements(inputs[2]);
        double *b = vector_input(inputs[2], narrow);
        int32_t code = rm_combustion_solve_dense((size_t)checked_integer(scalar_input(inputs[0]), true), a, a_len, b, b_len, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = vector_result(b, b_len, narrow);
        return result;
    }
}
static mxArray *slice_mixture_u_r(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_mixture_u_r_f32(thermo, thermo_len, n, n_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_mixture_u_r(thermo, thermo_len, n, n_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_flame_temperature_hp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t reactants_len = mxGetNumberOfElements(inputs[1]);
        const float *reactants = vector_input(inputs[1], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[3]);
        const float *products = vector_input(inputs[3], narrow);
        float out;
        int32_t code = rm_combustion_flame_temperature_hp_f32(thermo, thermo_len, reactants, reactants_len, (float)scalar_input(inputs[2]), products, products_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t reactants_len = mxGetNumberOfElements(inputs[1]);
        const double *reactants = vector_input(inputs[1], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[3]);
        const double *products = vector_input(inputs[3], narrow);
        double out;
        int32_t code = rm_combustion_flame_temperature_hp(thermo, thermo_len, reactants, reactants_len, scalar_input(inputs[2]), products, products_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_flame_temperature_uv(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t reactants_len = mxGetNumberOfElements(inputs[1]);
        const float *reactants = vector_input(inputs[1], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[3]);
        const float *products = vector_input(inputs[3], narrow);
        float out;
        int32_t code = rm_combustion_flame_temperature_uv_f32(thermo, thermo_len, reactants, reactants_len, (float)scalar_input(inputs[2]), products, products_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t reactants_len = mxGetNumberOfElements(inputs[1]);
        const double *reactants = vector_input(inputs[1], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[3]);
        const double *products = vector_input(inputs[3], narrow);
        double out;
        int32_t code = rm_combustion_flame_temperature_uv(thermo, thermo_len, reactants, reactants_len, scalar_input(inputs[2]), products, products_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_explosion_pressure_ratio(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t reactants_len = mxGetNumberOfElements(inputs[0]);
        const float *reactants = vector_input(inputs[0], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[2]);
        const float *products = vector_input(inputs[2], narrow);
        float out;
        int32_t code = rm_combustion_explosion_pressure_ratio_f32(reactants, reactants_len, (float)scalar_input(inputs[1]), products, products_len, (float)scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t reactants_len = mxGetNumberOfElements(inputs[0]);
        const double *reactants = vector_input(inputs[0], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[2]);
        const double *products = vector_input(inputs[2], narrow);
        double out;
        int32_t code = rm_combustion_explosion_pressure_ratio(reactants, reactants_len, scalar_input(inputs[1]), products, products_len, scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_flame_temperature_hp_loss(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t reactants_len = mxGetNumberOfElements(inputs[1]);
        const float *reactants = vector_input(inputs[1], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[3]);
        const float *products = vector_input(inputs[3], narrow);
        float out;
        int32_t code = rm_combustion_flame_temperature_hp_loss_f32(thermo, thermo_len, reactants, reactants_len, (float)scalar_input(inputs[2]), products, products_len, (float)scalar_input(inputs[4]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t reactants_len = mxGetNumberOfElements(inputs[1]);
        const double *reactants = vector_input(inputs[1], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[3]);
        const double *products = vector_input(inputs[3], narrow);
        double out;
        int32_t code = rm_combustion_flame_temperature_hp_loss(thermo, thermo_len, reactants, reactants_len, scalar_input(inputs[2]), products, products_len, scalar_input(inputs[4]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_preheat_temperature_hp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t reactants_len = mxGetNumberOfElements(inputs[1]);
        const float *reactants = vector_input(inputs[1], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[2]);
        const float *products = vector_input(inputs[2], narrow);
        float out;
        int32_t code = rm_combustion_preheat_temperature_hp_f32(thermo, thermo_len, reactants, reactants_len, products, products_len, (float)scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t reactants_len = mxGetNumberOfElements(inputs[1]);
        const double *reactants = vector_input(inputs[1], narrow);
        size_t products_len = mxGetNumberOfElements(inputs[2]);
        const double *products = vector_input(inputs[2], narrow);
        double out;
        int32_t code = rm_combustion_preheat_temperature_hp(thermo, thermo_len, reactants, reactants_len, products, products_len, scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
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
        int32_t code = rm_combustion_cj_detonation(a[0], a[1], &result, detail);
        if (code != 0) { return code; }
        v[0] = result.mach;
        v[1] = result.p_ratio;
        v[2] = result.rho_ratio;
        v[3] = result.t_ratio;
        return code;
    }
}
static mxArray *slice_element_totals(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t formula_len = mxGetNumberOfElements(inputs[0]);
        const float *formula = vector_input(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        size_t b_len = (size_t)checked_integer(scalar_input(inputs[0]), true);
        float *b = mxCalloc(b_len ? b_len : 1, sizeof(float));
        int32_t code = rm_combustion_element_totals_f32(formula, formula_len, n, n_len, b, b_len, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = vector_result(b, b_len, narrow);
        return result;
    }
    else {
        size_t formula_len = mxGetNumberOfElements(inputs[0]);
        const double *formula = vector_input(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        size_t b_len = (size_t)checked_integer(scalar_input(inputs[0]), true);
        double *b = mxCalloc(b_len ? b_len : 1, sizeof(double));
        int32_t code = rm_combustion_element_totals(formula, formula_len, n, n_len, b, b_len, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = vector_result(b, b_len, narrow);
        return result;
    }
}
static mxArray *slice_stoichiometric_ratio(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t valence_len = mxGetNumberOfElements(inputs[0]);
        const float *valence = vector_input(inputs[0], narrow);
        size_t fuel_len = mxGetNumberOfElements(inputs[1]);
        const float *fuel = vector_input(inputs[1], narrow);
        size_t oxidizer_len = mxGetNumberOfElements(inputs[2]);
        const float *oxidizer = vector_input(inputs[2], narrow);
        float out;
        int32_t code = rm_combustion_stoichiometric_ratio_f32(valence, valence_len, fuel, fuel_len, oxidizer, oxidizer_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t valence_len = mxGetNumberOfElements(inputs[0]);
        const double *valence = vector_input(inputs[0], narrow);
        size_t fuel_len = mxGetNumberOfElements(inputs[1]);
        const double *fuel = vector_input(inputs[1], narrow);
        size_t oxidizer_len = mxGetNumberOfElements(inputs[2]);
        const double *oxidizer = vector_input(inputs[2], narrow);
        double out;
        int32_t code = rm_combustion_stoichiometric_ratio(valence, valence_len, fuel, fuel_len, oxidizer, oxidizer_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_equivalence_ratio(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t valence_len = mxGetNumberOfElements(inputs[0]);
        const float *valence = vector_input(inputs[0], narrow);
        size_t fuel_len = mxGetNumberOfElements(inputs[1]);
        const float *fuel = vector_input(inputs[1], narrow);
        size_t oxidizer_len = mxGetNumberOfElements(inputs[2]);
        const float *oxidizer = vector_input(inputs[2], narrow);
        float out;
        int32_t code = rm_combustion_equivalence_ratio_f32(valence, valence_len, fuel, fuel_len, oxidizer, oxidizer_len, (float)scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t valence_len = mxGetNumberOfElements(inputs[0]);
        const double *valence = vector_input(inputs[0], narrow);
        size_t fuel_len = mxGetNumberOfElements(inputs[1]);
        const double *fuel = vector_input(inputs[1], narrow);
        size_t oxidizer_len = mxGetNumberOfElements(inputs[2]);
        const double *oxidizer = vector_input(inputs[2], narrow);
        double out;
        int32_t code = rm_combustion_equivalence_ratio(valence, valence_len, fuel, fuel_len, oxidizer, oxidizer_len, scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_reaction_h_r(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const float *nu = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_reaction_h_r_f32(thermo, thermo_len, nu, nu_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const double *nu = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_reaction_h_r(thermo, thermo_len, nu, nu_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_reaction_ln_kp(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const float *nu = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_reaction_ln_kp_f32(thermo, thermo_len, nu, nu_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const double *nu = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_reaction_ln_kp(thermo, thermo_len, nu, nu_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_reaction_s_r(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const float *nu = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_reaction_s_r_f32(thermo, thermo_len, nu, nu_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const double *nu = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_reaction_s_r(thermo, thermo_len, nu, nu_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_reaction_cp_r(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const float *nu = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_reaction_cp_r_f32(thermo, thermo_len, nu, nu_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const double *nu = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_reaction_cp_r(thermo, thermo_len, nu, nu_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_reaction_ln_kc(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const float *nu = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_reaction_ln_kc_f32(thermo, thermo_len, nu, nu_len, (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[1]);
        const double *nu = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_reaction_ln_kc(thermo, thermo_len, nu, nu_len, scalar_input(inputs[2]), scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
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
        int32_t code = rm_combustion_arrhenius_rate(a[0], a[1], a[2], a[3], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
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
        int32_t code = rm_combustion_reverse_rate_constant(a[0], a[1], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
        return code;
    }
}
static mxArray *slice_rate_of_progress(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t conc_len = mxGetNumberOfElements(inputs[2]);
        const float *conc = vector_input(inputs[2], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[3]);
        const float *nu = vector_input(inputs[3], narrow);
        float out;
        int32_t code = rm_combustion_rate_of_progress_f32((float)scalar_input(inputs[0]), (float)scalar_input(inputs[1]), conc, conc_len, nu, nu_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t conc_len = mxGetNumberOfElements(inputs[2]);
        const double *conc = vector_input(inputs[2], narrow);
        size_t nu_len = mxGetNumberOfElements(inputs[3]);
        const double *nu = vector_input(inputs[3], narrow);
        double out;
        int32_t code = rm_combustion_rate_of_progress(scalar_input(inputs[0]), scalar_input(inputs[1]), conc, conc_len, nu, nu_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static int32_t call_reflected_shock(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        RmCombustionReflectedShock_f32 result;
        int32_t code = rm_combustion_reflected_shock_f32((float)(a[0]), (float)(a[1]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result.mach;
        v[1] = (double)result.p_ratio;
        v[2] = (double)result.rho_ratio;
        v[3] = (double)result.t_ratio;
        return code;
    } else {
        RmCombustionReflectedShock result;
        int32_t code = rm_combustion_reflected_shock(a[0], a[1], &result, detail);
        if (code != 0) { return code; }
        v[0] = result.mach;
        v[1] = result.p_ratio;
        v[2] = result.rho_ratio;
        v[3] = result.t_ratio;
        return code;
    }
}
static mxArray *slice_rocket_finite_area(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t molar_mass_len = mxGetNumberOfElements(inputs[1]);
        const float *molar_mass = vector_input(inputs[1], narrow);
        size_t n_injector_len = mxGetNumberOfElements(inputs[6]);
        float *n_injector = vector_input(inputs[6], narrow);
        size_t n_combustor_len = mxGetNumberOfElements(inputs[7]);
        float *n_combustor = vector_input(inputs[7], narrow);
        size_t n_exit_len = mxGetNumberOfElements(inputs[8]);
        float *n_exit = vector_input(inputs[8], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionFiniteAreaRocket_f32 out;
        int32_t code = rm_combustion_rocket_finite_area_f32(system, molar_mass, molar_mass_len, (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), (float)scalar_input(inputs[4]), (float)scalar_input(inputs[5]), n_injector, n_injector_len, n_combustor, n_combustor_len, n_exit, n_exit_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        mxArray *injector_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "injector", injector_result);
        set_result(injector_result, "t", numeric_result((double)out.injector.t, narrow));
        set_result(injector_result, "p_ratio", numeric_result((double)out.injector.p_ratio, narrow));
        set_result(injector_result, "velocity", numeric_result((double)out.injector.velocity, narrow));
        set_result(injector_result, "n_total", numeric_result((double)out.injector.n_total, narrow));
        mxArray *combustor_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "combustor", combustor_result);
        set_result(combustor_result, "t", numeric_result((double)out.combustor.t, narrow));
        set_result(combustor_result, "p_ratio", numeric_result((double)out.combustor.p_ratio, narrow));
        set_result(combustor_result, "velocity", numeric_result((double)out.combustor.velocity, narrow));
        set_result(combustor_result, "n_total", numeric_result((double)out.combustor.n_total, narrow));
        set_result(result, "p_inf_ratio", numeric_result((double)out.p_inf_ratio, narrow));
        mxArray *rocket_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "rocket", rocket_result);
        set_result(rocket_result, "t_chamber", numeric_result((double)out.rocket.t_chamber, narrow));
        set_result(rocket_result, "t_throat", numeric_result((double)out.rocket.t_throat, narrow));
        set_result(rocket_result, "pt_pc", numeric_result((double)out.rocket.pt_pc, narrow));
        set_result(rocket_result, "t_exit", numeric_result((double)out.rocket.t_exit, narrow));
        set_result(rocket_result, "velocity_exit", numeric_result((double)out.rocket.velocity_exit, narrow));
        set_result(rocket_result, "area_ratio", numeric_result((double)out.rocket.area_ratio, narrow));
        set_result(rocket_result, "cstar", numeric_result((double)out.rocket.cstar, narrow));
        set_result(rocket_result, "cf", numeric_result((double)out.rocket.cf, narrow));
        set_result(rocket_result, "isp_vacuum", numeric_result((double)out.rocket.isp_vacuum, narrow));
        set_result(result, "n_injector", vector_result(n_injector, n_injector_len, narrow));
        set_result(result, "n_combustor", vector_result(n_combustor, n_combustor_len, narrow));
        set_result(result, "n_exit", vector_result(n_exit, n_exit_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t molar_mass_len = mxGetNumberOfElements(inputs[1]);
        const double *molar_mass = vector_input(inputs[1], narrow);
        size_t n_injector_len = mxGetNumberOfElements(inputs[6]);
        double *n_injector = vector_input(inputs[6], narrow);
        size_t n_combustor_len = mxGetNumberOfElements(inputs[7]);
        double *n_combustor = vector_input(inputs[7], narrow);
        size_t n_exit_len = mxGetNumberOfElements(inputs[8]);
        double *n_exit = vector_input(inputs[8], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionFiniteAreaRocket out;
        int32_t code = rm_combustion_rocket_finite_area(system, molar_mass, molar_mass_len, scalar_input(inputs[2]), scalar_input(inputs[3]), scalar_input(inputs[4]), scalar_input(inputs[5]), n_injector, n_injector_len, n_combustor, n_combustor_len, n_exit, n_exit_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        mxArray *injector_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "injector", injector_result);
        set_result(injector_result, "t", numeric_result(out.injector.t, narrow));
        set_result(injector_result, "p_ratio", numeric_result(out.injector.p_ratio, narrow));
        set_result(injector_result, "velocity", numeric_result(out.injector.velocity, narrow));
        set_result(injector_result, "n_total", numeric_result(out.injector.n_total, narrow));
        mxArray *combustor_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "combustor", combustor_result);
        set_result(combustor_result, "t", numeric_result(out.combustor.t, narrow));
        set_result(combustor_result, "p_ratio", numeric_result(out.combustor.p_ratio, narrow));
        set_result(combustor_result, "velocity", numeric_result(out.combustor.velocity, narrow));
        set_result(combustor_result, "n_total", numeric_result(out.combustor.n_total, narrow));
        set_result(result, "p_inf_ratio", numeric_result(out.p_inf_ratio, narrow));
        mxArray *rocket_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "rocket", rocket_result);
        set_result(rocket_result, "t_chamber", numeric_result(out.rocket.t_chamber, narrow));
        set_result(rocket_result, "t_throat", numeric_result(out.rocket.t_throat, narrow));
        set_result(rocket_result, "pt_pc", numeric_result(out.rocket.pt_pc, narrow));
        set_result(rocket_result, "t_exit", numeric_result(out.rocket.t_exit, narrow));
        set_result(rocket_result, "velocity_exit", numeric_result(out.rocket.velocity_exit, narrow));
        set_result(rocket_result, "area_ratio", numeric_result(out.rocket.area_ratio, narrow));
        set_result(rocket_result, "cstar", numeric_result(out.rocket.cstar, narrow));
        set_result(rocket_result, "cf", numeric_result(out.rocket.cf, narrow));
        set_result(rocket_result, "isp_vacuum", numeric_result(out.rocket.isp_vacuum, narrow));
        set_result(result, "n_injector", vector_result(n_injector, n_injector_len, narrow));
        set_result(result, "n_combustor", vector_result(n_combustor, n_combustor_len, narrow));
        set_result(result, "n_exit", vector_result(n_exit, n_exit_len, narrow));
        return result;
    }
}
static mxArray *slice_rocket_finite_area_with_options(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t molar_mass_len = mxGetNumberOfElements(inputs[1]);
        const float *molar_mass = vector_input(inputs[1], narrow);
        double limit = checked_integer(scalar_input(required_field(inputs[6], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[6], 0, "tol")), (uint32_t)limit};
        size_t n_injector_len = mxGetNumberOfElements(inputs[7]);
        float *n_injector = vector_input(inputs[7], narrow);
        size_t n_combustor_len = mxGetNumberOfElements(inputs[8]);
        float *n_combustor = vector_input(inputs[8], narrow);
        size_t n_exit_len = mxGetNumberOfElements(inputs[9]);
        float *n_exit = vector_input(inputs[9], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionFiniteAreaRocket_f32 out;
        int32_t code = rm_combustion_rocket_finite_area_with_options_f32(system, molar_mass, molar_mass_len, (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), (float)scalar_input(inputs[4]), (float)scalar_input(inputs[5]), options, n_injector, n_injector_len, n_combustor, n_combustor_len, n_exit, n_exit_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        mxArray *injector_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "injector", injector_result);
        set_result(injector_result, "t", numeric_result((double)out.injector.t, narrow));
        set_result(injector_result, "p_ratio", numeric_result((double)out.injector.p_ratio, narrow));
        set_result(injector_result, "velocity", numeric_result((double)out.injector.velocity, narrow));
        set_result(injector_result, "n_total", numeric_result((double)out.injector.n_total, narrow));
        mxArray *combustor_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "combustor", combustor_result);
        set_result(combustor_result, "t", numeric_result((double)out.combustor.t, narrow));
        set_result(combustor_result, "p_ratio", numeric_result((double)out.combustor.p_ratio, narrow));
        set_result(combustor_result, "velocity", numeric_result((double)out.combustor.velocity, narrow));
        set_result(combustor_result, "n_total", numeric_result((double)out.combustor.n_total, narrow));
        set_result(result, "p_inf_ratio", numeric_result((double)out.p_inf_ratio, narrow));
        mxArray *rocket_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "rocket", rocket_result);
        set_result(rocket_result, "t_chamber", numeric_result((double)out.rocket.t_chamber, narrow));
        set_result(rocket_result, "t_throat", numeric_result((double)out.rocket.t_throat, narrow));
        set_result(rocket_result, "pt_pc", numeric_result((double)out.rocket.pt_pc, narrow));
        set_result(rocket_result, "t_exit", numeric_result((double)out.rocket.t_exit, narrow));
        set_result(rocket_result, "velocity_exit", numeric_result((double)out.rocket.velocity_exit, narrow));
        set_result(rocket_result, "area_ratio", numeric_result((double)out.rocket.area_ratio, narrow));
        set_result(rocket_result, "cstar", numeric_result((double)out.rocket.cstar, narrow));
        set_result(rocket_result, "cf", numeric_result((double)out.rocket.cf, narrow));
        set_result(rocket_result, "isp_vacuum", numeric_result((double)out.rocket.isp_vacuum, narrow));
        set_result(result, "n_injector", vector_result(n_injector, n_injector_len, narrow));
        set_result(result, "n_combustor", vector_result(n_combustor, n_combustor_len, narrow));
        set_result(result, "n_exit", vector_result(n_exit, n_exit_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t molar_mass_len = mxGetNumberOfElements(inputs[1]);
        const double *molar_mass = vector_input(inputs[1], narrow);
        double limit = checked_integer(scalar_input(required_field(inputs[6], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[6], 0, "tol")), (uint32_t)limit};
        size_t n_injector_len = mxGetNumberOfElements(inputs[7]);
        double *n_injector = vector_input(inputs[7], narrow);
        size_t n_combustor_len = mxGetNumberOfElements(inputs[8]);
        double *n_combustor = vector_input(inputs[8], narrow);
        size_t n_exit_len = mxGetNumberOfElements(inputs[9]);
        double *n_exit = vector_input(inputs[9], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionFiniteAreaRocket out;
        int32_t code = rm_combustion_rocket_finite_area_with_options(system, molar_mass, molar_mass_len, scalar_input(inputs[2]), scalar_input(inputs[3]), scalar_input(inputs[4]), scalar_input(inputs[5]), options, n_injector, n_injector_len, n_combustor, n_combustor_len, n_exit, n_exit_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        mxArray *injector_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "injector", injector_result);
        set_result(injector_result, "t", numeric_result(out.injector.t, narrow));
        set_result(injector_result, "p_ratio", numeric_result(out.injector.p_ratio, narrow));
        set_result(injector_result, "velocity", numeric_result(out.injector.velocity, narrow));
        set_result(injector_result, "n_total", numeric_result(out.injector.n_total, narrow));
        mxArray *combustor_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "combustor", combustor_result);
        set_result(combustor_result, "t", numeric_result(out.combustor.t, narrow));
        set_result(combustor_result, "p_ratio", numeric_result(out.combustor.p_ratio, narrow));
        set_result(combustor_result, "velocity", numeric_result(out.combustor.velocity, narrow));
        set_result(combustor_result, "n_total", numeric_result(out.combustor.n_total, narrow));
        set_result(result, "p_inf_ratio", numeric_result(out.p_inf_ratio, narrow));
        mxArray *rocket_result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "rocket", rocket_result);
        set_result(rocket_result, "t_chamber", numeric_result(out.rocket.t_chamber, narrow));
        set_result(rocket_result, "t_throat", numeric_result(out.rocket.t_throat, narrow));
        set_result(rocket_result, "pt_pc", numeric_result(out.rocket.pt_pc, narrow));
        set_result(rocket_result, "t_exit", numeric_result(out.rocket.t_exit, narrow));
        set_result(rocket_result, "velocity_exit", numeric_result(out.rocket.velocity_exit, narrow));
        set_result(rocket_result, "area_ratio", numeric_result(out.rocket.area_ratio, narrow));
        set_result(rocket_result, "cstar", numeric_result(out.rocket.cstar, narrow));
        set_result(rocket_result, "cf", numeric_result(out.rocket.cf, narrow));
        set_result(rocket_result, "isp_vacuum", numeric_result(out.rocket.isp_vacuum, narrow));
        set_result(result, "n_injector", vector_result(n_injector, n_injector_len, narrow));
        set_result(result, "n_combustor", vector_result(n_combustor, n_combustor_len, narrow));
        set_result(result, "n_exit", vector_result(n_exit, n_exit_len, narrow));
        return result;
    }
}
static mxArray *slice_frozen_gamma(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        float out;
        int32_t code = rm_combustion_frozen_gamma_f32(thermo, thermo_len, n, n_len, (float)scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        double out;
        int32_t code = rm_combustion_frozen_gamma(thermo, thermo_len, n, n_len, scalar_input(inputs[2]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_frozen_sound_speed(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        size_t molar_mass_len = mxGetNumberOfElements(inputs[2]);
        const float *molar_mass = vector_input(inputs[2], narrow);
        float out;
        int32_t code = rm_combustion_frozen_sound_speed_f32(thermo, thermo_len, n, n_len, molar_mass, molar_mass_len, (float)scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result((double)out, narrow);
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        size_t molar_mass_len = mxGetNumberOfElements(inputs[2]);
        const double *molar_mass = vector_input(inputs[2], narrow);
        double out;
        int32_t code = rm_combustion_frozen_sound_speed(thermo, thermo_len, n, n_len, molar_mass, molar_mass_len, scalar_input(inputs[3]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = numeric_result(out, narrow);
        return result;
    }
}
static mxArray *slice_rocket_frozen(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo_f32 *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const float *n = vector_input(inputs[1], narrow);
        size_t molar_mass_len = mxGetNumberOfElements(inputs[2]);
        const float *molar_mass = vector_input(inputs[2], narrow);
        RmCombustionRocket_f32 out;
        int32_t code = rm_combustion_rocket_frozen_f32(thermo, thermo_len, n, n_len, molar_mass, molar_mass_len, (float)scalar_input(inputs[3]), (float)scalar_input(inputs[4]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t_chamber", numeric_result((double)out.t_chamber, narrow));
        set_result(result, "t_throat", numeric_result((double)out.t_throat, narrow));
        set_result(result, "pt_pc", numeric_result((double)out.pt_pc, narrow));
        set_result(result, "t_exit", numeric_result((double)out.t_exit, narrow));
        set_result(result, "velocity_exit", numeric_result((double)out.velocity_exit, narrow));
        set_result(result, "area_ratio", numeric_result((double)out.area_ratio, narrow));
        set_result(result, "cstar", numeric_result((double)out.cstar, narrow));
        set_result(result, "cf", numeric_result((double)out.cf, narrow));
        set_result(result, "isp_vacuum", numeric_result((double)out.isp_vacuum, narrow));
        return result;
    }
    else {
        size_t thermo_len = mxGetNumberOfElements(inputs[0]);
        const RmCombustionThermo *thermo = thermo_data(inputs[0], narrow);
        size_t n_len = mxGetNumberOfElements(inputs[1]);
        const double *n = vector_input(inputs[1], narrow);
        size_t molar_mass_len = mxGetNumberOfElements(inputs[2]);
        const double *molar_mass = vector_input(inputs[2], narrow);
        RmCombustionRocket out;
        int32_t code = rm_combustion_rocket_frozen(thermo, thermo_len, n, n_len, molar_mass, molar_mass_len, scalar_input(inputs[3]), scalar_input(inputs[4]), &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t_chamber", numeric_result(out.t_chamber, narrow));
        set_result(result, "t_throat", numeric_result(out.t_throat, narrow));
        set_result(result, "pt_pc", numeric_result(out.pt_pc, narrow));
        set_result(result, "t_exit", numeric_result(out.t_exit, narrow));
        set_result(result, "velocity_exit", numeric_result(out.velocity_exit, narrow));
        set_result(result, "area_ratio", numeric_result(out.area_ratio, narrow));
        set_result(result, "cstar", numeric_result(out.cstar, narrow));
        set_result(result, "cf", numeric_result(out.cf, narrow));
        set_result(result, "isp_vacuum", numeric_result(out.isp_vacuum, narrow));
        return result;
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
        int32_t code = rm_combustion_characteristic_velocity(a[0], a[1], a[2], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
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
        int32_t code = rm_combustion_thrust_coefficient(a[0], a[1], a[2], a[3], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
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
        int32_t code = rm_combustion_exhaust_velocity(a[0], a[1], a[2], a[3], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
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
        int32_t code = rm_combustion_area_ratio_from_mach(a[0], a[1], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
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
        int32_t code = rm_combustion_pressure_ratio_from_mach(a[0], a[1], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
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
        int32_t code = rm_combustion_mach_from_area_ratio(a[0], a[1], (int32_t)(checked_integer(a[2], false)), &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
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
        int32_t code = rm_combustion_normal_shock(a[0], a[1], &result, detail);
        if (code != 0) { return code; }
        v[0] = result.mach;
        v[1] = result.p_ratio;
        v[2] = result.rho_ratio;
        v[3] = result.t_ratio;
        v[4] = result.p0_ratio;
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
        int32_t code = rm_combustion_mach_from_shock_pressure_ratio(a[0], a[1], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
        return code;
    }
}
static mxArray *slice_rocket_shifting(const mxArray **inputs, bool narrow, RmCombustionErrorDetail *detail) {
    if (narrow) {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem_f32 system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t molar_mass_len = mxGetNumberOfElements(inputs[1]);
        const float *molar_mass = vector_input(inputs[1], narrow);
        double limit = checked_integer(scalar_input(required_field(inputs[5], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions_f32 options = {(float)scalar_input(required_field(inputs[5], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[6]);
        float *n = vector_input(inputs[6], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len_f32(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        float *work = mxCalloc(work_len ? work_len : 1, sizeof(float));
        RmCombustionRocket_f32 out;
        int32_t code = rm_combustion_rocket_shifting_f32(system, molar_mass, molar_mass_len, (float)scalar_input(inputs[2]), (float)scalar_input(inputs[3]), (float)scalar_input(inputs[4]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t_chamber", numeric_result((double)out.t_chamber, narrow));
        set_result(result, "t_throat", numeric_result((double)out.t_throat, narrow));
        set_result(result, "pt_pc", numeric_result((double)out.pt_pc, narrow));
        set_result(result, "t_exit", numeric_result((double)out.t_exit, narrow));
        set_result(result, "velocity_exit", numeric_result((double)out.velocity_exit, narrow));
        set_result(result, "area_ratio", numeric_result((double)out.area_ratio, narrow));
        set_result(result, "cstar", numeric_result((double)out.cstar, narrow));
        set_result(result, "cf", numeric_result((double)out.cf, narrow));
        set_result(result, "isp_vacuum", numeric_result((double)out.isp_vacuum, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
    else {
        const mxArray *th = required_field(inputs[0], 0, "thermo");
        const mxArray *fm = required_field(inputs[0], 0, "formula");
        const mxArray *bt = required_field(inputs[0], 0, "b");
        RmCombustionSystem system = {thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)};
        size_t molar_mass_len = mxGetNumberOfElements(inputs[1]);
        const double *molar_mass = vector_input(inputs[1], narrow);
        double limit = checked_integer(scalar_input(required_field(inputs[5], 0, "max_iter")), true);
        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }
        RmCombustionOptions options = {scalar_input(required_field(inputs[5], 0, "tol")), (uint32_t)limit};
        size_t n_len = mxGetNumberOfElements(inputs[6]);
        double *n = vector_input(inputs[6], narrow);
        size_t work_len = 0;
        int32_t work_code = rm_combustion_equilibrium_work_len(system.b_len, system.thermo_len, &work_len, detail);
        if (work_code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        double *work = mxCalloc(work_len ? work_len : 1, sizeof(double));
        RmCombustionRocket out;
        int32_t code = rm_combustion_rocket_shifting(system, molar_mass, molar_mass_len, scalar_input(inputs[2]), scalar_input(inputs[3]), scalar_input(inputs[4]), options, n, n_len, work, work_len, &out, detail);
        if (code != 0) { return mxCreateDoubleMatrix(0, 0, mxREAL); }
        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
        set_result(result, "t_chamber", numeric_result(out.t_chamber, narrow));
        set_result(result, "t_throat", numeric_result(out.t_throat, narrow));
        set_result(result, "pt_pc", numeric_result(out.pt_pc, narrow));
        set_result(result, "t_exit", numeric_result(out.t_exit, narrow));
        set_result(result, "velocity_exit", numeric_result(out.velocity_exit, narrow));
        set_result(result, "area_ratio", numeric_result(out.area_ratio, narrow));
        set_result(result, "cstar", numeric_result(out.cstar, narrow));
        set_result(result, "cf", numeric_result(out.cf, narrow));
        set_result(result, "isp_vacuum", numeric_result(out.isp_vacuum, narrow));
        set_result(result, "n", vector_result(n, n_len, narrow));
        return result;
    }
}
static int32_t call_falloff_rate_lindemann(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_falloff_rate_lindemann_f32((float)(a[0]), (float)(a[1]), (float)(a[2]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_falloff_rate_lindemann(a[0], a[1], a[2], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
        return code;
    }
}
static int32_t call_falloff_rate_troe(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_falloff_rate_troe_f32((float)(a[0]), (float)(a[1]), (float)(a[2]), (float)(a[3]), (float)(a[4]), (float)(a[5]), (float)(a[6]), (float)(a[7]), (int32_t)(checked_integer(a[8], false)), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_falloff_rate_troe(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], (int32_t)(checked_integer(a[8], false)), &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
        return code;
    }
}
static int32_t call_falloff_rate_sri(const double *a, bool narrow, double *v, RmCombustionErrorDetail *detail) {
    if (narrow) {
        float result;
        int32_t code = rm_combustion_falloff_rate_sri_f32((float)(a[0]), (float)(a[1]), (float)(a[2]), (float)(a[3]), (float)(a[4]), (float)(a[5]), (float)(a[6]), (float)(a[7]), (float)(a[8]), &result, detail);
        if (code != 0) { return code; }
        v[0] = (double)result;
        return code;
    } else {
        double result;
        int32_t code = rm_combustion_falloff_rate_sri(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], &result, detail);
        if (code != 0) { return code; }
        v[0] = result;
        return code;
    }
}
static const Binding bindings[] = {
    {"equilibrium_work_len", 2, 1, {NULL}, call_equilibrium_work_len, NULL},
    {"mixture_cp_r", 3, 0, {NULL}, NULL, slice_mixture_cp_r},
    {"mixture_h_r", 3, 0, {NULL}, NULL, slice_mixture_h_r},
    {"mixture_s_r", 4, 0, {NULL}, NULL, slice_mixture_s_r},
    {"temperature_from_enthalpy", 3, 0, {NULL}, NULL, slice_temperature_from_enthalpy},
    {"temperature_from_entropy", 4, 0, {NULL}, NULL, slice_temperature_from_entropy},
    {"equilibrium_tp", 5, 0, {NULL}, NULL, slice_equilibrium_tp},
    {"equilibrium_hp", 5, 0, {NULL}, NULL, slice_equilibrium_hp},
    {"equilibrium_sp", 5, 0, {NULL}, NULL, slice_equilibrium_sp},
    {"equilibrium_newton_work_len", 2, 1, {NULL}, call_equilibrium_newton_work_len, NULL},
    {"equilibrium_derivatives_work_len", 2, 1, {NULL}, call_equilibrium_derivatives_work_len, NULL},
    {"equilibrium_condensed_work_len", 2, 1, {NULL}, call_equilibrium_condensed_work_len, NULL},
    {"equilibrium_ions_work_len", 2, 1, {NULL}, call_equilibrium_ions_work_len, NULL},
    {"equilibrium_newton_tp", 5, 0, {NULL}, NULL, slice_equilibrium_newton_tp},
    {"equilibrium_newton_hp", 6, 0, {NULL}, NULL, slice_equilibrium_newton_hp},
    {"equilibrium_newton_sp", 6, 0, {NULL}, NULL, slice_equilibrium_newton_sp},
    {"equilibrium_derivatives", 5, 0, {NULL}, NULL, slice_equilibrium_derivatives},
    {"equilibrium_sound_speed", 6, 0, {NULL}, NULL, slice_equilibrium_sound_speed},
    {"equilibrium_condensed_tp", 6, 0, {NULL}, NULL, slice_equilibrium_condensed_tp},
    {"equilibrium_ions_tp", 7, 0, {NULL}, NULL, slice_equilibrium_ions_tp},
    {"solve_dense", 3, 0, {NULL}, NULL, slice_solve_dense},
    {"mixture_u_r", 3, 0, {NULL}, NULL, slice_mixture_u_r},
    {"flame_temperature_hp", 4, 0, {NULL}, NULL, slice_flame_temperature_hp},
    {"flame_temperature_uv", 4, 0, {NULL}, NULL, slice_flame_temperature_uv},
    {"explosion_pressure_ratio", 4, 0, {NULL}, NULL, slice_explosion_pressure_ratio},
    {"flame_temperature_hp_loss", 5, 0, {NULL}, NULL, slice_flame_temperature_hp_loss},
    {"preheat_temperature_hp", 4, 0, {NULL}, NULL, slice_preheat_temperature_hp},
    {"cj_detonation", 2, 4, {"mach", "p_ratio", "rho_ratio", "t_ratio"}, call_cj_detonation, NULL},
    {"element_totals", 3, 0, {NULL}, NULL, slice_element_totals},
    {"stoichiometric_ratio", 3, 0, {NULL}, NULL, slice_stoichiometric_ratio},
    {"equivalence_ratio", 4, 0, {NULL}, NULL, slice_equivalence_ratio},
    {"reaction_h_r", 3, 0, {NULL}, NULL, slice_reaction_h_r},
    {"reaction_ln_kp", 3, 0, {NULL}, NULL, slice_reaction_ln_kp},
    {"reaction_s_r", 3, 0, {NULL}, NULL, slice_reaction_s_r},
    {"reaction_cp_r", 3, 0, {NULL}, NULL, slice_reaction_cp_r},
    {"reaction_ln_kc", 4, 0, {NULL}, NULL, slice_reaction_ln_kc},
    {"arrhenius_rate", 4, 1, {NULL}, call_arrhenius_rate, NULL},
    {"reverse_rate_constant", 2, 1, {NULL}, call_reverse_rate_constant, NULL},
    {"rate_of_progress", 4, 0, {NULL}, NULL, slice_rate_of_progress},
    {"reflected_shock", 2, 4, {"mach", "p_ratio", "rho_ratio", "t_ratio"}, call_reflected_shock, NULL},
    {"rocket_finite_area", 9, 0, {NULL}, NULL, slice_rocket_finite_area},
    {"rocket_finite_area_with_options", 10, 0, {NULL}, NULL, slice_rocket_finite_area_with_options},
    {"frozen_gamma", 3, 0, {NULL}, NULL, slice_frozen_gamma},
    {"frozen_sound_speed", 4, 0, {NULL}, NULL, slice_frozen_sound_speed},
    {"rocket_frozen", 5, 0, {NULL}, NULL, slice_rocket_frozen},
    {"characteristic_velocity", 3, 1, {NULL}, call_characteristic_velocity, NULL},
    {"thrust_coefficient", 4, 1, {NULL}, call_thrust_coefficient, NULL},
    {"exhaust_velocity", 4, 1, {NULL}, call_exhaust_velocity, NULL},
    {"area_ratio_from_mach", 2, 1, {NULL}, call_area_ratio_from_mach, NULL},
    {"pressure_ratio_from_mach", 2, 1, {NULL}, call_pressure_ratio_from_mach, NULL},
    {"mach_from_area_ratio", 3, 1, {NULL}, call_mach_from_area_ratio, NULL},
    {"normal_shock", 2, 5, {"mach", "p_ratio", "rho_ratio", "t_ratio", "p0_ratio"}, call_normal_shock, NULL},
    {"mach_from_shock_pressure_ratio", 2, 1, {NULL}, call_mach_from_shock_pressure_ratio, NULL},
    {"rocket_shifting", 7, 0, {NULL}, NULL, slice_rocket_shifting},
    {"falloff_rate_lindemann", 3, 1, {NULL}, call_falloff_rate_lindemann, NULL},
    {"falloff_rate_troe", 9, 1, {NULL}, call_falloff_rate_troe, NULL},
    {"falloff_rate_sri", 9, 1, {NULL}, call_falloff_rate_sri, NULL},
};
