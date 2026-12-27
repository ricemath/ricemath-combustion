import com.ricemath.combustion.kotlin.Combustion
import com.ricemath.combustion.kotlin.CombustionException
import com.ricemath.combustion.kotlin.ErrorKind
import com.ricemath.combustion.kotlin.Measured
import com.ricemath.combustion.kotlin.Options
import com.ricemath.combustion.kotlin.OptionsF32
import com.ricemath.combustion.kotlin.SpeciesSystem
import com.ricemath.combustion.kotlin.SpeciesSystemF32
import com.ricemath.combustion.kotlin.Thermo
import com.ricemath.combustion.kotlin.ThermoF32
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.ln
import kotlin.math.sqrt

private class Species(
    val coef: List<DoubleArray>,
    val t: DoubleArray,
    val formula: Map<String, Double>,
    val mass: Double,
)

private fun fail(text: String): Nothing = throw AssertionError(text)

private fun lines(file: String): List<String> =
    Files.readAllLines(Path.of(file)).filter { !it.startsWith("#") && it.isNotBlank() }

private fun list(s: String): DoubleArray = s.split(",").map { it.toDouble() }.toDoubleArray()

private fun inputs(s: String): Map<String, String> =
    s.split(";").associate { kv -> kv.substringBefore('=') to kv.substringAfter('=') }

private fun species(): Map<String, Species> {
    val out = LinkedHashMap<String, Species>()
    for (line in lines("tests/fixtures/species.tsv")) {
        val f = line.split("\t")
        if (f[0] == "name" || f[1] != "nasa7") continue
        val halves = f[5].split("|")
        val formula = f[2].split(",").associate { p -> p.substringBefore(':') to p.substringAfter(':').toDouble() }
        out[f[0]] = Species(listOf(list(halves[0]), list(halves[1])), list(f[4]), formula, f[3].toDouble())
    }
    return out
}

private fun nasa7(s: Species, quantity: Int, t: Double): Double {
    val a = s.coef[if (t < s.t[1]) 0 else 1]
    val cp = a[0] + t * (a[1] + t * (a[2] + t * (a[3] + t * a[4])))
    val h = a[0] + t * (a[1] / 2 + t * (a[2] / 3 + t * (a[3] / 4 + t * a[4] / 5))) + a[5] / t
    val sr = a[0] * ln(t) + t * (a[1] + t * (a[2] / 2 + t * (a[3] / 3 + t * a[4] / 4))) + a[6]
    return when (quantity) {
        0 -> cp
        1 -> h
        2 -> sr
        else -> h - sr
    }
}

private fun thermo(all: Map<String, Species>, names: String): Array<Thermo> =
    names.split(",").map { n ->
        val s = all.getValue(n)
        Thermo(s.t[0], s.t[2]) { q, t -> nasa7(s, q, t) }
    }.toTypedArray()

private fun system(all: Map<String, Species>, input: Map<String, String>): SpeciesSystem {
    val names = input.getValue("species").split(",")
    val elements = input.getValue("elements").split(",")
    val formula = DoubleArray(elements.size * names.size)
    for (s in names.indices) for (e in elements.indices) {
        formula[e * names.size + s] = all.getValue(names[s]).formula[elements[e]] ?: 0.0
    }
    return SpeciesSystem(thermo(all, input.getValue("species")), formula, list(input.getValue("b")))
}

private fun close(what: String, got: Double, want: Double, limit: Double) {
    if (!(abs(got - want) <= limit)) fail("$what: got $got want $want")
}

private val replayed = java.util.TreeMap<String, Int>()

private fun count(name: String) {
    replayed.merge(name, 1) { a, b -> a + b }
}

private fun plain(fn: String, i: Map<String, String>, index: String, all: Map<String, Species>): Double {
    fun d(k: String) = i.getValue(k).toDouble()
    return when (fn) {
        "area_ratio_from_mach" -> Combustion.areaRatioFromMach(d("gamma"), d("mach"))
        "pressure_ratio_from_mach" -> Combustion.pressureRatioFromMach(d("gamma"), d("mach"))
        "mach_from_area_ratio" -> Combustion.machFromAreaRatio(d("gamma"), d("area_ratio"), d("supersonic") != 0.0)
        "characteristic_velocity" -> Combustion.characteristicVelocity(d("gamma"), d("r_specific"), d("t_c"))
        "exhaust_velocity" -> Combustion.exhaustVelocity(d("gamma"), d("r_specific"), d("t_c"), d("pe_pc"))
        "thrust_coefficient" ->
            Combustion.thrustCoefficient(d("gamma"), d("pe_pc"), d("pa_pc"), d("area_ratio"))
        "equivalence_ratio" ->
            Combustion.equivalenceRatio(list(i.getValue("valence")), list(i.getValue("fuel")), list(i.getValue("oxidizer")), d("ratio"))
        "stoichiometric_ratio" ->
            Combustion.stoichiometricRatio(list(i.getValue("valence")), list(i.getValue("fuel")), list(i.getValue("oxidizer")))
        "equilibrium_work_len" ->
            Combustion.equilibriumWorkLen(d("n_elements").toLong(), d("n_species").toLong()).toDouble()
        "mixture_cp_r" -> Combustion.mixtureCpR(thermo(all, i.getValue("species")), list(i.getValue("n")), d("t"))
        "mixture_h_r" -> Combustion.mixtureHR(thermo(all, i.getValue("species")), list(i.getValue("n")), d("t"))
        "mixture_u_r" -> Combustion.mixtureUR(thermo(all, i.getValue("species")), list(i.getValue("n")), d("t"))
        "mixture_s_r" ->
            Combustion.mixtureSR(thermo(all, i.getValue("species")), list(i.getValue("n")), d("t"), d("p_ratio"))
        "frozen_gamma" -> Combustion.frozenGamma(thermo(all, i.getValue("species")), list(i.getValue("n")), d("t"))
        "solve_dense" -> {
            val b = list(i.getValue("b"))
            Combustion.solveDense(list(i.getValue("a")), b)
            b[index.substring(2).toInt()]
        }
        "element_totals" -> {
            val elements = i.getValue("elements").split(",")
            val names = i.getValue("species").split(",")
            val formula = DoubleArray(elements.size * names.size)
            for (e in elements.indices) for (s in names.indices) {
                formula[e * names.size + s] = all.getValue(names[s]).formula[elements[e]] ?: 0.0
            }
            val b = DoubleArray(elements.size)
            Combustion.elementTotals(formula, list(i.getValue("n")), b)
            val e = elements.indexOf(index.removePrefix("b:"))
            if (e < 0) fail("index $index")
            b[e]
        }
        else -> Double.NaN
    }
}

private fun casesReplay(all: Map<String, Species>) {
    val eps = Math.ulp(1.0)
    for (line in lines("tests/fixtures/cases.tsv")) {
        val f = line.split("\t")
        if (f[0] == "function" || f[2] != "-" || f[5] != "-") continue
        val got = plain(f[0], inputs(f[3]), f[4], all)
        if (got.isNaN()) continue
        val unit = if (f[8] == "eps") eps else 1.0
        close("${f[0]} ${f[1]} ${f[3]}", got, f[6].toDouble(), f[10].toDouble() * unit * f[9].toDouble())
        count(f[0])
    }
}

private fun shocks() {
    for (single in listOf(false, true)) {
        val eps = if (single) Math.ulp(1.0f).toDouble() else Math.ulp(1.0)
        val suffix = if (single) "_f32" else ""
        for (line in lines("tests/data/reflected_shock$suffix.tsv")) {
            val c = line.split("\t")
            if (c[0] == "name" || c[0] == "function" || c[0] == "case") continue
            val g = c[1].toDouble()
            val m = c[2].toDouble()
            val v = if (single) {
                val r = Combustion.reflectedShock(g.toFloat(), m.toFloat())
                doubleArrayOf(r.mach.toDouble(), r.pRatio.toDouble(), r.rhoRatio.toDouble(), r.tRatio.toDouble())
            } else {
                val r = Combustion.reflectedShock(g, m)
                doubleArrayOf(r.mach, r.pRatio, r.rhoRatio, r.tRatio)
            }
            val oracle = list(c[3])
            val scale = list(c[4])
            for (k in v.indices) {
                if (abs(v[k] - oracle[k]) > 32 * eps * scale[k]) fail("reflected shock $line")
            }
            count(if (single) "reflected_shock_f32" else "reflected_shock")
        }
    }
}

private fun options() = Options(sqrt(Math.ulp(1.0)), 200)

private fun newton(all: Map<String, Species>) {
    val o = options()
    for (line in lines("tests/data/equilibrium_newton.tsv")) {
        val f = line.split("\t")
        if (f[0] == "function") continue
        val i = inputs(f[3])
        val sys = system(all, i)
        val p = i.getValue("p_ratio").toDouble()
        val n = DoubleArray(sys.thermo().size)
        val r = when (f[0]) {
            "equilibrium_newton_tp" -> Combustion.equilibriumNewtonTp(sys, i.getValue("t").toDouble(), p, o, n)
            "equilibrium_newton_hp" ->
                Combustion.equilibriumNewtonHp(sys, i.getValue("h_r").toDouble(), p, i.getValue("t_start").toDouble(), o, n)
            else -> Combustion.equilibriumNewtonSp(sys, i.getValue("s_r").toDouble(), p, i.getValue("t_start").toDouble(), o, n)
        }
        val got = when (f[4]) {
            "t" -> r.t
            "n_total" -> r.nTotal
            else -> n[i.getValue("species").split(",").indexOf(f[4].substring(2))]
        }
        close("${f[0]} ${f[1]} ${f[4]}", got, f[6].toDouble(), f[9].toDouble() * f[10].toDouble())
        count(f[0])
    }
}

private fun derivatives(all: Map<String, Species>) {
    val o = options()
    for (line in lines("tests/data/equilibrium_derivatives.tsv")) {
        val f = line.split("\t")
        if (f[0] == "function") continue
        val i = inputs(f[3])
        val sys = system(all, i)
        val t = i.getValue("t").toDouble()
        val p = i.getValue("p_ratio").toDouble()
        val n = DoubleArray(sys.thermo().size)
        val got = if (f[4] == "sound_speed") {
            val mass = i.getValue("species").split(",").map { all.getValue(it).mass }.toDoubleArray()
            Combustion.equilibriumSoundSpeed(sys, t, p, mass, o, n)
        } else {
            val d = Combustion.equilibriumDerivatives(sys, t, p, o, n)
            when (f[4]) {
                "cp_r" -> d.cpR
                "cv_r" -> d.cvR
                "dlnv_dlnt" -> d.dlnvDlnt
                "dlnv_dlnp" -> d.dlnvDlnp
                else -> d.gammaS
            }
        }
        close("${f[0]} ${f[1]} ${f[4]}", got, f[6].toDouble(), f[9].toDouble() * f[10].toDouble())
        count(f[0])
    }
}

private fun constant(g: Double) = Thermo(200.0, 6000.0) { q, _ ->
    when (q) {
        0, 1 -> 0.0
        2 -> -g
        else -> g
    }
}

private fun rejected(call: () -> Unit) {
    try {
        call()
    } catch (_: CombustionException) {
        return
    }
    fail("invalid equilibrium input was accepted")
}

private fun phases() {
    for (ions in listOf(false, true)) {
        val file = if (ions) "equilibrium_ions" else "equilibrium_condensed"
        for (line in lines("tests/data/$file.tsv")) {
            val f = line.split("\t")
            if (f[0] == "function") continue
            val p = f[1].toDouble()
            val g = f[2].toDouble()
            val bx = f[if (ions) 4 else 3].toDouble()
            val by = f[4].toDouble()
            val sp = if (ions) arrayOf(constant(0.0), constant(g), constant(f[3].toDouble()))
            else arrayOf(constant(0.0), constant(0.0), constant(g))
            val formula = if (ions) doubleArrayOf(1.0, 1.0, 0.0) else doubleArrayOf(1.0, 0.0, 1.0, 0.0, 1.0, 0.0)
            val totals = if (ions) doubleArrayOf(bx) else doubleArrayOf(bx, by)
            val sys = SpeciesSystem(sp, formula, totals)
            val n = DoubleArray(3)
            val o = options()
            if (ions) Combustion.equilibriumIonsTp(sys, doubleArrayOf(0.0, 1.0, -1.0), 2L, 1000.0, p, o, n)
            else Combustion.equilibriumCondensedTp(sys, 2L, 1000.0, p, o, n)
            val tol = f[7].toDouble()
            close(file, n[0], f[5].toDouble(), tol * (if (ions) bx else bx + by))
            close(file, n[2], f[6].toDouble(), tol * (if (ions) f[6].toDouble() else bx + by))
            close("$file balance", n[1], if (ions) n[2] else by, tol * (if (ions) n[2] else bx + by))
            val sp32 = Array(3) { k -> ThermoF32(200f, 6000f) { q, t -> sp[k].eval().eval(q, t.toDouble()).toFloat() } }
            val sys32 = SpeciesSystemF32(sp32, FloatArray(formula.size) { formula[it].toFloat() }, FloatArray(totals.size) { totals[it].toFloat() })
            val o32 = OptionsF32(sqrt(Math.ulp(1.0f)), 200)
            val n32 = FloatArray(3)
            if (ions) Combustion.equilibriumIonsTp(sys32, floatArrayOf(0f, 1f, -1f), 2L, 1000f, p.toFloat(), o32, n32)
            else Combustion.equilibriumCondensedTp(sys32, 2L, 1000f, p.toFloat(), o32, n32)
            val tol32 = f[8].toDouble()
            close("$file f32", n32[0].toDouble(), f[5].toDouble(), tol32 * (if (ions) bx else bx + by))
            close("$file f32", n32[2].toDouble(), f[6].toDouble(), tol32 * (if (ions) f[6].toDouble() else bx + by))
            rejected {
                if (ions) Combustion.equilibriumIonsTp(sys, doubleArrayOf(0.0, 1.0, -1.0), 0L, 1000.0, p, o, n)
                else Combustion.equilibriumCondensedTp(sys, 0L, 1000.0, p, o, n)
            }
            count(if (ions) "equilibrium_ions_tp" else "equilibrium_condensed_tp")
        }
    }
}

private fun kotlinNames(): Set<String> =
    Combustion::class.java.declaredMethods.map { it.name }.toSet()

private fun replay() {
    val all = species()
    casesReplay(all)
    shocks()
    newton(all)
    derivatives(all)
    phases()
    println("replayed $replayed")
    if (replayed.size < 14) fail("too few functions replayed: ${replayed.size}")
    val camel = { s: String -> s.split("_").mapIndexed { k, w -> if (k == 0) w else w.replaceFirstChar { c -> c.uppercase() } }.joinToString("") }
    val done = replayed.keys.map { camel(it.removeSuffix("_f32")) }.toSet()
    val none = kotlinNames().filter { it !in done && it != "version" && !it.contains('$') }.sorted()
    println("no replay data in the Kotlin test (the Java test replays or checks them; no failure): $none")
}

private fun camel(snake: String): String {
    val sb = StringBuilder()
    var up = false
    for (ch in snake) {
        if (ch == '_') up = true else { sb.append(if (up) ch.uppercaseChar() else ch); up = false }
    }
    return sb.toString()
}

private fun covered(c: String, methods: List<java.lang.reflect.Method>): Boolean {
    val has = { name: String, with: (java.lang.reflect.Method) -> Boolean -> methods.any { it.name == name && with(it) } }
    val measured = { m: java.lang.reflect.Method -> m.parameterTypes.any { it == Measured::class.java } }
    val single = { m: java.lang.reflect.Method -> m.parameterTypes.any { it == Float::class.javaPrimitiveType || it == FloatArray::class.java || it.simpleName.endsWith("F32") } }
    return when {
        c.endsWith("_f32_u") -> has(camel(c.removeSuffix("_f32_u")) + "F32U") { true }
        c.endsWith("_f32_propagate") -> has(camel(c.removeSuffix("_f32_propagate")) + "F32Propagate") { true }
        c.endsWith("_u") -> has(camel(c.removeSuffix("_u"))) { measured(it) }
        c.endsWith("_propagate") -> has(camel(c)) { true }
        c.endsWith("_f32") -> has(camel(c.removeSuffix("_f32"))) { single(it) } || has(camel(c)) { true }
        else -> has(camel(c)) { !measured(it) }
    }
}

private fun coverage() {
    val names = ArrayList<String>()
    val pattern = Regex("(?:int32_t|const char \\*) (rm_combustion_\\w+)\\(")
    for (h in listOf("capi/include/ricemath_combustion.h", "capi/include/ricemath_combustion_uncertain.h")) {
        pattern.findAll(Files.readString(Path.of(h))).forEach { names.add(it.groupValues[1]) }
    }
    if (names.isEmpty()) fail("the header parse found no function")
    val reasons = lines("kotlin/not-in-this-package.tsv").associate { it.substringBefore('\t') to it.substringAfter('\t') }
    val methods = Combustion::class.java.declaredMethods.toList()
    val missing = names.filter { n -> !covered(n.removePrefix("rm_combustion_"), methods) && reasons[n].isNullOrBlank() }
    if (missing.isNotEmpty()) fail("no Kotlin call and no line in kotlin/not-in-this-package.tsv for $missing")
    val stale = reasons.keys.filter { it !in names }
    if (stale.isNotEmpty()) fail("kotlin/not-in-this-package.tsv names no function of the headers: $stale")
    println("coverage ok: ${names.size} header functions, ${reasons.size} with a reason")
}

private fun expectKind(kind: ErrorKind, call: () -> Unit) {
    try {
        call()
    } catch (e: CombustionException) {
        if (e.kind() != kind) fail("kind ${e.kind()} want $kind")
        return
    }
    fail("no exception, want $kind")
}

private fun errors() {
    try {
        Combustion.areaRatioFromMach(0.5, 2.0)
        fail("a bad gamma was accepted")
    } catch (e: CombustionException) {
        if (e.kind() != ErrorKind.INVALID_INPUT || e.field() != "gamma" || e.argument() != 1) fail("bad error detail: $e")
    }
    expectKind(ErrorKind.BAD_STD_DEV) { Measured(1.0, -1.0) }
    val u = Combustion.areaRatioFromMach(Measured(1.4, 0.01), Measured.exact(2.0))
    if (!(u.value() > 1.0 && u.stdDev() > 0.0)) fail("uncertain call gave no spread")
    val bad = Thermo(100.0, 6000.0) { _, _ -> throw IllegalStateException("callback failure") }
    try {
        Combustion.mixtureCpR(arrayOf(bad), doubleArrayOf(1.0), 300.0)
        fail("callback error lost")
    } catch (_: IllegalStateException) {
        // The failure of the callback returns through the wrapper.
    }
    println("errors ok")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    if (text.contains("package: in preparation")) fail("the page still says: in preparation")
    for (name in kotlinNames().filter { it != "INSTANCE" && !it.startsWith("get") && !it.contains('$') }) {
        if (!text.contains("`$name`")) fail("the page has no table line for $name")
    }
    for (head in listOf("## Install", "## Quick start", "## Errors", "## Release notes")) {
        if (!text.contains(head)) fail("the page has no $head")
    }
    println("page ok")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> fail("test name: coverage, replay, errors or page")
    }
}
