import com.ricemath.combustion.Combustion;
import com.ricemath.combustion.Combustion.Equilibrium;
import com.ricemath.combustion.Combustion.EquilibriumDerivatives;
import com.ricemath.combustion.Combustion.Options;
import com.ricemath.combustion.Combustion.SpeciesSystem;
import com.ricemath.combustion.Combustion.Thermo;
import com.ricemath.combustion.CombustionException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** Replays tests/data/equilibrium_newton.tsv and equilibrium_derivatives.tsv through the C library. Run from the repository root. */
public final class EquilibriumReplayTest {
    private record Species(double[][] coef, double[] t, Map<String, Double> formula, double mass) { }

    private EquilibriumReplayTest() { }

    private static double[] list(String s) {
        String[] p = s.split(",");
        double[] v = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            v[i] = Double.parseDouble(p[i]);
        }
        return v;
    }

    private static Map<String, Species> species() throws Exception {
        Map<String, Species> out = new LinkedHashMap<>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/species.tsv"))) {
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
            out.put(f[0], new Species(new double[][] {list(halves[0]), list(halves[1])}, list(f[4]), formula, Double.parseDouble(f[3])));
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

    private static SpeciesSystem system(Map<String, Species> all, Map<String, String> in) {
        String[] names = in.get("species").split(",");
        String[] elements = in.get("elements").split(",");
        Thermo[] thermo = new Thermo[names.length];
        double[] formula = new double[elements.length * names.length];
        for (int s = 0; s < names.length; s++) {
            Species sp = all.get(names[s]);
            thermo[s] = new Thermo(sp.t()[0], sp.t()[2], (q, t) -> nasa7(sp, q, t));
            for (int e = 0; e < elements.length; e++) {
                formula[e * names.length + s] = sp.formula().getOrDefault(elements[e], 0.0);
            }
        }
        return new SpeciesSystem(thermo, formula, list(in.get("b")));
    }

    private static Map<String, String> inputs(String s) {
        Map<String, String> m = new HashMap<>();
        for (String kv : s.split(";")) {
            int i = kv.indexOf('=');
            m.put(kv.substring(0, i), kv.substring(i + 1));
        }
        return m;
    }

    private static void check(String what, double got, double want, double limit) {
        if (!(Math.abs(got - want) <= limit)) {
            throw new AssertionError(what + ": got " + got + " want " + want);
        }
    }

    private static void newton(Map<String, Species> all) throws Exception {
        Options o = new Options(Math.sqrt(Math.ulp(1.0)), 200);
        int rows = 0;
        List<String> lines = Files.readAllLines(Path.of("tests/data/equilibrium_newton.tsv"));
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t");
            Map<String, String> in = inputs(f[3]);
            SpeciesSystem sys = system(all, in);
            double p = Double.parseDouble(in.get("p_ratio"));
            double[] n = new double[sys.thermo().length];
            Equilibrium r = switch (f[0]) {
                case "equilibrium_newton_tp" -> Combustion.equilibriumNewtonTp(sys, Double.parseDouble(in.get("t")), p, o, n);
                case "equilibrium_newton_hp" -> Combustion.equilibriumNewtonHp(sys, Double.parseDouble(in.get("h_r")), p, Double.parseDouble(in.get("t_start")), o, n);
                default -> Combustion.equilibriumNewtonSp(sys, Double.parseDouble(in.get("s_r")), p, Double.parseDouble(in.get("t_start")), o, n);
            };
            double got;
            if (f[4].equals("t")) {
                got = r.t();
            } else if (f[4].equals("n_total")) {
                got = r.nTotal();
            } else {
                got = n[List.of(in.get("species").split(",")).indexOf(f[4].substring(2))];
            }
            check(f[0] + " " + f[1] + " " + f[4], got, Double.parseDouble(f[6]), Double.parseDouble(f[9]) * Double.parseDouble(f[10]));
            rows++;
        }
        if (rows < 200) {
            throw new AssertionError("too few newton rows: " + rows);
        }
    }

    private static void derivatives(Map<String, Species> all) throws Exception {
        Options o = new Options(Math.sqrt(Math.ulp(1.0)), 200);
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/equilibrium_derivatives.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t");
            Map<String, String> in = inputs(f[3]);
            SpeciesSystem sys = system(all, in);
            double t = Double.parseDouble(in.get("t"));
            double p = Double.parseDouble(in.get("p_ratio"));
            double[] n = new double[sys.thermo().length];
            double got;
            if (f[4].equals("sound_speed")) {
                String[] names = in.get("species").split(",");
                double[] mass = new double[names.length];
                for (int i = 0; i < names.length; i++) {
                    mass[i] = all.get(names[i]).mass();
                }
                got = Combustion.equilibriumSoundSpeed(sys, t, p, mass, o, n);
            } else {
                EquilibriumDerivatives d = Combustion.equilibriumDerivatives(sys, t, p, o, n);
                got = switch (f[4]) {
                    case "cp_r" -> d.cpR();
                    case "cv_r" -> d.cvR();
                    case "dlnv_dlnt" -> d.dlnvDlnt();
                    case "dlnv_dlnp" -> d.dlnvDlnp();
                    default -> d.gammaS();
                };
            }
            check(f[0] + " " + f[1] + " " + f[4], got, Double.parseDouble(f[6]), Double.parseDouble(f[9]) * Double.parseDouble(f[10]));
            rows++;
        }
        if (rows < 54) {
            throw new AssertionError("too few derivative rows: " + rows);
        }
    }

    private static void rejected(Runnable call) {
        try {
            call.run();
        } catch (CombustionException e) {
            return;
        }
        throw new AssertionError("invalid equilibrium input was accepted");
    }

    private static Thermo constant(double g) {
        return new Thermo(200, 6000, (q, t) -> switch (q) {
            case 0, 1 -> 0;
            case 2 -> -g;
            default -> g;
        });
    }

    private static void phases() throws Exception {
        for (boolean ions : new boolean[] {false, true}) {
            String file = ions ? "equilibrium_ions" : "equilibrium_condensed";
            int rows = 0;
            for (String line : Files.readAllLines(Path.of("tests/data/" + file + ".tsv"))) {
                if (line.startsWith("#") || line.startsWith("function\t")) continue;
                String[] f = line.split("\t");
                double p = Double.parseDouble(f[1]);
                double g = Double.parseDouble(f[2]);
                double bx = Double.parseDouble(f[ions ? 4 : 3]);
                double by = Double.parseDouble(f[4]);
                Thermo[] sp = ions
                    ? new Thermo[] {constant(0), constant(g), constant(Double.parseDouble(f[3]))}
                    : new Thermo[] {constant(0), constant(0), constant(g)};
                double[] formula = ions ? new double[] {1, 1, 0} : new double[] {1, 0, 1, 0, 1, 0};
                double[] totals = ions ? new double[] {bx} : new double[] {bx, by};
                SpeciesSystem sys = new SpeciesSystem(sp, formula, totals);
                double[] n = new double[3];
                Options o = new Options(Math.sqrt(Math.ulp(1.0)), 200);
                if (ions) Combustion.equilibriumIonsTp(sys, new double[] {0, 1, -1}, 2, 1000, p, o, n);
                else Combustion.equilibriumCondensedTp(sys, 2, 1000, p, o, n);
                check(file, n[0], Double.parseDouble(f[5]), Double.parseDouble(f[7]) * (ions ? bx : bx + by));
                check(file, n[2], Double.parseDouble(f[6]), Double.parseDouble(f[7]) * (ions ? Double.parseDouble(f[6]) : bx + by));
                check(file + " balance", n[1], ions ? n[2] : by, Double.parseDouble(f[7]) * (ions ? n[2] : bx + by));
                var sp32 = new Combustion.ThermoF32[3];
                for (int i = 0; i < sp32.length; i++) {
                    Thermo source = sp[i];
                    sp32[i] = new Combustion.ThermoF32(200, 6000, (q, t) -> (float) source.eval().eval(q, t));
                }
                float[] a32 = new float[formula.length];
                float[] b32 = new float[totals.length];
                for (int i = 0; i < formula.length; i++) a32[i] = (float) formula[i];
                for (int i = 0; i < totals.length; i++) b32[i] = (float) totals[i];
                var sys32 = new Combustion.SpeciesSystemF32(sp32, a32, b32);
                var o32 = new Combustion.OptionsF32((float) Math.sqrt(Math.ulp(1.0f)), 200);
                float[] n32 = new float[3];
                if (ions) Combustion.equilibriumIonsTp(sys32, new float[] {0, 1, -1}, 2, 1000, (float) p, o32, n32);
                else Combustion.equilibriumCondensedTp(sys32, 2, 1000, (float) p, o32, n32);
                check(file + " f32", n32[0], Double.parseDouble(f[5]), Double.parseDouble(f[8]) * (ions ? bx : bx + by));
                check(file + " f32", n32[2], Double.parseDouble(f[6]), Double.parseDouble(f[8]) * (ions ? Double.parseDouble(f[6]) : bx + by));
                check(file + " f32 balance", n32[1], ions ? n32[2] : by, Double.parseDouble(f[8]) * (ions ? n32[2] : bx + by));
                if (ions) {
                    rejected(() -> Combustion.equilibriumIonsTp(sys, new double[] {0, 1, -1}, 0, 1000, p, o, n));
                    rejected(() -> Combustion.equilibriumIonsTp(sys32, new float[] {0, 1, -1}, 0, 1000, (float) p, o32, n32));
                } else {
                    rejected(() -> Combustion.equilibriumCondensedTp(sys, 0, 1000, p, o, n));
                    rejected(() -> Combustion.equilibriumCondensedTp(sys32, 0, 1000, (float) p, o32, n32));
                }
                rows++;
            }
            if (rows == 0) throw new AssertionError("empty phase reference " + file);
        }
    }

    private static void invalid(Map<String, Species> all) {
        Map<String, String> in = Map.of("species", "X2,Y2,X2Y,XY,X,Y", "elements", "X,Y", "b", "2.0,1.0");
        SpeciesSystem sys = system(all, in);
        Options o = new Options(Math.sqrt(Math.ulp(1.0)), 200);
        boolean thrown = false;
        try {
            Combustion.equilibriumNewtonTp(sys, -1.0, 1.0, o, new double[6]);
        } catch (CombustionException e) {
            thrown = true;
        }
        if (!thrown) {
            throw new AssertionError("a negative temperature must raise CombustionException");
        }
        thrown = false;
        try {
            Combustion.equilibriumSoundSpeed(sys, 2500.0, 1.0, new double[0], o, new double[6]);
        } catch (CombustionException e) {
            thrown = true;
        }
        if (!thrown) {
            throw new AssertionError("an empty molar mass list must raise CombustionException");
        }
        rejected(() -> Combustion.equilibriumNewtonHp(sys, 0, 0, 1000, o, new double[6]));
        rejected(() -> Combustion.equilibriumNewtonSp(sys, 0, 0, 1000, o, new double[6]));
        rejected(() -> Combustion.equilibriumDerivatives(sys, 2500, 0, o, new double[6]));
        long len = Combustion.equilibriumCondensedWorkLen(2, 6) + Combustion.equilibriumIonsWorkLen(2, 6);
        if (len <= 0) {
            throw new AssertionError("work length must be positive");
        }
    }

    private static void examples() {
        Thermo gas = new Thermo(200, 6000, (q, t) -> switch (q) {
            case 0, 1 -> 3.5;
            case 2 -> 3.5 * Math.log(t);
            default -> 3.5 * (1 - Math.log(t));
        });
        SpeciesSystem sys = new SpeciesSystem(new Thermo[] {gas}, new double[] {1}, new double[] {1});
        Options o = new Options(Math.sqrt(Math.ulp(1.0)), 200);
        double[] n = new double[1];
        check("tp example", Combustion.equilibriumNewtonTp(sys, 1500, 1, o, n).t(), 1500, 1e-6);
        check("hp example", Combustion.equilibriumNewtonHp(sys, 5250, 1, 1000, o, n).t(), 1500, 1e-6);
        check("sp example", Combustion.equilibriumNewtonSp(sys, 3.5 * Math.log(1500), 1, 1000, o, n).t(), 1500, 1e-6);
        check("gamma example", Combustion.equilibriumDerivatives(sys, 1500, 1, o, n).gammaS(), 1.4, 1e-6);
        check("sound example", Combustion.equilibriumSoundSpeed(sys, 1500, 1, new double[] {.028}, o, n), 789.6738, .00005);
        check("Newton length", Combustion.equilibriumNewtonWorkLen(1, 1), 14, 0);
        check("derivative length", Combustion.equilibriumDerivativesWorkLen(1, 1), 14, 0);
        check("phase length", Combustion.equilibriumCondensedWorkLen(2, 3), 68, 0);
        check("ion length", Combustion.equilibriumIonsWorkLen(1, 3), 54, 0);
        SpeciesSystem phase = new SpeciesSystem(new Thermo[] {constant(0), constant(0), constant(-1)},
            new double[] {1, 0, 1, 0, 1, 0}, new double[] {2, 1});
        double[] amounts = new double[3];
        Combustion.equilibriumCondensedTp(phase, 2, 1000, 1, o, amounts);
        check("phase example", amounts[2], 1.418023, .0000005);
        SpeciesSystem ions = new SpeciesSystem(new Thermo[] {constant(0), constant(1), constant(0)},
            new double[] {1, 1, 0}, new double[] {2});
        Combustion.equilibriumIonsTp(ions, new double[] {0, 1, -1}, 2, 1000, 1, o, amounts);
        check("ion example", amounts[1], 1.037191, .0000005);
    }

    /**
     * Runs the replay.
     *
     * @param args unused
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        Map<String, Species> all = species();
        newton(all);
        derivatives(all);
        phases();
        examples();
        invalid(all);
        System.out.println("EquilibriumReplayTest ok: newton, derivatives, phases (f64/f32), invalid");
    }
}
