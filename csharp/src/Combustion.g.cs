// Generated from capi/include/ricemath_combustion.h by a one-off script. Edit the header, not this file.
using static RiceMath.Combustion.Errors;

namespace RiceMath.Combustion;

public static unsafe partial class Combustion
{
    /// <summary>Returns equilibrium workspace length in float values.</summary>
    public static long EquilibriumWorkLen(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumWorkLen((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    public static long EquilibriumWorkLenF32(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumWorkLenF32((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    /// <summary>Mixture heat capacity divided by R.</summary>
    public static double MixtureCpR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_n = n)
        {
            _status = Native.MixtureCpR(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float MixtureCpR(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_n = n)
        {
            _status = Native.MixtureCpRF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Mixture enthalpy divided by R.</summary>
    public static double MixtureHR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_n = n)
        {
            _status = Native.MixtureHR(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float MixtureHR(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_n = n)
        {
            _status = Native.MixtureHRF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Mixture entropy divided by R.</summary>
    public static double MixtureSR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t, double pRatio)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_n = n)
        {
            _status = Native.MixtureSR(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, pRatio, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float MixtureSR(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, float t, float pRatio)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_n = n)
        {
            _status = Native.MixtureSRF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, pRatio, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Temperature at fixed mixture enthalpy.</summary>
    public static double TemperatureFromEnthalpy(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double hR)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_n = n)
        {
            _status = Native.TemperatureFromEnthalpy(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, hR, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float TemperatureFromEnthalpy(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, float hR)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_n = n)
        {
            _status = Native.TemperatureFromEnthalpyF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, hR, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Temperature at fixed mixture entropy.</summary>
    public static double TemperatureFromEntropy(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double sR, double pRatio)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_n = n)
        {
            _status = Native.TemperatureFromEntropy(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, sR, pRatio, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float TemperatureFromEntropy(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, float sR, float pRatio)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_n = n)
        {
            _status = Native.TemperatureFromEntropyF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, sR, pRatio, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium at fixed temperature and pressure.</summary>
    public static Equilibrium EquilibriumTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Equilibrium _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_n = n)
                {
                    fixed (double* _p_work = work)
                    {
                        _status = Native.EquilibriumTp(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumF32 EquilibriumTp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, float t, float pRatio, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_n = n)
                {
                    fixed (float* _p_work = work)
                    {
                        _status = Native.EquilibriumTpF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium at fixed enthalpy and pressure.</summary>
    public static Equilibrium EquilibriumHp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double hR, double pRatio, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Equilibrium _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_n = n)
                {
                    fixed (double* _p_work = work)
                    {
                        _status = Native.EquilibriumHp(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), hR, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumF32 EquilibriumHp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, float hR, float pRatio, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_n = n)
                {
                    fixed (float* _p_work = work)
                    {
                        _status = Native.EquilibriumHpF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), hR, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium at fixed entropy and pressure.</summary>
    public static Equilibrium EquilibriumSp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double sR, double pRatio, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Equilibrium _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_n = n)
                {
                    fixed (double* _p_work = work)
                    {
                        _status = Native.EquilibriumSp(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), sR, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumF32 EquilibriumSp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, float sR, float pRatio, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_n = n)
                {
                    fixed (float* _p_work = work)
                    {
                        _status = Native.EquilibriumSpF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), sR, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Returns combined Newton equilibrium workspace length in float values.</summary>
    public static long EquilibriumNewtonWorkLen(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumNewtonWorkLen((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    public static long EquilibriumNewtonWorkLenF32(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumNewtonWorkLenF32((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    /// <summary>Returns equilibrium derivatives workspace length in float values.</summary>
    public static long EquilibriumDerivativesWorkLen(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumDerivativesWorkLen((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    public static long EquilibriumDerivativesWorkLenF32(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumDerivativesWorkLenF32((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    /// <summary>Returns condensed-species equilibrium workspace length in float values.</summary>
    public static long EquilibriumCondensedWorkLen(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumCondensedWorkLen((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    public static long EquilibriumCondensedWorkLenF32(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumCondensedWorkLenF32((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    /// <summary>Returns ion equilibrium workspace length in float values.</summary>
    public static long EquilibriumIonsWorkLen(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumIonsWorkLen((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    public static long EquilibriumIonsWorkLenF32(int elements, int species)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(elements);
        ArgumentOutOfRangeException.ThrowIfNegative(species);
        ErrorDetail _detail = default;
        int _status;
        nuint _out = default;
        _status = Native.EquilibriumIonsWorkLenF32((nuint)elements, (nuint)species, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return checked((long)_out);
    }

    /// <summary>Combined Newton equilibrium at fixed temperature and pressure.</summary>
    public static Equilibrium EquilibriumNewtonTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Equilibrium _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_n = n)
                {
                    fixed (double* _p_work = work)
                    {
                        _status = Native.EquilibriumNewtonTp(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumF32 EquilibriumNewtonTp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, float t, float pRatio, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_n = n)
                {
                    fixed (float* _p_work = work)
                    {
                        _status = Native.EquilibriumNewtonTpF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Combined Newton equilibrium at fixed enthalpy and pressure.</summary>
    public static Equilibrium EquilibriumNewtonHp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double hR, double pRatio, double tStart, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Equilibrium _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_n = n)
                {
                    fixed (double* _p_work = work)
                    {
                        _status = Native.EquilibriumNewtonHp(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), hR, pRatio, tStart, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumF32 EquilibriumNewtonHp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, float hR, float pRatio, float tStart, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_n = n)
                {
                    fixed (float* _p_work = work)
                    {
                        _status = Native.EquilibriumNewtonHpF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), hR, pRatio, tStart, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Combined Newton equilibrium at fixed entropy and pressure.</summary>
    public static Equilibrium EquilibriumNewtonSp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double sR, double pRatio, double tStart, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Equilibrium _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_n = n)
                {
                    fixed (double* _p_work = work)
                    {
                        _status = Native.EquilibriumNewtonSp(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), sR, pRatio, tStart, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumF32 EquilibriumNewtonSp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, float sR, float pRatio, float tStart, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_n = n)
                {
                    fixed (float* _p_work = work)
                    {
                        _status = Native.EquilibriumNewtonSpF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), sR, pRatio, tStart, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium with heat capacity, gamma and the derivatives of the state.</summary>
    public static EquilibriumDerivatives EquilibriumDerivatives(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumDerivatives _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_n = n)
                {
                    fixed (double* _p_work = work)
                    {
                        _status = Native.EquilibriumDerivatives(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumDerivativesF32 EquilibriumDerivatives(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, float t, float pRatio, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumDerivativesF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_n = n)
                {
                    fixed (float* _p_work = work)
                    {
                        _status = Native.EquilibriumDerivativesF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium sound speed of a mixture.</summary>
    public static double EquilibriumSoundSpeed(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, ReadOnlySpan<double> molarMass, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_molarMass = molarMass)
                {
                    fixed (double* _p_n = n)
                    {
                        fixed (double* _p_work = work)
                        {
                            _status = Native.EquilibriumSoundSpeed(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), t, pRatio, Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float EquilibriumSoundSpeed(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, float t, float pRatio, ReadOnlySpan<float> molarMass, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_molarMass = molarMass)
                {
                    fixed (float* _p_n = n)
                    {
                        fixed (float* _p_work = work)
                        {
                            _status = Native.EquilibriumSoundSpeedF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), t, pRatio, Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium with condensed species at fixed temperature and pressure.</summary>
    public static Equilibrium EquilibriumCondensedTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, int gasSpecies, double t, double pRatio, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        ArgumentOutOfRangeException.ThrowIfNegative(gasSpecies);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Equilibrium _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_n = n)
                {
                    fixed (double* _p_work = work)
                    {
                        _status = Native.EquilibriumCondensedTp(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), (nuint)gasSpecies, t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumF32 EquilibriumCondensedTp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, int gasSpecies, float t, float pRatio, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        ArgumentOutOfRangeException.ThrowIfNegative(gasSpecies);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_n = n)
                {
                    fixed (float* _p_work = work)
                    {
                        _status = Native.EquilibriumCondensedTpF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), (nuint)gasSpecies, t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium with ions at fixed temperature and pressure.</summary>
    public static Equilibrium EquilibriumIonsTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, ReadOnlySpan<double> charges, int electron, double t, double pRatio, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        ArgumentOutOfRangeException.ThrowIfNegative(electron);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Equilibrium _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_charges = charges)
                {
                    fixed (double* _p_n = n)
                    {
                        fixed (double* _p_work = work)
                        {
                            _status = Native.EquilibriumIonsTp(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), Nz(_p_charges, &_pad), (nuint)charges.Length, (nuint)electron, t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static EquilibriumF32 EquilibriumIonsTp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, ReadOnlySpan<float> charges, int electron, float t, float pRatio, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        ArgumentOutOfRangeException.ThrowIfNegative(electron);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        EquilibriumF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_charges = charges)
                {
                    fixed (float* _p_n = n)
                    {
                        fixed (float* _p_work = work)
                        {
                            _status = Native.EquilibriumIonsTpF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), Nz(_p_charges, &_pad), (nuint)charges.Length, (nuint)electron, t, pRatio, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Solves a dimensionless dense system in place; b receives the solution.</summary>
    public static void SolveDense(int n, Span<double> a, Span<double> b)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(n);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        fixed (double* _p_a = a)
        {
            fixed (double* _p_b = b)
            {
                _status = Native.SolveDense((nuint)n, Nz(_p_a, &_pad), (nuint)a.Length, Nz(_p_b, &_pad), (nuint)b.Length, &_detail);
            }
        }
        Errors.Check(_status, in _detail);
    }

    public static void SolveDense(int n, Span<float> a, Span<float> b)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(n);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        fixed (float* _p_a = a)
        {
            fixed (float* _p_b = b)
            {
                _status = Native.SolveDenseF32((nuint)n, Nz(_p_a, &_pad), (nuint)a.Length, Nz(_p_b, &_pad), (nuint)b.Length, &_detail);
            }
        }
        Errors.Check(_status, in _detail);
    }

    /// <summary>Mixture internal energy divided by R.</summary>
    public static double MixtureUR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_n = n)
        {
            _status = Native.MixtureUR(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float MixtureUR(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_n = n)
        {
            _status = Native.MixtureURF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Adiabatic flame temperature at constant pressure.</summary>
    public static double FlameTemperatureHp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_reactants = reactants)
        {
            fixed (double* _p_products = products)
            {
                _status = Native.FlameTemperatureHp(_thermo.Pointer, _thermo.Count, Nz(_p_reactants, &_pad), (nuint)reactants.Length, tReactants, Nz(_p_products, &_pad), (nuint)products.Length, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float FlameTemperatureHp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> reactants, float tReactants, ReadOnlySpan<float> products)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_reactants = reactants)
        {
            fixed (float* _p_products = products)
            {
                _status = Native.FlameTemperatureHpF32(_thermo.Pointer, _thermo.Count, Nz(_p_reactants, &_pad), (nuint)reactants.Length, tReactants, Nz(_p_products, &_pad), (nuint)products.Length, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Adiabatic flame temperature at constant volume.</summary>
    public static double FlameTemperatureUv(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_reactants = reactants)
        {
            fixed (double* _p_products = products)
            {
                _status = Native.FlameTemperatureUv(_thermo.Pointer, _thermo.Count, Nz(_p_reactants, &_pad), (nuint)reactants.Length, tReactants, Nz(_p_products, &_pad), (nuint)products.Length, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float FlameTemperatureUv(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> reactants, float tReactants, ReadOnlySpan<float> products)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_reactants = reactants)
        {
            fixed (float* _p_products = products)
            {
                _status = Native.FlameTemperatureUvF32(_thermo.Pointer, _thermo.Count, Nz(_p_reactants, &_pad), (nuint)reactants.Length, tReactants, Nz(_p_products, &_pad), (nuint)products.Length, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Closed-vessel explosion pressure ratio.</summary>
    public static double ExplosionPressureRatio(ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products, double tProducts)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_reactants = reactants)
        {
            fixed (double* _p_products = products)
            {
                _status = Native.ExplosionPressureRatio(Nz(_p_reactants, &_pad), (nuint)reactants.Length, tReactants, Nz(_p_products, &_pad), (nuint)products.Length, tProducts, &_out, &_detail);
            }
        }
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ExplosionPressureRatio(ReadOnlySpan<float> reactants, float tReactants, ReadOnlySpan<float> products, float tProducts)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_reactants = reactants)
        {
            fixed (float* _p_products = products)
            {
                _status = Native.ExplosionPressureRatioF32(Nz(_p_reactants, &_pad), (nuint)reactants.Length, tReactants, Nz(_p_products, &_pad), (nuint)products.Length, tProducts, &_out, &_detail);
            }
        }
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Flame temperature at constant pressure with heat loss.</summary>
    public static double FlameTemperatureHpLoss(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products, double heatLossR)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_reactants = reactants)
        {
            fixed (double* _p_products = products)
            {
                _status = Native.FlameTemperatureHpLoss(_thermo.Pointer, _thermo.Count, Nz(_p_reactants, &_pad), (nuint)reactants.Length, tReactants, Nz(_p_products, &_pad), (nuint)products.Length, heatLossR, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float FlameTemperatureHpLoss(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> reactants, float tReactants, ReadOnlySpan<float> products, float heatLossR)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_reactants = reactants)
        {
            fixed (float* _p_products = products)
            {
                _status = Native.FlameTemperatureHpLossF32(_thermo.Pointer, _thermo.Count, Nz(_p_reactants, &_pad), (nuint)reactants.Length, tReactants, Nz(_p_products, &_pad), (nuint)products.Length, heatLossR, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Reactant temperature for a given flame temperature.</summary>
    public static double PreheatTemperatureHp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> reactants, ReadOnlySpan<double> products, double tFlame)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_reactants = reactants)
        {
            fixed (double* _p_products = products)
            {
                _status = Native.PreheatTemperatureHp(_thermo.Pointer, _thermo.Count, Nz(_p_reactants, &_pad), (nuint)reactants.Length, Nz(_p_products, &_pad), (nuint)products.Length, tFlame, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float PreheatTemperatureHp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> reactants, ReadOnlySpan<float> products, float tFlame)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_reactants = reactants)
        {
            fixed (float* _p_products = products)
            {
                _status = Native.PreheatTemperatureHpF32(_thermo.Pointer, _thermo.Count, Nz(_p_reactants, &_pad), (nuint)reactants.Length, Nz(_p_products, &_pad), (nuint)products.Length, tFlame, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Chapman-Jouguet detonation state.</summary>
    public static Detonation CjDetonation(double gamma, double qRt)
    {
        ErrorDetail _detail = default;
        int _status;
        Detonation _out = default;
        _status = Native.CjDetonation(gamma, qRt, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static DetonationF32 CjDetonation(float gamma, float qRt)
    {
        ErrorDetail _detail = default;
        int _status;
        DetonationF32 _out = default;
        _status = Native.CjDetonationF32(gamma, qRt, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Element totals of a species mixture; b receives the totals.</summary>
    public static void ElementTotals(ReadOnlySpan<double> formula, ReadOnlySpan<double> n, Span<double> b)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_n = n)
            {
                fixed (double* _p_b = b)
                {
                    _status = Native.ElementTotals(Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_b, &_pad), (nuint)b.Length, &_detail);
                }
            }
        }
        Errors.Check(_status, in _detail);
    }

    public static void ElementTotals(ReadOnlySpan<float> formula, ReadOnlySpan<float> n, Span<float> b)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_n = n)
            {
                fixed (float* _p_b = b)
                {
                    _status = Native.ElementTotalsF32(Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_b, &_pad), (nuint)b.Length, &_detail);
                }
            }
        }
        Errors.Check(_status, in _detail);
    }

    /// <summary>Stoichiometric fuel-to-oxidizer ratio.</summary>
    public static double StoichiometricRatio(ReadOnlySpan<double> valence, ReadOnlySpan<double> fuel, ReadOnlySpan<double> oxidizer)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_valence = valence)
        {
            fixed (double* _p_fuel = fuel)
            {
                fixed (double* _p_oxidizer = oxidizer)
                {
                    _status = Native.StoichiometricRatio(Nz(_p_valence, &_pad), (nuint)valence.Length, Nz(_p_fuel, &_pad), (nuint)fuel.Length, Nz(_p_oxidizer, &_pad), (nuint)oxidizer.Length, &_out, &_detail);
                }
            }
        }
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float StoichiometricRatio(ReadOnlySpan<float> valence, ReadOnlySpan<float> fuel, ReadOnlySpan<float> oxidizer)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_valence = valence)
        {
            fixed (float* _p_fuel = fuel)
            {
                fixed (float* _p_oxidizer = oxidizer)
                {
                    _status = Native.StoichiometricRatioF32(Nz(_p_valence, &_pad), (nuint)valence.Length, Nz(_p_fuel, &_pad), (nuint)fuel.Length, Nz(_p_oxidizer, &_pad), (nuint)oxidizer.Length, &_out, &_detail);
                }
            }
        }
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equivalence ratio of a fuel and oxidizer mixture.</summary>
    public static double EquivalenceRatio(ReadOnlySpan<double> valence, ReadOnlySpan<double> fuel, ReadOnlySpan<double> oxidizer, double ratio)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_valence = valence)
        {
            fixed (double* _p_fuel = fuel)
            {
                fixed (double* _p_oxidizer = oxidizer)
                {
                    _status = Native.EquivalenceRatio(Nz(_p_valence, &_pad), (nuint)valence.Length, Nz(_p_fuel, &_pad), (nuint)fuel.Length, Nz(_p_oxidizer, &_pad), (nuint)oxidizer.Length, ratio, &_out, &_detail);
                }
            }
        }
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float EquivalenceRatio(ReadOnlySpan<float> valence, ReadOnlySpan<float> fuel, ReadOnlySpan<float> oxidizer, float ratio)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_valence = valence)
        {
            fixed (float* _p_fuel = fuel)
            {
                fixed (float* _p_oxidizer = oxidizer)
                {
                    _status = Native.EquivalenceRatioF32(Nz(_p_valence, &_pad), (nuint)valence.Length, Nz(_p_fuel, &_pad), (nuint)fuel.Length, Nz(_p_oxidizer, &_pad), (nuint)oxidizer.Length, ratio, &_out, &_detail);
                }
            }
        }
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Reaction enthalpy divided by R.</summary>
    public static double ReactionHR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_nu = nu)
        {
            _status = Native.ReactionHR(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ReactionHR(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> nu, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_nu = nu)
        {
            _status = Native.ReactionHRF32(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Natural logarithm of the equilibrium constant Kp.</summary>
    public static double ReactionLnKp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_nu = nu)
        {
            _status = Native.ReactionLnKp(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ReactionLnKp(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> nu, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_nu = nu)
        {
            _status = Native.ReactionLnKpF32(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Reaction entropy divided by R.</summary>
    public static double ReactionSR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_nu = nu)
        {
            _status = Native.ReactionSR(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ReactionSR(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> nu, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_nu = nu)
        {
            _status = Native.ReactionSRF32(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Reaction heat capacity divided by R.</summary>
    public static double ReactionCpR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_nu = nu)
        {
            _status = Native.ReactionCpR(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ReactionCpR(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> nu, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_nu = nu)
        {
            _status = Native.ReactionCpRF32(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Natural logarithm of the concentration equilibrium constant Kc.</summary>
    public static double ReactionLnKc(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t, double pRef)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_nu = nu)
        {
            _status = Native.ReactionLnKc(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, pRef, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ReactionLnKc(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> nu, float t, float pRef)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_nu = nu)
        {
            _status = Native.ReactionLnKcF32(_thermo.Pointer, _thermo.Count, Nz(_p_nu, &_pad), (nuint)nu.Length, t, pRef, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Modified Arrhenius forward rate constant.</summary>
    public static double ArrheniusRate(double a, double b, double eaR, double t)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.ArrheniusRate(a, b, eaR, t, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ArrheniusRate(float a, float b, float eaR, float t)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.ArrheniusRateF32(a, b, eaR, t, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Reverse rate constant from the forward constant and ln Kc.</summary>
    public static double ReverseRateConstant(double kf, double lnKc)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.ReverseRateConstant(kf, lnKc, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ReverseRateConstant(float kf, float lnKc)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.ReverseRateConstantF32(kf, lnKc, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Net rate of progress of one reaction.</summary>
    public static double RateOfProgress(double kf, double kr, ReadOnlySpan<double> conc, ReadOnlySpan<double> nu)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_conc = conc)
        {
            fixed (double* _p_nu = nu)
            {
                _status = Native.RateOfProgress(kf, kr, Nz(_p_conc, &_pad), (nuint)conc.Length, Nz(_p_nu, &_pad), (nuint)nu.Length, &_out, &_detail);
            }
        }
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float RateOfProgress(float kf, float kr, ReadOnlySpan<float> conc, ReadOnlySpan<float> nu)
    {
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_conc = conc)
        {
            fixed (float* _p_nu = nu)
            {
                _status = Native.RateOfProgressF32(kf, kr, Nz(_p_conc, &_pad), (nuint)conc.Length, Nz(_p_nu, &_pad), (nuint)nu.Length, &_out, &_detail);
            }
        }
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Closed-end reflected shock; ratios are region 3 over region 2.</summary>
    public static ReflectedShock ReflectedShock(double gamma, double mach)
    {
        ErrorDetail _detail = default;
        int _status;
        ReflectedShock _out = default;
        _status = Native.ReflectedShock(gamma, mach, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static ReflectedShockF32 ReflectedShock(float gamma, float mach)
    {
        ErrorDetail _detail = default;
        int _status;
        ReflectedShockF32 _out = default;
        _status = Native.ReflectedShockF32(gamma, mach, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium finite-area combustor and nozzle; default options.</summary>
    public static FiniteAreaRocket RocketFiniteArea(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, ReadOnlySpan<double> molarMass, double hR, double pinjRatio, double pinjPe, double acAt, Span<double> nInjector, Span<double> nCombustor, Span<double> nExit, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        FiniteAreaRocket _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_molarMass = molarMass)
                {
                    fixed (double* _p_nInjector = nInjector)
                    {
                        fixed (double* _p_nCombustor = nCombustor)
                        {
                            fixed (double* _p_nExit = nExit)
                            {
                                fixed (double* _p_work = work)
                                {
                                    _status = Native.RocketFiniteArea(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, hR, pinjRatio, pinjPe, acAt, Nz(_p_nInjector, &_pad), (nuint)nInjector.Length, Nz(_p_nCombustor, &_pad), (nuint)nCombustor.Length, Nz(_p_nExit, &_pad), (nuint)nExit.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                                }
                            }
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static FiniteAreaRocketF32 RocketFiniteArea(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, ReadOnlySpan<float> molarMass, float hR, float pinjRatio, float pinjPe, float acAt, Span<float> nInjector, Span<float> nCombustor, Span<float> nExit, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        FiniteAreaRocketF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_molarMass = molarMass)
                {
                    fixed (float* _p_nInjector = nInjector)
                    {
                        fixed (float* _p_nCombustor = nCombustor)
                        {
                            fixed (float* _p_nExit = nExit)
                            {
                                fixed (float* _p_work = work)
                                {
                                    _status = Native.RocketFiniteAreaF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, hR, pinjRatio, pinjPe, acAt, Nz(_p_nInjector, &_pad), (nuint)nInjector.Length, Nz(_p_nCombustor, &_pad), (nuint)nCombustor.Length, Nz(_p_nExit, &_pad), (nuint)nExit.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                                }
                            }
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Equilibrium finite-area combustor and nozzle; caller options.</summary>
    public static FiniteAreaRocket RocketFiniteAreaWithOptions(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, ReadOnlySpan<double> molarMass, double hR, double pinjRatio, double pinjPe, double acAt, Options options, Span<double> nInjector, Span<double> nCombustor, Span<double> nExit, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        FiniteAreaRocket _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_molarMass = molarMass)
                {
                    fixed (double* _p_nInjector = nInjector)
                    {
                        fixed (double* _p_nCombustor = nCombustor)
                        {
                            fixed (double* _p_nExit = nExit)
                            {
                                fixed (double* _p_work = work)
                                {
                                    _status = Native.RocketFiniteAreaWithOptions(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, hR, pinjRatio, pinjPe, acAt, options, Nz(_p_nInjector, &_pad), (nuint)nInjector.Length, Nz(_p_nCombustor, &_pad), (nuint)nCombustor.Length, Nz(_p_nExit, &_pad), (nuint)nExit.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                                }
                            }
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static FiniteAreaRocketF32 RocketFiniteAreaWithOptions(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, ReadOnlySpan<float> molarMass, float hR, float pinjRatio, float pinjPe, float acAt, OptionsF32 options, Span<float> nInjector, Span<float> nCombustor, Span<float> nExit, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        FiniteAreaRocketF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_molarMass = molarMass)
                {
                    fixed (float* _p_nInjector = nInjector)
                    {
                        fixed (float* _p_nCombustor = nCombustor)
                        {
                            fixed (float* _p_nExit = nExit)
                            {
                                fixed (float* _p_work = work)
                                {
                                    _status = Native.RocketFiniteAreaWithOptionsF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, hR, pinjRatio, pinjPe, acAt, options, Nz(_p_nInjector, &_pad), (nuint)nInjector.Length, Nz(_p_nCombustor, &_pad), (nuint)nCombustor.Length, Nz(_p_nExit, &_pad), (nuint)nExit.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                                }
                            }
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Frozen specific-heat ratio of a mixture.</summary>
    public static double FrozenGamma(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_n = n)
        {
            _status = Native.FrozenGamma(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float FrozenGamma(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_n = n)
        {
            _status = Native.FrozenGammaF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, t, &_out, &_detail);
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Frozen sound speed of a mixture.</summary>
    public static double FrozenSoundSpeed(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, ReadOnlySpan<double> molarMass, double t)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        fixed (double* _p_n = n)
        {
            fixed (double* _p_molarMass = molarMass)
            {
                _status = Native.FrozenSoundSpeed(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, t, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float FrozenSoundSpeed(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, ReadOnlySpan<float> molarMass, float t)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        fixed (float* _p_n = n)
        {
            fixed (float* _p_molarMass = molarMass)
            {
                _status = Native.FrozenSoundSpeedF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, t, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Frozen-composition rocket performance.</summary>
    public static Rocket RocketFrozen(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, ReadOnlySpan<double> molarMass, double tC, double pcPe)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Rocket _out = default;
        fixed (double* _p_n = n)
        {
            fixed (double* _p_molarMass = molarMass)
            {
                _status = Native.RocketFrozen(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, tC, pcPe, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static RocketF32 RocketFrozen(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> n, ReadOnlySpan<float> molarMass, float tC, float pcPe)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        RocketF32 _out = default;
        fixed (float* _p_n = n)
        {
            fixed (float* _p_molarMass = molarMass)
            {
                _status = Native.RocketFrozenF32(_thermo.Pointer, _thermo.Count, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, tC, pcPe, &_out, &_detail);
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Characteristic velocity of a perfect gas.</summary>
    public static double CharacteristicVelocity(double gamma, double rSpecific, double tC)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.CharacteristicVelocity(gamma, rSpecific, tC, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float CharacteristicVelocity(float gamma, float rSpecific, float tC)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.CharacteristicVelocityF32(gamma, rSpecific, tC, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Thrust coefficient of a perfect gas.</summary>
    public static double ThrustCoefficient(double gamma, double pePc, double paPc, double areaRatio)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.ThrustCoefficient(gamma, pePc, paPc, areaRatio, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ThrustCoefficient(float gamma, float pePc, float paPc, float areaRatio)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.ThrustCoefficientF32(gamma, pePc, paPc, areaRatio, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Exhaust velocity of a perfect gas.</summary>
    public static double ExhaustVelocity(double gamma, double rSpecific, double tC, double pePc)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.ExhaustVelocity(gamma, rSpecific, tC, pePc, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float ExhaustVelocity(float gamma, float rSpecific, float tC, float pePc)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.ExhaustVelocityF32(gamma, rSpecific, tC, pePc, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Area ratio at a Mach number.</summary>
    public static double AreaRatioFromMach(double gamma, double mach)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.AreaRatioFromMach(gamma, mach, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float AreaRatioFromMach(float gamma, float mach)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.AreaRatioFromMachF32(gamma, mach, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Pressure ratio at a Mach number.</summary>
    public static double PressureRatioFromMach(double gamma, double mach)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.PressureRatioFromMach(gamma, mach, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float PressureRatioFromMach(float gamma, float mach)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.PressureRatioFromMachF32(gamma, mach, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Mach number at an area ratio; supersonic is 0 or 1.</summary>
    public static double MachFromAreaRatio(double gamma, double areaRatio, bool supersonic)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.MachFromAreaRatio(gamma, areaRatio, supersonic ? 1 : 0, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float MachFromAreaRatio(float gamma, float areaRatio, bool supersonic)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.MachFromAreaRatioF32(gamma, areaRatio, supersonic ? 1 : 0, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Normal-shock state across a shock.</summary>
    public static Shock NormalShock(double gamma, double mach)
    {
        ErrorDetail _detail = default;
        int _status;
        Shock _out = default;
        _status = Native.NormalShock(gamma, mach, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static ShockF32 NormalShock(float gamma, float mach)
    {
        ErrorDetail _detail = default;
        int _status;
        ShockF32 _out = default;
        _status = Native.NormalShockF32(gamma, mach, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Upstream Mach number from the shock pressure ratio.</summary>
    public static double MachFromShockPressureRatio(double gamma, double p2P1)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.MachFromShockPressureRatio(gamma, p2P1, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float MachFromShockPressureRatio(float gamma, float p2P1)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.MachFromShockPressureRatioF32(gamma, p2P1, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Shifting-equilibrium rocket performance.</summary>
    public static Rocket RocketShifting(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, ReadOnlySpan<double> molarMass, double hR, double pcRatio, double pcPe, Options options, Span<double> n, Span<double> work)
    {
        using var _thermo = new ThermoScope(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        Rocket _out = default;
        fixed (double* _p_formula = formula)
        {
            fixed (double* _p_b = b)
            {
                fixed (double* _p_molarMass = molarMass)
                {
                    fixed (double* _p_n = n)
                    {
                        fixed (double* _p_work = work)
                        {
                            _status = Native.RocketShifting(new NativeSystem(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, hR, pcRatio, pcPe, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static RocketF32 RocketShifting(ReadOnlySpan<ThermoF32> thermo, ReadOnlySpan<float> formula, ReadOnlySpan<float> b, ReadOnlySpan<float> molarMass, float hR, float pcRatio, float pcPe, OptionsF32 options, Span<float> n, Span<float> work)
    {
        using var _thermo = new ThermoScopeF32(thermo);
        long _pad = 0;
        ErrorDetail _detail = default;
        int _status;
        RocketF32 _out = default;
        fixed (float* _p_formula = formula)
        {
            fixed (float* _p_b = b)
            {
                fixed (float* _p_molarMass = molarMass)
                {
                    fixed (float* _p_n = n)
                    {
                        fixed (float* _p_work = work)
                        {
                            _status = Native.RocketShiftingF32(new NativeSystemF32(_thermo.Pointer, _thermo.Count, Nz(_p_formula, &_pad), (nuint)formula.Length, Nz(_p_b, &_pad), (nuint)b.Length), Nz(_p_molarMass, &_pad), (nuint)molarMass.Length, hR, pcRatio, pcPe, options, Nz(_p_n, &_pad), (nuint)n.Length, Nz(_p_work, &_pad), (nuint)work.Length, &_out, &_detail);
                        }
                    }
                }
            }
        }
        _thermo.ThrowIfFailed();
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Lindemann falloff rate constant.</summary>
    public static double FalloffRateLindemann(double k0, double kinf, double m)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.FalloffRateLindemann(k0, kinf, m, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float FalloffRateLindemann(float k0, float kinf, float m)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.FalloffRateLindemannF32(k0, kinf, m, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1.</summary>
    public static double FalloffRateTroe(double k0, double kinf, double m, double t, double a, double t3, double t1, double t2, bool hasT2)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.FalloffRateTroe(k0, kinf, m, t, a, t3, t1, t2, hasT2 ? 1 : 0, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float FalloffRateTroe(float k0, float kinf, float m, float t, float a, float t3, float t1, float t2, bool hasT2)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.FalloffRateTroeF32(k0, kinf, m, t, a, t3, t1, t2, hasT2 ? 1 : 0, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    /// <summary>SRI falloff rate constant.</summary>
    public static double FalloffRateSri(double k0, double kinf, double m, double t, double a, double b, double c, double d, double e)
    {
        ErrorDetail _detail = default;
        int _status;
        double _out = default;
        _status = Native.FalloffRateSri(k0, kinf, m, t, a, b, c, d, e, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }

    public static float FalloffRateSri(float k0, float kinf, float m, float t, float a, float b, float c, float d, float e)
    {
        ErrorDetail _detail = default;
        int _status;
        float _out = default;
        _status = Native.FalloffRateSriF32(k0, kinf, m, t, a, b, c, d, e, &_out, &_detail);
        Errors.Check(_status, in _detail);
        return _out;
    }
}
