namespace RiceMath.Combustion;

/// <summary>A measured number: a value and its standard deviation (in the unit of the value; for a temperature, a difference).</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation; 0 is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation. The constructor throws <see cref="CombustionException"/> when it is negative, infinite or NaN.</summary>
    public double StdDev { get; } = Uncertainty.CheckStdDev(StdDev, "value");

    /// <summary>Returns an exact input: the standard deviation is 0.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The exact number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);
}
