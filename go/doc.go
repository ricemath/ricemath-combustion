// Package combustion calculates ideal-gas combustion thermochemistry and
// ideal rocket performance. It is a port of the Rust crate ricemath-combustion
// in this repository. The caller supplies the species coefficients. The
// package holds no species data.
//
// Temperatures are in K. Enthalpies and entropies are divided by the gas
// constant R (K and dimensionless per mole). Pressures are ratios to the
// species reference pressure. Velocities are in m/s with molar masses in kg/mol.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Functions
//
// The package has equilibrium solvers at fixed temperature and pressure
// ([EquilibriumTp]), at fixed enthalpy ([EquilibriumHp]) and at fixed entropy
// ([EquilibriumSp]). It has mixture functions ([MixtureCpR], [MixtureHR],
// [MixtureSR]), flame temperature functions ([FlameTemperatureHp]), reaction
// functions ([ReactionLnKp]), pressure-dependent rates
// ([FalloffRateLindemann], [FalloffRateTroe], [FalloffRateSri]) and rocket
// functions ([RocketFrozen], [RocketShifting]). The function [SolveDense]
// solves a dense linear system.
//
// # Types
//
// Each function takes float32 or float64 through the type set [Float]. The
// caller gives species data through the [Thermo] interface. The types [Nasa7]
// and [Nasa9] implement it. Build a [System] with [NewSystem]. Get default
// settings from [DefaultOptions].
//
// # Errors
//
// Each function returns an error value. Test an error with [errors.Is] and one
// of the sentinels: [ErrInvalidInput], [ErrOutOfRange], [ErrNoSolution],
// [ErrNoConvergence] or [ErrSingular]. Read the details with [errors.As] and
// the error types, for example [SingularError].
//
// # Examples
//
// The file example_test.go in this module holds runnable examples. They show
// on pkg.go.dev. The file README.md of this module shows the first one.
package combustion
