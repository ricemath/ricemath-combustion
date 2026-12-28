<?php

declare(strict_types=1);

namespace RiceMath\Combustion;

/** Holds what must stay alive during one C call, and the first error of a callback. */
final class Keep
{
    /** @var list<mixed> */
    public array $items = [];
    public ?\Throwable $error = null;
}

/** Loads the C library and moves data between PHP and C. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the FFI object. The first call loads the C library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** The file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_combustion_capi.dylib',
            'Windows' => 'ricemath_combustion_capi.dll',
            default => 'libricemath_combustion_capi.so',
        };
    }

    /**
     * Return the places that the loader tries, in order: the variable RICEMATH_COMBUSTION_LIB,
     * the folder php/lib/, then the search of the system (the bare file name).
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_COMBUSTION_LIB');
        if ($env !== false && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw CombustionException::libraryNotFound('the PHP extension ffi is not loaded');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw CombustionException::libraryNotFound('cannot read declarations.h');
        }
        $tried = [];
        foreach (self::candidates() as $path) {
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw CombustionException::libraryNotFound('tried: ' . implode('; ', $tried));
    }

    /** Throw the callback error, or the error of a bad status. */
    public static function check(int $status, \FFI\CData $detail, Keep $keep): void
    {
        if ($keep->error !== null) {
            throw $keep->error;
        }
        if ($status !== 0) {
            throw CombustionException::fromDetail($status, $detail);
        }
    }

    /**
     * Make a C array of at least one element from a PHP list.
     *
     * @param array<int|string, int|float> $values
     */
    public static function floats(string $ctype, array $values): \FFI\CData
    {
        $arr = self::ffi()->new($ctype . '[' . max(1, count($values)) . ']');
        $i = 0;
        foreach ($values as $v) {
            $arr[$i++] = $v;
        }
        return $arr;
    }

    /** Make a zero C array. */
    public static function buffer(string $ctype, int $n): \FFI\CData
    {
        return self::ffi()->new($ctype . '[' . max(1, $n) . ']');
    }

    /**
     * Read the first `$n` elements of a C array.
     *
     * @return list<int|float>
     */
    public static function read(\FFI\CData $arr, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $arr[$i];
        }
        return $out;
    }

    /**
     * Check the length of an input list.
     *
     * @param array<int|string, mixed>|null $values
     */
    public static function expectLength(string $name, ?array $values, int $n): void
    {
        if ($values !== null && count($values) !== $n) {
            throw new \InvalidArgumentException("$name must have $n numbers, it has " . count($values));
        }
    }

    /**
     * Make the C array of species of a list of Thermo objects.
     *
     * @param array<int|string, mixed> $list
     */
    public static function thermo(string $ctype, array $list, Keep $keep): \FFI\CData
    {
        $arr = self::ffi()->new($ctype . '[' . max(1, count($list)) . ']');
        $i = 0;
        foreach ($list as $sp) {
            if (!$sp instanceof Thermo) {
                throw new \InvalidArgumentException('each species must be a Thermo object');
            }
            $eval = $sp->eval;
            $arr[$i]->t_low = $sp->tLow;
            $arr[$i]->t_high = $sp->tHigh;
            $arr[$i]->eval = static function ($ctx, int $q, float $t) use ($eval, $keep): float {
                try {
                    return (float) $eval($q, $t);
                } catch (\Throwable $e) {
                    $keep->error ??= $e;
                    return NAN;
                }
            };
            $i++;
        }
        $keep->items[] = $arr;
        return $arr;
    }

    /** Make the C struct of a System. */
    public static function system(string $ctype, string $thermoType, System $s, Keep $keep): \FFI\CData
    {
        $real = str_ends_with($ctype, '_f32') ? 'float' : 'double';
        $c = self::ffi()->new($ctype);
        $thermo = self::thermo($thermoType, $s->thermo, $keep);
        $formula = self::floats($real, $s->formula);
        $b = self::floats($real, $s->b);
        $keep->items[] = [$thermo, $formula, $b];
        $c->thermo = \FFI::addr($thermo[0]);
        $c->thermo_len = count($s->thermo);
        $c->formula = \FFI::addr($formula[0]);
        $c->formula_len = count($s->formula);
        $c->b = \FFI::addr($b[0]);
        $c->b_len = count($s->b);
        return $c;
    }

    /** Make the C struct of an Options object. */
    public static function options(string $ctype, Options $o): \FFI\CData
    {
        $c = self::ffi()->new($ctype);
        $c->tol = $o->tol;
        $c->max_iter = $o->maxIter;
        return $c;
    }

    /** Make the C struct of a Measured object. */
    public static function measured(string $ctype, Measured $m): \FFI\CData
    {
        $c = self::ffi()->new($ctype);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /**
     * Make the work space of an equilibrium or rocket call.
     *
     * @return array{0: \FFI\CData, 1: int}
     */
    public static function workspace(string $real, string $lenFunction, System $system): array
    {
        $ffi = self::ffi();
        $len = $ffi->new('size_t[1]');
        $detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->$lenFunction(count($system->b), count($system->thermo), $len, $detail);
        self::check($status, $detail[0], new Keep());
        $n = (int) $len[0];
        return [self::buffer($real, $n), $n];
    }
}
