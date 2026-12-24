using System.Globalization;

namespace RiceMath.Combustion;

/// <summary>
/// One output of a call with uncertainty: the value (the bits of the plain result), its standard deviation and the
/// gradient with respect to the inputs, in the order of the arguments. An output can be unavailable (a jump of the
/// function inside the uncertainty): reading it then throws <see cref="CombustionException"/> with the reason, and
/// <see cref="IsAvailable"/> tests it.
/// </summary>
public sealed record Uncertain
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;

    internal Uncertain(double value, double stdDev, double[] gradient, bool isAvailable, string reason, IReadOnlyList<string> warnings)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.IsAvailable = isAvailable;
        this.Reason = reason;
        this.Warnings = warnings;
    }

    /// <summary>Gets the value. Throws when the output is unavailable.</summary>
    public double Value => this.Need(this.value);

    /// <summary>Gets the standard deviation. Throws when the output is unavailable.</summary>
    public double StdDev => this.Need(this.stdDev);

    /// <summary>Gets a copy of the partial derivatives with respect to the inputs. Throws when the output is unavailable.</summary>
    public double[] Gradient => this.Need(this.gradient).ToArray();

    /// <summary>Gets a value that tells whether the output is available.</summary>
    public bool IsAvailable { get; }

    /// <summary>Gets the reason when the output is unavailable, else an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the near_limit warnings of the call, each naming an input.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <inheritdoc/>
    public override string ToString()
    {
        if (!this.IsAvailable)
        {
            return "unavailable (" + this.Reason + ")";
        }

        string text = this.value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + this.stdDev.ToString("R", CultureInfo.InvariantCulture);
        return this.Warnings.Count == 0 ? text : text + " [" + string.Join("; ", this.Warnings) + "]";
    }

    private T Need<T>(T x) =>
        this.IsAvailable ? x : throw CombustionException.Named(CombustionErrorKind.Unavailable, string.Empty, this.Reason);
}

internal static class Uncertainty
{
    internal static double CheckStdDev(double sd, string name)
    {
        if (!(sd >= 0.0) || double.IsInfinity(sd))
        {
            throw CombustionException.Named(CombustionErrorKind.BadStdDev, "std_dev", $"std_dev of {name} is negative, infinite or NaN: {sd.ToString(CultureInfo.InvariantCulture)}");
        }

        return sd;
    }

    internal static void Check(string[] inputs, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        int n = inputs.Length;
        if (value.Length != n || stdDev.Length != n)
        {
            throw CombustionException.Named(CombustionErrorKind.InvalidInput, "value", $"value and std_dev need {n} numbers ({string.Join(", ", inputs)})");
        }

        for (int i = 0; i < n; i++)
        {
            CheckStdDev(stdDev[i], inputs[i]);
        }

        if (corr.Length != 0 && corr.Length != n * n)
        {
            throw CombustionException.Named(CombustionErrorKind.BadCorrelation, "corr", $"the correlation matrix must be {n} x {n}, row-major, or empty");
        }
    }

    private static string InputAt(string[] inputs, int note)
    {
        int position = (int)((uint)note >> 8);
        return position >= 1 && position <= inputs.Length ? inputs[position - 1] : string.Empty;
    }

    internal static Uncertain[] Read(string[] inputs, string[] outputs, double[] ov, double[] os, int[] on, double[] og)
    {
        int n = inputs.Length;
        var warnings = new List<string>();
        foreach (int note in on)
        {
            if ((note & 255) == 1)
            {
                string text = "near_limit: input " + InputAt(inputs, note) + " is within 2 standard deviations of its limit; the result is valid";
                if (!warnings.Contains(text))
                {
                    warnings.Add(text);
                }
            }
        }

        var result = new Uncertain[outputs.Length];
        for (int k = 0; k < result.Length; k++)
        {
            bool ok = (on[k] & 255) != 2;
            string near = InputAt(inputs, on[k]);
            string reason = ok ? string.Empty : $"output {outputs[k]} is unavailable: a jump of the function lies within 2 standard deviations of the input" + (near.Length == 0 ? string.Empty : " " + near);
            result[k] = new Uncertain(ov[k], os[k], og.AsSpan(k * n, n).ToArray(), ok, reason, warnings);
        }

        return result;
    }
}
