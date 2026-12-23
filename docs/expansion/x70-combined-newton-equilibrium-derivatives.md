# Combined Newton equilibrium and equilibrium derivatives (Rust, done)

New public signatures (module `equilibrium_newton`, `equilibrium_derivatives`; not at the crate root):

```text
pub fn equilibrium_newton_work_len(elements: usize, species: usize) -> usize
pub fn equilibrium_newton_tp<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, t: T, p_ratio: T, options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<Equilibrium<T>, Error>
pub fn equilibrium_newton_hp<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, h_r: T, p_ratio: T, t_start: T, options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<Equilibrium<T>, Error>
pub fn equilibrium_newton_sp<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, s_r: T, p_ratio: T, t_start: T, options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<Equilibrium<T>, Error>
pub fn equilibrium_derivatives_work_len(elements: usize, species: usize) -> usize
pub fn equilibrium_derivatives<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, t: T, p_ratio: T, options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<EquilibriumDerivatives<T>, Error>
pub fn equilibrium_sound_speed<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, t: T, p_ratio: T, molar_mass: &[T], options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<T, Error>
```

`EquilibriumDerivatives<T>` has the fields `equilibrium`, `cp_r`, `cv_r`, `dlnv_dlnt`, `dlnv_dlnp`, `gamma`, `gamma_s`.

Left out, with the reason:
- The reference data (`tests/data/equilibrium_newton.tsv`, `equilibrium_derivatives.tsv`) is float64 only; the `f32` type is compiled but has no reference rows (bounded task size).
- `equilibrium_newton_hp` and `_sp` need a start temperature `t_start`; a start-temperature estimate is not built (tested with 0.7 of the answer).
- Binding work follows the Rust implementation; the progress below records the current coverage.
- The Newton and derivative functions are gas-phase functions; phase and ion solvers have separate APIs.
Go now offers all functions listed above as native generic ports, tested against the existing reference tables. Ada, WebAssembly/JavaScript and Excel remain for the continuation of COMBUST-EQUILIBRIUM-NATIVE-PORTS.

Binding progress: C exports and Java methods now cover the Newton, derivative,
sound-speed, condensed-phase and ion functions in both precisions. Java replays
all four reference tables, with both precisions for phases and ions. R provides
the same calls with automatic workspace; its replay covers all four tables and
checks the native R page examples. Newton and derivative tables provide only f64
references. MATLAB/Octave now has generated wrappers with corrected workspace allocation and
checked native examples. Its replay reads all four expansion tables in place and
checks Rust tolerances, both phase precisions and invalid inputs for all new calls.
Python (ctypes and PyO3), Perl, Fortran, COBOL and Excel XLL equilibrium extensions
remain to be written; their present bindings are unchanged.

Update 2026-12-23: Fortran now binds all ten functions of the expansion (double precision),
with reflected_shock compared with its reference table. COBOL offers reflected_shock only; the
other nine take RmCombustionSystem by value with callbacks, which GnuCOBOL cannot pass (see
cobol/README.md). Fortran equilibrium functions are checked for bad input only, not yet
against their reference tables.

Update 2026-12-23: Perl offers all ten functions in both precisions (binary64 and binary32); `docs/perl.md` and the POD describe each one, and `perl/t/05-rest.t` compares them with the reference tables.
