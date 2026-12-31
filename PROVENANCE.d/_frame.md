# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X of the dense solve (`numpy.linalg.solve`) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X of the equilibrium at fixed `T` and `p` (`scipy.optimize.root`, method `lm`) |
| Gordon, S. and McBride, B. J. (1994), NASA RP-1311 | as published | public report (cite, no text copied) | text | the equilibrium method and the rocket model; read later for the places in the register (see the fetched-sources table below); not read for the seed |
| McBride, Zehe and Gordon (2002), NASA TP-2002-211556 | as published | public report (cite, no text copied) | text | the 9-term polynomial form; not read for the seed (`read: none`) |
| The books in `spec/*.yaml` (Turns; Sutton and Biblarz; Golub and Van Loan) | as published | books (cite, no text copied) | text | not read for the seed (`read: none`), not on the machine of the seed session |
<!-- parts -->

The oracle environment of the owner (`ricemath-oracles`, Python 3.14.4 with mpmath 1.4.1, numpy
2.5.5 and scipy 1.18.1) was only called for values. The seed session did not read the source of
mpmath, numpy or scipy, and no code of them is in this repository.

The Rust code and the oracle are written new from the mathematics (ideal-gas thermodynamics, the
Lagrange conditions of the Gibbs-energy minimum, isentropic flow). The step-factor rule of the
equilibrium iteration in the stub doc of `src/equilibrium_tp.rs` was written from memory of the
method; it was compared with equations (3.1) to (3.3) of RP-1311 part 1 afterwards and agrees (`PLAN.md`, "Not measured or not done in the seed").

Not read and not to be read for this crate (plan row THERMO-8 names them as the existing tools):
the code of NASA CEA (Fortran, Apache-2.0) and of Cantera (C++ and Python, BSD-3-Clause). Their
data files (thermo.inp, the Cantera YAML data) were not read and are not in this repository; their
terms are not checked.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and
any other GPL or LGPL code. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL
library or of Numerical Recipes, did not read the source of NASA CEA, Cantera, mpmath, numpy or
scipy, while writing this repository. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

## Method citations

The [specs](spec/) record each citation below with `read: none` and `locator: missing`. No source text was read for these methods.

| Source | Used for | Read |
|---|---|---|
| Gordon, S. and McBride, B. J. (1994), *Computer Program for Calculation of Complex Chemical Equilibrium Compositions and Applications, I. Analysis*, NASA RP-1311 | species polynomials, ideal-gas mixtures, Gibbs equilibrium, rocket performance | none |
| McBride, B. J., Zehe, M. J. and Gordon, S. (2002), *NASA Glenn Coefficients for Calculating Thermodynamic Properties of Individual Species*, NASA TP-2002-211556 | the NASA 9-term form | none |
| Turns, S. R., *An Introduction to Combustion* | flame temperature, stoichiometry, equilibrium constants | none |
| Sutton, G. P. and Biblarz, O., *Rocket Propulsion Elements* | ideal rocket relations | none |
| Golub, G. H. and Van Loan, C. F., *Matrix Computations* | Gaussian elimination with partial pivoting | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| Gordon, S. and McBride, B. J. (1994), NASA RP-1311 part 1, https://ntrs.nasa.gov/api/citations/19950013764/downloads/19950013764.pdf, fetched 2026-12-22, sha256 6241ca2eece86c36edf82bc400039bc83f137223ebf1db7e3eb0186e6b23d097, local copy docs/sources/nasa-rp-1311-part1.pdf (not in git, not in the published package) | terms: NASA record states work of the US Government, public use permitted | equations only (not copied text): 2.49a to 2.49c, 2.50, 2.70 to 2.74 (equilibrium cp, volume derivatives, gamma_s, sound speed) and the linearised iteration conditions of section 2.4 | direct |

The reflected closed-end normal shock is derived in `src/reflected_shock.rs` from mass,
momentum and energy conservation with the final gas at rest. No source text was read
(`read: none`, `locator: missing`); no fitted constant is used.

## Condensed species and ions (2026-12-22)

NASA RP-1311 part 1, Gordon and McBride (1994), already fetched 2026-12-22:
https://ntrs.nasa.gov/api/citations/19950013764/downloads/19950013764.pdf
Local copy (not kept in git, ignored by `.gitignore`; fetch it from the link and compare the SHA-256): `docs/sources/nasa-rp-1311-part1.pdf`; SHA-256
`6241ca2eece86c36edf82bc400039bc83f137223ebf1db7e3eb0186e6b23d097`.
The document report form, field 12a, states “Unclassified - Unlimited”.
The existing record identifies US Government work and public use permission.
Used directly: section 2.3 (species potentials and reduced Gibbs iteration),
section 3.4, equation (3.7) (phase inclusion and removal), and section 3.7,
equation (3.12) (charge conservation). No species constants or code copied.
The Cargo include list excludes `docs/sources/`.

## Directly read report for the finite-area combustor

| Title | Address | Read date | SHA256 | Terms checked | Use |
|---|---|---|---|---|---|
| Gordon and McBride, NASA RP-1311, Part I: Analysis (1994) | https://ntrs.nasa.gov/api/citations/19950013764/downloads/19950013764.pdf | 2026-12-22 | 6241ca2eece86c36edf82bc400039bc83f137223ebf1db7e3eb0186e6b23d097 | Keeper-supplied NASA record: US Government work, public use permitted. Document report-data page, item 12a: Unclassified - Unlimited. No restriction on mathematical use appears in the document. | Chapter 6, sections 6.1, 6.2 and 6.4: equilibrium FAC assumptions; equations (6.1)-(6.5), (6.9), (6.11)-(6.14), (6.28), (6.32). Read directly; no code or species tables used. |

The supplied report is not kept in git. The register above holds its citation, link and SHA-256; a local copy may sit at `docs/sources/nasa-rp-1311-part1.pdf`.
The Cargo.toml package include list excludes `docs/sources/`.
The earlier no-download and `read: none` statements describe the seed session only.
