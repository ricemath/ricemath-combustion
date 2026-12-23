package com.ricemath.combustion;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;

/** The error of a call. It holds the error kind and the fields of the error detail of the library. */
public final class CombustionException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    private static final int EXPECTED = 1;
    private static final int FOUND = 2;
    private static final int INDEX = 4;
    private static final int EXPECTED_VALUE = 8;
    private static final int FOUND_VALUE = 16;

    /** A field of the error. */
    private final ErrorKind kind;
    /** A field of the error. */
    private final int argument;
    /** A field of the error. */
    private final int set;
    /** A field of the error. */
    private final long expected;
    /** A field of the error. */
    private final long found;
    /** A field of the error. */
    private final long index;
    /** A field of the error. */
    private final double expectedValue;
    /** A field of the error. */
    private final double foundValue;
    /** A field of the error. */
    private final String field;
    /** A field of the error. */
    private final String reason;

    CombustionException(ErrorKind kind, String message) {
        this(kind, 0, 0, 0, 0, 0, 0, 0, "", message);
    }

    private CombustionException(ErrorKind kind, int argument, int set, long expected, long found, long index,
            double expectedValue, double foundValue, String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " (" + field + ")") + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.argument = argument;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }

    static CombustionException named(ErrorKind kind, String field, String reason) {
        return new CombustionException(kind, 0, 0, 0, 0, 0, 0, 0, field, reason);
    }

    static CombustionException fromDetail(int status, MemorySegment d) {
        int code = d.get(ValueLayout.JAVA_INT, 0);
        if (code == 0) {
            code = status;
        }
        return new CombustionException(ErrorKind.of(code), code >>> 8, d.get(ValueLayout.JAVA_INT, 4),
                d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16), d.get(ValueLayout.JAVA_LONG, 24),
                d.get(ValueLayout.JAVA_DOUBLE, 32), d.get(ValueLayout.JAVA_DOUBLE, 40),
                text(d, 48, 32), text(d, 80, 128));
    }

    private static String text(MemorySegment d, long offset, int size) {
        int n = 0;
        while (n < size && d.get(ValueLayout.JAVA_BYTE, offset + n) != 0) {
            n++;
        }
        byte[] b = new byte[n];
        MemorySegment.copy(d, ValueLayout.JAVA_BYTE, offset, b, 0, n);
        return new String(b, StandardCharsets.UTF_8);
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the 1-based position of the argument at fault, or 0.
     *
     * @return the position
     */
    public int argument() {
        return argument;
    }

    /**
     * Returns the name of the input at fault, or an empty text.
     *
     * @return the name
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason, or an empty text.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }

    /**
     * Tells if the library gave an expected count.
     *
     * @return true when {@link #expected()} is set
     */
    public boolean hasExpected() {
        return (set & EXPECTED) != 0;
    }

    /**
     * Returns the expected count; 0 when not set.
     *
     * @return the count
     */
    public long expected() {
        return expected;
    }

    /**
     * Tells if the library gave a found count.
     *
     * @return true when {@link #found()} is set
     */
    public boolean hasFound() {
        return (set & FOUND) != 0;
    }

    /**
     * Returns the found count; 0 when not set.
     *
     * @return the count
     */
    public long found() {
        return found;
    }

    /**
     * Tells if the library gave an index.
     *
     * @return true when {@link #index()} is set
     */
    public boolean hasIndex() {
        return (set & INDEX) != 0;
    }

    /**
     * Returns the index of the item at fault; 0 when not set.
     *
     * @return the index
     */
    public long index() {
        return index;
    }

    /**
     * Tells if the library gave an expected value.
     *
     * @return true when {@link #expectedValue()} is set
     */
    public boolean hasExpectedValue() {
        return (set & EXPECTED_VALUE) != 0;
    }

    /**
     * Returns the expected value; 0 when not set.
     *
     * @return the value
     */
    public double expectedValue() {
        return expectedValue;
    }

    /**
     * Tells if the library gave a found value.
     *
     * @return true when {@link #foundValue()} is set
     */
    public boolean hasFoundValue() {
        return (set & FOUND_VALUE) != 0;
    }

    /**
     * Returns the found value; 0 when not set.
     *
     * @return the value
     */
    public double foundValue() {
        return foundValue;
    }
}
