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
} Binding;
static double checked_integer(double value, bool count) {
    if (!isfinite(value) || floor(value) != value ||
        (count ? (value < 0 || value >= (double)SIZE_MAX) :
                 (value < INT32_MIN || value > INT32_MAX))) {
        mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Integer argument out of range");
    }
    return value;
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
static mxArray *evaluate(const Binding *binding, const mxArray *prhs[]) {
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
        RmCombustionErrorDetail detail = {0};
        for (int arg = 0; arg < binding->inputs; ++arg) {
            args[arg] = narrow ? (double)((const float *)mxGetData(prhs[arg + 1]))[idx] :
                                        ((const double *)mxGetData(prhs[arg + 1]))[idx];
        }
        const int32_t code = binding->call(args, narrow, values, &detail);
        if (code != 0) {
            char identifier[100];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:combustion:%s",
                           rm_combustion_error_kind_name(code));
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
        }
        for (int field = 0; field < binding->outputs; ++field) {
            if (narrow) { ((float *)mxGetData(arrays[field]))[idx] = (float)values[field]; }
            else { ((double *)mxGetData(arrays[field]))[idx] = values[field]; }
        }
    }
    return result == NULL ? arrays[0] : result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[100];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Expected a function name");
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
            check_inputs(&bindings[idx], nrhs, prhs);
            plhs[0] = evaluate(&bindings[idx], prhs);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:combustion:invalid_input", "Unknown function: %s", name);
}
