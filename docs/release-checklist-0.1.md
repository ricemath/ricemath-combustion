# Owner checklist for release 0.1

Nothing is published by this change. Before the first publish, the owner should:

- Check the project licence and confirm it is correct for release.
- Check data terms before adding any species data set. No species data ships in 0.1.
- Review `PLAN.md`, including all open points below.
- Set `publish = true` in `Cargo.toml` only when ready to publish.
- Review `cargo package --list` and confirm package contents.
- Run `cargo publish --dry-run`.
- Create the release tag after the owner approves the package.

## Open points from the plan

The plan records these items as not measured or not done in the seed:

- Iterative fixture tolerances were not measured by a float mirror; tests prove oracle values
  meet bounds and broken values fail.
- Synthetic species have no comparison with CEA or published tables.
- Equilibrium step-factor constants came from memory, not a read report.
- No build used the declared Rust 1.85 MSRV.
- No CI workflow exists; adding one is an owner step.
- Runtime speed is not measured.

Plan adjustments for 0.1:

1. Release scope uses eight medium function rows in place of one large row.
2. Species data is omitted because source data terms were not checked; callers provide coefficients.
3. Condensed species, ions, and transport properties are deferred.
4. Rocket performance uses the infinite-area-chamber model and golden-section search for the throat.
5. `equilibrium_hp` and `equilibrium_sp` wrap `equilibrium_tp` in a temperature root search.
6. Equivalence ratio uses separate fuel and oxidizer valence sums; mixed signs in one part are out
   of scope.
7. `solve_dense` and `System` were added to support the Newton systems and equilibrium problem.

## Gate result

Pending. Record the gate result and source head after the final gate run.
