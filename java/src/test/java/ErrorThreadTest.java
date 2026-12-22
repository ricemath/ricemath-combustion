import com.ricemath.combustion.Combustion;
import com.ricemath.combustion.Combustion.Thermo;
import com.ricemath.combustion.CombustionException;
import com.ricemath.combustion.ErrorKind;
import java.util.ArrayList;
import java.util.List;

/** Checks the error mapping, the callback exception and the use from four threads. */
public final class ErrorThreadTest {
    private ErrorThreadTest() { }

    private static final class Boom extends RuntimeException {
        private static final long serialVersionUID = 1L;
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    private static void missingPlatform() {
        System.setProperty("os.name", "MissingOS");
        System.setProperty("os.arch", "riscv64");
        try {
            Combustion.version();
            throw new AssertionError("missing platform loaded");
        } catch (ExceptionInInitializerError e) {
            if (!(e.getCause() instanceof CombustionException cause)
                    || cause.kind() != ErrorKind.LIBRARY_NOT_FOUND
                    || !cause.getMessage().contains("missingos-riscv64")
                    || !cause.getMessage().contains("ricemath.combustion.lib")) {
                throw new AssertionError("incomplete loader diagnostic", e);
            }
        }
        System.out.println("missingPlatform PASS");
    }

    /**
     * Runs the checks.
     *
     * @param args use missing-platform to test an absent jar resource
     * @throws Exception when a thread fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("missing-platform")) {
            missingPlatform();
            return;
        }
        try {
            Combustion.areaRatioFromMach(0.5, 2.0);
            check(false, "gamma 0.5 must fail");
        } catch (CombustionException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT || e.kind() == ErrorKind.OUT_OF_RANGE, "kind " + e.kind());
            check(e.argument() == 1, "argument " + e.argument());
            check(!e.field().isEmpty(), "field named");
            System.out.println("error: " + e.getMessage());
        }
        try {
            Combustion.solveDense(new double[] {1, 2, 2, 4}, new double[] {1, 1});
            check(false, "singular matrix must fail");
        } catch (CombustionException e) {
            check(e.kind() == ErrorKind.SINGULAR, "singular " + e.kind());
        }
        try {
            Thermo bad = new Thermo(200, 6000, (q, t) -> {
                throw new Boom();
            });
            Combustion.mixtureCpR(new Thermo[] {bad}, new double[] {1.0}, 300.0);
            check(false, "callback exception must come back");
        } catch (Boom e) {
            System.out.println("callback exception returned");
        }
        double single = Combustion.areaRatioFromMach(1.4, 2.0);
        List<Thread> threads = new ArrayList<>();
        double[] results = new double[4];
        for (int i = 0; i < 4; i++) {
            final int k = i;
            Thread th = new Thread(() -> {
                double v = 0;
                for (int j = 0; j < 2000; j++) {
                    v = Combustion.areaRatioFromMach(1.4, 2.0);
                    Thermo s = new Thermo(200, 6000, (q, t) -> 3.5);
                    Combustion.mixtureCpR(new Thermo[] {s}, new double[] {1.0}, 300.0);
                }
                results[k] = v;
            });
            threads.add(th);
            th.start();
        }
        for (Thread th : threads) {
            th.join();
        }
        for (double r : results) {
            check(r == single, "thread result " + r + " vs " + single);
        }
        check(!Combustion.version().isEmpty(), "version");
        System.out.println("ErrorThreadTest ok");
    }
}
