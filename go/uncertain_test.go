package combustion

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func parseFloats(t *testing.T, s string) []float64 {
	t.Helper()
	out := make([]float64, 0, 4)
	for _, f := range strings.Split(s, ",") {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func zeros(n int) []float64 { return make([]float64, n) }

func outputs1(p Propagated[float64], err error) ([]Propagated[float64], error) {
	return []Propagated[float64]{p}, err
}

func outputsN[A ~[4]Propagated[float64]](a A, err error) ([]Propagated[float64], error) {
	return a[:], err
}

// replayUncertain runs the Propagate function by name with exact inputs.
func replayUncertain(name, flag string, x []float64) ([]Propagated[float64], error) {
	z := zeros(len(x))
	switch name {
	case "arrhenius_rate":
		return outputs1(ArrheniusRatePropagate(x, z, nil))
	case "reverse_rate_constant":
		return outputs1(ReverseRateConstantPropagate(x, z, nil))
	case "falloff_rate_lindemann":
		return outputs1(FalloffRateLindemannPropagate(x, z, nil))
	case "cj_detonation":
		return outputsN(CjDetonationPropagate(x, z, nil))
	case "characteristic_velocity":
		return outputs1(CharacteristicVelocityPropagate(x, z, nil))
	case "thrust_coefficient":
		return outputs1(ThrustCoefficientPropagate(x, z, nil))
	case "exhaust_velocity":
		return outputs1(ExhaustVelocityPropagate(x, z, nil))
	case "area_ratio_from_mach":
		return outputs1(AreaRatioFromMachPropagate(x, z, nil))
	case "pressure_ratio_from_mach":
		return outputs1(PressureRatioFromMachPropagate(x, z, nil))
	case "mach_from_area_ratio":
		return outputs1(MachFromAreaRatioPropagate(x, z, flag == "supersonic", nil))
	case "normal_shock":
		a, err := NormalShockPropagate(x, z, nil)
		return a[:], err
	case "mach_from_shock_pressure_ratio":
		return outputs1(MachFromShockPressureRatioPropagate(x, z, nil))
	}
	return nil, errors.New("unknown function " + name)
}

func TestUncertainReferenceTableCopiesAreEqual(t *testing.T) {
	// Given the table of tests/data and its copy in go/testdata, when both are read, then they are equal.
	a, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("repository table not present: the module works alone")
	}
	b, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(a, b) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

func TestUncertainReferenceTable(t *testing.T) {
	// Given the reference table, when each row is replayed, then value and gradient agree at 1e-9.
	text, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(strings.TrimSpace(string(text)), "\n") {
		f := strings.Split(line, "\t")
		if len(f) != 7 {
			t.Fatalf("bad row %q", line)
		}
		if f[0] == "reflected_shock" {
			continue // the Go module has no plain ReflectedShock, so it has no uncertain form
		}
		outs, err := replayUncertain(f[0], f[2], parseFloats(t, f[3]))
		if err != nil {
			t.Fatalf("%s: %v", f[0], err)
		}
		idx, idxErr := strconv.Atoi(f[4])
		must(t, idxErr)
		wantV, wantG := parseFloats(t, f[5])[0], parseFloats(t, f[6])
		got := outs[idx]
		if math.Abs(got.Output.Value-wantV) > 1e-9*math.Abs(wantV) {
			t.Errorf("%s value %v want %v", f[0], got.Output.Value, wantV)
		}
		scale := 0.0
		for _, w := range wantG {
			scale = math.Max(scale, math.Abs(w))
		}
		for i, w := range wantG {
			if math.Abs(got.Gradient[i]-w) > 1e-9*math.Max(math.Abs(w), 1e-3*scale) {
				t.Errorf("%s %s: gradient %d %v want %v", f[0], f[4], i, got.Gradient[i], w)
			}
		}
		rows++
	}
	if rows < 40 {
		t.Fatalf("only %d rows", rows)
	}
}

func TestUncertainValueBitsAndExactInputs(t *testing.T) {
	// Given a test point, when the U function runs, then value bits equal the plain result; exact inputs give std_dev 0.
	e := Exact[float64]
	m := func(v, s float64) Measured[float64] { r, err := NewMeasured(v, s); must(t, err); return r }
	plain, err := ArrheniusRate(1e10, 0.5, 8000.0, 1000.0)
	must(t, err)
	u, err := ArrheniusRateU(e(1e10), e(0.5), e(8000.0), e(1000.0))
	must(t, err)
	if math.Float64bits(u.Value) != math.Float64bits(plain) || u.StdDev != 0 || u.Warning != nil {
		t.Fatalf("exact: %v", u)
	}
	u, err = ArrheniusRateU(m(1e10, 1e9), e(0.5), e(8000.0), m(1000.0, 5))
	must(t, err)
	if math.Float64bits(u.Value) != math.Float64bits(plain) || u.StdDev <= 0 {
		t.Fatalf("uncertain: %v", u)
	}
	ns, err := NormalShockU(m(1.4, 0.01), m(2.0, 0.05))
	must(t, err)
	want, wantErr := NormalShock(1.4, 2.0)
	must(t, wantErr)
	for i, o := range []Uncertain[float64]{ns.MachDownstream, ns.PressureRatio, ns.DensityRatio, ns.TemperatureRatio, ns.StagnationPressureRatio} {
		if o.Err != nil || math.Float64bits(o.Value) != math.Float64bits(want[i]) {
			t.Fatalf("normal shock %d: %v", i, o)
		}
	}
	f32, err := CharacteristicVelocityU(Measured[float32]{1.2, 0.01}, Exact(float32(300)), Exact(float32(3500)))
	must(t, err)
	plain32, plain32Err := CharacteristicVelocity(float32(1.2), 300, 3500)
	must(t, plain32Err)
	if math.Float32bits(f32.Value) != math.Float32bits(plain32) || f32.StdDev <= 0 {
		t.Fatalf("float32: %v", f32)
	}
	if k0, err := FalloffRateLindemannU(e(1e3), e(1e9), e(0)); err != nil || k0.Value != 0 {
		t.Fatalf("m = 0: %v %v", k0, err)
	}
}

func must(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestUncertainNearLimitNamesTheInput(t *testing.T) {
	// Given a point within 2 standard deviations of a limit, when the U function runs, then err is nil and Warning names the input.
	u, err := ArrheniusRateU(Exact(1e10), Exact(0.5), Exact(8000.0), Measured[float64]{1000, 600})
	must(t, err)
	if u.Warning == nil || u.Warning.Input != "t" || !strings.Contains(u.String(), "(warning: near_limit: t)") {
		t.Fatalf("no warning: %v", u)
	}
	p, err := ThrustCoefficientU(Exact(1.2), Measured[float64]{0.99, 0.01}, Exact(0.01), Exact(10.0))
	must(t, err)
	if p.Warning == nil || p.Warning.Input != "pe_pc" {
		t.Fatalf("no warning: %v", p)
	}
	// A nominal value outside the range is an error, as in the plain call.
	_, err = MachFromShockPressureRatioU(Exact(1.4), Measured[float64]{0.9, 0.01})
	var in *InvalidInputError
	if !errors.As(err, &in) {
		t.Fatalf("want InvalidInputError, got %v", err)
	}
}

func TestUncertainUnavailableOutputs(t *testing.T) {
	// Given an infinite slope for an input with std_dev above 0, then that output is unavailable
	// (NaN and Err), other outputs are normal, and a one-output function gives an error.
	c, err := CjDetonationU(Exact(1.4), Measured[float64]{0, 0.1})
	must(t, err)
	var un *UnavailableError
	if !errors.As(c.Mach.Err, &un) || !strings.Contains(un.Reason, "q_rt") || !math.IsNaN(c.Mach.Value) {
		t.Fatalf("mach: %v", c.Mach)
	}
	if !errors.Is(c.Mach.Err, ErrUnavailable) {
		t.Fatal("errors.Is")
	}
	exact, err := CjDetonationU(Exact(1.4), Exact(0.0))
	must(t, err)
	if exact.Mach.Err != nil || exact.Mach.StdDev != 0 {
		t.Fatalf("exact: %v", exact.Mach)
	}
	_, err = ThrustCoefficientU(Exact(1.2), Measured[float64]{1, 0.01}, Exact(0.0), Exact(10.0))
	if !errors.As(err, &un) || !strings.Contains(un.Reason, "pe_pc") {
		t.Fatalf("thrust: %v", err)
	}
	_, err = MachFromAreaRatioU(Exact(1.2), Measured[float64]{1, 0.01}, true)
	if !errors.As(err, &un) || !strings.Contains(un.Reason, "area_ratio") {
		t.Fatalf("mach: %v", err)
	}
	// Propagate promises the full gradient: unavailable also for exact inputs.
	a, err := CjDetonationPropagate([]float64{1.4, 0}, zeros(2), nil)
	must(t, err)
	if a[0].Output.Err == nil || a[0].Gradient != nil {
		t.Fatal("mach should be unavailable")
	}
	if _, err = MachFromAreaRatioPropagate([]float64{1.2, 1}, zeros(2), true, nil); err == nil {
		t.Fatal("want error")
	}
}

func TestUncertainBadStdDevAndCorrelation(t *testing.T) {
	// Given a bad std_dev or a bad matrix, then an error that errors.As reads.
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var b *BadStdDevError
		if !errors.As(err, &b) {
			t.Fatalf("std_dev %v: %v", s, err)
		}
	}
	_, err := ArrheniusRatePropagate([]float64{1e10, 0.5, 8000, 1000}, []float64{0, 0, 0, -1}, nil)
	var b *BadStdDevError
	if !errors.As(err, &b) || b.Input != "t" || !strings.Contains(err.Error(), "`t`") {
		t.Fatalf("got %v", err)
	}
	x, s := []float64{1.4, 2}, []float64{0.1, 0.1}
	for _, m := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{1, 0.5}, {0.5, 0.9}}, {{1, 1.1}, {1.1, 1}}} {
		_, err := NormalShockPropagate(x, s, m)
		var c *BadCorrelationError
		if !errors.As(err, &c) {
			t.Fatalf("matrix %v: %v", m, err)
		}
	}
	m3 := [][]float64{{1, 0.9, -0.9}, {0.9, 1, 0.9}, {-0.9, 0.9, 1}}
	if _, err := FalloffRateLindemannPropagate([]float64{1e3, 1e9, 40}, []float64{1, 1, 1}, m3); !errors.Is(err, ErrBadCorrelation) {
		t.Fatalf("m3: %v", err)
	}
	if _, err := NormalShockPropagate(x, s, [][]float64{{1, 1}, {1, 1}}); err != nil {
		t.Fatalf("perfect correlation: %v", err)
	}
}

func TestUncertainCorrelationChangesTheStdDev(t *testing.T) {
	// Given linked inputs, when a correlation matrix is given, then the variance follows the formula.
	x, s := []float64{2, 1}, []float64{0.2, 0.1}
	ind, err := ReverseRateConstantPropagate(x, s, nil)
	must(t, err)
	cor, err := ReverseRateConstantPropagate(x, s, [][]float64{{1, 0.8}, {0.8, 1}})
	must(t, err)
	g := ind.Gradient
	wantInd := math.Sqrt(sq(g[0]*s[0]) + sq(g[1]*s[1]))
	wantCor := math.Sqrt(sq(g[0]*s[0]) + sq(g[1]*s[1]) + 2*0.8*g[0]*g[1]*s[0]*s[1])
	if math.Abs(ind.Output.StdDev-wantInd) > 1e-12 || math.Abs(cor.Output.StdDev-wantCor) > 1e-12 || wantInd == wantCor {
		t.Fatalf("std_dev %v %v want %v %v", ind.Output.StdDev, cor.Output.StdDev, wantInd, wantCor)
	}
}

func TestUncertainLindemannCornerAtMZero(t *testing.T) {
	// Given m = 0, when the gradient is asked, then only m has the slope k0.
	at0, err := FalloffRateLindemannPropagate([]float64{1e3, 1e9, 0}, zeros(3), nil)
	must(t, err)
	if at0.Gradient[0] != 0 || at0.Gradient[1] != 0 || at0.Gradient[2] != 1e3 {
		t.Fatalf("gradient %v", at0.Gradient)
	}
}

func sq(x float64) float64 { return x * x }
