# Worked examples

These examples use synthetic inputs to show common checks and calculations.

## Check oxygen for methane

A burner uses 1 mol of methane (CH4) and oxygen (O2). The valences are dimensionless.

```rust
use ricemath_combustion::{Error, stoichiometric_ratio};
fn main() -> Result<(), Error> {
    let valence = [4.0, 1.0, -2.0];
    let fuel = [1.0, 4.0, 0.0];
    let oxygen = [0.0, 0.0, 2.0];
    println!("oxygen = {} mol O2", stoichiometric_ratio(&valence, &fuel, &oxygen)?);
    Ok(())
}
```

```python
import pyrmathcombustion as api
valence = [4.0, 1.0, -2.0]
fuel = [1.0, 4.0, 0.0]
oxygen = [0.0, 0.0, 2.0]
print(f"oxygen = {api.stoichiometric_ratio(valence, fuel, oxygen):g} mol O2")
```

Printed result: `oxygen = 2 mol O2`. The burner needs two moles of oxygen for each mole of methane.

## Estimate rocket throat speed

A chamber has gamma 1.2, gas constant 350 J/(kg K), and temperature 3200 K.

```rust
use ricemath_combustion::{Error, characteristic_velocity};
fn main() -> Result<(), Error> {
    let c = characteristic_velocity(1.2_f64, 350.0, 3200.0)?;
    println!("c* = {c:.2} m/s");
    Ok(())
}
```

```python
import pyrmathcombustion as api
c = api.characteristic_velocity(1.2, 350.0, 3200.0)
print(f"c* = {c:.2f} m/s")
```

Printed result: `c* = 1631.84 m/s`. This is the characteristic speed used to compare chamber and throat flow.

## Find pressure at a nozzle station

A gas with gamma 1.2 flows at Mach 2.5. The pressure result is relative to chamber pressure.

```rust
use ricemath_combustion::{Error, pressure_ratio_from_mach};
fn main() -> Result<(), Error> {
    let p = pressure_ratio_from_mach(1.2_f64, 2.5)?;
    println!("p/pc = {p:.5}");
    Ok(())
}
```

```python
import pyrmathcombustion as api
p = api.pressure_ratio_from_mach(1.2, 2.5)
print(f"p/pc = {p:.5f}")
```

Printed result: `p/pc = 0.05431`. The station pressure is about five percent of chamber pressure.
