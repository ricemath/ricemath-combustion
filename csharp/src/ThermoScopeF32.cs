using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace RiceMath.Combustion;

/// <summary>Holds the native species table and the callbacks for the time of one call.</summary>
internal sealed unsafe class ThermoScopeF32 : IDisposable
{
    private readonly GCHandle[] handles;
    private readonly NativeThermoF32* table;
    private Exception? error;

    internal ThermoScopeF32(ReadOnlySpan<ThermoF32> thermo)
    {
        this.handles = new GCHandle[thermo.Length];
        this.Count = (nuint)thermo.Length;
        this.table = (NativeThermoF32*)NativeMemory.AllocZeroed((nuint)Math.Max(1, thermo.Length), (nuint)sizeof(NativeThermoF32));
        for (int i = 0; i < thermo.Length; i++)
        {
            this.handles[i] = GCHandle.Alloc(new Entry(this, thermo[i].Eval));
            this.table[i] = new NativeThermoF32
            {
                Ctx = GCHandle.ToIntPtr(this.handles[i]),
                TLow = thermo[i].TLow,
                THigh = thermo[i].THigh,
                Eval = &Callback,
            };
        }
    }

    internal NativeThermoF32* Pointer => this.table;

    internal nuint Count { get; }

    /// <summary>Throws again the first exception that a callback threw.</summary>
    internal void ThrowIfFailed()
    {
        if (this.error is not null)
        {
            ExceptionDispatchInfo.Capture(this.error).Throw();
        }
    }

    public void Dispose()
    {
        foreach (GCHandle h in this.handles)
        {
            h.Free();
        }

        NativeMemory.Free(this.table);
    }

    [UnmanagedCallersOnly]
    private static float Callback(nint ctx, int kind, float t)
    {
        var entry = (Entry)GCHandle.FromIntPtr(ctx).Target!;
        if (entry.Owner.error is not null)
        {
            return float.NaN;
        }

        try
        {
            return entry.Eval((ThermoKind)kind, t);
        }
        catch (Exception e)
        {
            entry.Owner.error = e;
            return float.NaN;
        }
    }

    private sealed record Entry(ThermoScopeF32 Owner, ThermoEvalF32 Eval);
}
