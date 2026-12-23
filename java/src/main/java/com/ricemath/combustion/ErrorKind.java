package com.ricemath.combustion;

/** The kind of an error that the library reports. */
public enum ErrorKind {
    /** An input is not valid. */
    INVALID_INPUT,
    /** An input is out of its range. */
    OUT_OF_RANGE,
    /** The problem has no solution. */
    NO_SOLUTION,
    /** The search did not finish in the allowed steps. */
    NO_CONVERGENCE,
    /** The matrix is singular. */
    SINGULAR,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The library stopped on an internal fault. */
    PANIC,
    /** The kind is not known. */
    UNKNOWN_ERROR,
    /** The C library file could not be loaded. */
    LIBRARY_NOT_FOUND,
    /** A standard deviation is negative, infinite or NaN. */
    BAD_STD_DEV,
    /** The correlation matrix is not valid. */
    BAD_CORRELATION,
    /** An output is unavailable (a jump), or no output is left. */
    UNAVAILABLE;

    static ErrorKind of(int code) {
        int kind = code & 0xff;
        if (kind >= 9 && kind <= 11) {
            return values()[kind];
        }
        return kind >= 1 && kind <= 8 ? values()[kind - 1] : UNKNOWN_ERROR;
    }
}
