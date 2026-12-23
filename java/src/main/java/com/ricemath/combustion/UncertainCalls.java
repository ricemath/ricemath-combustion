package com.ricemath.combustion;

import java.lang.System.Logger;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/** The calls of the C functions with the ending _propagate. */
final class UncertainCalls {
    private static final Logger LOG = System.getLogger("com.ricemath.combustion");
    private static final MemoryLayout DETAIL = MemoryLayout.structLayout(
            ValueLayout.JAVA_INT.withName("code"),
            ValueLayout.JAVA_INT.withName("set"),
            ValueLayout.JAVA_LONG.withName("expected"),
            ValueLayout.JAVA_LONG.withName("found"),
            ValueLayout.JAVA_LONG.withName("index"),
            ValueLayout.JAVA_DOUBLE.withName("expected_value"),
            ValueLayout.JAVA_DOUBLE.withName("found_value"),
            MemoryLayout.sequenceLayout(32, ValueLayout.JAVA_BYTE).withName("field"),
            MemoryLayout.sequenceLayout(128, ValueLayout.JAVA_BYTE).withName("reason"));

    private UncertainCalls() { }

    static double[] values(Measured... m) {
        double[] v = new double[m.length];
        for (int i = 0; i < m.length; i++) {
            v[i] = m[i].value();
        }
        return v;
    }

    static double[] devs(Measured... m) {
        double[] v = new double[m.length];
        for (int i = 0; i < m.length; i++) {
            v[i] = m[i].stdDev();
        }
        return v;
    }

    private static void checkStdDev(String[] inputs, double[] sd) {
        for (int i = 0; i < sd.length; i++) {
            if (!(sd[i] >= 0.0) || Double.isInfinite(sd[i])) {
                throw CombustionException.named(ErrorKind.BAD_STD_DEV, "std_dev",
                        "std_dev of " + inputs[i] + " is negative, infinite or NaN: " + sd[i]);
            }
        }
    }

    private static MemorySegment matrix(Arena arena, double[][] corr, int n) {
        if (corr == null) {
            return MemorySegment.NULL;
        }
        if (corr.length != n) {
            throw CombustionException.named(ErrorKind.BAD_CORRELATION, "corr",
                    "the correlation matrix must be " + n + " x " + n);
        }
        MemorySegment seg = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) n * n);
        for (int i = 0; i < n; i++) {
            if (corr[i] == null || corr[i].length != n) {
                throw CombustionException.named(ErrorKind.BAD_CORRELATION, "corr",
                        "the correlation matrix must be " + n + " x " + n);
            }
            for (int j = 0; j < n; j++) {
                seg.setAtIndex(ValueLayout.JAVA_DOUBLE, (long) i * n + j, corr[i][j]);
            }
        }
        return seg;
    }

    private static String inputAt(String[] inputs, int note) {
        int position = note >>> 8;
        return position >= 1 && position <= inputs.length ? inputs[position - 1] : "";
    }

    /** Calls cname + "_propagate". supersonic is -1 when the function has no such argument. */
    static Uncertain[] propagate(String cname, String[] inputs, String[] outputs, double[] value, double[] sd,
            double[][] corr, int supersonic) {
        int n = inputs.length;
        if (value == null || sd == null || value.length != n || sd.length != n) {
            throw CombustionException.named(ErrorKind.INVALID_INPUT, "value",
                    "value and std_dev need " + n + " numbers (" + String.join(", ", inputs) + ")");
        }
        checkStdDev(inputs, sd);
        int m = outputs.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, value);
            MemorySegment s = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, sd);
            MemorySegment c = matrix(arena, corr, n);
            MemorySegment ov = arena.allocate(ValueLayout.JAVA_DOUBLE, m);
            MemorySegment os = arena.allocate(ValueLayout.JAVA_DOUBLE, m);
            MemorySegment on = arena.allocate(ValueLayout.JAVA_INT, m);
            MemorySegment og = arena.allocate(ValueLayout.JAVA_DOUBLE, (long) m * n);
            int status;
            if (supersonic < 0) {
                status = Library.call(cname + "_propagate", FunctionDescriptor.of(ValueLayout.JAVA_INT,
                        ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                        ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS),
                        v, s, c, ov, os, on, og, detail);
            } else {
                status = Library.call(cname + "_propagate", FunctionDescriptor.of(ValueLayout.JAVA_INT,
                        ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_INT,
                        ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                        ValueLayout.ADDRESS), v, s, c, supersonic, ov, os, on, og, detail);
            }
            if (status != 0) {
                throw CombustionException.fromDetail(status, detail);
            }
            return read(inputs, outputs, ov, os, on, og);
        }
    }

    private static Uncertain[] read(String[] inputs, String[] outputs, MemorySegment ov, MemorySegment os,
            MemorySegment on, MemorySegment og) {
        int n = inputs.length;
        List<String> warnings = new ArrayList<>();
        for (int k = 0; k < outputs.length; k++) {
            int note = on.getAtIndex(ValueLayout.JAVA_INT, k);
            if ((note & 255) == 1) {
                String text = "near_limit: input " + inputAt(inputs, note)
                        + " is within 2 standard deviations of its limit; the result is valid";
                if (!warnings.contains(text)) {
                    warnings.add(text);
                }
            }
        }
        Uncertain[] out = new Uncertain[outputs.length];
        for (int k = 0; k < out.length; k++) {
            int note = on.getAtIndex(ValueLayout.JAVA_INT, k);
            double[] g = new double[n];
            for (int i = 0; i < n; i++) {
                g[i] = og.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) k * n + i);
            }
            boolean ok = (note & 255) != 2;
            String near = inputAt(inputs, note);
            String reason = ok ? "" : "output " + outputs[k] + " is unavailable: a jump of the function lies within"
                    + " 2 standard deviations of the input" + (near.isEmpty() ? "" : " " + near);
            out[k] = new Uncertain(ov.getAtIndex(ValueLayout.JAVA_DOUBLE, k),
                    os.getAtIndex(ValueLayout.JAVA_DOUBLE, k), g, ok, reason, warnings);
        }
        if (!warnings.isEmpty()) {
            LOG.log(Logger.Level.WARNING, String.join("; ", warnings));
        }
        return out;
    }
}
