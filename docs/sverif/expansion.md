# Expansion after release 0.1

This is a proposal, not a change to PLAN.md or an authorization to implement it.
Inputs: AGENTS.md; PLAN.md (scope, adjustments, D1–D17 and Later);
PROVENANCE.md; spec/; src/lib.rs public exports; docs/sverif/dod.md
(D1.19–D1.22, D5, D6 and D7). Existing specs describe a wider surface than the
root exports; a spec marked implemented alone does not establish release parity.

SKIPPED: upstream documentation, adjacent-module names/docstrings and report downloads.
The session prohibits research network access. No download was attempted; no upstream
catalog completeness or fresh licence audit is claimed. Only repository-held evidence
is used. Citations below are inherited leads, with unread texts marked `read: none`
and `locator: missing` in drafts. No source, data or reference value was copied.

## Sources, terms and sizing

Source keys below apply to every candidate that cites them:

- **G**: Gordon and McBride (1994), NASA RP-1311, as published; PROVENANCE.md
  permits citing a public report, with no text copied. Its contents were not read.
- **S**: Sutton and Biblarz, Rocket Propulsion Elements, as published; book,
  citation only, no text copied; unread. Listed in PROVENANCE.md via spec/.
- **T**: Turns, An Introduction to Combustion, as published; book, citation only,
  no text copied; unread. Listed in PROVENANCE.md via spec/.
- **V**: validation documentation pins: mpmath 1.4.1, NumPy 2.5.5, SciPy 1.18.1,
  all BSD-3-Clause per PROVENANCE.md. No upstream implementation is an input.
  O uses independent mpmath mathematics; X uses independent NumPy/SciPy float64;
  P uses identities in Rust tests. When X is unavailable, identify independent S
  explicitly; never claim X coverage from O or the crate itself.

All new core code would be written from mathematics under MIT OR Apache-2.0,
with libm only, no allocation, no_std and f32/f64. V applies to every oracle entry.
Caller-supplied coefficients, masses and reactions remain caller inputs. Real-species,
transport and mechanism data require their own source terms and owner approval;
the report's availability does not license a separate data collection.

Sizes are counts of separate **m** implementation rows, not session estimates.
A simple Rust function plus spec, independent oracle and generated fixtures is
1–2 m rows (split oracle preparation where the fixture rule requires it).
A row must fit 40 minutes of writing, plus separate test work; larger work splits
at the stated boundary. Estimates below exclude bindings. For **each** addition,
budget a further 1 m row each for C, wasm, pure Go, ctypes and pyo3: **+5 m**
minimum, with separate parity tests and docs. pyo3 is requested future scope here,
not a claim that the baseline done bar already supplies it. Larger structured APIs
need multiple rows per binding. Other existing language surfaces need an owner
parity decision before scheduling; these estimates do not silently include them.
No new lint checker, dependency or runtime tool is proposed for the five drafts.
Draft fixture paths and test names are future targets; no fixture is added here.

## Candidates

Sketch conventions: T: Float, S: Thermo<T>; signatures omit `pub fn` and bounds
for space. All sketches return Result<shown output, Error>. `sys` means
`&System<'_, T, S>`, `opt` means `&Options<T>`. New result types are tentative.
Each needs cell includes the next scope decision; +5 m is the binding floor above.

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence | Oracle route | Core size; needs / owner |
|---|---|---|---|---|---|
| C1 Convenience | `mixture_cv_r(thermo: &[S], n: &[T], t: T) -> T` | Closed-vessel users need Cv directly rather than subtracting total moles from Cp (spec/flame.yaml U and PLAN D13). | G; V; no data | O independent species sum; X NumPy Cp-minus-N; P dU/dT | 1 m +5 m; THERMO-8; decide error for nonpositive Cv; draft |
| C2 Convenience | `temperature_from_internal_energy(thermo: &[S], n: &[T], u_r: T) -> T` | Users measuring vessel energy need the U analogue of temperature_from_enthalpy (spec/mixture.yaml and spec/flame.yaml). | G; V; no data | O high-precision root; X bracketed SciPy root; P U round trip | 1–2 m +5 m; THERMO-8; approve positive-Cv monotonic domain; draft |
| C3 Convenience | `mass_fractions_to_moles(y: &[T], molar_mass: &[T], n: &mut [T]) -> ()` | Mass-based feed specifications need conversion to the mole input used by System (PLAN units and spec/rocket_frozen.yaml mass sum). | G; V; caller masses, terms caller-owned | O normalized sums; X NumPy sums; P round trip and scaling | 1 m +5 m; THERMO-8; choose normalized mole fractions rather than moles per kg; draft |
| C4 Convenience | `mach_from_pressure_ratio(gamma: T, p_pc: T) -> T` | A measured static/stagnation pressure ratio should invert pressure_ratio_from_mach without an area-ratio solve (spec/rocket_gamma.yaml). | S; V; no data | O closed inverse; X SciPy root of forward relation; P round trip | 1 m +5 m; THERMO-8; accept zero Mach at equal pressures; draft |
| C5 Convenience | `oxidizer_ratio_from_equivalence(valence: &[T], fuel: &[T], oxidizer: &[T], phi: T) -> T` | Feed controllers specify phi and need the oxidizer/fuel ratio accepted by equivalence_ratio (spec/reaction.yaml). | G, T; V; caller compositions | O valence sums; X NumPy sums; P phi round trip | 1 m +5 m; THERMO-8; retain separated fuel/oxidizer valence restriction; draft |
| C6 Convenience | `equilibrium_uv(sys, u_r: T, volume_r: T, opt, n: &mut [T], work: &mut [T]) -> Equilibrium<T>` | Closed vessels need dissociation at fixed U and V rather than prescribed products (PLAN D12–D13, spec/flame.yaml). | G; V; caller coefficients | O joint element/energy equations; X constrained nonlinear root; P energy/elements/EOS | 2 m +5 m; THERMO-8; define volume_r=V p_ref/R, pressure N t/volume_r and workspace |
| S1 Sibling | `equilibrium_cp_r(sys, t: T, p_ratio: T, opt, n: &mut [T], work: &mut [T]) -> T` | Equilibrium heat capacity supports dissociating energy calculations (PLAN Later derivatives). | G; V; caller coefficients | O differentiated equilibrium equations; X central differences of independent equilibrium; P frozen limit | 2 m +5 m; THERMO-8; research derivative conditioning and error bounds first |
| S2 Sibling | `equilibrium_sound_speed(sys, molar_mass: &[T], t: T, p_ratio: T, opt, n: &mut [T], work: &mut [T]) -> T` | Equilibrium acoustic speed enables a physical sonic-state check (PLAN adjustment 4). | G; V; caller masses | O isentropic equilibrium derivative; X independent finite differences; P frozen limit | 2 m +5 m; THERMO-8; depends on derivative infrastructure and density convention |
| S3 Sibling | `equilibrium_hp_newton(sys, h_r: T, p_ratio: T, opt, n: &mut [T], work: &mut [T]) -> Equilibrium<T>` | A combined temperature Newton step may reduce nested solves (PLAN adjustment 5 and Later). | G; V; no data | O joint high-precision solve; X independent root; P agreement with HP | 2 m +5 m if public; THERMO-8; benchmark first; prefer internal optimization if API adds no value |
| S4 Sibling | `equilibrium_tp_phases(problem: &PhaseSystem<T, S>, t: T, p_ratio: T, opt, amounts: &mut [T], work: &mut [T]) -> PhaseEquilibrium<T>` | Condensate appearance matters when gas-only states are inadequate (PLAN adjustment 3 and Later). | G; V; phase data terms need owner check | O constrained minimum; X independent constrained optimization; P phase complementarity | 2 m research + at least 4 m core + binding multiples; THERMO-8; new phase model and active-set design |
| S5 Sibling | `equilibrium_tp_ions(problem: &ChargedSystem<T, S>, t: T, p_ratio: T, opt, n: &mut [T], work: &mut [T]) -> Equilibrium<T>` | High-temperature plasmas need charge balance and electron conventions (PLAN adjustment 3 and Later). | G; V; ion/electron data terms need check | O charge-constrained equilibrium; X independent root; P charge/element balance | 2 m research + at least 2 m core + binding multiples; THERMO-8; decide charge rows and electron standard state |
| S6 Sibling | `rocket_finite_chamber(problem: &FiniteChamber<T, S>, contraction: T, opt, work: &mut [T]) -> Rocket<T>` | Finite inlet velocity changes chamber and throat conditions (PLAN adjustment 4 and Later). | G, S; V; caller thermo | O coupled conservation; X independent nonlinear solve; P infinite-area limit | 2 m research + at least 2 m core + binding multiples; THERMO-8; define inlet constraints and branches |
| A1 Adjacent | `mixture_viscosity(transport: &[Transport<T>], x: &[T], t: T) -> T` | Flow calculations require viscous transport beyond ideal thermochemistry (PLAN Later transport). | T topic lead; V; transport correlation/data terms unchecked | O chosen mixing law; X independent formula; P pure-species limit | 2 m research + 1–2 m core +5 m; catalog transport-properties crate, exact shelf ID owner lookup; new correlation/data model |
| A2 Adjacent | `integrate_reactor(mechanism: &Mechanism<T>, state: &mut [T], dt: T, work: &mut [T]) -> ()` | Elementary rates alone do not advance a reacting state in time (spec/kinetics.yaml; PLAN Later kinetics). | T topic lead; V; mechanism terms unchecked | O high-precision time integration; X SciPy stiff solve; P conservation/positivity | 2 m research + at least 4 m core + binding multiples; catalog kinetics/ODE crate, exact shelf ID owner lookup; stiff solver needs separate approval |
| A3 Adjacent | `pressure_ratio(pressure_pa: T, reference_pa: T) -> T` | SI callers need the reference-pressure conversion explicit at the boundary (PLAN units and Later units). | G conventions; V; no data | O quotient; X NumPy quotient; P reference scaling | 1 m +5 m if separate public API; catalog units/conversion crate, exact shelf ID owner lookup; consider documentation example instead |

## Later-list reconciliation

PLAN.md gives no separate rationale for every deferred topic: where it lists only a
name, that is the reason recorded here, rather than an invented historical decision.

| PLAN entry | Stated reason and whether it still holds |
|---|---|
| Condensed species and ions | Adjustment 3 excludes them from 0.1; still holds for S4/S5 and requires new physical models. |
| Combined d ln T Newton system | Adjustment 5 chooses nested temperature roots with the same final state; still holds absent speed evidence (S3). |
| Equilibrium Cp, gamma, sound speed | Later deferral; adjustment 4 avoids equilibrium acoustic derivatives for throat finding; still holds. S1/S2 must derive equilibrium gamma from compressibility, not simply Cp/(Cp-N). |
| CJ detonations and shocks | Later deferral is partly stale: spec/cjdetonation.yaml and spec/normalshock.yaml mark one-gamma formulas implemented. Do not reschedule those functions. Variable-Cp or equilibrium versions need a separate future scope. |
| Finite-area combustors | Adjustment 4 fixes infinite-area chambers; still holds pending S6. |
| Transport properties | Adjustment 3 excludes transport; still holds, and A1 belongs to a catalog transport owner. |
| Chemical kinetics | Later deferral is partly stale: spec/kinetics.yaml specifies elementary rates. Mechanism integration A2 remains outside the present core. |
| Species data set | Adjustment 2 requires licence checks and owner decision; still holds. No data-bundling candidate is recommended before that decision. |
| Units | Later deferral; ratio conventions already exist; A3 should preferably be a boundary example or a units-crate function. |
| Python, C ABI, other languages | Later list is stale against dod.md D5's C/wasm/Go/ctypes inventory; verify actual parity before expanding, and scope pyo3 separately. |
| Calculator pages and platform matrix | Later deferral, not new numerical functions; keep as release/product work rather than inflate this candidate list. |

## Draft acceptance and implementation boundaries

The five proposed YAML files use the same fields as spec/ but are deliberately outside
its implemented-function checker. Their formulas are proposals from the repository's
mathematical conventions, not assertions extracted from unread books or reports.
Before promotion, each implementation row fixes operation order, domain, generated
rounding/conditioning scales and validation coverage without changing baseline fixtures.
Oracle preparation needs its own authorized paths: ordinary function rows cannot edit
tools/, tests/fixtures/ or tests/common/. No real-species tables are needed.

Each draft names its future Rust test and Given/When/Then checks. Include both types,
invalid scalars, shape mismatches, zero entries, range endpoints and overflow. Each new
test must finish in under one minute. Tests use independent generated references and
identities; no board reads, logfile reads or Petri changes are part of this work.
C/wasm/Go/ctypes/pyo3 rows follow core acceptance and preserve errors and units.

## Verification of this proposal

Document checks pass: 15 complete candidate rows, 15 ranked decisions, five YAML
specs with the baseline fields, O/X/P routes, both types and honest citation metadata.
The documents total fewer than 400 lines. The base diff contains only these documents
and the separately mandated session worker note.
The requested local-cache gate was run: it exited 2 at Perl syntax checks with
`Can't open perl script` / `No such file or directory`; the same step fails alone.
It did not reach `GATE GREEN`. Python Ruff also reported 21 findings in unchanged
files; Python tests passed (2248), as did wasm fixture replay (2196 rows).
These baseline gate issues are outside this docs-only row; no lint or code was changed.

## Ranked decisions before implementation (best first)

1. **C1 mixture_cv_r** — [draft](proposed/mixture_cv_r.yaml); decide whether finite nonpositive Cv is returned or rejected; proposed behavior is return the thermodynamic sum.
2. **C2 temperature_from_internal_energy** — [draft](proposed/temperature_from_internal_energy.yaml); approve the caller guarantee of positive Cv throughout the common interval and the oracle-preparation split.
3. **C3 mass_fractions_to_moles** — [draft](proposed/mass_fractions_to_moles.yaml); approve normalized output and finite unnormalized weights as input; choose an eventual name that makes normalization clear.
4. **C4 mach_from_pressure_ratio** — [draft](proposed/mach_from_pressure_ratio.yaml); approve Mach zero for p_pc=1 despite the forward function's strictly positive Mach domain.
5. **C5 oxidizer_ratio_from_equivalence** — [draft](proposed/oxidizer_ratio_from_equivalence.yaml); approve the inverse name and preserve present valence-sign restrictions.
6. **C6 equilibrium_uv** — fix volume units, pressure coupling and work-buffer contract before a two-row core split.
7. **S1 equilibrium_cp_r** — choose analytic constrained derivatives and their conditioning policy before drafting.
8. **S2 equilibrium_sound_speed** — complete S1 infrastructure and decide isentropic derivative and equilibrium-gamma conventions.
9. **S3 equilibrium_hp_newton** — obtain a benchmark case that justifies the extra solve path and decide public versus private API.
10. **S6 rocket_finite_chamber** — select inlet state constraints and contraction-branch behavior, then split research from conservation solves.
11. **A3 pressure_ratio** — ask the units catalog owner whether this merits an API rather than a documented quotient.
12. **S4 equilibrium_tp_phases** — approve phase types, phase-appearance research and caller-data terms before implementation planning.
13. **S5 equilibrium_tp_ions** — approve electron thermodynamics and signed charge conservation before implementation planning.
14. **A1 mixture_viscosity** — resolve the transport catalog shelf and correlation/data licences before any new source is read.
15. **A2 integrate_reactor** — resolve the kinetics/ODE catalog shelf, mechanism terms and stiff-integrator ownership before any dependency proposal.
