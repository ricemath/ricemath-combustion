using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Combustion;

// Console test program. Run it from any folder; it finds the repository root itself.
// It returns a non-zero exit code when a check fails.
string root = FindRoot();
if (Environment.GetEnvironmentVariable("RICEMATH_COMBUSTION_LIB") is null && args.Length == 0)
{
    string file = OperatingSystem.IsWindows() ? "ricemath_combustion_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_combustion_capi.dylib" : "libricemath_combustion_capi.so";
    Environment.SetEnvironmentVariable("RICEMATH_COMBUSTION_LIB", Path.Combine(root, "target", "release", file));
}

if (args.Length == 1 && args[0] == "missing-library")
{
    try
    {
        Combustion.AreaRatioFromMach(1.4, 2.0);
        return 1;
    }
    catch (DllNotFoundException e) when (e.Message.Contains("RICEMATH_COMBUSTION_LIB") && e.Message.Contains("ricemath_combustion_capi"))
    {
        return 0;
    }
}

var failures = new List<string>();
void Check(bool ok, string what)
{
    if (!ok)
    {
        failures.Add(what);
        Console.WriteLine("FAIL " + what);
    }
}

void Run(string name, Action test)
{
    var clock = Stopwatch.StartNew();
    try
    {
        test();
    }
    catch (Exception e)
    {
        failures.Add(name + ": " + e);
        Console.WriteLine($"FAIL {name}: {e}");
    }

    Console.WriteLine($"done {name} ({clock.ElapsedMilliseconds} ms)");
}

Run("version", () =>
{
    var cargo = File.ReadAllText(Path.Combine(root, "Cargo.toml"));
    var expected = Regex.Match(cargo, "(?m)^version = \"([^\"]+)\"").Groups[1].Value;
    Check(expected.Length > 0 && Combustion.Version() == expected, "version matches core");
});
Run("coverage", Coverage);
Run("replay", Replay);
Run("errors", Errors);
Run("callback-exception", CallbackException);
Run("threads", Threads);
Run("missing-library", MissingLibrary);
Run("single-precision", SinglePrecision);
Run("readme-example", ReadmeExample);
Run("uncertain-plain-calls", UncertainPlainCalls);
Run("uncertain-replay", UncertainReplay);
Run("uncertain-variance-errors", UncertainVarianceAndErrors);
Run("uncertain-near-limit", UncertainNearLimit);
Run("uncertain-readme", UncertainReadme);
Run("function-examples", FunctionExamples);

if (failures.Count > 0)
{
    Console.WriteLine($"{failures.Count} test(s) failed");
    return 1;
}

Console.WriteLine("all C# tests passed");
return 0;

static string FindRoot()
{
    string? dir = AppContext.BaseDirectory;
    while (dir is not null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_combustion.h")))
    {
        dir = Path.GetDirectoryName(dir);
    }

    return dir ?? throw new InvalidOperationException("repository root not found");
}

static string Pascal(string snake) => string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

void Coverage()
{
    string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_combustion.h"));
    string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
    var listed = Regex.Matches(readme, @"^\| `(rm_combustion_\w+)` \|", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToHashSet();
    var methods = typeof(Combustion).GetMethods(BindingFlags.Public | BindingFlags.Static);
    int seen = 0;
    foreach (Match m in Regex.Matches(header, @"int32_t (rm_combustion_\w+)\("))
    {
        string fn = m.Groups[1].Value;
        seen++;
        // The number forms of this language come with their own task.
        string formBase = Regex.Replace(fn, @"_(ratio|i64)$", string.Empty);
        if (formBase != fn && methods.Any(x => x.Name == Pascal(formBase["rm_combustion_".Length..]))) continue;
        bool single = fn.EndsWith("_f32", StringComparison.Ordinal);
        string name = Pascal(fn["rm_combustion_".Length..].Replace("_f32", string.Empty, StringComparison.Ordinal));
        bool found = methods.Any(x =>
            (x.Name == name || x.Name == name + "F32")
            && (UsesSingle(x) == single));
        Check(found || listed.Contains(fn), $"coverage: {fn} has neither a method nor a README entry");
        Check(!(found && listed.Contains(fn)), $"coverage: {fn} has a method and a README entry");
    }

    Check(seen > 100, "coverage: header parsed");
}

static bool UsesSingle(MethodInfo m) =>
    m.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal) || p.ParameterType.Name.EndsWith("F32", StringComparison.Ordinal))
    || m.Name.EndsWith("F32", StringComparison.Ordinal);

static double[] List(string s) => s.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

static Dictionary<string, string> Inputs(string s) =>
    s.Split(';').Select(kv => kv.Split('=', 2)).ToDictionary(p => p[0], p => p[1]);

static double Nasa7(double[][] coef, double[] bounds, ThermoKind kind, double t)
{
    double[] a = coef[t < bounds[1] ? 0 : 1];
    double cp = a[0] + (t * (a[1] + (t * (a[2] + (t * (a[3] + (t * a[4])))))));
    double h = a[0] + (t * ((a[1] / 2) + (t * ((a[2] / 3) + (t * ((a[3] / 4) + (t * a[4] / 5))))))) + (a[5] / t);
    double s = (a[0] * Math.Log(t)) + (t * (a[1] + (t * ((a[2] / 2) + (t * ((a[3] / 3) + (t * a[4] / 4))))))) + a[6];
    return kind switch { ThermoKind.CpR => cp, ThermoKind.HRt => h, ThermoKind.SR => s, _ => h - s };
}

void Replay()
{
    var all = new Dictionary<string, Thermo>();
    foreach (string line in File.ReadLines(Path.Combine(root, "tests", "fixtures", "species.tsv")))
    {
        if (line.StartsWith('#') || line.StartsWith("name\t", StringComparison.Ordinal))
        {
            continue;
        }

        string[] f = line.Split('\t');
        if (f[1] != "nasa7")
        {
            continue;
        }

        string[] halves = f[5].Split('|');
        double[][] coef = [List(halves[0]), List(halves[1])];
        double[] bounds = List(f[4]);
        all[f[0]] = new Thermo(bounds[0], bounds[2], (k, t) => Nasa7(coef, bounds, k, t));
    }

    Thermo[] Thermos(string names) => names.Split(',').Select(n => all[n]).ToArray();
    double Call(string fn, Dictionary<string, string> i)
    {
        double D(string k) => double.Parse(i[k], CultureInfo.InvariantCulture);
        return fn switch
        {
            "area_ratio_from_mach" => Combustion.AreaRatioFromMach(D("gamma"), D("mach")),
            "pressure_ratio_from_mach" => Combustion.PressureRatioFromMach(D("gamma"), D("mach")),
            "mach_from_area_ratio" => Combustion.MachFromAreaRatio(D("gamma"), D("area_ratio"), D("supersonic") != 0),
            "characteristic_velocity" => Combustion.CharacteristicVelocity(D("gamma"), D("r_specific"), D("t_c")),
            "exhaust_velocity" => Combustion.ExhaustVelocity(D("gamma"), D("r_specific"), D("t_c"), D("pe_pc")),
            "thrust_coefficient" => Combustion.ThrustCoefficient(D("gamma"), D("pe_pc"), D("pa_pc"), D("area_ratio")),
            "equivalence_ratio" => Combustion.EquivalenceRatio(List(i["valence"]), List(i["fuel"]), List(i["oxidizer"]), D("ratio")),
            "stoichiometric_ratio" => Combustion.StoichiometricRatio(List(i["valence"]), List(i["fuel"]), List(i["oxidizer"])),
            "equilibrium_work_len" => Combustion.EquilibriumWorkLen((int)D("n_elements"), (int)D("n_species")),
            "mixture_cp_r" => Combustion.MixtureCpR(Thermos(i["species"]), List(i["n"]), D("t")),
            "mixture_h_r" => Combustion.MixtureHR(Thermos(i["species"]), List(i["n"]), D("t")),
            "mixture_u_r" => Combustion.MixtureUR(Thermos(i["species"]), List(i["n"]), D("t")),
            "mixture_s_r" => Combustion.MixtureSR(Thermos(i["species"]), List(i["n"]), D("t"), D("p_ratio")),
            "frozen_gamma" => Combustion.FrozenGamma(Thermos(i["species"]), List(i["n"]), D("t")),
            _ => double.NaN,
        };
    }

    var counts = new SortedDictionary<string, int>();
    foreach (string line in File.ReadLines(Path.Combine(root, "tests", "fixtures", "cases.tsv")))
    {
        if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
        {
            continue;
        }

        string[] f = line.Split('\t');
        if (f[2] != "-" || f[5] != "-")
        {
            continue;
        }

        double got = Call(f[0], Inputs(f[3]));
        if (double.IsNaN(got))
        {
            continue;
        }

        double want = double.Parse(f[6], CultureInfo.InvariantCulture);
        double unit = f[8] == "eps" ? 2.220446049250313e-16 : 1.0;
        double limit = double.Parse(f[10], CultureInfo.InvariantCulture) * unit * double.Parse(f[9], CultureInfo.InvariantCulture);
        counts[f[0]] = counts.GetValueOrDefault(f[0]) + 1;
        Check(Math.Abs(got - want) <= limit, $"replay {f[0]} {f[1]} {f[3]}: got {got} want {want}");
    }

    Console.WriteLine("replayed " + string.Join(", ", counts.Select(kv => $"{kv.Key}={kv.Value}")));
    Check(counts.Count >= 12, "replay: too few functions replayed: " + counts.Count);
}

void Errors()
{
    var e = Assert<CombustionException>(() => Combustion.AreaRatioFromMach(1.4, -1.0));
    Console.WriteLine($"error example: [{e.Message}] kind={e.Kind} position={e.ArgumentPosition} field={e.Field} reason={e.Reason}");
    Check(e.Kind is CombustionErrorKind.InvalidInput or CombustionErrorKind.OutOfRange, "errors: kind " + e.Kind);
    Check(e.ArgumentPosition > 0, "errors: argument position " + e.ArgumentPosition);
    Check(e.Field.Length > 0 || e.Reason.Length > 0, "errors: field or reason text");
    Check(e.Message.Contains(e.Kind.ToString(), StringComparison.Ordinal), "errors: message names the kind");
    var e2 = Assert<CombustionException>(() => Combustion.StoichiometricRatio([1.0, 2.0], [1.0], [1.0, 2.0, 3.0]));
    Check(e2.Kind == CombustionErrorKind.InvalidInput || e2.Kind == CombustionErrorKind.OutOfRange, "errors: length mismatch kind " + e2.Kind);
    Check(Combustion.AreaRatioFromMach(1.4, 2.0) > 1.0, "errors: process continues after an error");
    Assert<ArgumentOutOfRangeException>(() => Combustion.EquilibriumWorkLen(-1, 2));
    Check(Combustion.EquilibriumWorkLen(0, 0) >= 0, "errors: empty sizes");
}

static T Assert<T>(Action a)
    where T : Exception
{
    try
    {
        a();
    }
    catch (T e)
    {
        return e;
    }

    throw new InvalidOperationException("no " + typeof(T).Name + " was thrown");
}

void CallbackException()
{
    var bad = new Thermo(200, 6000, (_, _) => throw new FormatException("from callback"));
    int calls = 0;
    var counting = new Thermo(200, 6000, (_, _) =>
    {
        calls++;
        throw new FormatException("from callback");
    });
    var e = Assert<FormatException>(() => Combustion.MixtureCpR([bad, counting], [1.0, 1.0], 300.0));
    Check(e.Message == "from callback", "callback: the same exception comes back");
    Check(Combustion.AreaRatioFromMach(1.4, 2.0) > 1.0, "callback: process continues");
}

void Threads()
{
    double want = Combustion.AreaRatioFromMach(1.3, 2.5);
    Thermo one = new(200, 6000, (k, t) => k == ThermoKind.CpR ? 3.5 : 1.0);
    double wantCp = Combustion.MixtureCpR([one], [2.0], 500.0);
    var errors = new List<string>();
    var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
    {
        try
        {
            for (int i = 0; i < 2000; i++)
            {
                if (Combustion.AreaRatioFromMach(1.3, 2.5) != want || Combustion.MixtureCpR([one], [2.0], 500.0) != wantCp)
                {
                    throw new InvalidOperationException("different result");
                }

                try
                {
                    Combustion.AreaRatioFromMach(1.3, -2.0);
                    throw new InvalidOperationException("no error");
                }
                catch (CombustionException)
                {
                }
            }
        }
        catch (Exception e)
        {
            lock (errors)
            {
                errors.Add(e.Message);
            }
        }
    })).ToList();
    threads.ForEach(t => t.Start());
    threads.ForEach(t => t.Join());
    Check(errors.Count == 0, "threads: " + string.Join("; ", errors));
    Check(wantCp == 7.0, "threads: cp " + wantCp);
}

void MissingLibrary()
{
    var info = new ProcessStartInfo(Environment.ProcessPath!);
    if (Path.GetFileNameWithoutExtension(Environment.ProcessPath!) == "dotnet")
    {
        info.ArgumentList.Add(Assembly.GetEntryAssembly()!.Location);
    }

    info.ArgumentList.Add("missing-library");
    info.Environment["RICEMATH_COMBUSTION_LIB"] = Path.Combine(root, "target", "no-such-file");
    using var p = Process.Start(info)!;
    p.WaitForExit();
    Check(p.ExitCode == 0, "loader: message names the variable and the file, exit " + p.ExitCode);
}

void SinglePrecision()
{
    double d = Combustion.AreaRatioFromMach(1.3, 2.5);
    float f = Combustion.AreaRatioFromMach(1.3f, 2.5f);
    Check(Math.Abs(d - f) <= 1e-5 * Math.Abs(d), $"f32: {f} vs {d}");
    var s = Combustion.NormalShock(1.4, 2.0);
    var s32 = Combustion.NormalShock(1.4f, 2.0f);
    Check(Math.Abs(s.PRatio - s32.PRatio) < 1e-5 * s.PRatio, "f32: normal shock");
    Check(Math.Abs(s.PRatio - 4.5) < 1e-12, "normal shock p2/p1 at Mach 2, gamma 1.4: " + s.PRatio);
    Check(Combustion.EquilibriumWorkLenF32(3, 5) == Combustion.EquilibriumWorkLen(3, 5), "f32: work length");
}

void ReadmeExample()
{
    Check(Math.Abs(Combustion.AreaRatioFromMach(1.4, 2.0) - 1.6875) < 1e-12, "readme: area ratio");
    var shock = Combustion.NormalShock(1.4, 2.0);
    Console.WriteLine($"shock: {shock}");
    Check(Math.Abs(shock.Mach - 0.5773502691896257) < 1e-12 && Math.Abs(shock.TRatio - 1.6875) < 1e-12, "readme: shock");
    Thermo gas = new(200.0, 6000.0, (kind, t) => kind == ThermoKind.CpR ? 3.5 : 0.0);
    Check(Combustion.MixtureCpR([gas], [2.0], 1000.0) == 7.0, "readme: mixture");
}

// Given plain calls with double and float arguments, when compiled and run, then no cast is needed and the bits stay.
void UncertainPlainCalls()
{
    double d = Combustion.ArrheniusRate(1e10, 0.5, 8000.0, 1000.0);
    float f = Combustion.ArrheniusRate(1e10f, 0.5f, 8000.0f, 1000.0f);
    Uncertain u = Combustion.ArrheniusRate(Measured.Exact(1e10), Measured.Exact(0.5), Measured.Exact(8000.0), Measured.Exact(1000.0));
    Check(BitConverter.DoubleToInt64Bits(d) == BitConverter.DoubleToInt64Bits(u.Value), "uncertain: value bits of the plain result");
    Check(u.StdDev == 0.0, "uncertain: exact inputs give std_dev 0");
    Check(f > 0.0f, "uncertain: float call");
    Check(Combustion.MachFromAreaRatio(1.4, 5.0, true) > 1.0, "uncertain: plain call with a flag");
    Check(Combustion.NormalShock(1.4, 2.0).Mach < 1.0, "uncertain: plain record call");
    Check(Combustion.NormalShock(1.4f, 2.0f).Mach < 1.0f, "uncertain: plain float record call");
}

static Uncertain[] ReplayCall(string name, string flag, double[] x)
{
    double[] sd = new double[x.Length];
    bool sup = flag == "supersonic";
    return name switch
    {
        "arrhenius_rate" => Combustion.ArrheniusRatePropagate(x, sd, default),
        "reverse_rate_constant" => Combustion.ReverseRateConstantPropagate(x, sd, default),
        "falloff_rate_lindemann" => Combustion.FalloffRateLindemannPropagate(x, sd, default),
        "characteristic_velocity" => Combustion.CharacteristicVelocityPropagate(x, sd, default),
        "thrust_coefficient" => Combustion.ThrustCoefficientPropagate(x, sd, default),
        "exhaust_velocity" => Combustion.ExhaustVelocityPropagate(x, sd, default),
        "area_ratio_from_mach" => Combustion.AreaRatioFromMachPropagate(x, sd, default),
        "pressure_ratio_from_mach" => Combustion.PressureRatioFromMachPropagate(x, sd, default),
        "mach_from_area_ratio" => Combustion.MachFromAreaRatioPropagate(x, sd, default, sup),
        "mach_from_shock_pressure_ratio" => Combustion.MachFromShockPressureRatioPropagate(x, sd, default),
        "cj_detonation" => Combustion.CjDetonationPropagate(x, sd, default),
        "reflected_shock" => Combustion.ReflectedShockPropagate(x, sd, default),
        "normal_shock" => Combustion.NormalShockPropagate(x, sd, default),
        _ => throw new InvalidOperationException("unknown function " + name),
    };
}

static double[] Numbers(string s) => s.Split(',').Select(p => double.Parse(p, CultureInfo.InvariantCulture)).ToArray();

// Given the reference table, when the overloads run, then value and gradient agree with it.
void UncertainReplay()
{
    int rows = 0;
    foreach (string line in File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
    {
        string[] f = line.Split('\t');
        Uncertain u = ReplayCall(f[0], f[2], Numbers(f[3]))[int.Parse(f[4], CultureInfo.InvariantCulture)];
        double want = double.Parse(f[5], CultureInfo.InvariantCulture);
        Check(Math.Abs(u.Value - want) <= 1e-9 * Math.Abs(want), $"uncertain replay: {f[0]} value {u.Value} {want}");
        double[] wantGrad = Numbers(f[6]);
        double scale = wantGrad.Max(Math.Abs);
        double[] got = u.Gradient;
        for (int i = 0; i < wantGrad.Length; i++)
        {
            Check(Math.Abs(got[i] - wantGrad[i]) <= 1e-9 * Math.Max(Math.Abs(wantGrad[i]), 1e-3 * scale), $"uncertain replay: {f[0]} gradient {i}: {got[i]} {wantGrad[i]}");
        }

        rows++;
    }

    Check(rows >= 40, "uncertain replay: rows " + rows);
}

// Given std_dev and a correlation, when propagated, then the variance follows the sum; bad input names the reason.
void UncertainVarianceAndErrors()
{
    Uncertain u = Combustion.ReverseRateConstant(new Measured(2.0, 0.1), new Measured(1.0, 0.2));
    double[] g = u.Gradient;
    double want = Math.Sqrt((g[0] * g[0] * 0.01) + (g[1] * g[1] * 0.04));
    Check(Math.Abs(u.StdDev - want) <= 1e-12 * want, "uncertain: variance without correlation");
    double[] r = [1.0, 0.5, 0.5, 1.0];
    Uncertain c = Combustion.ReverseRateConstantPropagate([2.0, 1.0], [0.1, 0.2], r)[0];
    double wantC = Math.Sqrt((g[0] * g[0] * 0.01) + (g[1] * g[1] * 0.04) + (2 * g[0] * g[1] * 0.1 * 0.2 * 0.5));
    Check(Math.Abs(c.StdDev - wantC) <= 1e-12 * wantC, "uncertain: variance with correlation");

    foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
    {
        try
        {
            _ = new Measured(1.0, bad);
            Check(false, "uncertain: std_dev " + bad);
        }
        catch (CombustionException e)
        {
            Check(e.Kind == CombustionErrorKind.BadStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal), "uncertain: bad std_dev: " + e.Message);
        }
    }

    try
    {
        Combustion.ArrheniusRatePropagate([1, 1, 1, 1], [0, double.NaN, 0, 0], default);
        Check(false, "uncertain: NaN std_dev in the array form");
    }
    catch (CombustionException e)
    {
        Check(e.Kind == CombustionErrorKind.BadStdDev, "uncertain: NaN std_dev: " + e.Message);
    }

    try
    {
        Combustion.NormalShock(Measured.Exact(1.0), Measured.Exact(2.0));
        Check(false, "uncertain: gamma 1 is an error");
    }
    catch (CombustionException e)
    {
        Check(e.Message.Contains("gamma", StringComparison.Ordinal), "uncertain: error names the input: " + e.Message);
    }

    try
    {
        Combustion.ReverseRateConstantPropagate([1, 1], [0, 0], [1.0]);
        Check(false, "uncertain: bad correlation");
    }
    catch (CombustionException e)
    {
        Check(e.Kind == CombustionErrorKind.BadCorrelation, "uncertain: bad correlation: " + e.Message);
    }
}

// Given an input within 2 std_dev of its limit, when called, then the result has a warning that names it.
void UncertainNearLimit()
{
    Uncertain u = Combustion.ExhaustVelocity(Measured.Exact(1.4), Measured.Exact(300.0), Measured.Exact(3000.0), new Measured(0.99, 0.01));
    Check(u.IsAvailable && u.Warnings.Count > 0, "uncertain: near_limit warning");
    Check(u.Warnings[0].Contains("pe_pc", StringComparison.Ordinal) && u.ToString().Contains("near_limit", StringComparison.Ordinal), "uncertain: warning names the input");
    Uncertain far = Combustion.ExhaustVelocity(Measured.Exact(1.4), Measured.Exact(300.0), Measured.Exact(3000.0), new Measured(0.5, 0.01));
    Check(far.Warnings.Count == 0, "uncertain: no warning away from the limit");
    var shock = Combustion.NormalShock(Measured.Exact(1.4), new Measured(2.0, 0.1));
    Check(Math.Abs(shock.PRatio.Value - 4.5) < 1e-12 && shock.PRatio.StdDev > 0.0, "uncertain: record result");
}

// Given the README, when its uncertain example runs, then the printed lines equal the page.
void UncertainReadme()
{
    var plain = Combustion.ArrheniusRate(1e10, 0.5, 8000.0, 1000.0);
    var k = Combustion.ArrheniusRate(Measured.Exact(1e10), Measured.Exact(0.5), Measured.Exact(8000.0), new Measured(1000.0, 10.0));
    string lines = $"plain: k = {plain.ToString("0.000000e+0", CultureInfo.InvariantCulture)}\n"
        + $"uncertain: k = {k.Value.ToString("0.000000e+0", CultureInfo.InvariantCulture)} +/- {k.StdDev.ToString("0.000e+0", CultureInfo.InvariantCulture)}\n";
    var near = Combustion.ExhaustVelocity(Measured.Exact(1.4), Measured.Exact(300.0), Measured.Exact(3000.0), new Measured(0.99, 0.01));
    lines += $"warning: {near.Warnings[0]}\n";
    Console.Write(lines);
    string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md")).Replace("\r\n", "\n", StringComparison.Ordinal);
    Check(readme.Contains(lines, StringComparison.Ordinal), "uncertain readme: the output block equals the printed lines");
}

// Given the function sections of the README, when their four examples run, then the printed lines equal the page.
void FunctionExamples()
{
    var det = Combustion.CjDetonation(1.4, 10.0);
    var back = Combustion.ReflectedShock(1.4, 2.0);
    var mach = Combustion.MachFromShockPressureRatio(1.4, 4.5);
    string lines = $"CJ Mach: {det.Mach:F4}\nreflected Mach: {back.Mach:F4}\nMach from pressure ratio 4.5: {mach:F4}\n";
    Thermo a = new(100.0, 6000.0, (kind, t) => kind switch { ThermoKind.CpR => 3.5, ThermoKind.SR => 10.0, ThermoKind.GRt => 1.0, _ => 3.5 });
    Thermo b = new(100.0, 6000.0, (kind, t) => kind switch { ThermoKind.CpR => 2.5, ThermoKind.SR => 12.0, ThermoKind.GRt => 3.0, _ => 2.5 });
    double[] nu = [-1.0, 1.0];
    lines += $"reaction cp/R: {Combustion.ReactionCpR([a, b], nu, 1000.0):F4}\n";
    lines += $"reaction s/R: {Combustion.ReactionSR([a, b], nu, 1000.0):F4}\n";
    lines += $"reaction ln Kc: {Combustion.ReactionLnKc([a, b], nu, 1000.0, 101325.0):F4}\n";
    var kr = Combustion.ReverseRateConstant(2.0, Math.Log(2.0));
    lines += $"reverse rate constant: {kr:F4}\n";
    lines += $"rate of progress: {Combustion.RateOfProgress(2.0, kr, [3.0, 1.0], nu):F4}\n";
    Thermo gas = new(100.0, 6000.0, (kind, t) => kind == ThermoKind.CpR ? 3.5 : kind == ThermoKind.HRt ? 3.5 : 0.0);
    lines += $"flame with loss: {Combustion.FlameTemperatureHpLoss([gas], [1.0], 300.0, [1.0], 175.0):F4}\n";
    lines += $"preheat: {Combustion.PreheatTemperatureHp([gas], [2.0], [1.0], 600.0):F4}\n";
    var gasEq = new Thermo(200.0, 6000.0, (kind, t) => kind switch { ThermoKind.CpR => 3.5, ThermoKind.HRt => 3.5, ThermoKind.SR => 3.5 * Math.Log(t), _ => 3.5 - 3.5 * Math.Log(t) });
    double[] formula = [1.0];
    double[] bTotals = [1.0];
    var options = new Options(1e-10, 100);
    double[] n = new double[1];
    double[] work = new double[Combustion.EquilibriumNewtonWorkLen(1, 1)];
    var eq = Combustion.EquilibriumNewtonTp([gasEq], formula, bTotals, 1500.0, 1.0, options, n, work);
    lines += $"Newton TP: T = {eq.T:F1} K, n = {n[0]:F4}\n";
    double[] workD = new double[Combustion.EquilibriumDerivativesWorkLen(1, 1)];
    var der = Combustion.EquilibriumDerivatives([gasEq], formula, bTotals, 1500.0, 1.0, options, n, workD);
    lines += $"gamma_s: {der.GammaS:F4}\n";
    double speed = Combustion.EquilibriumSoundSpeed([gasEq], formula, bTotals, 1500.0, 1.0, [0.028], options, n, workD);
    lines += $"sound speed: {speed:F4} m/s\n";
    Console.Write(lines);
    string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md")).Replace("\r\n", "\n", StringComparison.Ordinal);
    Check(readme.Contains(lines, StringComparison.Ordinal), "function examples: the output block equals the printed lines");
}
