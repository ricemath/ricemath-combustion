package combustion

import (
	"errors"
	"math"
	"reflect"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

func failPart2(t *testing.T, failed bool, detail ...any) {
	t.Helper()
	if failed {
		t.Fatal(detail...)
	}
}

func invalidPart2(t *testing.T, err error, name, reason string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != name || input.Reason != reason {
		t.Fatalf("got %v; want InvalidInput:%s: %s", err, name, reason)
	}
}

type namedPart2 float32

func TestOptionsDefaultsAndChecks(t *testing.T) {
	optionsPart2[float64](t)
	optionsPart2[float32](t)
	optionsPart2[namedPart2](t)
}

func optionsPart2[T Float](t *testing.T) {
	t.Helper()
	o := DefaultOptions[T]()
	failPart2(t, o.Tol != sqrt(epsilon[T]()) || o.MaxIter != 200 || o.Validate() != nil, o)
	for _, bad := range []T{0, -1, 1, T(math.NaN()), T(math.Inf(1))} {
		invalidPart2(t, (Options[T]{Tol: bad}).Validate(), "tol", "must be finite, greater than 0 and less than 1")
	}
	o.MaxIter = 0
	invalidPart2(t, o.Validate(), "max_iter", "must be at least 1")
}

func TestEquilibriumRocketConstructors(t *testing.T) {
	e := NewEquilibrium(3000.0, 2.5, 7)
	failPart2(t, e.T != 3000 || e.NTotal != 2.5 || e.Iterations != 7, e)
	r := RocketFromArray([9]float32{1, 2, 3, 4, 5, 6, 7, 8, 9})
	failPart2(t, r != (Rocket[float32]{1, 2, 3, 4, 5, 6, 7, 8, 9}), r)
	failPart2(t, !math.IsNaN(NewEquilibrium(math.NaN(), -1.0, 0).T), "constructor checked fields")
}

type rangePart2[T Float] struct{ lo, hi T }

func (s rangePart2[T]) TRange() (low, high T) { return s.lo, s.hi }
func (s rangePart2[T]) CpR(v T) (T, error)    { return v, checkTemperature("t", v, s.lo, s.hi) }
func (s rangePart2[T]) HRt(v T) (T, error)    { return s.CpR(v) }
func (s rangePart2[T]) SR(v T) (T, error)     { return s.CpR(v) }
func (s rangePart2[T]) GRt(v T) (T, error)    { return s.CpR(v) }

func TestSystemChecksInOrder(t *testing.T) { systemPart2[float32](t); systemPart2[float64](t) }
func systemPart2[T Float](t *testing.T) {
	t.Helper()
	sp := []Thermo[T]{rangePart2[T]{200, 6000}, rangePart2[T]{300, 5000}}
	maxValue := math.MaxFloat64
	if is32[T]() {
		maxValue = math.MaxFloat32
	}
	_, overflow := checkMoles("n", 2, []T{T(maxValue), T(maxValue)})
	invalidPart2(t, overflow, "n", "the sum must be finite and greater than 0")
	for _, tc := range []struct {
		sp           []Thermo[T]
		f, b         []T
		name, reason string
	}{
		{nil, nil, []T{1}, "thermo", "must hold at least one species"},
		{sp, nil, nil, "b", "must not be empty; the sum must be greater than 0"},
		{sp, nil, []T{-1}, "b", "each value must be finite and at least 0"},
		{sp, nil, []T{T(math.NaN())}, "b", "each value must be finite and at least 0"},
		{sp, nil, []T{T(maxValue), T(maxValue)}, "b", "must not be empty; the sum must be greater than 0"},
		{sp, nil, []T{0}, "b", "must not be empty; the sum must be greater than 0"},
		{sp, []T{1}, []T{1}, "formula", "must hold elements * species finite values of at least 0"},
		{sp, []T{1, -2}, []T{1}, "formula", "must hold elements * species finite values of at least 0"},
		{sp, []T{1, T(math.Inf(1))}, []T{1}, "formula", "must hold elements * species finite values of at least 0"},
	} {
		_, err := NewSystem(tc.sp, tc.f, tc.b)
		invalidPart2(t, err, tc.name, tc.reason)
	}
	f, b := []T{1, 2}, []T{1}
	s, err := NewSystem(sp, f, b)
	if err != nil || s.Elements() != 1 || s.Species() != 2 || !reflect.DeepEqual(s.Thermo(), sp) || !reflect.DeepEqual(s.Formula(), f) || !reflect.DeepEqual(s.B(), b) {
		t.Fatalf("system: %v %v", s, err)
	}
}

func TestThermoRangesAndFloatHelpers(t *testing.T) {
	failPart2(t, float64(epsilon[float32]()) != float64(math.Nextafter32(1, 2)-1), "float32 epsilon")
	failPart2(t, epsilon[float64]() != math.Nextafter(1, 2)-1, "float64 epsilon")
	floatPart2[float32](t)
	floatPart2[float64](t)
	temperaturePart2[float32](t)
	temperaturePart2[float64](t)
}

func floatPart2[T Float](t *testing.T) {
	t.Helper()
	tiny := T(0x1p-60)
	failPart2(t, expM1(tiny) != tiny || ln1p(tiny) != tiny, "small-argument cancellation")
	failPart2(t, is32[T]() != (reflect.TypeFor[T]().Bits() == 32), "precision")
	for _, tc := range []struct{ got, want T }{{abs(T(-2.5)), T(2.5)}, {sqrt(T(9)), 3}, {cbrt(T(-8)), -2}, {powf(T(2), T(10)), 1024}, {exp(T(0)), 1}, {expM1(T(0)), 0}, {ln(T(1)), 0}, {ln1p(T(0)), 0}, {fromF64[T](0.1), T(0.1)}} {
		failPart2(t, tc.got != tc.want, tc)
	}
	failPart2(t, !isNan(T(math.NaN())) || isFinite(T(math.Inf(1))) || math.Signbit(float64(abs(T(math.Copysign(0, -1))))), "flags")
	failPart2(t, checkFinite("h_r", T(-3)) != nil, "finite negative input")
	invalidPart2(t, checkFinite("h_r", T(math.NaN())), "h_r", "must be finite")
	for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
		invalidPart2(t, checkTemperature("t", bad, T(200), T(6000)), "t", "must be finite and greater than 0")
	}
}

func temperaturePart2[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []T{200, 6000} {
		failPart2(t, checkTemperature("t", v, T(200), T(6000)) != nil, "range boundary")
	}
	failPart2(t, !errors.Is(checkTemperature("t", T(199), T(200), T(6000)), ErrOutOfRange), "range")
	sp := []Thermo[T]{rangePart2[T]{200, 6000}, rangePart2[T]{300, 5000}}
	lo, hi, ok := commonRange(sp)
	failPart2(t, !ok || lo != 300 || hi != 5000, "intersection")
	for _, sp := range [][]Thermo[T]{nil, {rangePart2[T]{200, 300}, rangePart2[T]{300, 500}}} {
		_, _, ok := commonRange(sp)
		failPart2(t, ok, "empty intersection")
	}
	total, err := checkMoles("n", 3, []T{0, 1, 0.5})
	failPart2(t, err != nil || total != 1.5, total, err)
	for _, tc := range []struct {
		n      []T
		reason string
	}{{[]T{1}, "must have one value for each species"}, {[]T{1, -0.5}, "each value must be finite and at least 0"}, {[]T{0, 0}, "the sum must be finite and greater than 0"}, {[]T{T(math.NaN()), 1}, "each value must be finite and at least 0"}} {
		_, err := checkMoles("n", 2, tc.n)
		invalidPart2(t, err, "n", tc.reason)
	}
}

func TestEquilibriumRocketFixtureReplay(t *testing.T) {
	replayPart2[float64](t, "cases.tsv")
	replayPart2[float32](t, "cases_f32.tsv")
}

func replayPart2[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + file)
	failPart2(t, err != nil, err)
	fields := []string{"t_chamber", "t_throat", "pt_pc", "t_exit", "velocity_exit", "area_ratio", "cstar", "cf", "isp_vacuum"}
	count := 0
	for _, row := range table.Rows {
		fn, index := row[table.Col("function")], row[table.Col("index")]
		if row[table.Col("error")] != "-" {
			continue
		}
		v, ok, err := fixture.Float(row[table.Col("o")])
		failPart2(t, err != nil || !ok, row, err)
		want := T(v)
		if strings.HasPrefix(fn, "equilibrium_") && (index == "t" || index == "n_total") {
			e := NewEquilibrium(want, want, 7)
			failPart2(t, e.T != want || e.NTotal != want || e.Iterations != 7, row, e)
			count++
		}
		i := slices.Index(fields, index)
		if !strings.HasPrefix(fn, "rocket_") || i < 0 {
			continue
		}
		values := [9]T{}
		values[i] = want
		r := RocketFromArray(values)
		got := [9]T{r.TChamber, r.TThroat, r.PtPc, r.TExit, r.VelocityExit, r.AreaRatio, r.Cstar, r.Cf, r.IspVacuum}
		failPart2(t, got != values, row, r)
		count++
	}
	failPart2(t, count == 0, "no fixture outputs replayed")
	t.Logf("%s: %d equilibrium and rocket result fields replayed", file, count)
}
