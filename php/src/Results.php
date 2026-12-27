<?php

// DO NOT EDIT: made by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Combustion;

/** Result of type `RmCombustionEquilibrium`. */
final readonly class Equilibrium
{
    public function __construct(
        public float $t,
        public float $nTotal,
        public int $iterations,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            t: $c->t,
            nTotal: $c->n_total,
            iterations: $c->iterations,
        );
    }
}

/** Result of type `RmCombustionEquilibrium_f32`. */
final readonly class EquilibriumF32
{
    public function __construct(
        public float $t,
        public float $nTotal,
        public int $iterations,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            t: $c->t,
            nTotal: $c->n_total,
            iterations: $c->iterations,
        );
    }
}

/** Result of type `RmCombustionEquilibriumDerivatives`. */
final readonly class EquilibriumDerivatives
{
    public function __construct(
        public Equilibrium $equilibrium,
        public float $cpR,
        public float $cvR,
        public float $dlnvDlnt,
        public float $dlnvDlnp,
        public float $gamma,
        public float $gammaS,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            equilibrium: Equilibrium::fromC($c->equilibrium),
            cpR: $c->cp_r,
            cvR: $c->cv_r,
            dlnvDlnt: $c->dlnv_dlnt,
            dlnvDlnp: $c->dlnv_dlnp,
            gamma: $c->gamma,
            gammaS: $c->gamma_s,
        );
    }
}

/** Result of type `RmCombustionEquilibriumDerivatives_f32`. */
final readonly class EquilibriumDerivativesF32
{
    public function __construct(
        public EquilibriumF32 $equilibrium,
        public float $cpR,
        public float $cvR,
        public float $dlnvDlnt,
        public float $dlnvDlnp,
        public float $gamma,
        public float $gammaS,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            equilibrium: EquilibriumF32::fromC($c->equilibrium),
            cpR: $c->cp_r,
            cvR: $c->cv_r,
            dlnvDlnt: $c->dlnv_dlnt,
            dlnvDlnp: $c->dlnv_dlnp,
            gamma: $c->gamma,
            gammaS: $c->gamma_s,
        );
    }
}

/** Result of type `RmCombustionDetonation`. */
final readonly class Detonation
{
    public function __construct(
        public float $mach,
        public float $pRatio,
        public float $rhoRatio,
        public float $tRatio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: $c->mach,
            pRatio: $c->p_ratio,
            rhoRatio: $c->rho_ratio,
            tRatio: $c->t_ratio,
        );
    }
}

/** Result of type `RmCombustionDetonation_f32`. */
final readonly class DetonationF32
{
    public function __construct(
        public float $mach,
        public float $pRatio,
        public float $rhoRatio,
        public float $tRatio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: $c->mach,
            pRatio: $c->p_ratio,
            rhoRatio: $c->rho_ratio,
            tRatio: $c->t_ratio,
        );
    }
}

/** Result of type `RmCombustionReflectedShock`. */
final readonly class ReflectedShock
{
    public function __construct(
        public float $mach,
        public float $pRatio,
        public float $rhoRatio,
        public float $tRatio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: $c->mach,
            pRatio: $c->p_ratio,
            rhoRatio: $c->rho_ratio,
            tRatio: $c->t_ratio,
        );
    }
}

/** Result of type `RmCombustionReflectedShock_f32`. */
final readonly class ReflectedShockF32
{
    public function __construct(
        public float $mach,
        public float $pRatio,
        public float $rhoRatio,
        public float $tRatio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: $c->mach,
            pRatio: $c->p_ratio,
            rhoRatio: $c->rho_ratio,
            tRatio: $c->t_ratio,
        );
    }
}

/** Result of type `RmCombustionCombustorState`. */
final readonly class CombustorState
{
    public function __construct(
        public float $t,
        public float $pRatio,
        public float $velocity,
        public float $nTotal,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            t: $c->t,
            pRatio: $c->p_ratio,
            velocity: $c->velocity,
            nTotal: $c->n_total,
        );
    }
}

/** Result of type `RmCombustionRocket`. */
final readonly class Rocket
{
    public function __construct(
        public float $tChamber,
        public float $tThroat,
        public float $ptPc,
        public float $tExit,
        public float $velocityExit,
        public float $areaRatio,
        public float $cstar,
        public float $cf,
        public float $ispVacuum,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            tChamber: $c->t_chamber,
            tThroat: $c->t_throat,
            ptPc: $c->pt_pc,
            tExit: $c->t_exit,
            velocityExit: $c->velocity_exit,
            areaRatio: $c->area_ratio,
            cstar: $c->cstar,
            cf: $c->cf,
            ispVacuum: $c->isp_vacuum,
        );
    }
}

/** Result of type `RmCombustionFiniteAreaRocket`. */
final readonly class FiniteAreaRocket
{
    public function __construct(
        public CombustorState $injector,
        public CombustorState $combustor,
        public float $pInfRatio,
        public Rocket $rocket,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            injector: CombustorState::fromC($c->injector),
            combustor: CombustorState::fromC($c->combustor),
            pInfRatio: $c->p_inf_ratio,
            rocket: Rocket::fromC($c->rocket),
        );
    }
}

/** Result of type `RmCombustionCombustorState_f32`. */
final readonly class CombustorStateF32
{
    public function __construct(
        public float $t,
        public float $pRatio,
        public float $velocity,
        public float $nTotal,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            t: $c->t,
            pRatio: $c->p_ratio,
            velocity: $c->velocity,
            nTotal: $c->n_total,
        );
    }
}

/** Result of type `RmCombustionRocket_f32`. */
final readonly class RocketF32
{
    public function __construct(
        public float $tChamber,
        public float $tThroat,
        public float $ptPc,
        public float $tExit,
        public float $velocityExit,
        public float $areaRatio,
        public float $cstar,
        public float $cf,
        public float $ispVacuum,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            tChamber: $c->t_chamber,
            tThroat: $c->t_throat,
            ptPc: $c->pt_pc,
            tExit: $c->t_exit,
            velocityExit: $c->velocity_exit,
            areaRatio: $c->area_ratio,
            cstar: $c->cstar,
            cf: $c->cf,
            ispVacuum: $c->isp_vacuum,
        );
    }
}

/** Result of type `RmCombustionFiniteAreaRocket_f32`. */
final readonly class FiniteAreaRocketF32
{
    public function __construct(
        public CombustorStateF32 $injector,
        public CombustorStateF32 $combustor,
        public float $pInfRatio,
        public RocketF32 $rocket,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            injector: CombustorStateF32::fromC($c->injector),
            combustor: CombustorStateF32::fromC($c->combustor),
            pInfRatio: $c->p_inf_ratio,
            rocket: RocketF32::fromC($c->rocket),
        );
    }
}

/** Result of type `RmCombustionShock`. */
final readonly class Shock
{
    public function __construct(
        public float $mach,
        public float $pRatio,
        public float $rhoRatio,
        public float $tRatio,
        public float $p0Ratio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: $c->mach,
            pRatio: $c->p_ratio,
            rhoRatio: $c->rho_ratio,
            tRatio: $c->t_ratio,
            p0Ratio: $c->p0_ratio,
        );
    }
}

/** Result of type `RmCombustionShock_f32`. */
final readonly class ShockF32
{
    public function __construct(
        public float $mach,
        public float $pRatio,
        public float $rhoRatio,
        public float $tRatio,
        public float $p0Ratio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: $c->mach,
            pRatio: $c->p_ratio,
            rhoRatio: $c->rho_ratio,
            tRatio: $c->t_ratio,
            p0Ratio: $c->p0_ratio,
        );
    }
}

/** Result of type `rm_measured_out`. */
final readonly class MeasuredOut
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            value: $c->value,
            stdDev: $c->std_dev,
            note: $c->note,
        );
    }
}

/** Result of type `rm_measured_out_f32`. */
final readonly class MeasuredOutF32
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            value: $c->value,
            stdDev: $c->std_dev,
            note: $c->note,
        );
    }
}

/** Result of type `RmCombustionDetonationU`. */
final readonly class DetonationU
{
    public function __construct(
        public MeasuredOut $mach,
        public MeasuredOut $pRatio,
        public MeasuredOut $rhoRatio,
        public MeasuredOut $tRatio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: MeasuredOut::fromC($c->mach),
            pRatio: MeasuredOut::fromC($c->p_ratio),
            rhoRatio: MeasuredOut::fromC($c->rho_ratio),
            tRatio: MeasuredOut::fromC($c->t_ratio),
        );
    }
}

/** Result of type `RmCombustionDetonationU_f32`. */
final readonly class DetonationUF32
{
    public function __construct(
        public MeasuredOutF32 $mach,
        public MeasuredOutF32 $pRatio,
        public MeasuredOutF32 $rhoRatio,
        public MeasuredOutF32 $tRatio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: MeasuredOutF32::fromC($c->mach),
            pRatio: MeasuredOutF32::fromC($c->p_ratio),
            rhoRatio: MeasuredOutF32::fromC($c->rho_ratio),
            tRatio: MeasuredOutF32::fromC($c->t_ratio),
        );
    }
}

/** Result of type `RmCombustionReflectedShockU`. */
final readonly class ReflectedShockU
{
    public function __construct(
        public MeasuredOut $mach,
        public MeasuredOut $pRatio,
        public MeasuredOut $rhoRatio,
        public MeasuredOut $tRatio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: MeasuredOut::fromC($c->mach),
            pRatio: MeasuredOut::fromC($c->p_ratio),
            rhoRatio: MeasuredOut::fromC($c->rho_ratio),
            tRatio: MeasuredOut::fromC($c->t_ratio),
        );
    }
}

/** Result of type `RmCombustionReflectedShockU_f32`. */
final readonly class ReflectedShockUF32
{
    public function __construct(
        public MeasuredOutF32 $mach,
        public MeasuredOutF32 $pRatio,
        public MeasuredOutF32 $rhoRatio,
        public MeasuredOutF32 $tRatio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: MeasuredOutF32::fromC($c->mach),
            pRatio: MeasuredOutF32::fromC($c->p_ratio),
            rhoRatio: MeasuredOutF32::fromC($c->rho_ratio),
            tRatio: MeasuredOutF32::fromC($c->t_ratio),
        );
    }
}

/** Result of type `RmCombustionShockU`. */
final readonly class ShockU
{
    public function __construct(
        public MeasuredOut $mach,
        public MeasuredOut $pRatio,
        public MeasuredOut $rhoRatio,
        public MeasuredOut $tRatio,
        public MeasuredOut $p0Ratio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: MeasuredOut::fromC($c->mach),
            pRatio: MeasuredOut::fromC($c->p_ratio),
            rhoRatio: MeasuredOut::fromC($c->rho_ratio),
            tRatio: MeasuredOut::fromC($c->t_ratio),
            p0Ratio: MeasuredOut::fromC($c->p0_ratio),
        );
    }
}

/** Result of type `RmCombustionShockU_f32`. */
final readonly class ShockUF32
{
    public function __construct(
        public MeasuredOutF32 $mach,
        public MeasuredOutF32 $pRatio,
        public MeasuredOutF32 $rhoRatio,
        public MeasuredOutF32 $tRatio,
        public MeasuredOutF32 $p0Ratio,
    ) {
    }

    /** Read the C struct. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            mach: MeasuredOutF32::fromC($c->mach),
            pRatio: MeasuredOutF32::fromC($c->p_ratio),
            rhoRatio: MeasuredOutF32::fromC($c->rho_ratio),
            tRatio: MeasuredOutF32::fromC($c->t_ratio),
            p0Ratio: MeasuredOutF32::fromC($c->p0_ratio),
        );
    }
}

/** The result of a `...Propagate` call: one entry for each output. */
final readonly class Propagated
{
    /**
     * @param list<float> $values the output values
     * @param list<float> $stdDevs the standard deviation of each output
     * @param list<int> $notes the note of each output; 0 means nothing to report
     * @param list<float>|null $gradient outputs x inputs, row-major, or null
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public ?array $gradient,
    ) {
    }
}
