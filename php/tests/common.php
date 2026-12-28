<?php

declare(strict_types=1);

// Helpers of the plain test programs. A test program exits with 1 when a check fails.

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($no): $text in $file:$line\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

define('REPO', dirname(__DIR__, 2));

/** @var int $FAILURES */
$GLOBALS['FAILURES'] = 0;

/** Report one failed check. */
function failure(string $what): void
{
    $GLOBALS['FAILURES']++;
    fwrite(STDERR, "FAIL: $what\n");
}

/** Check that a condition holds. */
function check(bool $condition, string $what): void
{
    if (!$condition) {
        failure($what);
    }
}

/** Check that two numbers agree within a limit. */
function near(string $what, float $got, float $want, float $limit): void
{
    if (!(abs($got - $want) <= $limit)) {
        failure("$what: got $got want $want limit $limit");
    }
}

/** Check that a call throws a CombustionException of the given kind (any kind when null). */
function throwsCombustion(string $what, callable $call, ?RiceMath\Combustion\ErrorKind $kind = null): void
{
    try {
        $call();
    } catch (RiceMath\Combustion\CombustionException $e) {
        check($kind === null || $e->kind === $kind, "$what: kind {$e->kind->name}");
        return;
    }
    failure("$what: no exception");
}

/** Finish the program: print the result and exit with 1 when a check failed. */
function finish(string $name): never
{
    if ($GLOBALS['FAILURES'] > 0) {
        fwrite(STDERR, "$name: " . $GLOBALS['FAILURES'] . " checks failed\n");
        exit(1);
    }
    echo "$name ok\n";
    exit(0);
}

/**
 * Read a tab-separated file; skip comment lines and the header line.
 *
 * @return list<list<string>>
 */
function rows(string $path, string $headerStart): array
{
    $lines = file($path, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES);
    if ($lines === false) {
        fwrite(STDERR, "cannot read $path\n");
        exit(1);
    }
    $out = [];
    foreach ($lines as $line) {
        if (str_starts_with($line, '#') || str_starts_with($line, $headerStart)) {
            continue;
        }
        $out[] = explode("\t", $line);
    }
    return $out;
}

/**
 * Split a comma list into numbers.
 *
 * @return list<float>
 */
function nums(string $s): array
{
    return array_map('floatval', explode(',', $s));
}

/**
 * Split a `key=value;key=value` field.
 *
 * @return array<string, string>
 */
function inputs(string $s): array
{
    $out = [];
    foreach (explode(';', $s) as $kv) {
        [$k, $v] = explode('=', $kv, 2);
        $out[$k] = $v;
    }
    return $out;
}

/**
 * Read the nasa7 species of the replay data.
 *
 * @return array<string, array{coef: list<list<float>>, t: list<float>, formula: array<string, float>, mass: float}>
 */
function species(): array
{
    $out = [];
    foreach (rows(REPO . '/tests/fixtures/species.tsv', 'name') as $f) {
        if ($f[1] !== 'nasa7') {
            continue;
        }
        $halves = explode('|', $f[5]);
        $formula = [];
        foreach (explode(',', $f[2]) as $part) {
            [$e, $c] = explode(':', $part);
            $formula[$e] = (float) $c;
        }
        $out[$f[0]] = ['coef' => [nums($halves[0]), nums($halves[1])], 't' => nums($f[4]), 'formula' => $formula, 'mass' => (float) $f[3]];
    }
    return $out;
}

/**
 * One property of a nasa7 species.
 *
 * @param array{coef: list<list<float>>, t: list<float>} $s
 */
function nasa7(array $s, int $quantity, float $t): float
{
    $a = $s['coef'][$t < $s['t'][1] ? 0 : 1];
    $cp = $a[0] + $t * ($a[1] + $t * ($a[2] + $t * ($a[3] + $t * $a[4])));
    $h = $a[0] + $t * ($a[1] / 2 + $t * ($a[2] / 3 + $t * ($a[3] / 4 + $t * $a[4] / 5))) + $a[5] / $t;
    $sr = $a[0] * log($t) + $t * ($a[1] + $t * ($a[2] / 2 + $t * ($a[3] / 3 + $t * $a[4] / 4))) + $a[6];
    return match ($quantity) {
        0 => $cp,
        1 => $h,
        2 => $sr,
        default => $h - $sr,
    };
}

/** Round a number to a single-precision float. */
function f32(float $x): float
{
    return unpack('f', pack('f', $x))[1];
}
