/* Stateless MEX dispatch; the generated adapters call only the C ABI. */
#include <mex.h>
#include <stdbool.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_combustion.h"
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
    for (size_t idx = 0; idx < mxGetNumberOfElements(prhs[1]); ++idx) {
        double args[8] = {0};
        double values[9] = {0};
        for (int arg = 0; arg < binding->inputs; ++arg) {
            args[arg] = narrow ? (double)((const float *)mxGetData(prhs[arg + 1]))[idx] :
                                        ((const double *)mxGetData(prhs[arg + 1]))[idx];
        }
        const int32_t code = binding->call(args, narrow, values, detail);
        if (code != 0) {
            if (result != NULL) { mxDestroyArray(result); }
            else { mxDestroyArray(arrays[0]); }
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
        for (int field = 0; field < binding->outputs; ++field) {
            if (narrow) { ((float *)mxGetData(arrays[field]))[idx] = (float)values[field]; }
            else { ((double *)mxGetData(arrays[field]))[idx] = values[field]; }
        }
    }
    return result == NULL ? arrays[0] : result;
}
static mxArray *evaluate_slice(const Binding *binding, int nrhs, const mxArray *prhs[],
                               RmCombustionErrorDetail *detail) {
    if (nrhs != binding->inputs + 1) { bad_input("Wrong argument count"); }
    bool narrow = false;
    for (int arg = 1; arg < nrhs; ++arg) { narrow = narrow || has_single(prhs[arg]); }
    return binding->slice(prhs + 1, narrow, detail);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[100];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Expected a function name");
    }
    if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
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
            RmCombustionErrorDetail detail = {0};
            if (bindings[idx].slice != NULL) {
                plhs[0] = evaluate_slice(&bindings[idx], nrhs, prhs, &detail);
            } else {
                check_inputs(&bindings[idx], nrhs, prhs);
                plhs[0] = evaluate(&bindings[idx], prhs, &detail);
            }
            if (detail.code != 0 && nlhs > 1) {
                mxDestroyArray(plhs[1]);
                plhs[1] = error_result(&detail);
            }
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Unknown function: %s", name);
}
