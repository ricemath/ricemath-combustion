using System.Runtime.InteropServices;

namespace RiceMath.Combustion;

/// <summary>The kind of value that a species callback returns.</summary>
public enum ThermoKind
{
    /// <summary>Heat capacity at constant pressure divided by R.</summary>
    CpR = 0,

    /// <summary>Enthalpy divided by R and T.</summary>
    HRt = 1,

    /// <summary>Entropy divided by R.</summary>
    SR = 2,

    /// <summary>Gibbs energy divided by R and T.</summary>
    GRt = 3,
}

/// <summary>Callback of a species (double): the value of <paramref name="kind"/> at the temperature in K.</summary>
public delegate double ThermoEval(ThermoKind kind, double t);

/// <summary>Callback of a species (float): the value of <paramref name="kind"/> at the temperature in K.</summary>
public delegate float ThermoEvalF32(ThermoKind kind, float t);

/// <summary>A species: temperature bounds in K and a callback that gives its thermodynamic values.</summary>
public readonly record struct Thermo(double TLow, double THigh, ThermoEval Eval);

/// <summary>A species (float): temperature bounds in K and a callback that gives its thermodynamic values.</summary>
public readonly record struct ThermoF32(float TLow, float THigh, ThermoEvalF32 Eval);

/// <summary>Solver options: relative tolerance and the largest number of iterations.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Options(double Tol, uint MaxIter);

/// <summary>Solver options (float): relative tolerance and the largest number of iterations.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct OptionsF32(float Tol, uint MaxIter);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeThermo
{
    public nint Ctx;
    public double TLow;
    public double THigh;
    public delegate* unmanaged<nint, int, double, double> Eval;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeThermoF32
{
    public nint Ctx;
    public float TLow;
    public float THigh;
    public delegate* unmanaged<nint, int, float, float> Eval;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe readonly struct NativeSystem(NativeThermo* thermo, nuint thermoLen, double* formula, nuint formulaLen, double* b, nuint bLen)
{
    public readonly NativeThermo* Thermo = thermo;
    public readonly nuint ThermoLen = thermoLen;
    public readonly double* Formula = formula;
    public readonly nuint FormulaLen = formulaLen;
    public readonly double* B = b;
    public readonly nuint BLen = bLen;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe readonly struct NativeSystemF32(NativeThermoF32* thermo, nuint thermoLen, float* formula, nuint formulaLen, float* b, nuint bLen)
{
    public readonly NativeThermoF32* Thermo = thermo;
    public readonly nuint ThermoLen = thermoLen;
    public readonly float* Formula = formula;
    public readonly nuint FormulaLen = formulaLen;
    public readonly float* B = b;
    public readonly nuint BLen = bLen;
}
