/* Windows host: registration and direct C parity, without Excel. */
#include "xll_abi.h"
#include "ricemath_combustion.h"
#include <stdio.h>
#include <string.h>
static unsigned registrations;
static int failures;
static void check(int ok) { if (!ok) { ++failures; } }
static int equal(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s); if (v->xltype != xltypeStr || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } } return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = name; }
    else if (fn == xlCoerce && count == 2) { *out = *args[0]; }
    else if (fn == xlfRegister && count >= 10) {
        unsigned match = 0;
#define UDF(c, id, shape, help) if (equal(args[1], "xll_" #c) && equal(args[2], TYPE_##shape) && equal(args[3], "COMBUSTION." #id)) { ++match; }
#include "udf_list.h"
#undef UDF
        check(match == 1); check(equal(args[6], "ricemath combustion")); ++registrations;
        out->xltype = xltypeNum; out->val.num = registrations;
    } else if (fn != xlFree) { return 1; }
    return xlretSuccess;
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    HMODULE dll = LoadLibraryA(argv[1]); if (dll == NULL) { return 1; }
    int (WINAPI *open_addin)(void) = NULL; FARPROC proc = GetProcAddress(dll, "xlAutoOpen");
    memcpy(&open_addin, &proc, sizeof(open_addin)); if (open_addin == NULL) { return 1; }
    check(open_addin() == 1); check(registrations == 4);
    printf("XLL: %u registrations, %d failures\n", registrations, failures);
    return failures != 0;
}
