package combustion

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

func gammaReplay[T Float](t *testing.T) {
	num := func(c replayCase, k string) T { return T(replayNum(c.text(k))) }
	cases := []struct {
		name         string
		rows, errors int
		f            func(replayCase) (T, error)
	}{
		{"characteristic_velocity", 12, 2, func(c replayCase) (T, error) {
			return CharacteristicVelocity(num(c, "gamma"), num(c, "r_specific"), num(c, "t_c"))
		}},
		{"thrust_coefficient", 47, 2, func(c replayCase) (T, error) {
			return ThrustCoefficient(num(c, "gamma"), num(c, "pe_pc"), num(c, "pa_pc"), num(c, "area_ratio"))
		}},
		{"exhaust_velocity", 16, 1, func(c replayCase) (T, error) {
			return ExhaustVelocity(num(c, "gamma"), num(c, "r_specific"), num(c, "t_c"), num(c, "pe_pc"))
		}},
		{"area_ratio_from_mach", choose(is32[T](), 40, 41), 1, func(c replayCase) (T, error) { return AreaRatioFromMach(num(c, "gamma"), num(c, "mach")) }},
		{"pressure_ratio_from_mach", choose(is32[T](), 40, 41), 1, func(c replayCase) (T, error) { return PressureRatioFromMach(num(c, "gamma"), num(c, "mach")) }},
		{"mach_from_area_ratio", 56, 1, func(c replayCase) (T, error) {
			return MachFromAreaRatio(num(c, "gamma"), num(c, "area_ratio"), c.text("supersonic") == "true")
		}},
	}
	for _, tc := range cases {
		r := replay[T](t, tc.name, tc.f)
		failPart2(t, r.Rows != tc.rows || r.ErrorRows != tc.errors || r.XRows != 0, tc.name, r)
	}
}

func TestCharacteristicVelocityThrustCoefficientExhaustVelocityAreaRatioFromMachPressureRatioFromMachMachFromAreaRatioReplay(t *testing.T) {
	gammaReplay[float64](t)
	gammaReplay[float32](t)
}

func TestAreaRatioFromMachRoundTripsAndSonicLimit(t *testing.T) {
	for _, g := range []float64{1.2, 1.4} {
		for _, m := range []float64{0.3, 2, 5} {
			a := replayMust(AreaRatioFromMach(g, m))
			actual := replayMust(MachFromAreaRatio(g, a, m > 1))
			failPart2(t, math.Abs(actual-m) > 1e-12*m, g, m, actual)
		}
		failPart2(t, math.Abs(replayMust(AreaRatioFromMach(g, 1))-1) > 4*epsilon[float64](), g)
		for _, sup := range []bool{false, true} {
			failPart2(t, replayMust(MachFromAreaRatio(g, 1, sup)) != 1, g, sup)
		}
	}
}

func TestCharacteristicVelocityMatchedPressureAndNearUnityGamma(t *testing.T) {
	for _, g := range []float64{1.0001, 1.2, 1.4} {
		c := replayMust(CharacteristicVelocity(g, 287, 3000))
		failPart2(t, !isFinite(c), c)
		for _, p := range []float64{0.0001, 0.1, 0.999999, 1} {
			u := replayMust(ExhaustVelocity(g, 287, 3000, p))
			cf := replayMust(ThrustCoefficient(g, p, p, 10))
			failPart2(t, !isFinite(u) || !isFinite(cf) || math.Abs(cf-u/c) > 1e-14, g, p, u, cf)
		}
		for _, m := range []float64{0.3, 1, 2, 5} {
			a := replayMust(AreaRatioFromMach(g, m))
			p := replayMust(PressureRatioFromMach(g, m))
			inverse := replayMust(MachFromAreaRatio(g, a, m > 1))
			failPart2(t, !isFinite(a) || !isFinite(p) || !isFinite(inverse), g, m)
		}
	}
}

func gammaInvalid(t *testing.T, name string, _ float64, err error) {
	t.Helper()
	failPart2(t, !replayError("InvalidInput:"+name, err), name, err)
}

func TestCharacteristicVelocityInvalidDomainsAndArgumentOrder(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, -1} {
		v, e := CharacteristicVelocity(bad, bad, bad)
		gammaInvalid(t, "gamma", v, e)
		v, e = CharacteristicVelocity(1.4, bad, bad)
		gammaInvalid(t, "r_specific", v, e)
		v, e = CharacteristicVelocity(1.4, 287, bad)
		gammaInvalid(t, "t_c", v, e)
		v, e = ExhaustVelocity(1.4, 287, 3000, bad)
		gammaInvalid(t, "pe_pc", v, e)
		v, e = AreaRatioFromMach(1.4, bad)
		gammaInvalid(t, "mach", v, e)
		v, e = PressureRatioFromMach(1.4, bad)
		gammaInvalid(t, "mach", v, e)
		v, e = MachFromAreaRatio(1.4, bad, true)
		gammaInvalid(t, "area_ratio", v, e)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), -1} {
		v, e := ThrustCoefficient(1.4, 0.1, bad, 0.5)
		gammaInvalid(t, "pa_pc", v, e)
	}
	v, e := ThrustCoefficient(1.0, 2.0, -1.0, 0.5)
	gammaInvalid(t, "gamma", v, e)
	v, e = ThrustCoefficient(1.4, 2.0, -1.0, 0.5)
	gammaInvalid(t, "pe_pc", v, e)
}

func shockReplay[T Float](t *testing.T) {
	name := choose(is32[T](), "normalshock_f32.tsv", "normalshock.tsv")
	table := replayMust(fixture.Read("../tests/data/" + name))
	errors, xs := 0, 0
	for _, c := range table.Rows {
		g, input := T(replayNum(c[1])), T(replayNum(c[2]))
		var actual []T
		var err error
		if c[0] == "normal_shock" {
			var r [5]T
			r, err = NormalShock(g, input)
			actual = r[:]
		} else {
			var r T
			r, err = MachFromShockPressureRatio(g, input)
			actual = []T{r}
		}
		if c[3] != "-" {
			errors++
			failPart2(t, !replayError("InvalidInput:"+c[3], err), c, err)
			continue
		}
		if err != nil {
			t.Fatal(c, err)
		}
		oracle, scale := replayList[float64](c[4]), replayList[float64](c[5])
		x := strings.Split(c[6], ",")
		for i, y := range actual {
			bound := 32 * float64(epsilon[T]()) * scale[i]
			failPart2(t, !isFinite(y) || math.Abs(float64(y)-oracle[i]) > bound, c, y, bound)
			if x[i] != "-" {
				xs++
				failPart2(t, math.Abs(replayNum(x[i])-oracle[i]) > 1e-9*math.Abs(oracle[i]), c)
			}
		}
	}
	failPart2(t, len(table.Rows) != choose(is32[T](), 47, 48) || errors != 12 || xs < 139, name, errors, xs)
	t.Logf("%s: rows=%d error_rows=%d x_values=%d", name, len(table.Rows), errors, xs)
}

func shockProperties[T Float](t *testing.T) {
	eps := float64(epsilon[T]())
	for _, gamma := range []float64{1.05, 1.2, 1.4, 5.0 / 3.0} {
		g := T(gamma)
		failPart2(t, replayMust(NormalShock(g, 1)) != [5]T{1, 1, 1, 1, 1} || replayMust(MachFromShockPressureRatio(g, 1)) != 1, g)
		previous := T(1)
		for _, mach := range []float64{1 + eps, 1 + math.Ldexp(1, -20), 1.01, 1.1, 2, 5, 20, 1000} {
			r := replayMust(NormalShock(g, T(mach)))
			failPart2(t, r[0] >= 1 || r[4] > previous, g, mach, r)
			previous = r[4]
			failPart2(t, math.Abs(float64(r[3]-r[1]/r[2])) > 8*eps*float64(r[3]), r)
			failPart2(t, math.Abs(float64(replayMust(MachFromShockPressureRatio(g, r[1])))-mach) > 64*eps*mach, g, mach)
		}
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, 1} {
		_, e := NormalShock(T(bad), T(math.NaN()))
		failPart2(t, !replayError("InvalidInput:gamma", e), e)
		_, e = MachFromShockPressureRatio(T(bad), T(math.NaN()))
		failPart2(t, !replayError("InvalidInput:gamma", e), e)
	}
}

func TestNormalShockMachFromShockPressureRatioReplayAndProperties(t *testing.T) {
	shockReplay[float64](t)
	shockReplay[float32](t)
	shockProperties[float64](t)
	shockProperties[float32](t)
}
