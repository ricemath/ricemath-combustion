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

Run("coverage", Coverage);
Run("replay", Replay);
Run("errors", Errors);
Run("callback-exception", CallbackException);
Run("threads", Threads);
Run("missing-library", MissingLibrary);
Run("single-precision", SinglePrecision);
Run("readme-example", ReadmeExample);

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
