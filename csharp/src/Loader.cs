using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Combustion;

internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_combustion_capi";
    internal const string EnvironmentVariable = "RICEMATH_COMBUSTION_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    /// <summary>Gets the file name of the C library on this system.</summary>
    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_combustion_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_combustion_capi.dylib"
        : "libricemath_combustion_capi.so";

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Lib)
        {
            return 0;
        }

        string? env = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out nint fromEnv))
            {
                return fromEnv;
            }

            throw new DllNotFoundException($"cannot load the file '{env}' named by the environment variable {EnvironmentVariable}; expected the file {FileName}");
        }

        string? dir = Path.GetDirectoryName(assembly.Location);
        if (!string.IsNullOrEmpty(dir))
        {
            string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
            string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
            string packaged = Path.Combine(dir, "runtimes", $"{os}-{arch}", "native", FileName);
            if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, searchPath, out nint fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException($"cannot find the C library; set the environment variable {EnvironmentVariable} to the path of the file {FileName}");
    }
}
