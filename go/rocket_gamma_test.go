package combustion

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

func gammaRow[T Float](c replayCase) (T, error) {
	num := func(k string) T { return T(replayNum(c.text(k))) }
	g := num("gamma")
	return map[string]func() (T, error){
		"characteristic_velocity":  func() (T, error) { return CharacteristicVelocity(g, num("r_specific"), num("t_c")) },
		"thrust_coefficient":       func() (T, error) { return ThrustCoefficient(g, num("pe_pc"), num("pa_pc"), num("area_ratio")) },
		"exhaust_velocity":         func() (T, error) { return ExhaustVelocity(g, num("r_specific"), num("t_c"), num("pe_pc")) },
		"mach_from_area_ratio":     func() (T, error) { return MachFromAreaRatio(g, num("area_ratio"), c.text("supersonic") == "1") },
		"area_ratio_from_mach":     func() (T, error) { return AreaRatioFromMach(g, num("mach")) },
		"pressure_ratio_from_mach": func() (T, error) { return PressureRatioFromMach(g, num("mach")) },
	}[c[0]]()
}

func gammaReplay[T Float](t *testing.T) {
	for name, counts := range map[string][2]int{
		"characteristic_velocity": {12, 2}, "thrust_coefficient": {47, 2}, "exhaust_velocity": {16, 1},
		"area_ratio_from_mach": {choose(is32[T](), 40, 41), 1}, "pressure_ratio_from_mach": {choose(is32[T](), 40, 41), 1}, "mach_from_area_ratio": {56, 1},
	} {
		r := replay[T](t, name, gammaRow[T])
		failPart2(t, r.Rows != counts[0] || r.ErrorRows != counts[1] || r.XRows != 0, name, r)
	}
}

func TestCharacteristicVelocityThrustCoefficientExhaustVelocityAreaRatioFromMachPressureRatioFromMachMachFromAreaRatioReplay(t *testing.T) {
	gammaReplay[float64](t)
	gammaReplay[float32](t)
}

func TestCharacteristicVelocityInvalidDomainsAndArgumentOrder(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, -1} {
		for _, tc := range []struct {
			name string
			call func() (float64, error)
		}{
			{"gamma", func() (float64, error) { return CharacteristicVelocity(bad, bad, bad) }},
			{"r_specific", func() (float64, error) { return CharacteristicVelocity(1.4, bad, bad) }},
			{"t_c", func() (float64, error) { return CharacteristicVelocity(1.4, 287, bad) }},
			{"pe_pc", func() (float64, error) { return ExhaustVelocity(1.4, 287, 3000, bad) }},
			{"mach", func() (float64, error) { return AreaRatioFromMach(1.4, bad) }},
			{"mach", func() (float64, error) { return PressureRatioFromMach(1.4, bad) }},
			{"area_ratio", func() (float64, error) { return MachFromAreaRatio(1.4, bad, true) }},
		} {
			_, err := tc.call()
			failPart2(t, !replayError("InvalidInput:"+tc.name, err), tc.name, err)
		}
	}
	for _, tc := range []struct {
		g, p, a float64
		name    string
	}{
		{1, 2, -1, "gamma"}, {1.4, 2, -1, "pe_pc"}, {1.4, 0.1, math.NaN(), "pa_pc"}, {1.4, 0.1, math.Inf(1), "pa_pc"}, {1.4, 0.1, -1, "pa_pc"},
	} {
		_, err := ThrustCoefficient(tc.g, tc.p, tc.a, 0.5)
		failPart2(t, !replayError("InvalidInput:"+tc.name, err), tc, err)
	}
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

func TestNormalShockMachFromShockPressureRatioReplay(t *testing.T) {
	shockReplay[float64](t)
	shockReplay[float32](t)
}

func TestAreaRatioFromMachRoundTripsAndSonicLimit(t *testing.T) {
	for _, gamma := range []float64{1.2, 1.4} {
		for _, mach := range []float64{0.3, 2, 5} {
			area := replayMust(AreaRatioFromMach(gamma, mach))
			actual := replayMust(MachFromAreaRatio(gamma, area, mach > 1))
			failPart2(t, math.Abs(actual-mach) > 1e-12*mach, gamma, mach, actual)
		}
		sonic := replayMust(AreaRatioFromMach(gamma, 1))
		failPart2(t, math.Abs(sonic-1) > 4*float64(epsilon[float64]()), gamma, sonic)
		for _, supersonic := range []bool{false, true} {
			failPart2(t, replayMust(MachFromAreaRatio(gamma, 1, supersonic)) != 1, gamma, supersonic)
		}
	}
}

func TestCharacteristicVelocityMatchedPressureAndNearUnityGamma(t *testing.T) {
	for _, gamma := range []float64{1.0001, 1.2, 1.4} {
		cstar := replayMust(CharacteristicVelocity(gamma, 287, 3000))
		failPart2(t, !isFinite(cstar), gamma, cstar)
		for _, pressure := range []float64{0.0001, 0.1, 0.999999, 1} {
			velocity := replayMust(ExhaustVelocity(gamma, 287, 3000, pressure))
			cf := replayMust(ThrustCoefficient(gamma, pressure, pressure, 10))
			failPart2(t, !isFinite(velocity) || !isFinite(cf) || math.Abs(cf-velocity/cstar) > 1e-14, gamma, pressure, velocity, cf)
		}
		for _, mach := range []float64{0.3, 1, 2, 5} {
			area := replayMust(AreaRatioFromMach(gamma, mach))
			pressure := replayMust(PressureRatioFromMach(gamma, mach))
			inverse := replayMust(MachFromAreaRatio(gamma, area, mach > 1))
			failPart2(t, !isFinite(area) || !isFinite(pressure) || !isFinite(inverse), gamma, mach)
		}
	}
}

func shockProperties[T Float](t *testing.T) {
	eps := float64(epsilon[T]())
	for _, gamma := range []float64{1.05, 1.2, 1.4, 5.0 / 3} {
		g := T(gamma)
		sonic := replayMust(NormalShock(g, 1))
		failPart2(t, sonic != [5]T{1, 1, 1, 1, 1} || replayMust(MachFromShockPressureRatio(g, 1)) != 1, gamma, sonic)
		previous := T(1)
		for _, mach := range []float64{1 + eps, 1 + math.Ldexp(1, -20), 1.01, 1.1, 2, 5, 20, 1000} {
			r := replayMust(NormalShock(g, T(mach)))
			failPart2(t, r[0] >= 1 || r[4] > previous, gamma, mach, r)
			previous = r[4]
			failPart2(t, math.Abs(float64(r[3])-float64(r[1]/r[2])) > 8*eps*float64(r[3]), gamma, mach, r)
			inverse := replayMust(MachFromShockPressureRatio(g, r[1]))
			failPart2(t, math.Abs(float64(inverse)-mach) > 64*eps*mach, gamma, mach, inverse)
		}
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, 1} {
		_, shockErr := NormalShock(T(bad), T(math.NaN()))
		_, inverseErr := MachFromShockPressureRatio(T(bad), T(math.NaN()))
		failPart2(t, !replayError("InvalidInput:gamma", shockErr) || !replayError("InvalidInput:gamma", inverseErr), bad, shockErr, inverseErr)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, 0, 0.5} {
		_, shockErr := NormalShock(T(1.4), T(bad))
		_, inverseErr := MachFromShockPressureRatio(T(1.4), T(bad))
		failPart2(t, !replayError("InvalidInput:mach", shockErr) || !replayError("InvalidInput:p2_p1", inverseErr), bad, shockErr, inverseErr)
	}
}

func TestNormalShockMachFromShockPressureRatioProperties(t *testing.T) {
	shockProperties[float64](t)
	shockProperties[float32](t)
}
