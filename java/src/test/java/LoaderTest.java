import com.ricemath.combustion.Combustion;
import com.ricemath.combustion.CombustionException;
import com.ricemath.combustion.ErrorKind;

/** Checks the diagnostic for a platform absent from the jar. */
public final class LoaderTest {
    private LoaderTest() { }

    /**
     * Given a missing platform, when loading, then the diagnostic names it and the override.
     * @param args unused
     */
    public static void main(String[] args) {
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
        System.out.println("LoaderTest PASS");
    }
}
