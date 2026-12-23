// Generated from capi/include/ricemath_combustion.h by a one-off script. Edit the header, not this file.
using System.Runtime.InteropServices;

namespace RiceMath.Combustion;

[StructLayout(LayoutKind.Sequential)]
public readonly record struct Options(double Tol, uint MaxIter);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct OptionsF32(float Tol, uint MaxIter);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct Equilibrium(double T, double NTotal, uint Iterations);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct EquilibriumF32(float T, float NTotal, uint Iterations);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct EquilibriumDerivatives(Equilibrium Equilibrium, double CpR, double CvR, double DlnvDlnt, double DlnvDlnp, double Gamma, double GammaS);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct EquilibriumDerivativesF32(EquilibriumF32 Equilibrium, float CpR, float CvR, float DlnvDlnt, float DlnvDlnp, float Gamma, float GammaS);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct Detonation(double Mach, double PRatio, double RhoRatio, double TRatio);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct DetonationF32(float Mach, float PRatio, float RhoRatio, float TRatio);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct Rocket(double TChamber, double TThroat, double PtPc, double TExit, double VelocityExit, double AreaRatio, double Cstar, double Cf, double IspVacuum);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct RocketF32(float TChamber, float TThroat, float PtPc, float TExit, float VelocityExit, float AreaRatio, float Cstar, float Cf, float IspVacuum);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct Shock(double Mach, double PRatio, double RhoRatio, double TRatio, double P0Ratio);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct ShockF32(float Mach, float PRatio, float RhoRatio, float TRatio, float P0Ratio);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct ReflectedShock(double Mach, double PRatio, double RhoRatio, double TRatio);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct ReflectedShockF32(float Mach, float PRatio, float RhoRatio, float TRatio);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct CombustorState(double T, double PRatio, double Velocity, double NTotal);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct CombustorStateF32(float T, float PRatio, float Velocity, float NTotal);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct FiniteAreaRocket(CombustorState Injector, CombustorState Combustor, double PInfRatio, Rocket Rocket);

[StructLayout(LayoutKind.Sequential)]
public readonly record struct FiniteAreaRocketF32(CombustorStateF32 Injector, CombustorStateF32 Combustor, float PInfRatio, RocketF32 Rocket);

