<?php

declare(strict_types=1);

namespace RiceMath\Combustion;

/**
 * One species. `eval(int $quantity, float $t): float` gives one property at the temperature `$t`
 * in K. The quantity is 0 for cp/R, 1 for h/(R T), 2 for s/R and 3 for g/(R T).
 */
final readonly class Thermo
{
    /** @param \Closure(int, float): float $eval */
    public function __construct(
        public float $tLow,
        public float $tHigh,
        public \Closure $eval,
    ) {
    }
}

/**
 * The species of a problem: the species, the formula matrix (elements x species, row-major)
 * and the element totals `b`.
 */
final readonly class System
{
    /**
     * @param list<Thermo> $thermo
     * @param list<float> $formula
     * @param list<float> $b
     */
    public function __construct(
        public array $thermo,
        public array $formula,
        public array $b,
    ) {
    }
}

/** The options of a solver: the tolerance and the largest number of iterations. */
final readonly class Options
{
    public function __construct(
        public float $tol,
        public int $maxIter,
    ) {
    }
}

/** A number with a standard deviation (the same unit as the value). 0 is an exact input. */
final readonly class Measured
{
    public function __construct(
        public float $value,
        public float $stdDev,
    ) {
    }

    /** Make an exact input. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
