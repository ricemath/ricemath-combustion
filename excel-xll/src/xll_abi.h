/* Own interoperability declarations for 64-bit Windows only; no SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
_Static_assert(sizeof(void *) == 8, "64-bit Windows required");
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union { double num; XCHAR *str; int32_t err; int32_t integer;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24]; } val;
    uint32_t xltype;
};
/* The largest ABI union arm is 24 bytes. A 4-byte tag follows; 8-byte
 * union alignment adds 4 trailing bytes, giving 32 bytes in Win64. */
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel tag offset");
_Static_assert(sizeof(XLOPER12) == 32, "Excel value size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial + 2,
       xlGetName = xlSpecial + 9, xlfRegister = 149 };
typedef int (WINAPI *Excel12vFn)(int, XLOPER12 *, int, XLOPER12 **);
#define TYPES_dense "QBQQ$"
#define TYPES_length "QBB$"
#define TYPES_equilibrium "QQBBQQQ$"
#define TYPES_mixture "QQQB$"
#endif
