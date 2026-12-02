package combustion

import (
	"math"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func shiftingReplay[T Float](t *testing.T) {
	r := replay[T](t, "rocket_shifting", func(c replayCase) (T, error) {
		sp, f := replaySpecies[T](strings.Split(c.text("species"), ","), strings.Split(c.text("elements"), ","))
		s := replayMust(NewSystem(sp, f, replayList[T](c.text("b"))))
		n, w := make([]T, s.Species()), make([]T, EquilibriumWorkLen(s.Elements(), s.Species()))
		num := func(k string) T { return T(replayNum(c.text(k))) }
		out, err := RocketShifting(s, replayList[T](c.text("molar_mass")), num("h_r"), num("pc_ratio"), num("pc_pe"), DefaultOptions[T](), n, w)
		return replayValue(err, func() T {
			return []T{out.TChamber, out.TThroat, out.PtPc, out.TExit, out.VelocityExit, out.AreaRatio, out.Cstar, out.Cf, out.IspVacuum}[slices.Index([]string{"t_chamber", "t_throat", "pt_pc", "t_exit", "velocity_exit", "area_ratio", "cstar", "cf", "isp_vacuum"}, c[4])]
		})
	})
	failPart2(t, r.Rows != choose(is32[T](), 20, 29) || r.ErrorRows != 2 || r.XRows != 0, r)
}

func TestRocketShiftingReplay(t *testing.T) { shiftingReplay[float64](t); shiftingReplay[float32](t) }

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"solve_dense": SolveDense[float64], "equilibrium_work_len": EquilibriumWorkLen, "equilibrium_tp": EquilibriumTp[float64], "equilibrium_hp": EquilibriumHp[float64], "equilibrium_sp": EquilibriumSp[float64],
		"mixture_cp_r": MixtureCpR[float64], "mixture_h_r": MixtureHR[float64], "mixture_s_r": MixtureSR[float64], "temperature_from_enthalpy": TemperatureFromEnthalpy[float64], "temperature_from_entropy": TemperatureFromEntropy[float64],
		"mixture_u_r": MixtureUR[float64], "flame_temperature_hp": FlameTemperatureHp[float64], "flame_temperature_uv": FlameTemperatureUv[float64], "explosion_pressure_ratio": ExplosionPressureRatio[float64], "flame_temperature_hp_loss": FlameTemperatureHpLoss[float64], "preheat_temperature_hp": PreheatTemperatureHp[float64], "cj_detonation": CjDetonation[float64],
		"element_totals": ElementTotals[float64], "stoichiometric_ratio": StoichiometricRatio[float64], "equivalence_ratio": EquivalenceRatio[float64], "reaction_h_r": ReactionHR[float64], "reaction_ln_kp": ReactionLnKp[float64], "reaction_s_r": ReactionSR[float64], "reaction_cp_r": ReactionCpR[float64], "reaction_ln_kc": ReactionLnKc[float64], "arrhenius_rate": ArrheniusRate[float64], "reverse_rate_constant": ReverseRateConstant[float64], "rate_of_progress": RateOfProgress[float64],
		"frozen_gamma": FrozenGamma[float64], "frozen_sound_speed": FrozenSoundSpeed[float64], "rocket_frozen": RocketFrozen[float64],
		"characteristic_velocity": CharacteristicVelocity[float64], "thrust_coefficient": ThrustCoefficient[float64], "exhaust_velocity": ExhaustVelocity[float64], "area_ratio_from_mach": AreaRatioFromMach[float64], "pressure_ratio_from_mach": PressureRatioFromMach[float64], "mach_from_area_ratio": MachFromAreaRatio[float64], "normal_shock": NormalShock[float64], "mach_from_shock_pressure_ratio": MachFromShockPressureRatio[float64], "rocket_shifting": RocketShifting[float64],
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	failPart2(t, len(ports) != 40, len(ports))
	for _, module := range []string{"equilibrium_hs", "equilibrium_tp", "flame", "linalg", "mixture", "reaction", "rocket_frozen", "rocket_gamma", "rocket_shifting"} {
		source := string(replayMust(os.ReadFile(filepath.Clean("../src/" + module + ".rs"))))
		source, _, _ = strings.Cut(source, "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			failPart2(t, ports[name] == nil, "missing Go function", name)
			delete(ports, name)
		}
	}
	failPart2(t, len(ports) != 0, "missing Rust functions", ports)
}

func TestRocketShiftingValidationOrderAndDomains(t *testing.T) {
	sp := portSpecies[float64]("X2")
	system := replayMust(NewSystem(sp, []float64{2}, []float64{2}))
	length := EquilibriumWorkLen(1, 1)
	work := make([]float64, length)
	options := DefaultOptions[float64]()
	bad := options
	bad.Tol = 0
	nan := math.NaN()
	check := func(name string, m []float64, h, pc, ratio float64, o Options[float64], n []float64, w int) {
		t.Helper()
		_, err := RocketShifting(system, m, h, pc, ratio, o, n, work[:w])
		failPart2(t, !replayError("InvalidInput:"+name, err), name, err)
	}
	for _, m := range [][]float64{nil, {0}, {-1}, {nan}, {math.Inf(1)}, {1, 1}} {
		check("molar_mass", m, nan, nan, nan, bad, nil, 0)
	}
	mass := []float64{0.028}
	check("h_r", mass, nan, nan, nan, bad, nil, 0)
	for _, pc := range []float64{0, -1, nan, math.Inf(1)} {
		check("pc_ratio", mass, 0, pc, nan, bad, nil, 0)
	}
	for _, ratio := range []float64{0, 1, nan, math.Inf(1)} {
		check("pc_pe", mass, 0, 1, ratio, bad, nil, 0)
	}
	check("tol", mass, 0, 1, 10, bad, nil, 0)
	bad = options
	bad.MaxIter = 0
	check("max_iter", mass, 0, 1, 10, bad, nil, 0)
	check("n", mass, 0, 1, 10, options, nil, 0)
	check("work", mass, 0, 1, 10, options, []float64{0}, length-1)
}

func TestRocketShiftingThroatConstraintAndUnsolvableChamber(t *testing.T) {
	sp := portSpecies[float64]("X2")
	system := replayMust(NewSystem(sp, []float64{2}, []float64{2}))
	n, work := make([]float64, 1), make([]float64, EquilibriumWorkLen(1, 1))
	h := replayMust(MixtureHR(sp, []float64{1}, 3000))
	_, err := RocketShifting(system, []float64{0.028}, h, 1, 1.01, DefaultOptions[float64](), n, work)
	failPart2(t, !replayError("InvalidInput:pc_pe", err), err)
	_, err = RocketShifting(system, []float64{0.028}, -1e20, 1, 10, DefaultOptions[float64](), n, work)
	failPart2(t, !replayError("NoSolution", err), err)
}

func TestRocketShiftingChamberAndIsentropicExit(t *testing.T) {
	sp, formula := replaySpecies[float64]([]string{"X2", "Y2", "X2Y", "XY", "X", "Y"}, []string{"X", "Y"})
	mass := make([]float64, len(sp))
	for j, name := range []string{"X2", "Y2", "X2Y", "XY", "X", "Y"} {
		mass[j] = replayNum(raw(name)[3])
	}
	b := []float64{2, 1}
	system := replayMust(NewSystem(sp, formula, b))
	h := replayMust(MixtureHR(sp, []float64{2, 1, 0, 0, 0, 0}, 298.15))
	options := DefaultOptions[float64]()
	n, work := make([]float64, len(sp)), make([]float64, EquilibriumWorkLen(2, len(sp)))
	chamber := replayMust(EquilibriumHp(system, h, 1, options, n, work))
	chamberN := slices.Clone(n)
	entropy := replayMust(MixtureSR(sp, n, chamber.T, 1))
	clear(n)
	r := replayMust(RocketShifting(system, mass, h, 1, 10, options, n, work))
	failPart2(t, math.Abs(r.TChamber/chamber.T-1) > 1e-12, r, chamber)
	frozen := replayMust(RocketFrozen(sp, chamberN, mass, chamber.T, 10))
	failPart2(t, r.VelocityExit <= frozen.VelocityExit || math.Abs(r.Cf/(r.VelocityExit/r.Cstar)-1) > 1e-14, r, frozen)
	changed := false
	for j, value := range n {
		changed = changed || math.Abs(value-chamberN[j]) > 1e-6
	}
	failPart2(t, !changed, n, chamberN)
	for i, target := range b {
		total := 0.0
		for j, value := range n {
			total += formula[i*len(sp)+j] * value
		}
		failPart2(t, math.Abs(total-target) > 1e-10, i, total, target)
	}
	exitEntropy := replayMust(MixtureSR(sp, n, r.TExit, 0.1))
	failPart2(t, math.Abs(exitEntropy-entropy) >= 1e-9, exitEntropy, entropy)
	exitN := slices.Clone(chamberN)
	exit := replayMust(EquilibriumSp(system, entropy, 0.1, options, exitN, work))
	failPart2(t, math.Abs(r.TExit/exit.T-1) >= 1e-10, r.TExit, exit.T)
	for j, value := range n {
		failPart2(t, math.Abs(value-exitN[j]) >= 1e-10, j, value, exitN[j])
	}
}
