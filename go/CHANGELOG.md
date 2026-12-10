# Changelog

This file follows the form of https://keepachangelog.com/en/1.1.0/.

Each release is the git tag `go/v<version>`, for example `go/v0.1.1`.

## [0.1.1]

First Go release.

- Linear solver: `SolveDense`.
- Equilibrium: `EquilibriumWorkLen`, `EquilibriumTp`, `EquilibriumHp`, `EquilibriumSp`.
- Mixture functions: `MixtureCpR`, `MixtureHR`, `MixtureSR`, `MixtureUR`, `TemperatureFromEnthalpy`, `TemperatureFromEntropy`.
- Flame functions: `FlameTemperatureHp`, `FlameTemperatureUv`, `ExplosionPressureRatio`, `FlameTemperatureHpLoss`, `PreheatTemperatureHp`, `CjDetonation`.
- Stoichiometry: `ElementTotals`, `StoichiometricRatio`, `EquivalenceRatio`.
- Reactions: `ReactionHR`, `ReactionLnKp`, `ReactionSR`, `ReactionCpR`, `ReactionLnKc`, `ArrheniusRate`, `ReverseRateConstant`, `RateOfProgress`.
- Rocket functions: `FrozenGamma`, `FrozenSoundSpeed`, `RocketFrozen`, `CharacteristicVelocity`, `ThrustCoefficient`, `ExhaustVelocity`, `AreaRatioFromMach`, `PressureRatioFromMach`, `MachFromAreaRatio`, `NormalShock`, `MachFromShockPressureRatio`, `RocketShifting`.
- Types: `Thermo`, `Nasa7`, `Nasa9`, `System`, `Options`, `Equilibrium`, `Rocket` and the five error types.
