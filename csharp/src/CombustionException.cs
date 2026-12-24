using System.Text;

namespace RiceMath.Combustion;

/// <summary>The kind of error that the C library reports.</summary>
public enum CombustionErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>An input is outside its range.</summary>
    OutOfRange = 2,

    /// <summary>The problem has no solution.</summary>
    NoSolution = 3,

    /// <summary>The iteration did not converge.</summary>
    NoConvergence = 4,

    /// <summary>A matrix is singular.</summary>
    Singular = 5,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 6,

    /// <summary>The library stopped on an internal fault.</summary>
    Panic = 7,

    /// <summary>The error is not known.</summary>
    Unknown = 8,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 9,

    /// <summary>A correlation matrix is not valid.</summary>
    BadCorrelation = 10,

    /// <summary>An output of a call with uncertainty is unavailable.</summary>
    Unavailable = 11,
}

/// <summary>The exception that a function of the library throws when the C library reports an error.</summary>
public sealed class CombustionException : Exception
{
    internal CombustionException(CombustionErrorKind kind, int argumentPosition, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue, string field, string reason)
        : base(BuildMessage(kind, argumentPosition, field, reason))
    {
        this.Kind = kind;
        this.ArgumentPosition = argumentPosition;
        this.Expected = expected;
        this.Found = found;
        this.Index = index;
        this.ExpectedValue = expectedValue;
        this.FoundValue = foundValue;
        this.Field = field;
        this.Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public CombustionErrorKind Kind { get; }

    /// <summary>Gets the 1-based position of the argument at fault, or 0 when none.</summary>
    public int ArgumentPosition { get; }

    /// <summary>Gets the expected count or size, when the library gives it.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the count or size that was found, when the library gives it.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the element at fault, when the library gives it.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected value, when the library gives it.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the value that was found, when the library gives it.</summary>
    public double? FoundValue { get; }

    /// <summary>Gets the name of the field at fault, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text of the library, or an empty text.</summary>
    public string Reason { get; }

    internal static CombustionException Named(CombustionErrorKind kind, string field, string reason) =>
        new(kind, 0, null, null, null, null, null, field, reason);

    private static string BuildMessage(CombustionErrorKind kind, int position, string field, string reason)
    {
        var sb = new StringBuilder().Append(kind);
        if (position > 0)
        {
            sb.Append(" (argument ").Append(position).Append(')');
        }

        if (field.Length > 0)
        {
            sb.Append(": ").Append(field);
        }

        if (reason.Length > 0)
        {
            sb.Append(": ").Append(reason);
        }

        return sb.ToString();
    }
}
