using System.Text;

namespace RiceMath.Combustion;

internal static unsafe class Errors
{
    private const int DetailExpected = 1;
    private const int DetailFound = 2;
    private const int DetailIndex = 4;
    private const int DetailExpectedValue = 8;
    private const int DetailFoundValue = 16;

    /// <summary>Returns a pointer that is never null, also for an empty slice.</summary>
    internal static T* Nz<T>(T* p, long* pad)
        where T : unmanaged => p != null ? p : (T*)pad;

    internal static void Check(int status, in ErrorDetail detail)
    {
        if (status == 0)
        {
            return;
        }

        int kindCode = status & 0xFF;
        int position = (int)((uint)status >> 8);
        var kind = kindCode is >= 1 and <= 11 ? (CombustionErrorKind)kindCode : CombustionErrorKind.Unknown;
        uint set = detail.Set;
        fixed (byte* field = detail.Field)
        fixed (byte* reason = detail.Reason)
        {
            throw new CombustionException(
                kind,
                position,
                (set & DetailExpected) != 0 ? detail.Expected : null,
                (set & DetailFound) != 0 ? detail.Found : null,
                (set & DetailIndex) != 0 ? detail.Index : null,
                (set & DetailExpectedValue) != 0 ? detail.ExpectedValue : null,
                (set & DetailFoundValue) != 0 ? detail.FoundValue : null,
                Text(field, 32),
                Text(reason, 128));
        }
    }

    private static string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }
}
