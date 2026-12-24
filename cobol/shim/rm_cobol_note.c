/* Text of the note of an uncertain result for GnuCOBOL. A COBOL field has no terminator, so the
 * text is copied into the buffer of the caller and padded with spaces. The shim holds no state. */
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_combustion_uncertain.h"

void rm_cobol_note_text(int32_t note, char *buf, size_t len);

void rm_cobol_note_text(int32_t note, char *buf, size_t len) {
    const char *t = rm_combustion_note_text(note);
    size_t n = t ? strlen(t) : 0;
    if (n > len) n = len;
    if (n) memcpy(buf, t, n);
    memset(buf + n, ' ', len - n);
}
