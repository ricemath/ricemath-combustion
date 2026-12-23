package com.ricemath.combustion;

import java.util.List;

/**
 * One output of an uncertain call: the value (the bits of the plain result), its standard deviation
 * and the gradient with respect to the inputs, in the order of the arguments. An output can be
 * unavailable (a jump of the function inside the uncertainty); reading it then throws the exception
 * with the reason, and {@link #isAvailable()} tests it.
 *
 * @param value the value
 * @param stdDev the standard deviation
 * @param gradient the partial derivatives with respect to the inputs
 * @param isAvailable false when the output is unavailable
 * @param reason the reason when the output is unavailable, else an empty text
 * @param warnings the near_limit warnings of the call, each naming an input
 */
public record Uncertain(double value, double stdDev, double[] gradient, boolean isAvailable, String reason,
        List<String> warnings) {
    /**
     * Copies the arrays and lists.
     *
     * @throws NullPointerException when an argument is null
     */
    public Uncertain {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    private void need() {
        if (!isAvailable) {
            throw CombustionException.named(ErrorKind.UNAVAILABLE, "", reason);
        }
    }

    /**
     * The value.
     *
     * @return the value
     * @throws CombustionException when the output is unavailable
     */
    @Override
    public double value() {
        need();
        return value;
    }

    /**
     * The standard deviation.
     *
     * @return the standard deviation
     * @throws CombustionException when the output is unavailable
     */
    @Override
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * The gradient.
     *
     * @return a copy of the partial derivatives
     * @throws CombustionException when the output is unavailable
     */
    @Override
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    @Override
    public String toString() {
        if (!isAvailable) {
            return "unavailable (" + reason + ")";
        }
        return value + " +/- " + stdDev + (warnings.isEmpty() ? "" : " " + warnings);
    }
}
