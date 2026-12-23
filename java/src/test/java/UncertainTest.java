import com.ricemath.combustion.Combustion;
import com.ricemath.combustion.CombustionException;
import com.ricemath.combustion.ErrorKind;
import com.ricemath.combustion.Measured;
import com.ricemath.combustion.Uncertain;
import java.nio.file.Files;
import java.nio.file.Path;

/** Tests of the overloads for measured numbers. Run from the repository root. */
public final class UncertainTest {
    private UncertainTest() { }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    private static double[] list(String s) {
        String[] p = s.split(",");
        double[] v = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            v[i] = Double.parseDouble(p[i]);
        }
        return v;
    }

    /** Given plain calls with double and float arguments, when compiled, then they need no cast and keep the bits. */
    private static void plainCallsStayUnambiguous() {
        double d = Combustion.arrheniusRate(1e10, 0.5, 8000.0, 1000.0);
        float f = Combustion.arrheniusRate(1e10f, 0.5f, 8000.0f, 1000.0f);
        Uncertain u = Combustion.arrheniusRate(Measured.exact(1e10), Measured.exact(0.5), Measured.exact(8000.0),
                Measured.exact(1000.0));
        check(Double.doubleToRawLongBits(d) == Double.doubleToRawLongBits(u.value()), "value bits of the plain result");
        check(u.stdDev() == 0.0, "exact inputs give std_dev 0");
        check(f > 0.0f, "float call");
        check(Combustion.machFromAreaRatio(1.4, 5.0, true) > 1.0, "plain call with a flag");
        check(Combustion.normalShock(1.4, 2.0).mach() < 1.0, "plain record call");
        check(Combustion.normalShock(1.4f, 2.0f).mach() < 1.0f, "plain float record call");
    }

    private static Uncertain[] replayRow(String name, String flag, double[] x) {
        double[] sd = new double[x.length];
        boolean sup = flag.equals("supersonic");
        return switch (name) {
            case "arrhenius_rate" -> Combustion.arrheniusRatePropagate(x, sd, null);
            case "reverse_rate_constant" -> Combustion.reverseRateConstantPropagate(x, sd, null);
            case "falloff_rate_lindemann" -> Combustion.falloffRateLindemannPropagate(x, sd, null);
            case "characteristic_velocity" -> Combustion.characteristicVelocityPropagate(x, sd, null);
            case "thrust_coefficient" -> Combustion.thrustCoefficientPropagate(x, sd, null);
            case "exhaust_velocity" -> Combustion.exhaustVelocityPropagate(x, sd, null);
            case "area_ratio_from_mach" -> Combustion.areaRatioFromMachPropagate(x, sd, null);
            case "pressure_ratio_from_mach" -> Combustion.pressureRatioFromMachPropagate(x, sd, null);
            case "mach_from_area_ratio" -> Combustion.machFromAreaRatioPropagate(x, sd, null, sup);
            case "mach_from_shock_pressure_ratio" -> Combustion.machFromShockPressureRatioPropagate(x, sd, null);
            case "cj_detonation" -> Combustion.cjDetonationPropagate(x, sd, null);
            case "reflected_shock" -> Combustion.reflectedShockPropagate(x, sd, null);
            case "normal_shock" -> Combustion.normalShockPropagate(x, sd, null);
            default -> throw new AssertionError("unknown function " + name);
        };
    }

    /** Given the reference table, when the methods run, then value and gradient agree with it. */
    private static void replayReference() throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            String[] f = line.split("\t");
            double[] x = list(f[3]);
            Uncertain u = replayRow(f[0], f[2], x)[Integer.parseInt(f[4])];
            double want = Double.parseDouble(f[5]);
            check(Math.abs(u.value() - want) <= 1e-9 * Math.abs(want), f[0] + " value " + u.value() + " " + want);
            double[] wantGrad = list(f[6]);
            double scale = 0.0;
            for (double w : wantGrad) {
                scale = Math.max(scale, Math.abs(w));
            }
            double[] got = u.gradient();
            for (int i = 0; i < wantGrad.length; i++) {
                check(Math.abs(got[i] - wantGrad[i]) <= 1e-9 * Math.max(Math.abs(wantGrad[i]), 1e-3 * scale),
                        f[0] + " gradient " + i + ": " + got[i] + " " + wantGrad[i]);
            }
            rows++;
        }
        check(rows >= 40, "rows replayed: " + rows);
    }

    /** Given std_dev, when propagated, then the variance follows the sum with the correlation. */
    private static void variance() {
        Uncertain u = Combustion.reverseRateConstant(new Measured(2.0, 0.1), new Measured(1.0, 0.2));
        double[] g = u.gradient();
        double want = Math.sqrt(g[0] * g[0] * 0.01 + g[1] * g[1] * 0.04);
        check(Math.abs(u.stdDev() - want) <= 1e-12 * want, "variance without correlation");
        double[][] r = {{1.0, 0.5}, {0.5, 1.0}};
        Uncertain c = Combustion.reverseRateConstantPropagate(new double[] {2.0, 1.0}, new double[] {0.1, 0.2}, r)[0];
        double wantC = Math.sqrt(g[0] * g[0] * 0.01 + g[1] * g[1] * 0.04 + 2 * g[0] * g[1] * 0.1 * 0.2 * 0.5);
        check(Math.abs(c.stdDev() - wantC) <= 1e-12 * wantC, "variance with correlation");
    }

    /** Given a bad std_dev or a point where the plain call fails, when called, then the exception names the reason. */
    private static void errors() {
        try {
            new Measured(1.0, -1.0);
            check(false, "negative std_dev");
        } catch (CombustionException e) {
            check(e.kind() == ErrorKind.BAD_STD_DEV && e.getMessage().contains("std_dev"), "bad std_dev: " + e);
        }
        try {
            Combustion.arrheniusRatePropagate(new double[] {1, 1, 1, 1}, new double[] {0, Double.NaN, 0, 0}, null);
            check(false, "NaN std_dev");
        } catch (CombustionException e) {
            check(e.kind() == ErrorKind.BAD_STD_DEV && e.getMessage().contains("b"), "NaN std_dev: " + e);
        }
        try {
            Combustion.normalShock(Measured.exact(1.0), Measured.exact(2.0));
            check(false, "gamma 1 is an error");
        } catch (CombustionException e) {
            check(e.getMessage().contains("gamma"), "error names the input: " + e);
        }
        try {
            Combustion.reverseRateConstantPropagate(new double[] {1, 1}, new double[] {0, 0}, new double[][] {{1.0}});
            check(false, "bad correlation");
        } catch (CombustionException e) {
            check(e.kind() == ErrorKind.BAD_CORRELATION, "bad correlation: " + e);
        }
    }

    /** Given an input within 2 std_dev of its limit, when called, then the result has a warning that names it. */
    private static void nearLimit() {
        Uncertain u = Combustion.exhaustVelocity(Measured.exact(1.4), Measured.exact(300.0), Measured.exact(3000.0),
                new Measured(0.99, 0.01));
        check(u.isAvailable() && !u.warnings().isEmpty(), "near_limit warning");
        check(u.warnings().get(0).contains("pe_pc") && u.toString().contains("near_limit"), "warning names input");
        Uncertain far = Combustion.exhaustVelocity(Measured.exact(1.4), Measured.exact(300.0),
                Measured.exact(3000.0), new Measured(0.5, 0.01));
        check(far.warnings().isEmpty(), "no warning away from the limit");
        Uncertain gone = new Uncertain(Double.NaN, Double.NaN, new double[] {Double.NaN}, false, "a jump", java.util.List.of());
        check(!gone.isAvailable(), "unavailable output");
        try {
            gone.value();
            check(false, "reading an unavailable output");
        } catch (CombustionException e) {
            check(e.kind() == ErrorKind.UNAVAILABLE && e.getMessage().contains("a jump"), "reason: " + e);
        }
    }

    /**
     * Runs the tests.
     *
     * @param args not used
     * @throws Exception when a test fails
     */
    public static void main(String[] args) throws Exception {
        plainCallsStayUnambiguous();
        replayReference();
        variance();
        errors();
        nearLimit();
        System.out.println("UncertainTest ok");
    }
}
