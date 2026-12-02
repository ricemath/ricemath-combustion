package combustion

import (
	"errors"
	"fmt"
)

// Error categories match the Rust Error variants.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrOutOfRange    = errors.New("out of range")
	ErrNoSolution    = errors.New("no solution")
	ErrNoConvergence = errors.New("no convergence")
	ErrSingular      = errors.New("singular")
)

// InvalidInputError identifies an invalid argument and its reason.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is this error's category.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// OutOfRangeError identifies a temperature outside the species data range.
type OutOfRangeError struct{ Name string }

func (e *OutOfRangeError) Error() string {
	return e.Name + " is outside the temperature range of the species data"
}

// Is reports whether target is this error's category.
func (e *OutOfRangeError) Is(target error) bool { return target == ErrOutOfRange }

// NoSolutionError describes a problem with no solution within the data range.
type NoSolutionError struct{ Reason string }

func (e *NoSolutionError) Error() string { return "no solution: " + e.Reason }

// Is reports whether target is this error's category.
func (e *NoSolutionError) Is(target error) bool { return target == ErrNoSolution }

// NoConvergenceError records the number of iterations made.
type NoConvergenceError struct{ Iterations uint32 }

func (e *NoConvergenceError) Error() string {
	return fmt.Sprintf("no convergence after %d iterations", e.Iterations)
}

// Is reports whether target is this error's category.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }

// SingularError reports a singular linear system.
type SingularError struct{}

func (e *SingularError) Error() string { return "the linear system is singular" }

// Is reports whether target is this error's category.
func (e *SingularError) Is(target error) bool { return target == ErrSingular }
