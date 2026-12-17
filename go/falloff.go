package combustion

import (
	"cmp"
	"math"
)

// falloffBase checks k0, kinf and m. present is false at m = 0.
// Otherwise it returns the Lindemann rate and log10 of the reduced pressure.
func falloffBase[T Float](k0, kinf, m T) (kl, lg T, present bool, err error) {
	if err := cmp.Or(checkPositive("k0", k0), checkPositive("kinf", kinf), inputUnless(isFinite(m) && m >= 0, "m", "must be finite and nonnegative")); err != nil {
		return 0, 0, false, err
	}
	if m <= 0 {
		return 0, 0, false, nil
	}
	lnPr := ln(k0) + ln(m) - ln(kinf)
	return kinf / (1 + exp(-lnPr)), lnPr / fromF64[T](math.Ln10), true, nil
}

// FalloffRateLindemann returns kinf*Pr/(1+Pr), with Pr = k0*m/kinf, in the units of kinf.
// k0 is that unit times m³/mol and m is the third-body concentration in mol/m³. m = 0 gives 0.
// Errors: InvalidInputError for k0, kinf, m, then a nonfinite result.
func FalloffRateLindemann[T Float](k0, kinf, m T) (T, error) {
	kl, _, present, err := falloffBase(k0, kinf, m)
	if err != nil || !present {
		return 0, err
	}
	return reactionResult(kl)
}

// FalloffRateTroe returns the Lindemann rate times the Troe broadening factor.
// p is [a, t3, t1] (a dimensionless, t3 and t1 in K). t2 is nil when that parameter is absent.
// m = 0 gives 0 after the checks. Errors: InvalidInputError for k0, kinf, m, t, a, t3, t1, t2, f_cent, then a nonfinite result.
func FalloffRateTroe[T Float](k0, kinf, m, t T, p [3]T, t2 *T) (T, error) {
	kl, lgPr, present, err := falloffBase(k0, kinf, m)
	if err != nil {
		return 0, err
	}
	a, t3, t1 := p[0], p[1], p[2]
	if err := cmp.Or(checkPositive("t", t), checkFinite("a", a), checkPositive("t3", t3), checkPositive("t1", t1)); err != nil {
		return 0, err
	}
	fCent := T((1-a)*exp(-t/t3)) + T(a*exp(-t/t1))
	if t2 != nil {
		if err := checkFinite("t2", *t2); err != nil {
			return 0, err
		}
		fCent += exp(-(*t2) / t)
	}
	if !isFinite(fCent) || fCent <= 0 {
		return 0, &InvalidInputError{"f_cent", "must be finite and greater than 0"}
	}
	if !present {
		return 0, nil
	}
	lgFc := ln(fCent) / fromF64[T](math.Ln10)
	x := lgPr - fromF64[T](0.4) - T(fromF64[T](0.67)*lgFc)
	n := fromF64[T](0.75) - T(fromF64[T](1.27)*lgFc)
	f1 := x / (n - T(fromF64[T](0.14)*x))
	return reactionResult(kl * exp(ln(fCent)/(1+T(f1*f1))))
}

// FalloffRateSri returns the Lindemann rate times the SRI factor d*base^x*t^e.
// p is [a, b, c, d, e]. Use d = 1 and e = 0 for the three-parameter form.
// m = 0 gives 0 after the checks. Errors: InvalidInputError for k0, kinf, m, t, a, b, c, d, e, base, then a nonfinite result.
func FalloffRateSri[T Float](k0, kinf, m, t T, p [5]T) (T, error) {
	kl, lgPr, present, err := falloffBase(k0, kinf, m)
	if err != nil {
		return 0, err
	}
	a, b, c, d, e := p[0], p[1], p[2], p[3], p[4]
	if err := cmp.Or(checkPositive("t", t), checkFinite("a", a), checkFinite("b", b), checkPositive("c", c), checkPositive("d", d), checkFinite("e", e)); err != nil {
		return 0, err
	}
	base := T(a*exp(-b/t)) + exp(-t/c)
	if !isFinite(base) || base <= 0 {
		return 0, &InvalidInputError{"base", "must be finite and greater than 0"}
	}
	if !present {
		return 0, nil
	}
	x := 1 / (1 + T(lgPr*lgPr))
	lnF := ln(d) + T(x*ln(base)) + T(e*ln(t))
	return reactionResult(kl * exp(lnF))
}
