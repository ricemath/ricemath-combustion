#include "xll_abi.h"
#include <libloaderapi.h>
#include <minwindef.h>
#include <stddef.h>
#include <corecrt.h>
#include <stdio.h>
#include <string.h>
/* Separate translation unit linked with the console harness. */
int docs_check(HMODULE dll, const unsigned *registrations, size_t count);
static const char *const expected[] = {
#define UDF(fn, id, shape, help) "COMBUSTION." #id,
#include "udf_list.h"
#undef UDF
};
#define DOC_LINES 4
#define DOC_WIDTH 160
static int docs_value(char *line, const char *label, const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    int count = snprintf(line, DOC_WIDTH, "%s = %.12g", label, value->val.num);
    return count > 0 && count < DOC_WIDTH;
}
static int docs_example(HMODULE dll, char lines[DOC_LINES][DOC_WIDTH]) {
    XLOPER12 *(WINAPI *length)(double, double);
    XLOPER12 *(WINAPI *rate)(double, double, double, double);
    XLOPER12 *(WINAPI *area)(double, double);
    FARPROC p = GetProcAddress(dll, "xll_equilibrium_work_len");
    if (p == NULL) { return 0; }
    (void)memcpy((void *)&length, (const void *)&p, sizeof p);
    p = GetProcAddress(dll, "xll_arrhenius_rate");
    if (p == NULL) { return 0; }
    (void)memcpy((void *)&rate, (const void *)&p, sizeof p);
    p = GetProcAddress(dll, "xll_area_ratio_from_mach");
    if (p == NULL) { return 0; }
    (void)memcpy((void *)&area, (const void *)&p, sizeof p);
    if (!docs_value(lines[0], "COMBUSTION.EQUILIBRIUM_WORK_LEN(1,1)", length(1, 1)) ||
        !docs_value(lines[1], "COMBUSTION.ARRHENIUS_RATE(2,0,0,300)", rate(2, 0, 0, 300)) ||
        !docs_value(lines[2], "COMBUSTION.AREA_RATIO_FROM_MACH(1.4,2)", area(1.4, 2))) { return 0; }
    const XLOPER12 *bad = area(1, 2);
    if (bad == NULL || bad->xltype != xltypeErr || bad->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], DOC_WIDTH, "COMBUSTION.AREA_RATIO_FROM_MACH(1,2) = #NUM!");
    for (size_t i = 0; i < DOC_LINES; ++i) { (void)puts(lines[i]); }
    return 1;
}
static int docs_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t n = strcspn(line, "\r\n");
    if (n >= capacity - 1) { return 0; }
    line[n] = '\0'; return 1;
}
static int docs_compare(FILE *file, char lines[DOC_LINES][DOC_WIDTH], size_t *line_number) {
    char line[DOC_WIDTH];
    for (size_t i = 0; i <= DOC_LINES; ++i) {
        ++*line_number;
        const char *want = i == DOC_LINES ? "```" : lines[i];
        if (!docs_line(file, line, sizeof line)) {
            (void)printf("docs/excel-xll.md:%lu: missing line; expected: %s\n", (unsigned long)*line_number, want); return 0;
        }
        if (strcmp(line, want) != 0) {
            (void)printf("docs/excel-xll.md:%lu: first differing line\n  document: %s\n  XLL: %s\n", (unsigned long)*line_number, line, want); return 0;
        }
    }
    return 1;
}
static int docs_registered(FILE *file, const unsigned *registrations) {
    char line[2048]; unsigned found[sizeof expected / sizeof expected[0]] = {0};
    while (docs_line(file, line, sizeof line)) {
        for (size_t i = 0; i < sizeof expected / sizeof expected[0]; ++i) {
            char prefix[DOC_WIDTH]; (void)snprintf(prefix, sizeof prefix, "| `%s` |", expected[i]);
            if (strncmp(line, prefix, strlen(prefix)) == 0) { ++found[i]; }
        }
        if (strstr(line, "TODO") != NULL) { (void)puts("docs/excel-xll.md: unresolved TODO"); return 0; }
    }
    for (size_t i = 0; i < sizeof found / sizeof found[0]; ++i) {
        if (found[i] != 1 || registrations[i] != 1) {
            (void)printf("docs/excel-xll.md: expected one registered function row for %s; found %u\n", expected[i], found[i]); return 0;
        }
    }
    return feof(file) != 0 && ferror(file) == 0;
}
int docs_check(HMODULE dll, const unsigned *registrations, size_t count) {
    if (registrations == NULL || count != sizeof expected / sizeof expected[0]) { return 0; }
    char lines[DOC_LINES][DOC_WIDTH];
    if (!docs_example(dll, lines)) { (void)puts("XLL documentation example failed"); return 0; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)puts("docs/excel-xll.md: cannot open document"); return 0; }
    int ok = docs_registered(file, registrations);
    if (fseek(file, 0, SEEK_SET) != 0) { (void)fclose(file); return 0; }
    char line[2048]; size_t line_number = 0; int block = 0;
    while (docs_line(file, line, sizeof line)) {
        ++line_number;
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") != 0) { continue; }
        ++line_number;
        block = docs_line(file, line, sizeof line) && strcmp(line, "```text") == 0;
        if (block) { block = docs_compare(file, lines, &line_number); }
        break;
    }
    if (!block) { (void)puts("docs/excel-xll.md: example block missing or different"); }
    if (fclose(file) != 0) { return 0; }
    return ok && block;
}
