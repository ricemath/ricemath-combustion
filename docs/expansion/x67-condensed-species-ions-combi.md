# X67: condensed species and ions (Rust)

The fixed-temperature functions below now exist. Caller-supplied thermodynamic
coefficients and invented species in tests avoid bundling substance data.
The combined gas Newton functions and equilibrium derivatives are documented in X70.

```rust
pub fn equilibrium_condensed_work_len(elements: usize, species: usize) -> usize;
pub fn equilibrium_condensed_tp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>, gas_species: usize, t: T, p_ratio: T,
    options: &Options<T>, n: &mut [T], work: &mut [T],
) -> Result<Equilibrium<T>, Error>;
pub fn equilibrium_ions_work_len(elements: usize, species: usize) -> usize;
pub fn equilibrium_ions_tp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>, charges: &[T], electron: usize, t: T,
    p_ratio: T, options: &Options<T>, n: &mut [T], work: &mut [T],
) -> Result<Equilibrium<T>, Error>;
```

Use each function through its module (`equilibrium_condensed` or `equilibrium_ions`),
as with the combined Newton module. Other language bindings are deferred to their rows.
The workspace bound is `(elements + species + 2)^2 + elements + species + 2 + 4*species`
float values, conservatively covering every candidate phase and the charge row.
Counts must fit `usize` arithmetic. Core code allocates nothing and supports no_std.

Temperature is K, amounts and element totals mol, pressure a ratio to the reference
pressure of the caller's species data. Gas columns precede condensed columns.
Condensed phases have unit activity and negligible volume; returned total is gas moles.
Gas warm starts are accepted, but phase selection starts with no condensed phases.
The most favorable phase is added after convergence; negative amounts remove a phase.
Dependent coexistence constraints return Singular. There is no phase-transition table.

Ions use one signed integer charge per species (positive for cations), an explicit
atomless electron of charge -1, and a zero-total-charge constraint. The electron's
thermodynamic functions come from the caller. Returned gas total includes electrons.
Relative charge residuals are tested even when ion amounts are trace quantities.

Direct mathematical sources: NASA RP-1311 part 1, section 2.3; section 3.4,
equation (3.7); section 3.7, equation (3.12). PROVENANCE records file hash and terms.
Synthetic references are generated at 60 digits by the two `gen_equilibrium_*` scripts.
Closed forms are independently checked with mpmath findroot. No crate code is called.

## Left out and reason

- Assigned-H/p and S/p condensed and ion functions: left out to keep this row within
  its 1500-line limit while completing and validating fixed-T functions. They need
  the temperature row, temperature-range step control, and independent thermal references.
- Simultaneous condensed and charged species: left out pending validation of the
  combined active-phase and charge system; current public APIs handle these separately.
- Triple points and dependent condensed phases: left out because the fixed-T system
  can be singular; choosing coexistence amounts requires additional state constraints.
- Dense-plasma Coulomb corrections and finite condensed volume: left out because
  these require physics beyond the ideal-gas/pure-condensed model requested here.

These are useful boundaries, not claims that the complete combined solver is finished.
No other language folder or existing calculation is changed.

Go now offers all functions listed above as native generic ports, tested against the existing reference tables. Ada, WebAssembly/JavaScript and Excel remain for the continuation of COMBUST-EQUILIBRIUM-NATIVE-PORTS.
