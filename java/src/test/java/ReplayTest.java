import com.ricemath.combustion.Combustion;
import com.ricemath.combustion.Combustion.Thermo;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

/** Replays the rows of tests/fixtures/cases.tsv that the Java methods can take. Run from the repository root. */
public final class ReplayTest {
    private record Species(String name, double[][] coef, double[] t, Map<String, Double> formula) { }

    private static final double EPS = Math.ulp(1.0) / 2 * 2;

    private ReplayTest() { }

    private static double[] list(String s) {
        String[] p = s.split(",");
        double[] v = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            v[i] = Double.parseDouble(p[i]);
        }
        return v;
    }

    private static Map<String, String> inputs(String s) {
        Map<String, String> m = new HashMap<>();
        for (String kv : s.split(";")) {
            int i = kv.indexOf('=');
            m.put(kv.substring(0, i), kv.substring(i + 1));
        }
        return m;
    }

    private static Map<String, Species> species(Path file) throws Exception {
        Map<String, Species> out = new LinkedHashMap<>();
        for (String line : Files.readAllLines(file)) {
            if (line.startsWith("#") || line.startsWith("name\t")) {
                continue;
            }
            String[] f = line.split("\t");
            if (!f[1].equals("nasa7")) {
                continue;
            }
            String[] halves = f[5].split("\\|");
            Map<String, Double> formula = new LinkedHashMap<>();
            for (String part : f[2].split(",")) {
                String[] kv = part.split(":");
                formula.put(kv[0], Double.parseDouble(kv[1]));
            }
            out.put(f[0], new Species(f[0], new double[][] {list(halves[0]), list(halves[1])}, list(f[4]), formula));
        }
        return out;
    }

    private static double nasa7(Species s, int quantity, double t) {
        double[] a = s.coef()[t < s.t()[1] ? 0 : 1];
        double cp = a[0] + t * (a[1] + t * (a[2] + t * (a[3] + t * a[4])));
        double h = a[0] + t * (a[1] / 2 + t * (a[2] / 3 + t * (a[3] / 4 + t * a[4] / 5))) + a[5] / t;
        double sr = a[0] * Math.log(t) + t * (a[1] + t * (a[2] / 2 + t * (a[3] / 3 + t * a[4] / 4))) + a[6];
        return switch (quantity) {
            case 0 -> cp;
            case 1 -> h;
            case 2 -> sr;
            default -> h - sr;
        };
    }

    private static Thermo[] thermo(Map<String, Species> all, String names) {
        List<Thermo> out = new ArrayList<>();
        for (String n : names.split(",")) {
            Species s = all.get(n);
            out.add(new Thermo(s.t()[0], s.t()[2], (q, t) -> nasa7(s, q, t)));
        }
        return out.toArray(new Thermo[0]);
    }

    private static double call(String fn, Map<String, String> in, String index, Map<String, Species> all) {
        switch (fn) {
            case "area_ratio_from_mach":
                return Combustion.areaRatioFromMach(d(in, "gamma"), d(in, "mach"));
            case "pressure_ratio_from_mach":
                return Combustion.pressureRatioFromMach(d(in, "gamma"), d(in, "mach"));
            case "mach_from_area_ratio":
                return Combustion.machFromAreaRatio(d(in, "gamma"), d(in, "area_ratio"), d(in, "supersonic") != 0);
            case "characteristic_velocity":
                return Combustion.characteristicVelocity(d(in, "gamma"), d(in, "r_specific"), d(in, "t_c"));
            case "exhaust_velocity":
                return Combustion.exhaustVelocity(d(in, "gamma"), d(in, "r_specific"), d(in, "t_c"), d(in, "pe_pc"));
            case "thrust_coefficient":
                return Combustion.thrustCoefficient(d(in, "gamma"), d(in, "pe_pc"), d(in, "pa_pc"), d(in, "area_ratio"));
            case "equivalence_ratio":
                return Combustion.equivalenceRatio(list(in.get("valence")), list(in.get("fuel")), list(in.get("oxidizer")), d(in, "ratio"));
            case "stoichiometric_ratio":
                return Combustion.stoichiometricRatio(list(in.get("valence")), list(in.get("fuel")), list(in.get("oxidizer")));
            case "equilibrium_work_len":
                return Combustion.equilibriumWorkLen((long) d(in, "n_elements"), (long) d(in, "n_species"));
            case "mixture_cp_r":
                return Combustion.mixtureCpR(thermo(all, in.get("species")), list(in.get("n")), d(in, "t"));
            case "mixture_h_r":
                return Combustion.mixtureHR(thermo(all, in.get("species")), list(in.get("n")), d(in, "t"));
            case "mixture_u_r":
                return Combustion.mixtureUR(thermo(all, in.get("species")), list(in.get("n")), d(in, "t"));
            case "mixture_s_r":
                return Combustion.mixtureSR(thermo(all, in.get("species")), list(in.get("n")), d(in, "t"), d(in, "p_ratio"));
            case "frozen_gamma":
                return Combustion.frozenGamma(thermo(all, in.get("species")), list(in.get("n")), d(in, "t"));
            case "solve_dense": {
                double[] a = list(in.get("a"));
                double[] b = list(in.get("b"));
                Combustion.solveDense(a, b);
                return b[Integer.parseInt(index.substring(2))];
            }
            case "element_totals": {
                String[] elements = in.get("elements").split(",");
                String[] names = in.get("species").split(",");
                double[] formula = new double[elements.length * names.length];
                for (int e = 0; e < elements.length; e++) {
                    for (int s = 0; s < names.length; s++) {
                        formula[e * names.length + s] = all.get(names[s]).formula().getOrDefault(elements[e], 0.0);
                    }
                }
                double[] b = new double[elements.length];
                Combustion.elementTotals(formula, list(in.get("n")), b);
                for (int e = 0; e < elements.length; e++) {
                    if (index.equals("b:" + elements[e])) {
                        return b[e];
                    }
                }
                throw new IllegalStateException("index " + index);
            }
            default:
                return Double.NaN;
        }
    }

    private static double d(Map<String, String> in, String key) {
        return Double.parseDouble(in.get(key));
    }

    /**
     * Runs the replay.
     *
     * @param args unused
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        shocksAndFac();
        Map<String, Species> all = species(Path.of("tests/fixtures/species.tsv"));
        Map<String, Integer> counts = new TreeMap<>();
        int bad = 0;
        for (String line : Files.readAllLines(Path.of("tests/fixtures/cases.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t");
            if (!f[2].equals("-") || !f[5].equals("-")) {
                continue;
            }
            double want = Double.parseDouble(f[6]);
            double got = call(f[0], inputs(f[3]), f[4], all);
            if (Double.isNaN(got)) {
                continue;
            }
            double unit = f[8].equals("eps") ? EPS : 1.0;
            double limit = Double.parseDouble(f[10]) * unit * Double.parseDouble(f[9]);
            counts.merge(f[0], 1, Integer::sum);
            if (!(Math.abs(got - want) <= limit)) {
                bad++;
                System.out.println("MISMATCH " + f[0] + " " + f[1] + " " + f[3] + " got " + got + " want " + want);
            }
        }
        System.out.println("replayed " + counts);
        if (counts.size() < 14) {
            throw new AssertionError("too few functions replayed: " + counts.size());
        }
        if (bad > 0) {
            throw new AssertionError(bad + " rows differ");
        }
        System.out.println("ReplayTest ok");
    }

    private static void shocksAndFac() throws Exception {
        for (boolean single : new boolean[] {false, true}) {
            double eps = single ? Math.ulp(1.0f) : Math.ulp(1.0);
            String suffix = single ? "_f32" : "";
            for (String line : Files.readAllLines(Path.of("tests/data/reflected_shock" + suffix + ".tsv"))) {
                if (line.startsWith("#") || line.startsWith("name") || line.startsWith("function") || line.startsWith("case")) { continue; }
                String[] c = line.split("\t"); double g = Double.parseDouble(c[1]), m = Double.parseDouble(c[2]);
                double[] values;
                if (single) {
                    var r = Combustion.reflectedShock((float) g, (float) m);
                    values = new double[] {r.mach(), r.pRatio(), r.rhoRatio(), r.tRatio()};
                } else {
                    var r = Combustion.reflectedShock(g, m);
                    values = new double[] {r.mach(), r.pRatio(), r.rhoRatio(), r.tRatio()};
                }
                double[] oracle = list(c[3]), scale = list(c[4]);
                for (int i = 0; i < values.length; i++) {
                    if (Math.abs(values[i] - oracle[i]) > 32 * eps * scale[i]) { throw new AssertionError("reflected shock " + line); }
                }
            }
            try {
                if (single) { Combustion.reflectedShock(1.4f, 0.0f); }
                else { Combustion.reflectedShock(1.4, 0.0); }
                throw new AssertionError("invalid shock accepted");
            } catch (com.ricemath.combustion.CombustionException expected) { /* Expected input error. */ }
            for (String line : Files.readAllLines(Path.of("tests/data/rocket_finite_area" + suffix + ".tsv"))) {
                if (line.startsWith("#") || line.startsWith("name") || line.startsWith("function") || line.startsWith("case")) { continue; }
                String[] c = line.split("\t");
                double[][] coef = c[1].equals("0") ? new double[][] {{3.5, 0, 0, 0, 0, 0, 0}}
                        : new double[][] {{3.5, .0001, 0, 0, 0, 0, 0}, {4, .0002, 0, 0, 0, 1000, -3}};
                double[] args = {Double.parseDouble(c[3]), Double.parseDouble(c[4]), Double.parseDouble(c[5]), Double.parseDouble(c[2])};
                double[] oracle = list(c[6]); double rtol = Double.parseDouble(c[8]);
                double[] plain = null;
                for (boolean explicit : new boolean[] {false, true}) {
                    double[] actual;
                    if (single) {
                        var th = new Combustion.ThermoF32[coef.length]; float[] f = new float[coef.length], mass = new float[coef.length];
                        for (int j = 0; j < coef.length; j++) {
                            double[] a = coef[j].clone(); for (int k = 0; k < a.length; k++) { a[k] = (float) a[k]; }
                            var sp = new Species("synthetic", new double[][] {a, a}, new double[] {100, 1000, 6000}, Map.of());
                            th[j] = new Combustion.ThermoF32(100, 6000, (q, t) -> (float) nasa7(sp, q, t)); f[j] = 1; mass[j] = .028f;
                        }
                        var sys = new Combustion.SpeciesSystemF32(th, f, new float[] {1});
                        float[] ni = new float[f.length], nc = new float[f.length], ne = new float[f.length];
                        var r = explicit ? Combustion.rocketFiniteAreaWithOptions(sys, mass, (float) args[0], (float) args[1], (float) args[2], (float) args[3], new Combustion.OptionsF32((float) Math.sqrt(Math.ulp(1.0f)), 200), ni, nc, ne)
                                : Combustion.rocketFiniteArea(sys, mass, (float) args[0], (float) args[1], (float) args[2], (float) args[3], ni, nc, ne);
                        var z = r.rocket();
                        actual = new double[] {r.injector().t(), r.injector().pRatio(), r.injector().velocity(), r.injector().nTotal(), r.combustor().t(), r.combustor().pRatio(), r.combustor().velocity(), r.combustor().nTotal(), r.pInfRatio(), z.tChamber(), z.tThroat(), z.ptPc(), z.tExit(), z.velocityExit(), z.areaRatio(), z.cstar(), z.cf(), z.ispVacuum(), ni.length > 1 ? ni[1] : 0, nc.length > 1 ? nc[1] : 0, ne.length > 1 ? ne[1] : 0};
                        try {
                            if (explicit) { Combustion.rocketFiniteAreaWithOptions(sys, mass, (float) args[0], (float) args[1], (float) args[2], 0f, new Combustion.OptionsF32((float) Math.sqrt(Math.ulp(1.0f)), 200), ni, nc, ne); }
                            else { Combustion.rocketFiniteArea(sys, mass, (float) args[0], (float) args[1], (float) args[2], 0f, ni, nc, ne); }
                            throw new AssertionError("invalid FAC accepted");
                        }
                        catch (com.ricemath.combustion.CombustionException expected) { /* Expected input error. */ }
                    } else {
                        var th = new Thermo[coef.length]; double[] f = new double[coef.length], mass = new double[coef.length];
                        for (int j = 0; j < coef.length; j++) {
                            double[] a = coef[j]; var sp = new Species("synthetic", new double[][] {a, a}, new double[] {100, 1000, 6000}, Map.of());
                            th[j] = new Thermo(100, 6000, (q, t) -> nasa7(sp, q, t)); f[j] = 1; mass[j] = .028;
                        }
                        var sys = new Combustion.SpeciesSystem(th, f, new double[] {1});
                        double[] ni = new double[f.length], nc = new double[f.length], ne = new double[f.length];
                        var r = explicit ? Combustion.rocketFiniteAreaWithOptions(sys, mass, args[0], args[1], args[2], args[3], new Combustion.Options(Math.sqrt(Math.ulp(1.0)), 200), ni, nc, ne)
                                : Combustion.rocketFiniteArea(sys, mass, args[0], args[1], args[2], args[3], ni, nc, ne);
                        var z = r.rocket();
                        actual = new double[] {r.injector().t(), r.injector().pRatio(), r.injector().velocity(), r.injector().nTotal(), r.combustor().t(), r.combustor().pRatio(), r.combustor().velocity(), r.combustor().nTotal(), r.pInfRatio(), z.tChamber(), z.tThroat(), z.ptPc(), z.tExit(), z.velocityExit(), z.areaRatio(), z.cstar(), z.cf(), z.ispVacuum(), ni.length > 1 ? ni[1] : 0, nc.length > 1 ? nc[1] : 0, ne.length > 1 ? ne[1] : 0};
                        try {
                            if (explicit) { Combustion.rocketFiniteAreaWithOptions(sys, mass, args[0], args[1], args[2], 0, new Combustion.Options(Math.sqrt(Math.ulp(1.0)), 200), ni, nc, ne); }
                            else { Combustion.rocketFiniteArea(sys, mass, args[0], args[1], args[2], 0, ni, nc, ne); }
                            throw new AssertionError("invalid FAC accepted");
                        }
                        catch (com.ricemath.combustion.CombustionException expected) { /* Expected input error. */ }
                    }
                    for (int i = 0; i < actual.length; i++) {
                        if (Math.abs(actual[i] - oracle[i]) > rtol * Math.max(1, Math.abs(oracle[i]))) { throw new AssertionError("FAC " + single + " index " + i + ": " + actual[i] + " vs " + oracle[i]); }
                    }
                    if (plain == null) { plain = actual; }
                    else if (!java.util.Arrays.equals(plain, actual)) { throw new AssertionError("default/options results differ"); }
                }
            }
        }
        var bad = new Thermo(100, 6000, (q, t) -> { throw new IllegalStateException("callback failure"); });
        try {
            Combustion.rocketFiniteArea(new Combustion.SpeciesSystem(new Thermo[] {bad}, new double[] {1}, new double[] {1}), new double[] {.028}, 10500, 10, 10, 2, new double[1], new double[1], new double[1]);
            throw new AssertionError("callback error lost");
        } catch (IllegalStateException expected) { /* Callback failure returns through Java. */ }
        System.out.println("Reflected shock and FAC reference replay ok (f64/f32, defaults/options)");
    }
}
