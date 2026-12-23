package combustion

import (
	"errors"
	"fmt"
	"math"
)

// Numbers with an uncertainty: the types and the engine of the U and Propagate functions.
// A caller who wants no uncertainty never uses this file; the plain functions do not change.
// The value of a result has the bits of the plain result. The variance is the sum over i and j
// of g[i] g[j] u[i] u[j] r[i][j]; r is the identity when no correlation matrix is given.

// Error categories of the uncertain calls, for errors.Is.
var (
	ErrBadStdDev      = errors.New("bad std_dev")
	ErrBadCorrelation = errors.New("bad correlation matrix")
	ErrUnavailable    = errors.New("unavailable")
)

// BadStdDevError reports a std_dev that is negative, infinite or NaN. Input is empty when unknown.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is this error's category.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError reports a correlation matrix that is not symmetric, has a diagonal other
// than 1, has an entry outside -1 to 1, or is not positive semidefinite.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is this error's category.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError says that an output has no correct standard deviation, with the reason.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is this error's category.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

// Measured is a real number with a standard deviation (0 for an exact number).
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured makes a measured number. It returns a *BadStdDevError when stdDev is negative,
// infinite or NaN. The value is not checked: the function that gets it checks the range.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{value, stdDev}, nil
}

// Exact makes a measured number with the standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// Warning says that a result is complete but a caller should look at it.
type Warning struct {
	Kind  string // always "near_limit"
	Input string // the name of the input
}

// String returns "near_limit: <input>".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is a result with its standard deviation. An output that is unavailable has NaN in
// Value and StdDev and the reason in Err. A near_limit warning is in Warning (nil when none).
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
	Err           error
}

// String shows the value, the standard deviation and the warning, or the reason.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return u.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is the result of a Propagate function: the output and the full gradient (the partial
// derivative of every input, also of an exact input). An unavailable output has a nil Gradient.
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// ---------------------------------------------------------------------------------------
// Forward-mode derivatives. A nil g is a constant.

type dual struct {
	v float64
	g []float64
}

func k(v float64) dual { return dual{v: v} }

func variable(v float64, i, n int) dual {
	g := make([]float64, n)
	g[i] = 1
	return dual{v, g}
}

func (a dual) chain(v, d float64) dual {
	if a.g == nil {
		return dual{v: v}
	}
	g := make([]float64, len(a.g))
	for i, x := range a.g {
		// A zero derivative of the argument stays zero even when d is infinite.
		if x != 0 {
			g[i] = x * d
		}
	}
	return dual{v, g}
}

func zip(a, o dual, v, da, do float64) dual {
	n := max(len(a.g), len(o.g))
	if n == 0 {
		return dual{v: v}
	}
	g := make([]float64, n)
	for i := range g {
		if i < len(a.g) && a.g[i] != 0 {
			g[i] += a.g[i] * da
		}
		if i < len(o.g) && o.g[i] != 0 {
			g[i] += o.g[i] * do
		}
	}
	return dual{v, g}
}

func (a dual) add(o dual) dual { return zip(a, o, a.v+o.v, 1, 1) }
func (a dual) sub(o dual) dual { return zip(a, o, a.v-o.v, 1, -1) }
func (a dual) mul(o dual) dual { return zip(a, o, a.v*o.v, o.v, a.v) }
func (a dual) div(o dual) dual {
	q := a.v / o.v
	return zip(a, o, q, 1/o.v, -q/o.v)
}
func (a dual) neg() dual { return k(0).sub(a) }
func (a dual) sqrt() dual {
	r := math.Sqrt(a.v)
	return a.chain(r, 0.5/r)
}
func (a dual) ln() dual    { return a.chain(math.Log(a.v), 1/a.v) }
func (a dual) exp() dual   { e := math.Exp(a.v); return a.chain(e, e) }
func (a dual) ln1p() dual  { return a.chain(math.Log1p(a.v), 1/(1+a.v)) }
func (a dual) expm1() dual { return a.chain(math.Expm1(a.v), math.Exp(a.v)) }

// ---------------------------------------------------------------------------------------
// The engine.

// limit is the range of one input.
type limit struct {
	name    string
	lo      float64
	loOpen  bool
	hi      float64
	noSlope string
}

func lim(name string, lo float64, loOpen bool, hi float64) limit {
	return limit{name, lo, loOpen, hi, "no finite slope with respect to " + name}
}

var inf = math.Inf(1)

type stdResult struct {
	std  float64
	grad []float64
	err  error
}

func badCorr(reason string) error { return &BadCorrelationError{reason} }

func checkCorrEntries(r [][]float64) error {
	for i, row := range r {
		if len(row) != len(r) {
			return badCorr("is not square")
		}
		for j, x := range row {
			switch {
			case math.IsNaN(x) || math.Abs(x) > 1+1e-12:
				return badCorr("has an entry outside -1 to 1")
			case math.Abs(x-r[j][i]) > 1e-12:
				return badCorr("is not symmetric")
			case i == j && math.Abs(x-1) > 1e-12:
				return badCorr("has a diagonal other than 1")
			}
		}
	}
	return nil
}

// checkCorr checks the matrix with a Cholesky factorisation that allows a semidefinite matrix.
func checkCorr(r [][]float64) error {
	if err := checkCorrEntries(r); err != nil {
		return err
	}
	n := len(r)
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for i := range n {
		for j := 0; j <= i; j++ {
			s := r[i][j]
			for c := range j {
				s -= l[i][c] * l[j][c]
			}
			switch {
			case i == j && s < -1e-9:
				return badCorr("is not positive semidefinite")
			case i == j && s > 1e-12:
				l[i][j] = math.Sqrt(s)
			case i != j && l[j][j] > 0:
				l[i][j] = s / l[j][j]
			case i != j && math.Abs(s) > 1e-9:
				return badCorr("is not positive semidefinite")
			}
		}
	}
	return nil
}

func nearLimit(x, sd []float64, limits []limit) *Warning {
	for i, lm := range limits {
		low, high := x[i]-2*sd[i], x[i]+2*sd[i]
		outLow := low < lm.lo
		if lm.loOpen {
			outLow = low <= lm.lo
		}
		if outLow || high > lm.hi {
			return &Warning{"near_limit", lm.name}
		}
	}
	return nil
}

func variance(g, sd []float64, corr [][]float64) float64 {
	v := 0.0
	for i, gi := range g {
		for j, gj := range g {
			if sd[i] == 0 || sd[j] == 0 {
				continue
			}
			r := 1.0
			if i != j {
				r = 0
				if corr != nil {
					r = corr[i][j]
				}
			}
			v += gi * gj * sd[i] * sd[j] * r
		}
	}
	return math.Max(v, 0)
}

// one calculates the standard deviation of one output. strict (the Propagate forms) makes an
// output unavailable when any derivative is not finite; the U forms look only at inputs with a
// standard deviation above 0.
func one(out dual, sd []float64, limits []limit, corr [][]float64, strict bool) stdResult {
	g := make([]float64, len(sd))
	copy(g, out.g)
	for i, gi := range g {
		if !math.IsInf(gi, 0) && !math.IsNaN(gi) {
			continue
		}
		if strict || sd[i] > 0 {
			return stdResult{err: &UnavailableError{limits[i].noSlope}}
		}
	}
	std := math.Sqrt(variance(g, sd, corr))
	if math.IsInf(std, 0) || math.IsNaN(std) {
		return stdResult{err: &UnavailableError{"the standard deviation is not finite"}}
	}
	return stdResult{std: std, grad: g}
}

func evaluate(x, sd []float64, limits []limit, corr [][]float64, strict bool, f func([]dual) []dual) ([]stdResult, *Warning, error) {
	for i, u := range sd {
		if math.IsInf(u, 0) || math.IsNaN(u) || u < 0 {
			return nil, nil, &BadStdDevError{limits[i].name}
		}
	}
	if corr != nil {
		if len(corr) != len(x) {
			return nil, nil, badCorr("is not square")
		}
		if err := checkCorr(corr); err != nil {
			return nil, nil, err
		}
	}
	warning := nearLimit(x, sd, limits)
	in := make([]dual, len(x))
	for i, v := range x {
		in[i] = variable(v, i, len(x))
	}
	outs := f(in)
	res := make([]stdResult, len(outs))
	for i, o := range outs {
		res[i] = one(o, sd, limits, corr, strict)
	}
	return res, warning, nil
}

func toF64[T Float](x []T) []float64 {
	out := make([]float64, len(x))
	for i, v := range x {
		out[i] = float64(v)
	}
	return out
}

func fromF64s[T Float](x []float64) []T {
	out := make([]T, len(x))
	for i, v := range x {
		out[i] = T(v)
	}
	return out
}

func finish[T Float](values []T, res []stdResult, w *Warning) []Propagated[T] {
	out := make([]Propagated[T], len(res))
	for i, r := range res {
		if r.err != nil {
			nan := T(math.NaN())
			out[i] = Propagated[T]{Output: Uncertain[T]{Value: nan, StdDev: nan, Err: r.err}}
			continue
		}
		out[i] = Propagated[T]{
			Output:   Uncertain[T]{Value: values[i], StdDev: T(r.std), Warning: w},
			Gradient: fromF64s[T](r.grad),
		}
	}
	return out
}

func measuredParts[T Float](x []Measured[T]) (v, s []T) {
	v, s = make([]T, len(x)), make([]T, len(x))
	for i, m := range x {
		v[i], s[i] = m.Value, m.StdDev
	}
	return v, s
}

// runU is the U form: the plain values and the inputs. Each output is available or has an Err.
func runU[T Float](values []T, x []Measured[T], limits []limit, f func([]dual) []dual) ([]Uncertain[T], error) {
	v, s := measuredParts(x)
	res, w, err := evaluate(toF64(v), toF64(s), limits, nil, false, f)
	if err != nil {
		return nil, err
	}
	p := finish(values, res, w)
	out := make([]Uncertain[T], len(p))
	for i := range p {
		out[i] = p[i].Output
	}
	return out, nil
}

// runU1 is the U form with one output; an unavailable output is an error.
func runU1[T Float](value T, x []Measured[T], limits []limit, f func([]dual) dual) (Uncertain[T], error) {
	out, err := runU([]T{value}, x, limits, func(d []dual) []dual { return []dual{f(d)} })
	if err != nil {
		return Uncertain[T]{}, err
	}
	if out[0].Err != nil {
		return Uncertain[T]{}, out[0].Err
	}
	return out[0], nil
}

func correlationF64[T Float](corr [][]T) [][]float64 {
	if corr == nil {
		return nil
	}
	out := make([][]float64, len(corr))
	for i, row := range corr {
		out[i] = toF64(row)
	}
	return out
}

func checkLen[T Float](n int, x, stdDev []T) error {
	if len(x) != n {
		return &InvalidInputError{"x", fmt.Sprintf("must have %d values", n)}
	}
	if len(stdDev) != n {
		return &InvalidInputError{"std_dev", fmt.Sprintf("must have %d values", n)}
	}
	return nil
}

// runP is the Propagate form.
func runP[T Float](values []T, x, sd []T, corr [][]T, limits []limit, f func([]dual) []dual) ([]Propagated[T], error) {
	res, w, err := evaluate(toF64(x), toF64(sd), limits, correlationF64(corr), true, f)
	if err != nil {
		return nil, err
	}
	return finish(values, res, w), nil
}

// runP1 is the Propagate form with one output; an unavailable output is an error.
func runP1[T Float](value T, x, sd []T, corr [][]T, limits []limit, f func([]dual) dual) (Propagated[T], error) {
	out, err := runP([]T{value}, x, sd, corr, limits, func(d []dual) []dual { return []dual{f(d)} })
	if err != nil {
		return Propagated[T]{}, err
	}
	if out[0].Output.Err != nil {
		return Propagated[T]{}, out[0].Output.Err
	}
	return out[0], nil
}
