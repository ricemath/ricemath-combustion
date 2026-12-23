package com.ricemath.combustion;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.util.concurrent.atomic.AtomicReference;

/**
 * Combustion calculations over the ricemath combustion C library.
 *
 * <p>Each method makes one call into the library. Each call uses its own confined arena and
 * keeps no memory after it returns. The methods may be called from more than one thread.
 * Each function has a {@code double} form and a {@code float} form. You give the library the
 * data of each species through {@link Thermo}; the library holds no species data.
 */
@SuppressWarnings("restricted")
public final class Combustion {
    private Combustion() { }

    /** The kinds of the thermodynamic quantity that a species callback is asked for. */
    public static final class Quantity {
        /** Heat capacity at constant pressure divided by R. */
        public static final int CP_R = 0;
        /** Enthalpy divided by R times T. */
        public static final int H_RT = 1;
        /** Entropy divided by R. */
        public static final int S_R = 2;
        /** Gibbs energy divided by R times T. */
        public static final int G_RT = 3;

        private Quantity() { }
    }

    /** The callback that gives the properties of one species (double). */
    @FunctionalInterface
    public interface ThermoFn {
        /**
         * Gives one property of the species.
         *
         * @param quantity one of the constants of {@link Quantity}
         * @param t the temperature in K
         * @return the value of the property
         */
        double eval(int quantity, double t);
    }

    /** The callback that gives the properties of one species (float). */
    @FunctionalInterface
    public interface ThermoFnF32 {
        /**
         * Gives one property of the species.
         *
         * @param quantity one of the constants of {@link Quantity}
         * @param t the temperature in K
         * @return the value of the property
         */
        float eval(int quantity, float t);
    }

    /**
     * One species.
     *
     * @param tLow the lowest valid temperature in K
     * @param tHigh the highest valid temperature in K
     * @param eval the callback that gives the properties
     */
    public record Thermo(double tLow, double tHigh, ThermoFn eval) { }

    /**
     * One species, single precision.
     *
     * @param tLow the lowest valid temperature in K
     * @param tHigh the highest valid temperature in K
     * @param eval the callback that gives the properties
     */
    public record ThermoF32(float tLow, float tHigh, ThermoFnF32 eval) { }

    /**
     * The species and the elements of an equilibrium problem.
     *
     * @param thermo the species
     * @param formula the formula matrix, element by species
     * @param b the element totals
     */
    public record SpeciesSystem(Thermo[] thermo, double[] formula, double[] b) { }

    /**
     * The species and the elements of an equilibrium problem, single precision.
     *
     * @param thermo the species
     * @param formula the formula matrix, element by species
     * @param b the element totals
     */
    public record SpeciesSystemF32(ThermoF32[] thermo, float[] formula, float[] b) { }

    /**
     * The limits of an iterative solve.
     *
     * @param tol the tolerance
     * @param maxIter the largest count of iterations
     */
    public record Options(double tol, int maxIter) { }

    /**
     * The limits of an iterative solve, single precision.
     *
     * @param tol the tolerance
     * @param maxIter the largest count of iterations
     */
    public record OptionsF32(float tol, int maxIter) { }

    /**
     * The result of an equilibrium solve.
     *
     * @param t the t
     * @param nTotal the n total
     * @param iterations the iterations
     */
    public record Equilibrium(double t, double nTotal, int iterations) { }

    /**
     * The result of an equilibrium solve. Single precision.
     *
     * @param t the t
     * @param nTotal the n total
     * @param iterations the iterations
     */
    public record EquilibriumF32(float t, float nTotal, int iterations) { }

    /**
     * A detonation state.
     *
     * @param mach the mach
     * @param pRatio the p ratio
     * @param rhoRatio the rho ratio
     * @param tRatio the t ratio
     */
    public record Detonation(double mach, double pRatio, double rhoRatio, double tRatio) { }

    /**
     * A detonation state. Single precision.
     *
     * @param mach the mach
     * @param pRatio the p ratio
     * @param rhoRatio the rho ratio
     * @param tRatio the t ratio
     */
    public record DetonationF32(float mach, float pRatio, float rhoRatio, float tRatio) { }

    /**
     * Rocket performance.
     *
     * @param tChamber the t chamber
     * @param tThroat the t throat
     * @param ptPc the pt pc
     * @param tExit the t exit
     * @param velocityExit the velocity exit
     * @param areaRatio the area ratio
     * @param cstar the cstar
     * @param cf the cf
     * @param ispVacuum the isp vacuum
     */
    public record Rocket(double tChamber, double tThroat, double ptPc, double tExit, double velocityExit, double areaRatio, double cstar, double cf, double ispVacuum) { }

    /**
     * Rocket performance. Single precision.
     *
     * @param tChamber the t chamber
     * @param tThroat the t throat
     * @param ptPc the pt pc
     * @param tExit the t exit
     * @param velocityExit the velocity exit
     * @param areaRatio the area ratio
     * @param cstar the cstar
     * @param cf the cf
     * @param ispVacuum the isp vacuum
     */
    public record RocketF32(float tChamber, float tThroat, float ptPc, float tExit, float velocityExit, float areaRatio, float cstar, float cf, float ispVacuum) { }

    /**
     * A normal-shock state.
     *
     * @param mach the mach
     * @param pRatio the p ratio
     * @param rhoRatio the rho ratio
     * @param tRatio the t ratio
     * @param p0Ratio the p0 ratio
     */
    public record Shock(double mach, double pRatio, double rhoRatio, double tRatio, double p0Ratio) { }

    /**
     * A normal-shock state. Single precision.
     *
     * @param mach the mach
     * @param pRatio the p ratio
     * @param rhoRatio the rho ratio
     * @param tRatio the t ratio
     * @param p0Ratio the p0 ratio
     */
    public record ShockF32(float mach, float pRatio, float rhoRatio, float tRatio, float p0Ratio) { }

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
    private static final MemoryLayout THERMO = MemoryLayout.structLayout(
            ValueLayout.ADDRESS.withName("ctx"),
            ValueLayout.JAVA_DOUBLE.withName("t_low"),
            ValueLayout.JAVA_DOUBLE.withName("t_high"),
            ValueLayout.ADDRESS.withName("eval"));
    private static final MemoryLayout THERMO_F32 = MemoryLayout.structLayout(
            ValueLayout.ADDRESS.withName("ctx"),
            ValueLayout.JAVA_FLOAT.withName("t_low"),
            ValueLayout.JAVA_FLOAT.withName("t_high"),
            ValueLayout.ADDRESS.withName("eval"));
    private static final MemoryLayout SYSTEM = MemoryLayout.structLayout(
            ValueLayout.ADDRESS.withName("thermo"),
            ValueLayout.JAVA_LONG.withName("thermo_len"),
            ValueLayout.ADDRESS.withName("formula"),
            ValueLayout.JAVA_LONG.withName("formula_len"),
            ValueLayout.ADDRESS.withName("b"),
            ValueLayout.JAVA_LONG.withName("b_len"));
    private static final MemoryLayout SYSTEM_F32 = MemoryLayout.structLayout(
            ValueLayout.ADDRESS.withName("thermo"),
            ValueLayout.JAVA_LONG.withName("thermo_len"),
            ValueLayout.ADDRESS.withName("formula"),
            ValueLayout.JAVA_LONG.withName("formula_len"),
            ValueLayout.ADDRESS.withName("b"),
            ValueLayout.JAVA_LONG.withName("b_len"));
    private static final MemoryLayout OPTIONS = MemoryLayout.structLayout(
            ValueLayout.JAVA_DOUBLE.withName("tol"),
            ValueLayout.JAVA_INT.withName("max_iter"),
            MemoryLayout.paddingLayout(4));
    private static final MemoryLayout OPTIONS_F32 = MemoryLayout.structLayout(
            ValueLayout.JAVA_FLOAT.withName("tol"),
            ValueLayout.JAVA_INT.withName("max_iter"));
    private static final MemoryLayout EQUILIBRIUM = MemoryLayout.structLayout(
            ValueLayout.JAVA_DOUBLE.withName("t"),
            ValueLayout.JAVA_DOUBLE.withName("n_total"),
            ValueLayout.JAVA_INT.withName("iterations"),
            MemoryLayout.paddingLayout(4));
    private static final MemoryLayout EQUILIBRIUM_F32 = MemoryLayout.structLayout(
            ValueLayout.JAVA_FLOAT.withName("t"),
            ValueLayout.JAVA_FLOAT.withName("n_total"),
            ValueLayout.JAVA_INT.withName("iterations"));
    private static final MemoryLayout DETONATION = MemoryLayout.structLayout(
            ValueLayout.JAVA_DOUBLE.withName("mach"),
            ValueLayout.JAVA_DOUBLE.withName("p_ratio"),
            ValueLayout.JAVA_DOUBLE.withName("rho_ratio"),
            ValueLayout.JAVA_DOUBLE.withName("t_ratio"));
    private static final MemoryLayout DETONATION_F32 = MemoryLayout.structLayout(
            ValueLayout.JAVA_FLOAT.withName("mach"),
            ValueLayout.JAVA_FLOAT.withName("p_ratio"),
            ValueLayout.JAVA_FLOAT.withName("rho_ratio"),
            ValueLayout.JAVA_FLOAT.withName("t_ratio"));
    private static final MemoryLayout ROCKET = MemoryLayout.structLayout(
            ValueLayout.JAVA_DOUBLE.withName("t_chamber"),
            ValueLayout.JAVA_DOUBLE.withName("t_throat"),
            ValueLayout.JAVA_DOUBLE.withName("pt_pc"),
            ValueLayout.JAVA_DOUBLE.withName("t_exit"),
            ValueLayout.JAVA_DOUBLE.withName("velocity_exit"),
            ValueLayout.JAVA_DOUBLE.withName("area_ratio"),
            ValueLayout.JAVA_DOUBLE.withName("cstar"),
            ValueLayout.JAVA_DOUBLE.withName("cf"),
            ValueLayout.JAVA_DOUBLE.withName("isp_vacuum"));
    private static final MemoryLayout ROCKET_F32 = MemoryLayout.structLayout(
            ValueLayout.JAVA_FLOAT.withName("t_chamber"),
            ValueLayout.JAVA_FLOAT.withName("t_throat"),
            ValueLayout.JAVA_FLOAT.withName("pt_pc"),
            ValueLayout.JAVA_FLOAT.withName("t_exit"),
            ValueLayout.JAVA_FLOAT.withName("velocity_exit"),
            ValueLayout.JAVA_FLOAT.withName("area_ratio"),
            ValueLayout.JAVA_FLOAT.withName("cstar"),
            ValueLayout.JAVA_FLOAT.withName("cf"),
            ValueLayout.JAVA_FLOAT.withName("isp_vacuum"));
    private static final MemoryLayout SHOCK = MemoryLayout.structLayout(
            ValueLayout.JAVA_DOUBLE.withName("mach"),
            ValueLayout.JAVA_DOUBLE.withName("p_ratio"),
            ValueLayout.JAVA_DOUBLE.withName("rho_ratio"),
            ValueLayout.JAVA_DOUBLE.withName("t_ratio"),
            ValueLayout.JAVA_DOUBLE.withName("p0_ratio"));
    private static final MemoryLayout SHOCK_F32 = MemoryLayout.structLayout(
            ValueLayout.JAVA_FLOAT.withName("mach"),
            ValueLayout.JAVA_FLOAT.withName("p_ratio"),
            ValueLayout.JAVA_FLOAT.withName("rho_ratio"),
            ValueLayout.JAVA_FLOAT.withName("t_ratio"),
            ValueLayout.JAVA_FLOAT.withName("p0_ratio"));

    /** Holds the first exception that a callback threw during one call. */
    private static final class Callbacks {
        private final AtomicReference<Throwable> error = new AtomicReference<>();

        double evalD(ThermoFn fn, MemorySegment ctx, int quantity, double t) {
            if (error.get() != null) {
                return Double.NaN;
            }
            try {
                return fn.eval(quantity, t);
            } catch (Throwable e) {
                error.compareAndSet(null, e);
                return Double.NaN;
            }
        }

        float evalF(ThermoFnF32 fn, MemorySegment ctx, int quantity, float t) {
            if (error.get() != null) {
                return Float.NaN;
            }
            try {
                return fn.eval(quantity, t);
            } catch (Throwable e) {
                error.compareAndSet(null, e);
                return Float.NaN;
            }
        }
    }

    private static final class Bridge {
        private final Callbacks cb;
        private final ThermoFn fd;
        private final ThermoFnF32 ff;

        Bridge(Callbacks cb, ThermoFn fd, ThermoFnF32 ff) {
            this.cb = cb;
            this.fd = fd;
            this.ff = ff;
        }

        double callD(MemorySegment ctx, int quantity, double t) {
            return cb.evalD(fd, ctx, quantity, t);
        }

        float callF(MemorySegment ctx, int quantity, float t) {
            return cb.evalF(ff, ctx, quantity, t);
        }
    }

    private static MemorySegment stub(Arena arena, Bridge bridge, boolean single) {
        try {
            MethodHandle mh;
            FunctionDescriptor fd;
            if (single) {
                mh = MethodHandles.lookup().findVirtual(Bridge.class, "callF",
                        MethodType.methodType(float.class, MemorySegment.class, int.class, float.class));
                fd = FunctionDescriptor.of(ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS,
                        ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT);
            } else {
                mh = MethodHandles.lookup().findVirtual(Bridge.class, "callD",
                        MethodType.methodType(double.class, MemorySegment.class, int.class, double.class));
                fd = FunctionDescriptor.of(ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS,
                        ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE);
            }
            return Linker.nativeLinker().upcallStub(mh.bindTo(bridge), fd, arena);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    private static MemorySegment thermoSeg(Arena arena, Thermo[] thermo, Callbacks cb) {
        MemorySegment s = arena.allocate(Math.max(1, thermo.length) * THERMO.byteSize(), 8);
        for (int i = 0; i < thermo.length; i++) {
            long o = i * THERMO.byteSize();
            s.set(ValueLayout.ADDRESS, o, MemorySegment.NULL);
            s.set(ValueLayout.JAVA_DOUBLE, o + 8, thermo[i].tLow());
            s.set(ValueLayout.JAVA_DOUBLE, o + 16, thermo[i].tHigh());
            s.set(ValueLayout.ADDRESS, o + 24, stub(arena, new Bridge(cb, thermo[i].eval(), null), false));
        }
        return s;
    }

    private static MemorySegment thermoSeg(Arena arena, ThermoF32[] thermo, Callbacks cb) {
        MemorySegment s = arena.allocate(Math.max(1, thermo.length) * THERMO_F32.byteSize(), 8);
        for (int i = 0; i < thermo.length; i++) {
            long o = i * THERMO_F32.byteSize();
            s.set(ValueLayout.ADDRESS, o, MemorySegment.NULL);
            s.set(ValueLayout.JAVA_FLOAT, o + 8, thermo[i].tLow());
            s.set(ValueLayout.JAVA_FLOAT, o + 12, thermo[i].tHigh());
            s.set(ValueLayout.ADDRESS, o + 16, stub(arena, new Bridge(cb, null, thermo[i].eval()), true));
        }
        return s;
    }

    private static MemorySegment systemSeg(Arena arena, SpeciesSystem sys, Callbacks cb) {
        MemorySegment s = arena.allocate(SYSTEM);
        s.set(ValueLayout.ADDRESS, 0, thermoSeg(arena, sys.thermo(), cb));
        s.set(ValueLayout.JAVA_LONG, 8, sys.thermo().length);
        s.set(ValueLayout.ADDRESS, 16, seg(arena, sys.formula()));
        s.set(ValueLayout.JAVA_LONG, 24, sys.formula().length);
        s.set(ValueLayout.ADDRESS, 32, seg(arena, sys.b()));
        s.set(ValueLayout.JAVA_LONG, 40, sys.b().length);
        return s;
    }

    private static MemorySegment systemSeg(Arena arena, SpeciesSystemF32 sys, Callbacks cb) {
        MemorySegment s = arena.allocate(SYSTEM_F32);
        s.set(ValueLayout.ADDRESS, 0, thermoSeg(arena, sys.thermo(), cb));
        s.set(ValueLayout.JAVA_LONG, 8, sys.thermo().length);
        s.set(ValueLayout.ADDRESS, 16, seg(arena, sys.formula()));
        s.set(ValueLayout.JAVA_LONG, 24, sys.formula().length);
        s.set(ValueLayout.ADDRESS, 32, seg(arena, sys.b()));
        s.set(ValueLayout.JAVA_LONG, 40, sys.b().length);
        return s;
    }

    private static MemorySegment optionsSeg(Arena arena, Options o) {
        MemorySegment s = arena.allocate(OPTIONS);
        s.set(ValueLayout.JAVA_DOUBLE, 0, o.tol());
        s.set(ValueLayout.JAVA_INT, 8, o.maxIter());
        return s;
    }

    private static MemorySegment optionsSeg(Arena arena, OptionsF32 o) {
        MemorySegment s = arena.allocate(OPTIONS_F32);
        s.set(ValueLayout.JAVA_FLOAT, 0, o.tol());
        s.set(ValueLayout.JAVA_INT, 4, o.maxIter());
        return s;
    }

    private static MemorySegment seg(Arena arena, double[] v) {
        MemorySegment s = arena.allocate(Math.max(1, v.length) * 8L, 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0, v.length);
        return s;
    }

    private static MemorySegment seg(Arena arena, float[] v) {
        MemorySegment s = arena.allocate(Math.max(1, v.length) * 4L, 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_FLOAT, 0, v.length);
        return s;
    }

    private static void copyBack(MemorySegment s, double[] v) {
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0, v, 0, v.length);
    }

    private static void copyBack(MemorySegment s, float[] v) {
        MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, 0, v, 0, v.length);
    }

    private static void check(int status, MemorySegment detail, Callbacks cb) {
        Throwable t = cb.error.get();
        if (t instanceof RuntimeException e) {
            throw e;
        }
        if (t instanceof Error e) {
            throw e;
        }
        if (status != 0) {
            throw CombustionException.fromDetail(status, detail);
        }
    }

    /**
     * The equilibrium result with the heat capacities, gamma and the derivatives of the state.
     *
     * @param equilibrium the temperature, the total moles and the iterations
     * @param cpR the equilibrium cp divided by R
     * @param cvR the equilibrium cv divided by R
     * @param dlnvDlnt the derivative of ln V by ln T at constant pressure
     * @param dlnvDlnp the derivative of ln V by ln p at constant temperature
     * @param gamma cp divided by cv
     * @param gammaS the isentropic exponent
     */
    public record EquilibriumDerivatives(Equilibrium equilibrium, double cpR, double cvR, double dlnvDlnt, double dlnvDlnp, double gamma, double gammaS) { }

    /**
     * The equilibrium result with the derivatives of the state, single precision.
     *
     * @param equilibrium the temperature, the total moles and the iterations
     * @param cpR the equilibrium cp divided by R
     * @param cvR the equilibrium cv divided by R
     * @param dlnvDlnt the derivative of ln V by ln T at constant pressure
     * @param dlnvDlnp the derivative of ln V by ln p at constant temperature
     * @param gamma cp divided by cv
     * @param gammaS the isentropic exponent
     */
    public record EquilibriumDerivativesF32(EquilibriumF32 equilibrium, float cpR, float cvR, float dlnvDlnt, float dlnvDlnp, float gamma, float gammaS) { }

    private static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    private static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    private static final ValueLayout.OfFloat F = ValueLayout.JAVA_FLOAT;
    private static final java.lang.foreign.AddressLayout A = ValueLayout.ADDRESS;

    private static long workLenOf(String symbol, long elements, long species) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_LONG);
            int status = Library.call(symbol, FunctionDescriptor.of(ValueLayout.JAVA_INT, L, L, A, A), elements, species, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Returns combined Newton equilibrium workspace length in float values.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumNewtonWorkLen(long elements, long species) {
        return workLenOf("rm_combustion_equilibrium_newton_work_len", elements, species);
    }

    /**
     * equilibriumNewtonWorkLen, single precision.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumNewtonWorkLenF32(long elements, long species) {
        return workLenOf("rm_combustion_equilibrium_newton_work_len_f32", elements, species);
    }

    /**
     * Returns equilibrium derivatives workspace length in float values.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumDerivativesWorkLen(long elements, long species) {
        return workLenOf("rm_combustion_equilibrium_derivatives_work_len", elements, species);
    }

    /**
     * equilibriumDerivativesWorkLen, single precision.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumDerivativesWorkLenF32(long elements, long species) {
        return workLenOf("rm_combustion_equilibrium_derivatives_work_len_f32", elements, species);
    }

    /**
     * Returns condensed-species equilibrium workspace length in float values.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumCondensedWorkLen(long elements, long species) {
        return workLenOf("rm_combustion_equilibrium_condensed_work_len", elements, species);
    }

    /**
     * equilibriumCondensedWorkLen, single precision.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumCondensedWorkLenF32(long elements, long species) {
        return workLenOf("rm_combustion_equilibrium_condensed_work_len_f32", elements, species);
    }

    /**
     * Returns ion equilibrium workspace length in float values.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumIonsWorkLen(long elements, long species) {
        return workLenOf("rm_combustion_equilibrium_ions_work_len", elements, species);
    }

    /**
     * equilibriumIonsWorkLen, single precision.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumIonsWorkLenF32(long elements, long species) {
        return workLenOf("rm_combustion_equilibrium_ions_work_len_f32", elements, species);
    }

    private static Equilibrium eqCall(String symbol, FunctionDescriptor fd, SpeciesSystem system, long workLen, Options options, double[] n, double[] extra, Object... lead) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 8);
            MemorySegment out = arena.allocate(EQUILIBRIUM);
            java.util.List<Object> args = new java.util.ArrayList<>();
            args.add(systemSeg);
            if (extra != null) {
                args.add(seg(arena, extra));
                args.add((long) extra.length);
            }
            for (Object o : lead) {
                args.add(o);
            }
            args.add(optionsSeg);
            args.add(nSeg);
            args.add((long) n.length);
            args.add(workSeg);
            args.add(workLen);
            args.add(out);
            args.add(detail);
            int status = Library.call(symbol, fd, args.toArray());
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readEquilibrium(out);
        }
    }

    private static EquilibriumF32 eqCallF32(String symbol, FunctionDescriptor fd, SpeciesSystemF32 system, long workLen, OptionsF32 options, float[] n, float[] extra, Object... lead) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 4);
            MemorySegment out = arena.allocate(EQUILIBRIUM_F32);
            java.util.List<Object> args = new java.util.ArrayList<>();
            args.add(systemSeg);
            if (extra != null) {
                args.add(seg(arena, extra));
                args.add((long) extra.length);
            }
            for (Object o : lead) {
                args.add(o);
            }
            args.add(optionsSeg);
            args.add(nSeg);
            args.add((long) n.length);
            args.add(workSeg);
            args.add(workLen);
            args.add(out);
            args.add(detail);
            int status = Library.call(symbol, fd, args.toArray());
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readEquilibriumF32(out);
        }
    }

    /**
     * Combined Newton equilibrium at fixed temperature and pressure.
     *
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Equilibrium equilibriumNewtonTp(SpeciesSystem system, double t, double pRatio, Options options, double[] n) {
        long w = equilibriumNewtonWorkLen((long) system.b().length, (long) system.thermo().length);
        return eqCall("rm_combustion_equilibrium_newton_tp", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, D, D, OPTIONS, A, L, A, L, A, A), system, w, options, n, null, t, pRatio);
    }

    /**
     * equilibriumNewtonTp, single precision.
     *
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumF32 equilibriumNewtonTp(SpeciesSystemF32 system, float t, float pRatio, OptionsF32 options, float[] n) {
        long w = equilibriumNewtonWorkLenF32((long) system.b().length, (long) system.thermo().length);
        return eqCallF32("rm_combustion_equilibrium_newton_tp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, F, F, OPTIONS_F32, A, L, A, L, A, A), system, w, options, n, null, t, pRatio);
    }

    /**
     * Combined Newton equilibrium at fixed enthalpy and pressure.
     *
     * @param system the species, the formula matrix and the element totals
     * @param hR the enthalpy divided by R in K
     * @param pRatio the pressure divided by the reference pressure
     * @param tStart the start temperature in K
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Equilibrium equilibriumNewtonHp(SpeciesSystem system, double hR, double pRatio, double tStart, Options options, double[] n) {
        long w = equilibriumNewtonWorkLen((long) system.b().length, (long) system.thermo().length);
        return eqCall("rm_combustion_equilibrium_newton_hp", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, D, D, D, OPTIONS, A, L, A, L, A, A), system, w, options, n, null, hR, pRatio, tStart);
    }

    /**
     * equilibriumNewtonHp, single precision.
     *
     * @param system the species, the formula matrix and the element totals
     * @param hR the enthalpy divided by R in K
     * @param pRatio the pressure divided by the reference pressure
     * @param tStart the start temperature in K
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumF32 equilibriumNewtonHp(SpeciesSystemF32 system, float hR, float pRatio, float tStart, OptionsF32 options, float[] n) {
        long w = equilibriumNewtonWorkLenF32((long) system.b().length, (long) system.thermo().length);
        return eqCallF32("rm_combustion_equilibrium_newton_hp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, F, F, F, OPTIONS_F32, A, L, A, L, A, A), system, w, options, n, null, hR, pRatio, tStart);
    }

    /**
     * Combined Newton equilibrium at fixed entropy and pressure.
     *
     * @param system the species, the formula matrix and the element totals
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @param tStart the start temperature in K
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Equilibrium equilibriumNewtonSp(SpeciesSystem system, double sR, double pRatio, double tStart, Options options, double[] n) {
        long w = equilibriumNewtonWorkLen((long) system.b().length, (long) system.thermo().length);
        return eqCall("rm_combustion_equilibrium_newton_sp", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, D, D, D, OPTIONS, A, L, A, L, A, A), system, w, options, n, null, sR, pRatio, tStart);
    }

    /**
     * equilibriumNewtonSp, single precision.
     *
     * @param system the species, the formula matrix and the element totals
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @param tStart the start temperature in K
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumF32 equilibriumNewtonSp(SpeciesSystemF32 system, float sR, float pRatio, float tStart, OptionsF32 options, float[] n) {
        long w = equilibriumNewtonWorkLenF32((long) system.b().length, (long) system.thermo().length);
        return eqCallF32("rm_combustion_equilibrium_newton_sp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, F, F, F, OPTIONS_F32, A, L, A, L, A, A), system, w, options, n, null, sR, pRatio, tStart);
    }

    /**
     * Equilibrium with condensed species at fixed temperature and pressure.
     *
     * @param system the species, the formula matrix and the element totals
     * @param gasSpecies the count of gas species; the condensed species follow them
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Equilibrium equilibriumCondensedTp(SpeciesSystem system, long gasSpecies, double t, double pRatio, Options options, double[] n) {
        long w = equilibriumCondensedWorkLen((long) system.b().length, (long) system.thermo().length);
        return eqCall("rm_combustion_equilibrium_condensed_tp", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, L, D, D, OPTIONS, A, L, A, L, A, A), system, w, options, n, null, gasSpecies, t, pRatio);
    }

    /**
     * equilibriumCondensedTp, single precision.
     *
     * @param system the species, the formula matrix and the element totals
     * @param gasSpecies the count of gas species; the condensed species follow them
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumF32 equilibriumCondensedTp(SpeciesSystemF32 system, long gasSpecies, float t, float pRatio, OptionsF32 options, float[] n) {
        long w = equilibriumCondensedWorkLenF32((long) system.b().length, (long) system.thermo().length);
        return eqCallF32("rm_combustion_equilibrium_condensed_tp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, L, F, F, OPTIONS_F32, A, L, A, L, A, A), system, w, options, n, null, gasSpecies, t, pRatio);
    }

    /**
     * Equilibrium with ions at fixed temperature and pressure.
     *
     * @param system the species, the formula matrix and the element totals
     * @param charges the charge of each species
     * @param electron the index of the electron species
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Equilibrium equilibriumIonsTp(SpeciesSystem system, double[] charges, long electron, double t, double pRatio, Options options, double[] n) {
        long w = equilibriumIonsWorkLen((long) system.b().length, (long) system.thermo().length);
        return eqCall("rm_combustion_equilibrium_ions_tp", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, A, L, L, D, D, OPTIONS, A, L, A, L, A, A), system, w, options, n, charges, electron, t, pRatio);
    }

    /**
     * equilibriumIonsTp, single precision.
     *
     * @param system the species, the formula matrix and the element totals
     * @param charges the charge of each species
     * @param electron the index of the electron species
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumF32 equilibriumIonsTp(SpeciesSystemF32 system, float[] charges, long electron, float t, float pRatio, OptionsF32 options, float[] n) {
        long w = equilibriumIonsWorkLenF32((long) system.b().length, (long) system.thermo().length);
        return eqCallF32("rm_combustion_equilibrium_ions_tp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, A, L, L, F, F, OPTIONS_F32, A, L, A, L, A, A), system, w, options, n, charges, electron, t, pRatio);
    }

    /**
     * Equilibrium with heat capacity, gamma and the derivatives of the state.
     *
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumDerivatives equilibriumDerivatives(SpeciesSystem system, double t, double pRatio, Options options, double[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumDerivativesWorkLen((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 8);
            MemorySegment out = arena.allocate(72, 8);
            int status = Library.call("rm_combustion_equilibrium_derivatives", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, D, D, OPTIONS, A, L, A, L, A, A), systemSeg, t, pRatio, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return new EquilibriumDerivatives(readEquilibrium(out), out.get(D, 24), out.get(D, 32), out.get(D, 40), out.get(D, 48), out.get(D, 56), out.get(D, 64));
        }
    }

    /**
     * equilibriumDerivatives, single precision.
     *
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumDerivativesF32 equilibriumDerivatives(SpeciesSystemF32 system, float t, float pRatio, OptionsF32 options, float[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumDerivativesWorkLenF32((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 4);
            MemorySegment out = arena.allocate(36, 4);
            int status = Library.call("rm_combustion_equilibrium_derivatives_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, F, F, OPTIONS_F32, A, L, A, L, A, A), systemSeg, t, pRatio, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return new EquilibriumDerivativesF32(readEquilibriumF32(out), out.get(F, 12), out.get(F, 16), out.get(F, 20), out.get(F, 24), out.get(F, 28), out.get(F, 32));
        }
    }

    /**
     * Equilibrium sound speed of a mixture.
     *
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param molarMass the molar mass of each species in kg per mole
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the sound speed in m per s
     * @throws CombustionException when the library rejects the input
     */
    public static double equilibriumSoundSpeed(SpeciesSystem system, double t, double pRatio, double[] molarMass, Options options, double[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumDerivativesWorkLen((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment massSeg = seg(arena, molarMass);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 8);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_equilibrium_sound_speed", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, D, D, A, L, OPTIONS, A, L, A, L, A, A), systemSeg, t, pRatio, massSeg, (long) molarMass.length, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return out.get(D, 0);
        }
    }

    /**
     * equilibriumSoundSpeed, single precision.
     *
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param molarMass the molar mass of each species in kg per mole
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the sound speed in m per s
     * @throws CombustionException when the library rejects the input
     */
    public static float equilibriumSoundSpeed(SpeciesSystemF32 system, float t, float pRatio, float[] molarMass, OptionsF32 options, float[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumDerivativesWorkLenF32((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment massSeg = seg(arena, molarMass);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 4);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_equilibrium_sound_speed_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, F, F, A, L, OPTIONS_F32, A, L, A, L, A, A), systemSeg, t, pRatio, massSeg, (long) molarMass.length, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return out.get(F, 0);
        }
    }

    private static Equilibrium readEquilibrium(MemorySegment s) {
        return new Equilibrium(s.get(ValueLayout.JAVA_DOUBLE, 0), s.get(ValueLayout.JAVA_DOUBLE, 8), s.get(ValueLayout.JAVA_INT, 16));
    }

    private static EquilibriumF32 readEquilibriumF32(MemorySegment s) {
        return new EquilibriumF32(s.get(ValueLayout.JAVA_FLOAT, 0), s.get(ValueLayout.JAVA_FLOAT, 4), s.get(ValueLayout.JAVA_INT, 8));
    }

    private static Detonation readDetonation(MemorySegment s) {
        return new Detonation(s.get(ValueLayout.JAVA_DOUBLE, 0), s.get(ValueLayout.JAVA_DOUBLE, 8), s.get(ValueLayout.JAVA_DOUBLE, 16), s.get(ValueLayout.JAVA_DOUBLE, 24));
    }

    private static DetonationF32 readDetonationF32(MemorySegment s) {
        return new DetonationF32(s.get(ValueLayout.JAVA_FLOAT, 0), s.get(ValueLayout.JAVA_FLOAT, 4), s.get(ValueLayout.JAVA_FLOAT, 8), s.get(ValueLayout.JAVA_FLOAT, 12));
    }

    private static Rocket readRocket(MemorySegment s) {
        return new Rocket(s.get(ValueLayout.JAVA_DOUBLE, 0), s.get(ValueLayout.JAVA_DOUBLE, 8), s.get(ValueLayout.JAVA_DOUBLE, 16), s.get(ValueLayout.JAVA_DOUBLE, 24), s.get(ValueLayout.JAVA_DOUBLE, 32), s.get(ValueLayout.JAVA_DOUBLE, 40), s.get(ValueLayout.JAVA_DOUBLE, 48), s.get(ValueLayout.JAVA_DOUBLE, 56), s.get(ValueLayout.JAVA_DOUBLE, 64));
    }

    private static RocketF32 readRocketF32(MemorySegment s) {
        return new RocketF32(s.get(ValueLayout.JAVA_FLOAT, 0), s.get(ValueLayout.JAVA_FLOAT, 4), s.get(ValueLayout.JAVA_FLOAT, 8), s.get(ValueLayout.JAVA_FLOAT, 12), s.get(ValueLayout.JAVA_FLOAT, 16), s.get(ValueLayout.JAVA_FLOAT, 20), s.get(ValueLayout.JAVA_FLOAT, 24), s.get(ValueLayout.JAVA_FLOAT, 28), s.get(ValueLayout.JAVA_FLOAT, 32));
    }

    private static Shock readShock(MemorySegment s) {
        return new Shock(s.get(ValueLayout.JAVA_DOUBLE, 0), s.get(ValueLayout.JAVA_DOUBLE, 8), s.get(ValueLayout.JAVA_DOUBLE, 16), s.get(ValueLayout.JAVA_DOUBLE, 24), s.get(ValueLayout.JAVA_DOUBLE, 32));
    }

    private static ShockF32 readShockF32(MemorySegment s) {
        return new ShockF32(s.get(ValueLayout.JAVA_FLOAT, 0), s.get(ValueLayout.JAVA_FLOAT, 4), s.get(ValueLayout.JAVA_FLOAT, 8), s.get(ValueLayout.JAVA_FLOAT, 12), s.get(ValueLayout.JAVA_FLOAT, 16));
    }

    /**
     * Returns the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        MemorySegment p = Library.callPointer("rm_combustion_version", FunctionDescriptor.of(ValueLayout.ADDRESS));
        return p.reinterpret(Long.MAX_VALUE).getString(0);
    }

    /**
     * Returns equilibrium workspace length in float values.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumWorkLen(long elements, long species) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_LONG);
            int status = Library.call("rm_combustion_equilibrium_work_len", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), elements, species, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * equilibriumWorkLenF32.
     *
     * @param elements the count of elements
     * @param species the count of species
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static long equilibriumWorkLenF32(long elements, long species) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_LONG);
            int status = Library.call("rm_combustion_equilibrium_work_len_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), elements, species, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Mixture heat capacity divided by R.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double mixtureCpR(Thermo[] thermo, double[] n, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_mixture_cp_r", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * mixtureCpR.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float mixtureCpR(ThermoF32[] thermo, float[] n, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_mixture_cp_r_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Mixture enthalpy divided by R.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double mixtureHR(Thermo[] thermo, double[] n, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_mixture_h_r", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * mixtureHR.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float mixtureHR(ThermoF32[] thermo, float[] n, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_mixture_h_r_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Mixture entropy divided by R.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double mixtureSR(Thermo[] thermo, double[] n, double t, double pRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_mixture_s_r", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, pRatio, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * mixtureSR.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float mixtureSR(ThermoF32[] thermo, float[] n, float t, float pRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_mixture_s_r_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, pRatio, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Temperature at fixed mixture enthalpy.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param hR the enthalpy divided by R in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double temperatureFromEnthalpy(Thermo[] thermo, double[] n, double hR) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_temperature_from_enthalpy", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, hR, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * temperatureFromEnthalpy.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param hR the enthalpy divided by R in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float temperatureFromEnthalpy(ThermoF32[] thermo, float[] n, float hR) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_temperature_from_enthalpy_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, hR, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Temperature at fixed mixture entropy.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double temperatureFromEntropy(Thermo[] thermo, double[] n, double sR, double pRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_temperature_from_entropy", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, sR, pRatio, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * temperatureFromEntropy.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float temperatureFromEntropy(ThermoF32[] thermo, float[] n, float sR, float pRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_temperature_from_entropy_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, sR, pRatio, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Equilibrium at fixed temperature and pressure.
     *
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Equilibrium equilibriumTp(SpeciesSystem system, double t, double pRatio, Options options, double[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumWorkLen((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 8);
            MemorySegment out = arena.allocate(EQUILIBRIUM);
            int status = Library.call("rm_combustion_equilibrium_tp", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, OPTIONS, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), systemSeg, t, pRatio, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readEquilibrium(out);
        }
    }

    /**
     * equilibriumTp.
     *
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumF32 equilibriumTp(SpeciesSystemF32 system, float t, float pRatio, OptionsF32 options, float[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumWorkLenF32((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 4);
            MemorySegment out = arena.allocate(EQUILIBRIUM_F32);
            int status = Library.call("rm_combustion_equilibrium_tp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, OPTIONS_F32, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), systemSeg, t, pRatio, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readEquilibriumF32(out);
        }
    }

    /**
     * Equilibrium at fixed enthalpy and pressure.
     *
     * @param system the species, the formula matrix and the element totals
     * @param hR the enthalpy divided by R in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Equilibrium equilibriumHp(SpeciesSystem system, double hR, double pRatio, Options options, double[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumWorkLen((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 8);
            MemorySegment out = arena.allocate(EQUILIBRIUM);
            int status = Library.call("rm_combustion_equilibrium_hp", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, OPTIONS, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), systemSeg, hR, pRatio, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readEquilibrium(out);
        }
    }

    /**
     * equilibriumHp.
     *
     * @param system the species, the formula matrix and the element totals
     * @param hR the enthalpy divided by R in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumF32 equilibriumHp(SpeciesSystemF32 system, float hR, float pRatio, OptionsF32 options, float[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumWorkLenF32((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 4);
            MemorySegment out = arena.allocate(EQUILIBRIUM_F32);
            int status = Library.call("rm_combustion_equilibrium_hp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, OPTIONS_F32, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), systemSeg, hR, pRatio, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readEquilibriumF32(out);
        }
    }

    /**
     * Equilibrium at fixed entropy and pressure.
     *
     * @param system the species, the formula matrix and the element totals
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Equilibrium equilibriumSp(SpeciesSystem system, double sR, double pRatio, Options options, double[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumWorkLen((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 8);
            MemorySegment out = arena.allocate(EQUILIBRIUM);
            int status = Library.call("rm_combustion_equilibrium_sp", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, OPTIONS, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), systemSeg, sR, pRatio, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readEquilibrium(out);
        }
    }

    /**
     * equilibriumSp.
     *
     * @param system the species, the formula matrix and the element totals
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static EquilibriumF32 equilibriumSp(SpeciesSystemF32 system, float sR, float pRatio, OptionsF32 options, float[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumWorkLenF32((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 4);
            MemorySegment out = arena.allocate(EQUILIBRIUM_F32);
            int status = Library.call("rm_combustion_equilibrium_sp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, OPTIONS_F32, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), systemSeg, sR, pRatio, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readEquilibriumF32(out);
        }
    }

    /**
     * Solves a dimensionless dense system in place; b receives the solution.
     *
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @throws CombustionException when the library rejects the input
     */
    public static void solveDense(double[] a, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment aSeg = seg(arena, a);
            MemorySegment bSeg = seg(arena, b);
            int status = Library.call("rm_combustion_solve_dense", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS), (long) b.length, aSeg, (long) a.length, bSeg, (long) b.length, detail);
            check(status, detail, cb);
            copyBack(aSeg, a);
            copyBack(bSeg, b);
        }
    }

    /**
     * solveDense.
     *
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @throws CombustionException when the library rejects the input
     */
    public static void solveDense(float[] a, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment aSeg = seg(arena, a);
            MemorySegment bSeg = seg(arena, b);
            int status = Library.call("rm_combustion_solve_dense_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS), (long) b.length, aSeg, (long) a.length, bSeg, (long) b.length, detail);
            check(status, detail, cb);
            copyBack(aSeg, a);
            copyBack(bSeg, b);
        }
    }

    /**
     * Mixture internal energy divided by R.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double mixtureUR(Thermo[] thermo, double[] n, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_mixture_u_r", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * mixtureUR.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float mixtureUR(ThermoF32[] thermo, float[] n, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_mixture_u_r_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Adiabatic flame temperature at constant pressure.
     *
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double flameTemperatureHp(Thermo[] thermo, double[] reactants, double tReactants, double[] products) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_flame_temperature_hp", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, reactantsSeg, (long) reactants.length, tReactants, productsSeg, (long) products.length, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * flameTemperatureHp.
     *
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float flameTemperatureHp(ThermoF32[] thermo, float[] reactants, float tReactants, float[] products) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_flame_temperature_hp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, reactantsSeg, (long) reactants.length, tReactants, productsSeg, (long) products.length, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Adiabatic flame temperature at constant volume.
     *
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double flameTemperatureUv(Thermo[] thermo, double[] reactants, double tReactants, double[] products) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_flame_temperature_uv", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, reactantsSeg, (long) reactants.length, tReactants, productsSeg, (long) products.length, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * flameTemperatureUv.
     *
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float flameTemperatureUv(ThermoF32[] thermo, float[] reactants, float tReactants, float[] products) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_flame_temperature_uv_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, reactantsSeg, (long) reactants.length, tReactants, productsSeg, (long) products.length, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Closed-vessel explosion pressure ratio.
     *
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @param tProducts the product temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double explosionPressureRatio(double[] reactants, double tReactants, double[] products, double tProducts) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_explosion_pressure_ratio", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), reactantsSeg, (long) reactants.length, tReactants, productsSeg, (long) products.length, tProducts, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * explosionPressureRatio.
     *
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @param tProducts the product temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float explosionPressureRatio(float[] reactants, float tReactants, float[] products, float tProducts) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_explosion_pressure_ratio_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), reactantsSeg, (long) reactants.length, tReactants, productsSeg, (long) products.length, tProducts, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Flame temperature at constant pressure with heat loss.
     *
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @param heatLossR the heat loss divided by R in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double flameTemperatureHpLoss(Thermo[] thermo, double[] reactants, double tReactants, double[] products, double heatLossR) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_flame_temperature_hp_loss", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, reactantsSeg, (long) reactants.length, tReactants, productsSeg, (long) products.length, heatLossR, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * flameTemperatureHpLoss.
     *
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @param heatLossR the heat loss divided by R in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float flameTemperatureHpLoss(ThermoF32[] thermo, float[] reactants, float tReactants, float[] products, float heatLossR) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_flame_temperature_hp_loss_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, reactantsSeg, (long) reactants.length, tReactants, productsSeg, (long) products.length, heatLossR, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Reactant temperature for a given flame temperature.
     *
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param products the moles of the products
     * @param tFlame the flame temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double preheatTemperatureHp(Thermo[] thermo, double[] reactants, double[] products, double tFlame) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_preheat_temperature_hp", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, reactantsSeg, (long) reactants.length, productsSeg, (long) products.length, tFlame, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * preheatTemperatureHp.
     *
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param products the moles of the products
     * @param tFlame the flame temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float preheatTemperatureHp(ThermoF32[] thermo, float[] reactants, float[] products, float tFlame) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment reactantsSeg = seg(arena, reactants);
            MemorySegment productsSeg = seg(arena, products);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_preheat_temperature_hp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, reactantsSeg, (long) reactants.length, productsSeg, (long) products.length, tFlame, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Chapman-Jouguet detonation state.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param qRt the heat release divided by R times the start temperature
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Detonation cjDetonation(double gamma, double qRt) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(DETONATION);
            int status = Library.call("rm_combustion_cj_detonation", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, qRt, out, detail);
            check(status, detail, cb);
            return readDetonation(out);
        }
    }

    /**
     * cjDetonation.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param qRt the heat release divided by R times the start temperature
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static DetonationF32 cjDetonation(float gamma, float qRt) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(DETONATION_F32);
            int status = Library.call("rm_combustion_cj_detonation_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, qRt, out, detail);
            check(status, detail, cb);
            return readDetonationF32(out);
        }
    }

    /**
     * Element totals of a species mixture; b receives the totals.
     *
     * @param formula the formula matrix, element by species
     * @param n the moles of each species; it receives the result
     * @param b the right side; it receives the result
     * @throws CombustionException when the library rejects the input
     */
    public static void elementTotals(double[] formula, double[] n, double[] b) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment formulaSeg = seg(arena, formula);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment bSeg = seg(arena, b);
            int status = Library.call("rm_combustion_element_totals", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS), formulaSeg, (long) formula.length, nSeg, (long) n.length, bSeg, (long) b.length, detail);
            check(status, detail, cb);
            copyBack(bSeg, b);
        }
    }

    /**
     * elementTotals.
     *
     * @param formula the formula matrix, element by species
     * @param n the moles of each species; it receives the result
     * @param b the right side; it receives the result
     * @throws CombustionException when the library rejects the input
     */
    public static void elementTotals(float[] formula, float[] n, float[] b) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment formulaSeg = seg(arena, formula);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment bSeg = seg(arena, b);
            int status = Library.call("rm_combustion_element_totals_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS), formulaSeg, (long) formula.length, nSeg, (long) n.length, bSeg, (long) b.length, detail);
            check(status, detail, cb);
            copyBack(bSeg, b);
        }
    }

    /**
     * Stoichiometric fuel-to-oxidizer ratio.
     *
     * @param valence the valence of each element
     * @param fuel the amounts of the fuel
     * @param oxidizer the amounts of the oxidizer
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double stoichiometricRatio(double[] valence, double[] fuel, double[] oxidizer) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment valenceSeg = seg(arena, valence);
            MemorySegment fuelSeg = seg(arena, fuel);
            MemorySegment oxidizerSeg = seg(arena, oxidizer);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_stoichiometric_ratio", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), valenceSeg, (long) valence.length, fuelSeg, (long) fuel.length, oxidizerSeg, (long) oxidizer.length, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * stoichiometricRatio.
     *
     * @param valence the valence of each element
     * @param fuel the amounts of the fuel
     * @param oxidizer the amounts of the oxidizer
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float stoichiometricRatio(float[] valence, float[] fuel, float[] oxidizer) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment valenceSeg = seg(arena, valence);
            MemorySegment fuelSeg = seg(arena, fuel);
            MemorySegment oxidizerSeg = seg(arena, oxidizer);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_stoichiometric_ratio_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), valenceSeg, (long) valence.length, fuelSeg, (long) fuel.length, oxidizerSeg, (long) oxidizer.length, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Equivalence ratio of a fuel and oxidizer mixture.
     *
     * @param valence the valence of each element
     * @param fuel the amounts of the fuel
     * @param oxidizer the amounts of the oxidizer
     * @param ratio the stoichiometric ratio
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double equivalenceRatio(double[] valence, double[] fuel, double[] oxidizer, double ratio) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment valenceSeg = seg(arena, valence);
            MemorySegment fuelSeg = seg(arena, fuel);
            MemorySegment oxidizerSeg = seg(arena, oxidizer);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_equivalence_ratio", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), valenceSeg, (long) valence.length, fuelSeg, (long) fuel.length, oxidizerSeg, (long) oxidizer.length, ratio, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * equivalenceRatio.
     *
     * @param valence the valence of each element
     * @param fuel the amounts of the fuel
     * @param oxidizer the amounts of the oxidizer
     * @param ratio the stoichiometric ratio
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float equivalenceRatio(float[] valence, float[] fuel, float[] oxidizer, float ratio) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment valenceSeg = seg(arena, valence);
            MemorySegment fuelSeg = seg(arena, fuel);
            MemorySegment oxidizerSeg = seg(arena, oxidizer);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_equivalence_ratio_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), valenceSeg, (long) valence.length, fuelSeg, (long) fuel.length, oxidizerSeg, (long) oxidizer.length, ratio, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Reaction enthalpy divided by R.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double reactionHR(Thermo[] thermo, double[] nu, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_reaction_h_r", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * reactionHR.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float reactionHR(ThermoF32[] thermo, float[] nu, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_reaction_h_r_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Natural logarithm of the equilibrium constant Kp.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double reactionLnKp(Thermo[] thermo, double[] nu, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_reaction_ln_kp", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * reactionLnKp.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float reactionLnKp(ThermoF32[] thermo, float[] nu, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_reaction_ln_kp_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Reaction entropy divided by R.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double reactionSR(Thermo[] thermo, double[] nu, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_reaction_s_r", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * reactionSR.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float reactionSR(ThermoF32[] thermo, float[] nu, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_reaction_s_r_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Reaction heat capacity divided by R.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double reactionCpR(Thermo[] thermo, double[] nu, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_reaction_cp_r", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * reactionCpR.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float reactionCpR(ThermoF32[] thermo, float[] nu, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_reaction_cp_r_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Natural logarithm of the concentration equilibrium constant Kc.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @param pRef the reference pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double reactionLnKc(Thermo[] thermo, double[] nu, double t, double pRef) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_reaction_ln_kc", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, pRef, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * reactionLnKc.
     *
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @param pRef the reference pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float reactionLnKc(ThermoF32[] thermo, float[] nu, float t, float pRef) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_reaction_ln_kc_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nuSeg, (long) nu.length, t, pRef, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Modified Arrhenius forward rate constant.
     *
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @param eaR the activation energy divided by R in K
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double arrheniusRate(double a, double b, double eaR, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_arrhenius_rate", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), a, b, eaR, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * arrheniusRate.
     *
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @param eaR the activation energy divided by R in K
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float arrheniusRate(float a, float b, float eaR, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_arrhenius_rate_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), a, b, eaR, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Reverse rate constant from the forward constant and ln Kc.
     *
     * @param kf the forward rate constant
     * @param lnKc the natural logarithm of Kc
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double reverseRateConstant(double kf, double lnKc) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_reverse_rate_constant", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), kf, lnKc, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * reverseRateConstant.
     *
     * @param kf the forward rate constant
     * @param lnKc the natural logarithm of Kc
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float reverseRateConstant(float kf, float lnKc) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_reverse_rate_constant_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), kf, lnKc, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Net rate of progress of one reaction.
     *
     * @param kf the forward rate constant
     * @param kr the reverse rate constant
     * @param conc the concentrations
     * @param nu the stoichiometric numbers of the species
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double rateOfProgress(double kf, double kr, double[] conc, double[] nu) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment concSeg = seg(arena, conc);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_rate_of_progress", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), kf, kr, concSeg, (long) conc.length, nuSeg, (long) nu.length, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * rateOfProgress.
     *
     * @param kf the forward rate constant
     * @param kr the reverse rate constant
     * @param conc the concentrations
     * @param nu the stoichiometric numbers of the species
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float rateOfProgress(float kf, float kr, float[] conc, float[] nu) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment concSeg = seg(arena, conc);
            MemorySegment nuSeg = seg(arena, nu);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_rate_of_progress_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), kf, kr, concSeg, (long) conc.length, nuSeg, (long) nu.length, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Frozen specific-heat ratio of a mixture.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double frozenGamma(Thermo[] thermo, double[] n, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_frozen_gamma", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * frozenGamma.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float frozenGamma(ThermoF32[] thermo, float[] n, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_frozen_gamma_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Frozen sound speed of a mixture.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param molarMass the molar mass of each species in kg per mole
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double frozenSoundSpeed(Thermo[] thermo, double[] n, double[] molarMass, double t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment molar_massSeg = seg(arena, molarMass);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_frozen_sound_speed", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, molar_massSeg, (long) molarMass.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * frozenSoundSpeed.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param molarMass the molar mass of each species in kg per mole
     * @param t the temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float frozenSoundSpeed(ThermoF32[] thermo, float[] n, float[] molarMass, float t) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment molar_massSeg = seg(arena, molarMass);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_frozen_sound_speed_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, molar_massSeg, (long) molarMass.length, t, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Frozen-composition rocket performance.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param molarMass the molar mass of each species in kg per mole
     * @param tC the chamber temperature in K
     * @param pcPe the chamber pressure divided by the exit pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Rocket rocketFrozen(Thermo[] thermo, double[] n, double[] molarMass, double tC, double pcPe) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment molar_massSeg = seg(arena, molarMass);
            MemorySegment out = arena.allocate(ROCKET);
            int status = Library.call("rm_combustion_rocket_frozen", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, molar_massSeg, (long) molarMass.length, tC, pcPe, out, detail);
            check(status, detail, cb);
            return readRocket(out);
        }
    }

    /**
     * rocketFrozen.
     *
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param molarMass the molar mass of each species in kg per mole
     * @param tC the chamber temperature in K
     * @param pcPe the chamber pressure divided by the exit pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static RocketF32 rocketFrozen(ThermoF32[] thermo, float[] n, float[] molarMass, float tC, float pcPe) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment thermoSeg = thermoSeg(arena, thermo, cb);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment molar_massSeg = seg(arena, molarMass);
            MemorySegment out = arena.allocate(ROCKET_F32);
            int status = Library.call("rm_combustion_rocket_frozen_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), thermoSeg, (long) thermo.length, nSeg, (long) n.length, molar_massSeg, (long) molarMass.length, tC, pcPe, out, detail);
            check(status, detail, cb);
            return readRocketF32(out);
        }
    }

    /**
     * Characteristic velocity of a perfect gas.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param rSpecific the specific gas constant in J per kg kelvin
     * @param tC the chamber temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double characteristicVelocity(double gamma, double rSpecific, double tC) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_characteristic_velocity", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, rSpecific, tC, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * characteristicVelocity.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param rSpecific the specific gas constant in J per kg kelvin
     * @param tC the chamber temperature in K
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float characteristicVelocity(float gamma, float rSpecific, float tC) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_characteristic_velocity_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, rSpecific, tC, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Thrust coefficient of a perfect gas.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param pePc the exit pressure divided by the chamber pressure
     * @param paPc the ambient pressure divided by the chamber pressure
     * @param areaRatio the area ratio
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double thrustCoefficient(double gamma, double pePc, double paPc, double areaRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_thrust_coefficient", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, pePc, paPc, areaRatio, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * thrustCoefficient.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param pePc the exit pressure divided by the chamber pressure
     * @param paPc the ambient pressure divided by the chamber pressure
     * @param areaRatio the area ratio
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float thrustCoefficient(float gamma, float pePc, float paPc, float areaRatio) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_thrust_coefficient_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, pePc, paPc, areaRatio, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Exhaust velocity of a perfect gas.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param rSpecific the specific gas constant in J per kg kelvin
     * @param tC the chamber temperature in K
     * @param pePc the exit pressure divided by the chamber pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double exhaustVelocity(double gamma, double rSpecific, double tC, double pePc) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_exhaust_velocity", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, rSpecific, tC, pePc, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * exhaustVelocity.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param rSpecific the specific gas constant in J per kg kelvin
     * @param tC the chamber temperature in K
     * @param pePc the exit pressure divided by the chamber pressure
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float exhaustVelocity(float gamma, float rSpecific, float tC, float pePc) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_exhaust_velocity_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, rSpecific, tC, pePc, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Area ratio at a Mach number.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double areaRatioFromMach(double gamma, double mach) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_area_ratio_from_mach", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, mach, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * areaRatioFromMach.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float areaRatioFromMach(float gamma, float mach) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_area_ratio_from_mach_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, mach, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Pressure ratio at a Mach number.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double pressureRatioFromMach(double gamma, double mach) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_pressure_ratio_from_mach", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, mach, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * pressureRatioFromMach.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float pressureRatioFromMach(float gamma, float mach) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_pressure_ratio_from_mach_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, mach, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Mach number at an area ratio; supersonic is 0 or 1.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param areaRatio the area ratio
     * @param supersonic true for the supersonic branch
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double machFromAreaRatio(double gamma, double areaRatio, boolean supersonic) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_mach_from_area_ratio", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, areaRatio, supersonic ? 1 : 0, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * machFromAreaRatio.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param areaRatio the area ratio
     * @param supersonic true for the supersonic branch
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float machFromAreaRatio(float gamma, float areaRatio, boolean supersonic) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_mach_from_area_ratio_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, areaRatio, supersonic ? 1 : 0, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Normal-shock state across a shock.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Shock normalShock(double gamma, double mach) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(SHOCK);
            int status = Library.call("rm_combustion_normal_shock", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, mach, out, detail);
            check(status, detail, cb);
            return readShock(out);
        }
    }

    /**
     * normalShock.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static ShockF32 normalShock(float gamma, float mach) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(SHOCK_F32);
            int status = Library.call("rm_combustion_normal_shock_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, mach, out, detail);
            check(status, detail, cb);
            return readShockF32(out);
        }
    }

    /**
     * Upstream Mach number from the shock pressure ratio.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param p2P1 the shock pressure ratio
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double machFromShockPressureRatio(double gamma, double p2P1) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_mach_from_shock_pressure_ratio", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, p2P1, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * machFromShockPressureRatio.
     *
     * @param gamma the specific-heat ratio, above 1
     * @param p2P1 the shock pressure ratio
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float machFromShockPressureRatio(float gamma, float p2P1) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_mach_from_shock_pressure_ratio_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, p2P1, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shifting-equilibrium rocket performance.
     *
     * @param system the species, the formula matrix and the element totals
     * @param molarMass the molar mass of each species in kg per mole
     * @param hR the enthalpy divided by R in K
     * @param pcRatio the chamber pressure divided by the reference pressure
     * @param pcPe the chamber pressure divided by the exit pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static Rocket rocketShifting(SpeciesSystem system, double[] molarMass, double hR, double pcRatio, double pcPe, Options options, double[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumWorkLen((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment molar_massSeg = seg(arena, molarMass);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 8);
            MemorySegment out = arena.allocate(ROCKET);
            int status = Library.call("rm_combustion_rocket_shifting", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, OPTIONS, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), systemSeg, molar_massSeg, (long) molarMass.length, hR, pcRatio, pcPe, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readRocket(out);
        }
    }

    /**
     * rocketShifting.
     *
     * @param system the species, the formula matrix and the element totals
     * @param molarMass the molar mass of each species in kg per mole
     * @param hR the enthalpy divided by R in K
     * @param pcRatio the chamber pressure divided by the reference pressure
     * @param pcPe the chamber pressure divided by the exit pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static RocketF32 rocketShifting(SpeciesSystemF32 system, float[] molarMass, float hR, float pcRatio, float pcPe, OptionsF32 options, float[] n) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            long workLen = equilibriumWorkLenF32((long) system.b().length, (long) system.thermo().length);
            MemorySegment systemSeg = systemSeg(arena, system, cb);
            MemorySegment molar_massSeg = seg(arena, molarMass);
            MemorySegment optionsSeg = optionsSeg(arena, options);
            MemorySegment nSeg = seg(arena, n);
            MemorySegment workSeg = arena.allocate(workLen * 4);
            MemorySegment out = arena.allocate(ROCKET_F32);
            int status = Library.call("rm_combustion_rocket_shifting_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, SYSTEM_F32, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, OPTIONS_F32, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS), systemSeg, molar_massSeg, (long) molarMass.length, hR, pcRatio, pcPe, optionsSeg, nSeg, (long) n.length, workSeg, workLen, out, detail);
            check(status, detail, cb);
            copyBack(nSeg, n);
            return readRocketF32(out);
        }
    }

    /**
     * Lindemann falloff rate constant.
     *
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double falloffRateLindemann(double k0, double kinf, double m) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_falloff_rate_lindemann", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), k0, kinf, m, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * falloffRateLindemann.
     *
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float falloffRateLindemann(float k0, float kinf, float m) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_falloff_rate_lindemann_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), k0, kinf, m, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Troe falloff rate constant; has_t2 is 0 or 1 and t2 is read only when 1.
     *
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param t3 the value of t3
     * @param t1 the value of t1
     * @param t2 the value of t2
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double falloffRateTroe(double k0, double kinf, double m, double t, double a, double t3, double t1, double t2) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_falloff_rate_troe", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), k0, kinf, m, t, a, t3, t1, t2, 1, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Troe falloff rate constant; has_t2 is 0 or 1 and t2 is read only when 1.
     *
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param t3 the value of t3
     * @param t1 the value of t1
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double falloffRateTroe(double k0, double kinf, double m, double t, double a, double t3, double t1) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_falloff_rate_troe", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), k0, kinf, m, t, a, t3, t1, 0.0, 0, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * falloffRateTroe.
     *
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param t3 the value of t3
     * @param t1 the value of t1
     * @param t2 the value of t2
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float falloffRateTroe(float k0, float kinf, float m, float t, float a, float t3, float t1, float t2) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_falloff_rate_troe_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), k0, kinf, m, t, a, t3, t1, t2, 1, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * falloffRateTroe.
     *
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param t3 the value of t3
     * @param t1 the value of t1
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float falloffRateTroe(float k0, float kinf, float m, float t, float a, float t3, float t1) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_falloff_rate_troe_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), k0, kinf, m, t, a, t3, t1, 0.0f, 0, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * SRI falloff rate constant.
     *
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @param c the value of c
     * @param d the value of d
     * @param e the value of e
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static double falloffRateSri(double k0, double kinf, double m, double t, double a, double b, double c, double d, double e) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE);
            int status = Library.call("rm_combustion_falloff_rate_sri", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), k0, kinf, m, t, a, b, c, d, e, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * falloffRateSri.
     *
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @param c the value of c
     * @param d the value of d
     * @param e the value of e
     * @return the result of the call
     * @throws CombustionException when the library rejects the input
     */
    public static float falloffRateSri(float k0, float kinf, float m, float t, float a, float b, float c, float d, float e) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(ValueLayout.JAVA_FLOAT);
            int status = Library.call("rm_combustion_falloff_rate_sri_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), k0, kinf, m, t, a, b, c, d, e, out, detail);
            check(status, detail, cb);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }
    /** Closed-end reflection; Mach is relative to region 2, ratios are region 3 over region 2.
     * @param mach the mach value
     * @param pRatio the pRatio value
     * @param rhoRatio the rhoRatio value
     * @param tRatio the tRatio value
     */
    public record ReflectedShock(double mach, double pRatio, double rhoRatio, double tRatio) { }

    /** Station temperature in K, static/reference pressure, velocity in m/s and total moles.
     * @param t the t value
     * @param pRatio the pRatio value
     * @param velocity the velocity value
     * @param nTotal the nTotal value
     */
    public record CombustorState(double t, double pRatio, double velocity, double nTotal) { }

    /** Injector and combustor states, fictitious stagnation/reference pressure, and nozzle performance.
     * @param injector the injector value
     * @param combustor the combustor value
     * @param pInfRatio the pInfRatio value
     * @param rocket the rocket value
     */
    public record FiniteAreaRocket(CombustorState injector, CombustorState combustor, double pInfRatio, Rocket rocket) { }

    /** Closed-end reflection for finite gamma above one and incident Mach at least one.
     * @param gamma specific-heat ratio
     * @param mach incident Mach number
     * @return reflected Mach and pressure, density, temperature jumps
     * @throws CombustionException for invalid gamma or Mach
     */
    public static ReflectedShock reflectedShock(double gamma, double mach) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(32, 8);
            int status = Library.call("rm_combustion_reflected_shock", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, mach, out, detail);
            check(status, detail, new Callbacks());
            return new ReflectedShock(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8), out.get(ValueLayout.JAVA_DOUBLE, 16), out.get(ValueLayout.JAVA_DOUBLE, 24));
        }
    }
    private static CombustorState readStation(MemorySegment s, long offset) {
        return new CombustorState(s.get(ValueLayout.JAVA_DOUBLE, offset), s.get(ValueLayout.JAVA_DOUBLE, offset + 8), s.get(ValueLayout.JAVA_DOUBLE, offset + 16), s.get(ValueLayout.JAVA_DOUBLE, offset + 24));
    }
    /** Equilibrium finite-area combustor and nozzle.
     * @param system species and element totals
     * @param molarMass masses in kg/mol
     * @param hR enthalpy divided by R in mol K
     * @param pinjRatio injector/reference pressure, positive
     * @param pinjPe injector/exit pressure, above one
     * @param acAt combustor/throat area, at least one
     * @param nInjector output composition, one slot per species
     * @param nCombustor output composition, one slot per species
     * @param nExit output composition, one slot per species
     * @return station states and nozzle performance
     * @throws CombustionException for invalid inputs, species ranges or failed equilibrium
     */
    public static FiniteAreaRocket rocketFiniteArea(SpeciesSystem system, double[] molarMass, double hR, double pinjRatio, double pinjPe, double acAt, double[] nInjector, double[] nCombustor, double[] nExit) {
        return finiteAreaCall(system, molarMass, hR, pinjRatio, pinjPe, acAt, null, nInjector, nCombustor, nExit);
    }
    /** Equilibrium finite-area combustor and nozzle.
     * @param system species and element totals
     * @param molarMass masses in kg/mol
     * @param hR enthalpy divided by R in mol K
     * @param pinjRatio injector/reference pressure, positive
     * @param pinjPe injector/exit pressure, above one
     * @param acAt combustor/throat area, at least one
     * @param options equilibrium tolerance and iteration limit
     * @param nInjector output composition, one slot per species
     * @param nCombustor output composition, one slot per species
     * @param nExit output composition, one slot per species
     * @return station states and nozzle performance
     * @throws CombustionException for invalid inputs, species ranges or failed equilibrium
     */
    public static FiniteAreaRocket rocketFiniteAreaWithOptions(SpeciesSystem system, double[] molarMass, double hR, double pinjRatio, double pinjPe, double acAt, Options options, double[] nInjector, double[] nCombustor, double[] nExit) {
        java.util.Objects.requireNonNull(options);
        return finiteAreaCall(system, molarMass, hR, pinjRatio, pinjPe, acAt, options, nInjector, nCombustor, nExit);
    }
    private static FiniteAreaRocket finiteAreaCall(SpeciesSystem system, double[] molarMass, double hR, double pinjRatio, double pinjPe, double acAt, Options options, double[] nInjector, double[] nCombustor, double[] nExit) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment sys = systemSeg(arena, system, cb);
            MemorySegment mass = seg(arena, molarMass);
            MemorySegment ni = seg(arena, nInjector), nc = seg(arena, nCombustor), ne = seg(arena, nExit);
            long workLen = equilibriumWorkLen(system.b().length, system.thermo().length);
            MemorySegment work = arena.allocate(workLen * 8);
            MemorySegment out = arena.allocate(144, 8);
            java.util.List<MemoryLayout> layouts = new java.util.ArrayList<>(java.util.List.of(SYSTEM, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE));
            java.util.List<Object> values = new java.util.ArrayList<>(java.util.List.of(sys, mass, (long) molarMass.length, hR, pinjRatio, pinjPe, acAt));
            if (options != null) {
                layouts.add(OPTIONS); values.add(optionsSeg(arena, options));
            }
            layouts.addAll(java.util.List.of(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
            values.addAll(java.util.List.of(ni, (long) nInjector.length, nc, (long) nCombustor.length, ne, (long) nExit.length, work, workLen, out, detail));
            String name = "rm_combustion_rocket_finite_area" + (options == null ? "" : "_with_options") + "";
            int status = Library.call(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts.toArray(MemoryLayout[]::new)), values.toArray());
            check(status, detail, cb);
            copyBack(ni, nInjector); copyBack(nc, nCombustor); copyBack(ne, nExit);
            return new FiniteAreaRocket(readStation(out, 0), readStation(out, 32), out.get(ValueLayout.JAVA_DOUBLE, 64), readRocket(out.asSlice(72)));
        }
    }
    /** Closed-end reflection; Mach is relative to region 2, ratios are region 3 over region 2.
     * @param mach the mach value
     * @param pRatio the pRatio value
     * @param rhoRatio the rhoRatio value
     * @param tRatio the tRatio value
     */
    public record ReflectedShockF32(float mach, float pRatio, float rhoRatio, float tRatio) { }

    /** Station temperature in K, static/reference pressure, velocity in m/s and total moles.
     * @param t the t value
     * @param pRatio the pRatio value
     * @param velocity the velocity value
     * @param nTotal the nTotal value
     */
    public record CombustorStateF32(float t, float pRatio, float velocity, float nTotal) { }

    /** Injector and combustor states, fictitious stagnation/reference pressure, and nozzle performance.
     * @param injector the injector value
     * @param combustor the combustor value
     * @param pInfRatio the pInfRatio value
     * @param rocket the rocket value
     */
    public record FiniteAreaRocketF32(CombustorStateF32 injector, CombustorStateF32 combustor, float pInfRatio, RocketF32 rocket) { }

    /** Closed-end reflection for finite gamma above one and incident Mach at least one.
     * @param gamma specific-heat ratio
     * @param mach incident Mach number
     * @return reflected Mach and pressure, density, temperature jumps
     * @throws CombustionException for invalid gamma or Mach
     */
    public static ReflectedShockF32 reflectedShock(float gamma, float mach) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment out = arena.allocate(16, 4);
            int status = Library.call("rm_combustion_reflected_shock_f32", FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.ADDRESS, ValueLayout.ADDRESS), gamma, mach, out, detail);
            check(status, detail, new Callbacks());
            return new ReflectedShockF32(out.get(ValueLayout.JAVA_FLOAT, 0), out.get(ValueLayout.JAVA_FLOAT, 4), out.get(ValueLayout.JAVA_FLOAT, 8), out.get(ValueLayout.JAVA_FLOAT, 12));
        }
    }
    private static CombustorStateF32 readStationF32(MemorySegment s, long offset) {
        return new CombustorStateF32(s.get(ValueLayout.JAVA_FLOAT, offset), s.get(ValueLayout.JAVA_FLOAT, offset + 4), s.get(ValueLayout.JAVA_FLOAT, offset + 8), s.get(ValueLayout.JAVA_FLOAT, offset + 12));
    }
    /** Equilibrium finite-area combustor and nozzle.
     * @param system species and element totals
     * @param molarMass masses in kg/mol
     * @param hR enthalpy divided by R in mol K
     * @param pinjRatio injector/reference pressure, positive
     * @param pinjPe injector/exit pressure, above one
     * @param acAt combustor/throat area, at least one
     * @param nInjector output composition, one slot per species
     * @param nCombustor output composition, one slot per species
     * @param nExit output composition, one slot per species
     * @return station states and nozzle performance
     * @throws CombustionException for invalid inputs, species ranges or failed equilibrium
     */
    public static FiniteAreaRocketF32 rocketFiniteArea(SpeciesSystemF32 system, float[] molarMass, float hR, float pinjRatio, float pinjPe, float acAt, float[] nInjector, float[] nCombustor, float[] nExit) {
        return finiteAreaCall(system, molarMass, hR, pinjRatio, pinjPe, acAt, null, nInjector, nCombustor, nExit);
    }
    /** Equilibrium finite-area combustor and nozzle.
     * @param system species and element totals
     * @param molarMass masses in kg/mol
     * @param hR enthalpy divided by R in mol K
     * @param pinjRatio injector/reference pressure, positive
     * @param pinjPe injector/exit pressure, above one
     * @param acAt combustor/throat area, at least one
     * @param options equilibrium tolerance and iteration limit
     * @param nInjector output composition, one slot per species
     * @param nCombustor output composition, one slot per species
     * @param nExit output composition, one slot per species
     * @return station states and nozzle performance
     * @throws CombustionException for invalid inputs, species ranges or failed equilibrium
     */
    public static FiniteAreaRocketF32 rocketFiniteAreaWithOptions(SpeciesSystemF32 system, float[] molarMass, float hR, float pinjRatio, float pinjPe, float acAt, OptionsF32 options, float[] nInjector, float[] nCombustor, float[] nExit) {
        java.util.Objects.requireNonNull(options);
        return finiteAreaCall(system, molarMass, hR, pinjRatio, pinjPe, acAt, options, nInjector, nCombustor, nExit);
    }
    private static FiniteAreaRocketF32 finiteAreaCall(SpeciesSystemF32 system, float[] molarMass, float hR, float pinjRatio, float pinjPe, float acAt, OptionsF32 options, float[] nInjector, float[] nCombustor, float[] nExit) {
        try (Arena arena = Arena.ofConfined()) {
            Callbacks cb = new Callbacks();
            MemorySegment detail = arena.allocate(DETAIL);
            MemorySegment sys = systemSeg(arena, system, cb);
            MemorySegment mass = seg(arena, molarMass);
            MemorySegment ni = seg(arena, nInjector), nc = seg(arena, nCombustor), ne = seg(arena, nExit);
            long workLen = equilibriumWorkLenF32(system.b().length, system.thermo().length);
            MemorySegment work = arena.allocate(workLen * 4);
            MemorySegment out = arena.allocate(72, 4);
            java.util.List<MemoryLayout> layouts = new java.util.ArrayList<>(java.util.List.of(SYSTEM_F32, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT));
            java.util.List<Object> values = new java.util.ArrayList<>(java.util.List.of(sys, mass, (long) molarMass.length, hR, pinjRatio, pinjPe, acAt));
            if (options != null) {
                layouts.add(OPTIONS_F32); values.add(optionsSeg(arena, options));
            }
            layouts.addAll(java.util.List.of(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS));
            values.addAll(java.util.List.of(ni, (long) nInjector.length, nc, (long) nCombustor.length, ne, (long) nExit.length, work, workLen, out, detail));
            String name = "rm_combustion_rocket_finite_area" + (options == null ? "" : "_with_options") + "_f32";
            int status = Library.call(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts.toArray(MemoryLayout[]::new)), values.toArray());
            check(status, detail, cb);
            copyBack(ni, nInjector); copyBack(nc, nCombustor); copyBack(ne, nExit);
            return new FiniteAreaRocketF32(readStationF32(out, 0), readStationF32(out, 16), out.get(ValueLayout.JAVA_FLOAT, 32), readRocketF32(out.asSlice(36)));
        }
    }

    private static final String[] UNCERTAIN_ARRHENIUS_RATE_IN = new String[] {"a", "b", "ea_r", "t"};
    private static final String[] UNCERTAIN_ARRHENIUS_RATE_OUT = new String[] {"result"};

    /**
     * arrheniusRate with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] arrheniusRatePropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_arrhenius_rate", UNCERTAIN_ARRHENIUS_RATE_IN, UNCERTAIN_ARRHENIUS_RATE_OUT, value, stdDev, corr, -1);
    }

    /**
     * arrheniusRate with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param a the measured a
     * @param b the measured b
     * @param eaR the measured ea_r
     * @param t the measured t
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain arrheniusRate(Measured a, Measured b, Measured eaR, Measured t) {
        return arrheniusRatePropagate(UncertainCalls.values(a, b, eaR, t), UncertainCalls.devs(a, b, eaR, t), null)[0];
    }

    private static final String[] UNCERTAIN_REVERSE_RATE_CONSTANT_IN = new String[] {"kf", "ln_kc"};
    private static final String[] UNCERTAIN_REVERSE_RATE_CONSTANT_OUT = new String[] {"result"};

    /**
     * reverseRateConstant with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] reverseRateConstantPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_reverse_rate_constant", UNCERTAIN_REVERSE_RATE_CONSTANT_IN, UNCERTAIN_REVERSE_RATE_CONSTANT_OUT, value, stdDev, corr, -1);
    }

    /**
     * reverseRateConstant with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param kf the measured kf
     * @param lnKc the measured ln_kc
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain reverseRateConstant(Measured kf, Measured lnKc) {
        return reverseRateConstantPropagate(UncertainCalls.values(kf, lnKc), UncertainCalls.devs(kf, lnKc), null)[0];
    }

    private static final String[] UNCERTAIN_FALLOFF_RATE_LINDEMANN_IN = new String[] {"k0", "kinf", "m"};
    private static final String[] UNCERTAIN_FALLOFF_RATE_LINDEMANN_OUT = new String[] {"result"};

    /**
     * falloffRateLindemann with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] falloffRateLindemannPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_falloff_rate_lindemann", UNCERTAIN_FALLOFF_RATE_LINDEMANN_IN, UNCERTAIN_FALLOFF_RATE_LINDEMANN_OUT, value, stdDev, corr, -1);
    }

    /**
     * falloffRateLindemann with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param k0 the measured k0
     * @param kinf the measured kinf
     * @param m the measured m
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain falloffRateLindemann(Measured k0, Measured kinf, Measured m) {
        return falloffRateLindemannPropagate(UncertainCalls.values(k0, kinf, m), UncertainCalls.devs(k0, kinf, m), null)[0];
    }

    private static final String[] UNCERTAIN_CHARACTERISTIC_VELOCITY_IN = new String[] {"gamma", "r_specific", "t_c"};
    private static final String[] UNCERTAIN_CHARACTERISTIC_VELOCITY_OUT = new String[] {"result"};

    /**
     * characteristicVelocity with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] characteristicVelocityPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_characteristic_velocity", UNCERTAIN_CHARACTERISTIC_VELOCITY_IN, UNCERTAIN_CHARACTERISTIC_VELOCITY_OUT, value, stdDev, corr, -1);
    }

    /**
     * characteristicVelocity with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param rSpecific the measured r_specific
     * @param tC the measured t_c
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain characteristicVelocity(Measured gamma, Measured rSpecific, Measured tC) {
        return characteristicVelocityPropagate(UncertainCalls.values(gamma, rSpecific, tC), UncertainCalls.devs(gamma, rSpecific, tC), null)[0];
    }

    private static final String[] UNCERTAIN_THRUST_COEFFICIENT_IN = new String[] {"gamma", "pe_pc", "pa_pc", "area_ratio"};
    private static final String[] UNCERTAIN_THRUST_COEFFICIENT_OUT = new String[] {"result"};

    /**
     * thrustCoefficient with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] thrustCoefficientPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_thrust_coefficient", UNCERTAIN_THRUST_COEFFICIENT_IN, UNCERTAIN_THRUST_COEFFICIENT_OUT, value, stdDev, corr, -1);
    }

    /**
     * thrustCoefficient with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param pePc the measured pe_pc
     * @param paPc the measured pa_pc
     * @param areaRatio the measured area_ratio
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain thrustCoefficient(Measured gamma, Measured pePc, Measured paPc, Measured areaRatio) {
        return thrustCoefficientPropagate(UncertainCalls.values(gamma, pePc, paPc, areaRatio), UncertainCalls.devs(gamma, pePc, paPc, areaRatio), null)[0];
    }

    private static final String[] UNCERTAIN_EXHAUST_VELOCITY_IN = new String[] {"gamma", "r_specific", "t_c", "pe_pc"};
    private static final String[] UNCERTAIN_EXHAUST_VELOCITY_OUT = new String[] {"result"};

    /**
     * exhaustVelocity with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] exhaustVelocityPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_exhaust_velocity", UNCERTAIN_EXHAUST_VELOCITY_IN, UNCERTAIN_EXHAUST_VELOCITY_OUT, value, stdDev, corr, -1);
    }

    /**
     * exhaustVelocity with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param rSpecific the measured r_specific
     * @param tC the measured t_c
     * @param pePc the measured pe_pc
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain exhaustVelocity(Measured gamma, Measured rSpecific, Measured tC, Measured pePc) {
        return exhaustVelocityPropagate(UncertainCalls.values(gamma, rSpecific, tC, pePc), UncertainCalls.devs(gamma, rSpecific, tC, pePc), null)[0];
    }

    private static final String[] UNCERTAIN_AREA_RATIO_FROM_MACH_IN = new String[] {"gamma", "mach"};
    private static final String[] UNCERTAIN_AREA_RATIO_FROM_MACH_OUT = new String[] {"result"};

    /**
     * areaRatioFromMach with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] areaRatioFromMachPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_area_ratio_from_mach", UNCERTAIN_AREA_RATIO_FROM_MACH_IN, UNCERTAIN_AREA_RATIO_FROM_MACH_OUT, value, stdDev, corr, -1);
    }

    /**
     * areaRatioFromMach with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param mach the measured mach
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain areaRatioFromMach(Measured gamma, Measured mach) {
        return areaRatioFromMachPropagate(UncertainCalls.values(gamma, mach), UncertainCalls.devs(gamma, mach), null)[0];
    }

    private static final String[] UNCERTAIN_PRESSURE_RATIO_FROM_MACH_IN = new String[] {"gamma", "mach"};
    private static final String[] UNCERTAIN_PRESSURE_RATIO_FROM_MACH_OUT = new String[] {"result"};

    /**
     * pressureRatioFromMach with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] pressureRatioFromMachPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_pressure_ratio_from_mach", UNCERTAIN_PRESSURE_RATIO_FROM_MACH_IN, UNCERTAIN_PRESSURE_RATIO_FROM_MACH_OUT, value, stdDev, corr, -1);
    }

    /**
     * pressureRatioFromMach with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param mach the measured mach
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain pressureRatioFromMach(Measured gamma, Measured mach) {
        return pressureRatioFromMachPropagate(UncertainCalls.values(gamma, mach), UncertainCalls.devs(gamma, mach), null)[0];
    }

    private static final String[] UNCERTAIN_MACH_FROM_AREA_RATIO_IN = new String[] {"gamma", "area_ratio"};
    private static final String[] UNCERTAIN_MACH_FROM_AREA_RATIO_OUT = new String[] {"result"};

    /**
     * machFromAreaRatio with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @param supersonic true for the supersonic branch
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] machFromAreaRatioPropagate(double[] value, double[] stdDev, double[][] corr, boolean supersonic) {
        return UncertainCalls.propagate("rm_combustion_mach_from_area_ratio", UNCERTAIN_MACH_FROM_AREA_RATIO_IN, UNCERTAIN_MACH_FROM_AREA_RATIO_OUT, value, stdDev, corr, supersonic ? 1 : 0);
    }

    /**
     * machFromAreaRatio with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param areaRatio the measured area_ratio
     * @param supersonic true for the supersonic branch
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain machFromAreaRatio(Measured gamma, Measured areaRatio, boolean supersonic) {
        return machFromAreaRatioPropagate(UncertainCalls.values(gamma, areaRatio), UncertainCalls.devs(gamma, areaRatio), null, supersonic)[0];
    }

    private static final String[] UNCERTAIN_MACH_FROM_SHOCK_PRESSURE_RATIO_IN = new String[] {"gamma", "p2_p1"};
    private static final String[] UNCERTAIN_MACH_FROM_SHOCK_PRESSURE_RATIO_OUT = new String[] {"result"};

    /**
     * machFromShockPressureRatio with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] machFromShockPressureRatioPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_mach_from_shock_pressure_ratio", UNCERTAIN_MACH_FROM_SHOCK_PRESSURE_RATIO_IN, UNCERTAIN_MACH_FROM_SHOCK_PRESSURE_RATIO_OUT, value, stdDev, corr, -1);
    }

    /**
     * machFromShockPressureRatio with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param p2P1 the measured p2_p1
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain machFromShockPressureRatio(Measured gamma, Measured p2P1) {
        return machFromShockPressureRatioPropagate(UncertainCalls.values(gamma, p2P1), UncertainCalls.devs(gamma, p2P1), null)[0];
    }

    private static final String[] UNCERTAIN_CJ_DETONATION_IN = new String[] {"gamma", "q_rt"};
    private static final String[] UNCERTAIN_CJ_DETONATION_OUT = new String[] {"mach", "p_ratio", "rho_ratio", "t_ratio"};

    /**
     * cjDetonation with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] cjDetonationPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_cj_detonation", UNCERTAIN_CJ_DETONATION_IN, UNCERTAIN_CJ_DETONATION_OUT, value, stdDev, corr, -1);
    }

    /**
     * cjDetonation with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param qRt the measured q_rt
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static DetonationU cjDetonation(Measured gamma, Measured qRt) {
        Uncertain[] r = cjDetonationPropagate(UncertainCalls.values(gamma, qRt), UncertainCalls.devs(gamma, qRt), null);
        return new DetonationU(r[0], r[1], r[2], r[3]);
    }

    private static final String[] UNCERTAIN_REFLECTED_SHOCK_IN = new String[] {"gamma", "mach"};
    private static final String[] UNCERTAIN_REFLECTED_SHOCK_OUT = new String[] {"mach", "p_ratio", "rho_ratio", "t_ratio"};

    /**
     * reflectedShock with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] reflectedShockPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_reflected_shock", UNCERTAIN_REFLECTED_SHOCK_IN, UNCERTAIN_REFLECTED_SHOCK_OUT, value, stdDev, corr, -1);
    }

    /**
     * reflectedShock with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param mach the measured mach
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static ReflectedShockU reflectedShock(Measured gamma, Measured mach) {
        Uncertain[] r = reflectedShockPropagate(UncertainCalls.values(gamma, mach), UncertainCalls.devs(gamma, mach), null);
        return new ReflectedShockU(r[0], r[1], r[2], r[3]);
    }

    private static final String[] UNCERTAIN_NORMAL_SHOCK_IN = new String[] {"gamma", "mach"};
    private static final String[] UNCERTAIN_NORMAL_SHOCK_OUT = new String[] {"mach", "p_ratio", "rho_ratio", "t_ratio", "p0_ratio"};

    /**
     * normalShock with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     *
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static Uncertain[] normalShockPropagate(double[] value, double[] stdDev, double[][] corr) {
        return UncertainCalls.propagate("rm_combustion_normal_shock", UNCERTAIN_NORMAL_SHOCK_IN, UNCERTAIN_NORMAL_SHOCK_OUT, value, stdDev, corr, -1);
    }

    /**
     * normalShock with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     *
     * @param gamma the measured gamma
     * @param mach the measured mach
     * @return the result with its standard deviation and gradient
     * @throws CombustionException when the library rejects the input
     */
    public static ShockU normalShock(Measured gamma, Measured mach) {
        Uncertain[] r = normalShockPropagate(UncertainCalls.values(gamma, mach), UncertainCalls.devs(gamma, mach), null);
        return new ShockU(r[0], r[1], r[2], r[3], r[4]);
    }

    /**
     * Uncertain result of DetonationU.
     *
     * @param mach the measured mach
     * @param pRatio the measured pRatio
     * @param rhoRatio the measured rhoRatio
     * @param tRatio the measured tRatio
     */
    public record DetonationU(Uncertain mach, Uncertain pRatio, Uncertain rhoRatio, Uncertain tRatio) {
        /**
         * The near_limit warnings of the call.
         *
         * @return the warnings, each naming an input
         */
        public java.util.List<String> warnings() {
            return mach.warnings();
        }
    }

    /**
     * Uncertain result of ReflectedShockU.
     *
     * @param mach the measured mach
     * @param pRatio the measured pRatio
     * @param rhoRatio the measured rhoRatio
     * @param tRatio the measured tRatio
     */
    public record ReflectedShockU(Uncertain mach, Uncertain pRatio, Uncertain rhoRatio, Uncertain tRatio) {
        /**
         * The near_limit warnings of the call.
         *
         * @return the warnings, each naming an input
         */
        public java.util.List<String> warnings() {
            return mach.warnings();
        }
    }

    /**
     * Uncertain result of ShockU.
     *
     * @param mach the measured mach
     * @param pRatio the measured pRatio
     * @param rhoRatio the measured rhoRatio
     * @param tRatio the measured tRatio
     * @param p0Ratio the measured p0Ratio
     */
    public record ShockU(Uncertain mach, Uncertain pRatio, Uncertain rhoRatio, Uncertain tRatio, Uncertain p0Ratio) {
        /**
         * The near_limit warnings of the call.
         *
         * @return the warnings, each naming an input
         */
        public java.util.List<String> warnings() {
            return mach.warnings();
        }
    }
}
