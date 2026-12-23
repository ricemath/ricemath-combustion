package com.ricemath.combustion;

/**
 * A measured number: a value and its standard deviation. The standard deviation has the unit of the
 * value; for a temperature it is a difference. A standard deviation of 0 is an exact input.
 *
 * @param value the value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws CombustionException with kind BAD_STD_DEV when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw CombustionException.named(ErrorKind.BAD_STD_DEV, "std_dev",
                    "std_dev is negative, infinite or NaN: " + stdDev);
        }
    }

    /**
     * An exact input (standard deviation 0).
     *
     * @param x the value
     * @return the exact measured number
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
