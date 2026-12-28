<?php

declare(strict_types=1);

// Errors, uncertain calls and the checks of arguments.

require __DIR__ . '/common.php';

use RiceMath\Combustion\Combustion as C;
use RiceMath\Combustion\CombustionException;
use RiceMath\Combustion\ErrorKind;
use RiceMath\Combustion\Measured;

// An input error carries the kind, the position, the field and the reason.
try {
    C::areaRatioFromMach(0.5, 2.0);
    failure('gamma 0.5 was accepted');
} catch (CombustionException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind is InvalidInput');
    check($e->argument === 1, 'argument is 1');
    check($e->field === 'gamma', 'field is gamma');
    check($e->reason !== '', 'reason is set');
    check(str_contains($e->getMessage(), 'gamma'), 'the message names the field');
}
throwsCombustion('mach below 1 is refused', fn () => C::normalShock(1.4, 0.5));

// The C helper functions.
check(C::errorKind(1 + 256 * 3) === 1, 'error_kind keeps the low byte');
check(C::errorKindName(1) === 'invalid_input', 'error_kind_name');
check(C::version() !== '', 'version is not empty');
check(ErrorKind::fromCode(2 + 256 * 5) === ErrorKind::OutOfRange, 'ErrorKind::fromCode');
check(ErrorKind::fromCode(250) === ErrorKind::UnknownError, 'an unknown code is UnknownError');

// An uncertain call gives the value of the plain call and a standard deviation.
$plain = C::arrheniusRate(1.0e10, 0.5, 8000.0, 1000.0);
$u = C::arrheniusRateU(new Measured(1.0e10, 1.0e9), Measured::exact(0.5), new Measured(8000.0, 50.0), new Measured(1000.0, 5.0));
check($u->value === $plain, 'the uncertain value has the bits of the plain value');
check($u->stdDev > 0.0 && $u->note === 0, 'the standard deviation is set and there is no note');
$exact = C::arrheniusRateU(Measured::exact(1.0e10), Measured::exact(0.5), Measured::exact(8000.0), Measured::exact(1000.0));
check($exact->stdDev === 0.0, 'exact inputs give std_dev 0');
throwsCombustion('negative std_dev', fn () => C::arrheniusRateU(new Measured(1.0e10, -1.0), Measured::exact(0.5), Measured::exact(8000.0), Measured::exact(1000.0)), ErrorKind::BadStdDev);

// Several outputs, the propagate form and the gradient.
$cj = C::cjDetonationU(new Measured(1.4, 0.01), new Measured(10.0, 0.1));
check($cj->mach->stdDev > 0.0, 'cj_detonation_u gives a std_dev for mach');
$p = C::arrheniusRatePropagate([1.0e10, 0.5, 8000.0, 1000.0], [1.0e9, 0.0, 50.0, 5.0], null, true);
check(count($p->values) === 1 && count($p->gradient ?? []) === 4, 'propagate gives one value and 4 partial derivatives');
near('propagate value', $p->values[0], $plain, 0.0);
check(C::arrheniusRatePropagate([1.0e10, 0.5, 8000.0, 1000.0], [0.0, 0.0, 0.0, 0.0])->gradient === null, 'no gradient when it is not asked for');
try {
    C::arrheniusRatePropagate([1.0], [1.0]);
    failure('a wrong length was accepted');
} catch (InvalidArgumentException) {
    // Expected: the package checks the length of the lists.
}
throwsCombustion('bad correlation', fn () => C::arrheniusRatePropagate([1.0e10, 0.5, 8000.0, 1000.0], [1.0, 0.0, 1.0, 1.0], array_fill(0, 16, 2.0)), ErrorKind::BadCorrelation);
check(C::noteText(1) !== '', 'note_text of near_limit');

// A float form takes the same PHP numbers.
near('float form', C::areaRatioFromMachF32(1.4, 2.0), 1.6875, 1e-6);
finish('errors');
