# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

Some of your inputs may be measured numbers: a temperature of 1000 K that you know to within
10 K. This page shows how to give the library such a number and get the spread of the result
back. You do not need this page to use the library. The [function list](../pages/functions.md)
and the other [guides](index.md) cover the plain calls.

## Without uncertainty nothing changes

- The plain call keeps its name, arguments, types and error messages.
- The result of a plain call has the same type and the same bits as before.
- A plain call is not slower.
- No new argument is needed, and there is nothing more to install.

If you never use an uncertain number, you never see one.

## One type for all ricemath libraries

The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries: they are the types of `ricemath_core::measured` (alias `num_core`), exported again at the same paths of `ricemath_combustion::uncertain`, with `Fraction` for `Measured::from_fraction`. `Measured::new` now gives the shared `num_core::measured::UncertainError`; `From` makes the error of this library from it, so `?` still works in a function that returns `UncertainError`.

## When to use it

Use it when an input has a measured spread and you want the spread of the result. For example,
the rate constant of a reaction depends on the temperature, and the temperature has a
thermocouple error.

## What `std_dev` means

A measured number is a pair: the value and its standard deviation (`std_dev`). The standard
deviation has the unit of the value. For a temperature it is a difference in K. A `std_dev`
of 0 is an exact input. If all inputs are exact, the `std_dev` of the result is 0.

The library gives one measured number for each input, in the order of the plain function. The
value of the uncertain result has the same bits as the plain result. The `std_dev` of the
result is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g are the
partial derivatives of the result, u are the standard deviations of the inputs, and r is the
correlation matrix (the identity matrix when you give none).

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## A worked example: `arrhenius_rate`

The plain call is on the left or at the top of each pair. The uncertain call is next to it.
The temperature is 1000 K with a `std_dev` of 10 K.

**Rust**

```rust
use ricemath_combustion::{Error, reaction::arrhenius_rate};

fn main() -> Result<(), Error> {
    let k = arrhenius_rate(1e10_f64, 0.5, 8000.0, 1000.0)?;
    println!("k = {k:.6e}");
    Ok(())
}
```

```text
k = 1.060826e8
```

```rust
use ricemath_combustion::reaction::arrhenius_rate;
use ricemath_combustion::reaction::arrhenius_rate_u;
use ricemath_combustion::uncertain::Measured;

fn main() -> Result<(), ricemath_combustion::uncertain::UncertainError> {
    let k = arrhenius_rate_u(
        Measured::exact(1e10_f64),
        Measured::exact(0.5),
        Measured::exact(8000.0),
        Measured::new(1000.0, 10.0)?,
    )?;
    let plain = arrhenius_rate(1e10_f64, 0.5, 8000.0, 1000.0)?;
    println!("k = {:.6e} +/- {:.3e}", k.value, k.std_dev);
    println!(
        "same bits as the plain call: {}",
        k.value.to_bits() == plain.to_bits()
    );
    Ok(())
}
```

```text
k = 1.060826e8 +/- 9.017e6
same bits as the plain call: true
```

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `api.arrhenius_rate(1e10, 0.5, 8000, 1000)` | `api.arrhenius_rate(1e10, 0.5, 8000, Uncertain(1000, 10))` |
| R | `arrhenius_rate(1e10, 0.5, 8000, 1000)` | `arrhenius_rate(1e10, 0.5, 8000, uncertain(1000, 10))` |
| Go | `combustion.ArrheniusRate(1e10, 0.5, 8000.0, 1000.0)` | `combustion.ArrheniusRateU(exact(1e10), exact(0.5), exact(8000.0), combustion.Measured[float64]{Value: 1000, StdDev: 10})` |
| C# | `Combustion.ArrheniusRate(1e10, 0.5, 8000.0, 1000.0)` | `Combustion.ArrheniusRate(Measured.Exact(1e10), Measured.Exact(0.5), Measured.Exact(8000.0), new Measured(1000.0, 10.0))` |
| Java | `Combustion.arrheniusRate(1.0e10, 0.5, 8000.0, 1000.0)` | `Combustion.arrheniusRate(Measured.exact(1.0e10), Measured.exact(0.5), Measured.exact(8000.0), new Measured(1000.0, 10.0))` |
| JavaScript | `m.f64.arrheniusRate(1e10, 0.5, 8000, 1000)` | `m.f64.arrheniusRate(1e10, 0.5, 8000, { value: 1000, stdDev: 10 })` |
| Perl | `arrhenius_rate(1e10, 0.5, 8000, 1000)` | `arrhenius_rate(1e10, 0.5, 8000, { value => 1000, std_dev => 10 })` |
| MATLAB | `ricemath.combustion.arrhenius_rate(1e10, 0.5, 8000, 1000)` | `ricemath.combustion.arrhenius_rate(1e10, 0.5, 8000, struct('value', 1000, 'std_dev', 10))` |

In JavaScript, Perl and MATLAB the inputs count as independent. These languages cannot pass
the link between two measured numbers. If your inputs are linked, use a language with a
correlation matrix (see the page of the language).

The Ada, Fortran and COBOL pages show the same pair of calls for their own function names: see the
[Ada page](../ada.md), the [Fortran page](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md)
and the [COBOL page](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md).

## A warning near a limit

Each input has a range, for example the temperature must be above 0 K. If the nominal value
plus or minus 2 standard deviations leaves the range, you get the full result and a warning
called `near_limit` that names the input. It is not a failure. A nominal value outside the range
is an error, as in the plain call.

Near a corner of the function (a place where the formula changes, but the value is continuous)
the larger `std_dev` is given with the same warning.

```rust
use ricemath_combustion::reaction::arrhenius_rate_u;
use ricemath_combustion::uncertain::Measured;

fn main() -> Result<(), ricemath_combustion::uncertain::UncertainError> {
    // The temperature 300 K with 200 K std_dev: 2 std_dev reach below 0 K.
    let k = arrhenius_rate_u(
        Measured::exact(1e10_f64),
        Measured::exact(0.5),
        Measured::exact(8000.0),
        Measured::new(300.0, 200.0)?,
    )?;
    if let Some(w) = k.warning {
        println!("warning: {w}");
    }
    println!("k = {:.6e}", k.value);
    Ok(())
}
```

```text
warning: near_limit: t
k = 4.543332e-1
```

How a warning looks in each language:

- Rust: the field `warning` of the result; its text is `near_limit: <input>`.
- Python: a `NearLimitWarning`. R: a warning of class `ricemath_near_limit`.
- Java: `Uncertain.warnings()` lists each warning.
- COBOL: the status is 0 and the note of the result names the input.
- Go, Ada, Fortran, JavaScript, Perl and MATLAB: see the page of the language.

## An output that is unavailable

At a jump, where the result changes by more than the `std_dev` could cover, the library does
not give a wrong `+/-`. That output is unavailable, with the reason. The other outputs of the
same call are normal. If the function has one output, or no output is left, you get an error.
When an output is unavailable, move the input away from the jump, or use the plain value
without a `std_dev`.

## Correlated inputs

When two inputs share a source of error, give the correlation matrix. The `_propagate`
form takes arrays of values and standard deviations and an optional matrix of correlations.

```rust
use ricemath_combustion::reaction::arrhenius_rate_propagate;

fn main() -> Result<(), ricemath_combustion::uncertain::UncertainError> {
    let x = [1e10_f64, 0.5, 8000.0, 1000.0];
    let sd = [0.0, 0.0, 400.0, 10.0];
    let mut r = [[0.0; 4]; 4];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let independent = arrhenius_rate_propagate(x, sd, Some(&r))?;
    r[2][3] = 0.9;
    r[3][2] = 0.9;
    let linked = arrhenius_rate_propagate(x, sd, Some(&r))?;
    println!("independent: std_dev = {:.3e}", independent.output.std_dev);
    println!("linked: std_dev = {:.3e}", linked.output.std_dev);
    Ok(())
}
```

```text
independent: std_dev = 4.338e7
linked: std_dev = 3.454e7
```

## The method is first order

The `std_dev` of the result uses the first derivatives of the function at the nominal point.
It is exact for a straight line and close when the spread of the inputs is small. If the spread is
large and the function bends, the `std_dev` is only an estimate.

## Which functions have an uncertain form

The table in [uncertainty-scope.md](../uncertainty-scope.md) lists each function. The
[function list](../pages/functions.md) has one line on the uncertain form of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
