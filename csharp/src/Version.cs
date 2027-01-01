using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Combustion;

internal static unsafe partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_combustion_version")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nint Version();
}

public static partial class Combustion
{
    /// <summary>Returns the loaded native library version.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version())
        ?? throw new InvalidOperationException("The native version pointer is null.");
}
