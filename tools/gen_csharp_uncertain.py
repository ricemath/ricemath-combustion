"""Writes csharp/src/Uncertain.g.cs: the _propagate imports and the overloads for Measured.

The table below follows capi/include/ricemath_combustion_uncertain.h (double functions only).
Run it, then run `dotnet format csharp/src/RiceMath.Combustion.csproj` to set the layout.
"""
import pathlib

_SHOCK4 = ["mach", "p_ratio", "rho_ratio", "t_ratio"]

# (C name, inputs as (C name, C# name), outputs as (C name, C# name) or None for one value, flag)
F = [
    ("arrhenius_rate", ["a", "b", "ea_r", "t"], None, False),
    ("reverse_rate_constant", ["kf", "ln_kc"], None, False),
    ("falloff_rate_lindemann", ["k0", "kinf", "m"], None, False),
    ("characteristic_velocity", ["gamma", "r_specific", "t_c"], None, False),
    ("thrust_coefficient", ["gamma", "pe_pc", "pa_pc", "area_ratio"], None, False),
    ("exhaust_velocity", ["gamma", "r_specific", "t_c", "pe_pc"], None, False),
    ("area_ratio_from_mach", ["gamma", "mach"], None, False),
    ("pressure_ratio_from_mach", ["gamma", "mach"], None, False),
    ("mach_from_area_ratio", ["gamma", "area_ratio"], None, True),
    ("mach_from_shock_pressure_ratio", ["gamma", "p2_p1"], None, False),
    ("cj_detonation", ["gamma", "q_rt"], ("DetonationU", _SHOCK4), False),
    ("reflected_shock", ["gamma", "mach"], ("ReflectedShockU", _SHOCK4), False),
    ("normal_shock", ["gamma", "mach"], ("ShockU", [*_SHOCK4, "p0_ratio"]), False),
]


def pascal(s: str) -> str:
    """Return the PascalCase form of a snake_case name."""
    return "".join(p.capitalize() for p in s.split("_"))


def camel(s: str) -> str:
    """Return the camelCase form of a snake_case name."""
    p = pascal(s)
    return p[0].lower() + p[1:]


def quote_list(items: list[str]) -> str:
    """Return the items as comma-separated C# string literals."""
    return ", ".join(f'"{x}"' for x in items)


def main() -> None:
    """Write csharp/src/Uncertain.g.cs."""
    imp, api, rec = [], [], []
    for cname, ins, outs, flag in F:
        P = pascal(cname)
        names = outs[1] if outs else ["value"]
        n, m = len(ins), len(names)
        sup = "int supersonic, " if flag else ""
        imp.append(
            '    [LibraryImport(Lib, EntryPoint = "rm_combustion_'
            f'{cname}_propagate")]\n'
            "    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]\n"
            f"    internal static partial int {P}Propagate(double* value, double* stdDev, "
            f"double* corr, {sup}double* outValue, double* outStdDev, int* outNote, "
            "double* outGrad, ErrorDetail* detail);\n"
        )
        q = quote_list
        flagp = ", bool supersonic" if flag else ""
        flagc = "supersonic ? 1 : 0, " if flag else ""
        flagd = "" if not flag else ", supersonic"
        args = ", ".join(f"Measured {camel(i)}" for i in ins)
        vals = ", ".join(f"{camel(i)}.Value" for i in ins)
        devs = ", ".join(f"{camel(i)}.StdDev" for i in ins)
        rtype = outs[0] if outs else "Uncertain"
        if outs:
            ctor = ", ".join(f"r[{k}]" for k in range(m))
            wrap = (
                f"        var r = {P}Propagate(new double[] {{ {vals} }}, "
                f"new double[] {{ {devs} }}, default{flagd});\n"
                f"        return new {rtype}({ctor});\n"
            )
        else:
            wrap = (
                f"        return {P}Propagate(new double[] {{ {vals} }}, "
                f"new double[] {{ {devs} }}, default{flagd})[0];\n"
            )
        doc1 = (
            f"/// <summary>{cname} for numbers with an uncertainty: one "
            '<see cref="Measured"/> for each input, in the order of the plain method.</summary>'
        )
        doc2 = (
            f"/// <summary>{cname} for arrays: values, standard deviations and the row-major "
            "correlation matrix (empty for the identity).</summary>"
        )
        fixed_line = (
            "fixed (double* pv = value, ps = stdDev, pc = corr, "
            "pov = outValue, pos = outStdDev, pog = outGrad)"
        )
        sig = "ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr"
        api.append(f"""    private static readonly string[] {P}In = [{q(ins)}];
    private static readonly string[] {P}Out = [{q(names)}];

    {doc1}
    public static {rtype} {P}({args}{flagp})
    {{
{wrap}    }}

    {doc2}
    public static unsafe Uncertain[] {P}Propagate({sig}{flagp})
    {{
        Uncertainty.Check({P}In, value, stdDev, corr);
        var outValue = new double[{m}];
        var outStdDev = new double[{m}];
        var outNote = new int[{m}];
        var outGrad = new double[{m * n}];
        ErrorDetail detail = default;
        int status;
        {fixed_line}
        fixed (int* pon = outNote)
        {{
            status = Native.{P}Propagate(pv, ps, pc, {flagc}pov, pos, pon, pog, &detail);
        }}

        Errors.Check(status, detail);
        return Uncertainty.Read({P}In, {P}Out, outValue, outStdDev, outNote, outGrad);
    }}
""")
        if outs and not any(r.startswith(f"public sealed record {rtype}(") for r in rec):
            fields = ", ".join(f"Uncertain {pascal(x)}" for x in names)
            rec.append(
                f"/// <summary>The outputs of <c>{cname}</c> for numbers with an uncertainty."
                f"</summary>\npublic sealed record {rtype}({fields});\n"
            )
    root = pathlib.Path(__file__).resolve().parent.parent / "csharp" / "src"
    (root / "Uncertain.g.cs").write_text(
        "// Generated by tools/gen_csharp_uncertain.py from "
        "capi/include/ricemath_combustion_uncertain.h. Edit the script, not this file.\n"
        "using System.Runtime.CompilerServices;\nusing System.Runtime.InteropServices;\n\n"
        "namespace RiceMath.Combustion;\n\n"
        + "\n".join(rec)
        + "\ninternal static unsafe partial class Native\n{\n" + "\n".join(imp) + "}\n\n"
        + "public static unsafe partial class Combustion\n{\n" + "\n".join(api) + "}\n")


main()
