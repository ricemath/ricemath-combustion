/* Stateless MEX dispatch; the generated adapters call only the C ABI. */
#include <mex.h>
#include <stdbool.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_combustion.h"
#include "ricemath_combustion_uncertain.h"
typedef struct {
    const char *name;
    int inputs;
    int outputs;
    const char *fields[9];
    int32_t (*call)(const double *, bool, double *, RmCombustionErrorDetail *);
    mxArray *(*slice)(const mxArray **, bool, RmCombustionErrorDetail *);
} Binding;
static double checked_integer(double value, bool count) {
    if (!isfinite(value) || floor(value) != value ||
        (count ? (value < 0 || value >= (double)SIZE_MAX) :
                 (value < INT32_MIN || value > INT32_MAX))) {
        mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Integer argument out of range");
    }
    return value;
}
static void bad_input(const char *text) {
    mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "%s", text);
}
static const mxArray *required_field(const mxArray *s, mwIndex idx, const char *name) {
    const mxArray *v = mxIsStruct(s) ? mxGetField(s, idx, name) : NULL;
    if (v == NULL) { bad_input("Missing struct field"); }
    return v;
}
static void validate_numeric(const mxArray *v) {
    if ((!mxIsSingle(v) && !mxIsDouble(v)) || mxIsComplex(v) || mxIsSparse(v) ||
        mxGetNumberOfDimensions(v) != 2 ||
        (mxGetM(v) > 1 && mxGetN(v) > 1)) { bad_input("Expected a real vector"); }
}
static double scalar_input(const mxArray *v) {
    validate_numeric(v);
    if (mxGetNumberOfElements(v) != 1) { bad_input("Expected a scalar"); }
    return mxGetScalar(v);
}
static bool has_single(const mxArray *v) {
    if (mxIsSingle(v)) { return true; }
    if (mxIsStruct(v)) {
        for (size_t i = 0; i < mxGetNumberOfElements(v); ++i) {
            for (int f = 0; f < mxGetNumberOfFields(v); ++f) {
                const mxArray *field = mxGetFieldByNumber(v, (mwIndex)i, f);
                if (field != NULL && has_single(field)) { return true; }
            }
        }
    }
    return false;
}
static void *vector_input(const mxArray *v, bool narrow) {
    validate_numeric(v);
    const size_t n = mxGetNumberOfElements(v);
    void *p = mxCalloc(n ? n : 1, narrow ? sizeof(float) : sizeof(double));
    for (size_t i = 0; i < n; ++i) {
        const double x = mxIsSingle(v) ? (double)((const float *)mxGetData(v))[i] :
                                                   ((const double *)mxGetData(v))[i];
        if (narrow) { ((float *)p)[i] = (float)x; } else { ((double *)p)[i] = x; }
    }
    return p;
}
static mxArray *vector_result(const void *p, size_t n, bool narrow) {
    mxArray *v = mxCreateNumericMatrix((mwSize)n, 1, narrow ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (n != 0) { memcpy(mxGetData(v), p, n * (narrow ? sizeof(float) : sizeof(double))); }
    return v;
}
static mxArray *numeric_result(double x, bool narrow) {
    const float small = (float)x;
    return vector_result(narrow ? (const void *)&small : (const void *)&x, 1, narrow);
}
static void set_result(mxArray *s, const char *name, mxArray *v) {
    const int f = mxAddField(s, name);
    mxSetFieldByNumber(s, 0, f, v);
}
typedef struct { const mxArray *handle; bool failed; } Callback;
static double eval_thermo(void *ctx, int32_t kind, double t) {
    Callback *c = ctx;
    if (c->failed) { return NAN; }
    mxArray *rhs[] = {mxDuplicateArray(c->handle), mxCreateDoubleScalar((double)kind),
                     mxCreateDoubleScalar(t)};
    mxArray *out = NULL;
    mxArray *trap = mexCallMATLABWithTrap(1, &out, 3, rhs, "feval");
    c->failed = trap != NULL || out == NULL || (!mxIsDouble(out) && !mxIsSingle(out)) ||
                mxIsComplex(out) || mxGetNumberOfElements(out) != 1;
    const double value = c->failed ? (double)NAN : mxGetScalar(out);
    for (int i = 0; i < 3; ++i) { mxDestroyArray(rhs[i]); }
    if (out != NULL) { mxDestroyArray(out); }
    if (trap != NULL) { mxDestroyArray(trap); }
    return value;
}
static float eval_thermo_f32(void *ctx, int32_t kind, float t) {
    return (float)eval_thermo(ctx, kind, (double)t);
}
static void *thermo_data(const mxArray *v, bool narrow) {
    const size_t n = mxGetNumberOfElements(v);
    if (!mxIsStruct(v)) { bad_input("Expected thermo struct array"); }
    void *p = mxCalloc(n ? n : 1, narrow ? sizeof(RmCombustionThermo_f32) : sizeof(RmCombustionThermo));
    Callback *ctx = mxCalloc(n ? n : 1, sizeof(Callback));
    for (size_t i = 0; i < n; ++i) {
        ctx[i].handle = required_field(v, (mwIndex)i, "eval");
        if (!mxIsClass(ctx[i].handle, "function_handle")) { bad_input("Expected eval function handle"); }
        const double lo = scalar_input(required_field(v, (mwIndex)i, "t_low"));
        const double hi = scalar_input(required_field(v, (mwIndex)i, "t_high"));
        if (narrow) {
            const RmCombustionThermo_f32 th = {&ctx[i], (float)lo, (float)hi, eval_thermo_f32};
            ((RmCombustionThermo_f32 *)p)[i] = th;
        } else {
            const RmCombustionThermo th = {&ctx[i], lo, hi, eval_thermo};
            ((RmCombustionThermo *)p)[i] = th;
        }
    }
    return p;
}
static mxArray *error_result(const RmCombustionErrorDetail *detail) {
    mxArray *err = mxCreateStructMatrix(1, 1, 0, NULL);
    set_result(err, "status", mxCreateDoubleScalar((double)detail->code));
    set_result(err, "kind_name", mxCreateString(rm_combustion_error_kind_name(detail->code)));
    if (detail->field[0] != '\0') { set_result(err, "field", mxCreateString(detail->field)); }
    if (detail->reason[0] != '\0') { set_result(err, "reason", mxCreateString(detail->reason)); }
    const char *names[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double values[] = {detail->expected_value, detail->found_value};
    for (unsigned int i = 0; i < 5; ++i) {
        if ((detail->set & (1U << i)) == 0) { continue; }
        mxArray *v = mxCreateNumericMatrix(1, 1, i < 3 ? mxUINT64_CLASS : mxDOUBLE_CLASS, mxREAL);
        if (i < 3) { *(uint64_t *)mxGetData(v) = integers[i]; }
        else { *(double *)mxGetData(v) = values[i - 3]; }
        set_result(err, names[i], v);
    }
    return err;
}
#include "ricemath_combustion_mex_table.h"
static void check_inputs(const Binding *binding, int nrhs, const mxArray *prhs[]) {
    if (nrhs != binding->inputs + 1) {
        mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Wrong argument count");
    }
    for (int arg = 1; arg < nrhs; ++arg) {
        if ((!mxIsDouble(prhs[arg]) && !mxIsSingle(prhs[arg])) ||
            mxIsComplex(prhs[arg]) || mxIsSparse(prhs[arg]) ||
            mxGetClassID(prhs[arg]) != mxGetClassID(prhs[1]) ||
            mxGetNumberOfDimensions(prhs[arg]) != mxGetNumberOfDimensions(prhs[1]) ||
            memcmp(mxGetDimensions(prhs[arg]), mxGetDimensions(prhs[1]),
                   (size_t)mxGetNumberOfDimensions(prhs[1]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Expected matching real arrays");
        }
    }
}
static mxArray *evaluate(const Binding *binding, const mxArray *prhs[],
                         RmCombustionErrorDetail *detail) {
    const bool narrow = mxIsSingle(prhs[1]);
    mxArray *arrays[9] = {NULL};
    const char *fields[9];
    memcpy((void *)fields, (const void *)binding->fields, sizeof(fields));
    mxArray *result = binding->fields[0] == NULL ? NULL :
        mxCreateStructMatrix(1, 1, binding->outputs, fields);
    for (int field = 0; field < binding->outputs; ++field) {
        arrays[field] = mxCreateNumericArray(mxGetNumberOfDimensions(prhs[1]),
            mxGetDimensions(prhs[1]), mxGetClassID(prhs[1]), mxREAL);
        if (result != NULL) { mxSetFieldByNumber(result, 0, field, arrays[field]); }
    }
    result = result == NULL ? arrays[0] : result;
    for (size_t idx = 0; idx < mxGetNumberOfElements(prhs[1]); ++idx) {
        double args[9] = {0};
        double values[9] = {0};
        for (int arg = 0; arg < binding->inputs; ++arg) {
            args[arg] = narrow ? (double)((const float *)mxGetData(prhs[arg + 1]))[idx] :
                                        ((const double *)mxGetData(prhs[arg + 1]))[idx];
        }
        const int32_t code = binding->call(args, narrow, values, detail);
        if (code != 0) {
            mxDestroyArray(result);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        for (int field = 0; field < binding->outputs; ++field) {
            if (narrow) { ((float *)mxGetData(arrays[field]))[idx] = (float)values[field]; }
            else { ((double *)mxGetData(arrays[field]))[idx] = values[field]; }
        }
    }
    return result;
}
static mxArray *evaluate_slice(const Binding *binding, int nrhs, const mxArray *prhs[],
                               RmCombustionErrorDetail *detail) {
    if (nrhs != binding->inputs + 1) { bad_input("Wrong argument count"); }
    bool narrow = false;
    for (int arg = 1; arg < nrhs; ++arg) { narrow = narrow || has_single(prhs[arg]); }
    return binding->slice(prhs + 1, narrow, detail);
}

/* Uncertain calls: ('uncertain', name, values, std_devs, flag) gives one row for each output:
   value, std_dev, note, then the gradient. The inputs are independent (no correlation). */
typedef int32_t (*PropFn)(const double *, const double *, int32_t, double *, double *, int32_t *,
                          double *, RmCombustionErrorDetail *);
typedef struct { const char *name; int inputs; int outputs; PropFn call; } PropBinding;
#define PROP_PLAIN(fn) \
    static int32_t prop_##fn(const double *v, const double *s, int32_t flag, double *ov, \
                             double *os, int32_t *on, double *og, RmCombustionErrorDetail *d) { \
        (void)flag; \
        return rm_combustion_##fn##_propagate(v, s, NULL, ov, os, on, og, d); \
    }
PROP_PLAIN(arrhenius_rate)
PROP_PLAIN(reverse_rate_constant)
PROP_PLAIN(characteristic_velocity)
PROP_PLAIN(thrust_coefficient)
PROP_PLAIN(exhaust_velocity)
PROP_PLAIN(area_ratio_from_mach)
PROP_PLAIN(pressure_ratio_from_mach)
PROP_PLAIN(mach_from_shock_pressure_ratio)
PROP_PLAIN(falloff_rate_lindemann)
PROP_PLAIN(cj_detonation)
PROP_PLAIN(normal_shock)
PROP_PLAIN(reflected_shock)
static int32_t prop_mach_from_area_ratio(const double *v, const double *s, int32_t flag, double *ov,
                                         double *os, int32_t *on, double *og,
                                         RmCombustionErrorDetail *d) {
    return rm_combustion_mach_from_area_ratio_propagate(v, s, NULL, flag, ov, os, on, og, d);
}
static const PropBinding prop_bindings[] = {
    {"arrhenius_rate", 4, 1, prop_arrhenius_rate},
    {"reverse_rate_constant", 2, 1, prop_reverse_rate_constant},
    {"characteristic_velocity", 3, 1, prop_characteristic_velocity},
    {"thrust_coefficient", 4, 1, prop_thrust_coefficient},
    {"exhaust_velocity", 4, 1, prop_exhaust_velocity},
    {"area_ratio_from_mach", 2, 1, prop_area_ratio_from_mach},
    {"pressure_ratio_from_mach", 2, 1, prop_pressure_ratio_from_mach},
    {"mach_from_area_ratio", 2, 1, prop_mach_from_area_ratio},
    {"mach_from_shock_pressure_ratio", 2, 1, prop_mach_from_shock_pressure_ratio},
    {"falloff_rate_lindemann", 3, 1, prop_falloff_rate_lindemann},
    {"cj_detonation", 2, 4, prop_cj_detonation},
    {"normal_shock", 2, 5, prop_normal_shock},
    {"reflected_shock", 2, 4, prop_reflected_shock},
};
static const char *uncertain_kind_name(int32_t code) {
    switch (code & 255) {
    case RM_COMBUSTION_BAD_STD_DEV: return "bad_std_dev";
    case RM_COMBUSTION_BAD_CORRELATION: return "bad_correlation";
    case RM_COMBUSTION_UNAVAILABLE: return "unavailable";
    default: return rm_combustion_error_kind_name(code);
    }
}
static void uncertain_call(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[100];
    if (nrhs != 5 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof(name)) != 0) {
        bad_input("Wrong argument count");
    }
    for (size_t idx = 0; idx < sizeof(prop_bindings) / sizeof(prop_bindings[0]); ++idx) {
        const PropBinding *b = &prop_bindings[idx];
        if (strcmp(name, b->name) != 0) { continue; }
        const size_t n = (size_t)b->inputs;
        const size_t m = (size_t)b->outputs;
        if (!mxIsDouble(prhs[2]) || !mxIsDouble(prhs[3]) || mxGetNumberOfElements(prhs[2]) != n ||
            mxGetNumberOfElements(prhs[3]) != n) { bad_input("Expected real vectors"); }
        const double *v = mxGetPr(prhs[2]);
        const double *s = mxGetPr(prhs[3]);
        const double flag = mxGetScalar(prhs[4]);
        double ov[5] = {0};
        double os[5] = {0};
        double og[40] = {0};
        int32_t on[5] = {0};
        RmCombustionErrorDetail detail = {0};
        const int32_t code = b->call(v, s, flag != 0.0 ? 1 : 0, ov, os, on, og, &detail);
        if (code != 0) {
            plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
            if (nlhs > 1) {
                mxDestroyArray(plhs[1]);
                plhs[1] = error_result(&detail);
                set_result(plhs[1], "kind_name", mxCreateString(uncertain_kind_name(code)));
            }
            return;
        }
        plhs[0] = mxCreateDoubleMatrix((mwSize)m, (mwSize)(n + 3), mxREAL);
        double *out = mxGetPr(plhs[0]);
        for (size_t k = 0; k < m; ++k) {
            out[k] = ov[k];
            out[m + k] = os[k];
            out[2 * m + k] = (double)on[k];
            for (size_t j = 0; j < n; ++j) { out[(3 + j) * m + k] = og[k * n + j]; }
        }
        return;
    }
    mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Unknown function: %s", name);
}
static void run_binding(const Binding *binding, int nlhs, mxArray *plhs[], int nrhs,
                        const mxArray *prhs[]) {
    RmCombustionErrorDetail detail = {0};
    if (binding->slice != NULL) {
        plhs[0] = evaluate_slice(binding, nrhs, prhs, &detail);
    } else {
        check_inputs(binding, nrhs, prhs);
        plhs[0] = evaluate(binding, prhs, &detail);
    }
    if (detail.code != 0 && nlhs > 1) {
        mxDestroyArray(plhs[1]);
        plhs[1] = error_result(&detail);
    }
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[100];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Expected a function name");
    }
    if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (strcmp(name, "uncertain") == 0) {
        uncertain_call(nlhs, plhs, nrhs, prhs);
        return;
    }
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_combustion_version());
        return;
    }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        const size_t count = sizeof(bindings) / sizeof(bindings[0]);
        plhs[0] = mxCreateCellMatrix((mwSize)(count + 1), 1);
        for (size_t idx = 0; idx < count; ++idx) {
            mxSetCell(plhs[0], (mwIndex)idx, mxCreateString(bindings[idx].name));
        }
        mxSetCell(plhs[0], (mwIndex)count, mxCreateString("version"));
        return;
    }
    for (size_t idx = 0; idx < sizeof(bindings) / sizeof(bindings[0]); ++idx) {
        if (strcmp(name, bindings[idx].name) == 0) {
            run_binding(&bindings[idx], nlhs, plhs, nrhs, prhs);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Unknown function: %s", name);
}
