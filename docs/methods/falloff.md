# Methods: falloff

All three functions return `k = kinf Pr/(1 + Pr) F` with `Pr = k0 m / kinf` (`m` the third-body concentration in mol/m^3). The code forms `ln Pr = ln k0 + ln m - ln kinf` so that `k0 m` cannot overflow, and `kl = kinf / (1 + exp(-ln Pr))`. Inputs: `k0 > 0`, `kinf > 0`, `m >= 0` finite, checked in this order; `m = 0` gives 0 after all checks; a nonfinite result is `InvalidInput "result"`.

## falloff_rate_lindemann

`F = 1`, so `k = kl`. Gap: the form is attributed to F. A. Lindemann (1922); no text of it was read.

## falloff_rate_troe

`F` from the center factor `f_cent = (1 - a) exp(-t/t3) + a exp(-t/t1) + exp(-t2/t)` (the last term only with `t2`), `c = -0.4 - 0.67 log10 f_cent`, `n = 0.75 - 1.27 log10 f_cent`, `x = log10 Pr + c`: `log10 F = log10 f_cent / (1 + (x / (n - 0.14 x))^2)`. Parameters `p = [a, t3, t1]`, optional `t2`; `t`, `t3`, `t1 > 0`; `f_cent > 0`. Errors in order: `k0`, `kinf`, `m`, `t`, `a`, `t3`, `t1`, `t2`, `f_cent`. Gap: the formula is published by Gilbert, Luther and Troe (1983); the paper was not read (the constants above are those of the code).

## falloff_rate_sri

`x = 1 / (1 + (log10 Pr)^2)`, `base = a exp(-b/t) + exp(-t/c)`, `F = d base^x t^e`; parameters `[a, b, c, d, e]`; `t`, `c`, `d > 0`, `base > 0`. Errors in order: `k0`, `kinf`, `m`, `t`, `a`, `b`, `c`, `d`, `e`, `base`. Gap: the formula is published by Stewart, Larson and Golden (1989); the paper was not read.
