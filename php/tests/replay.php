<?php

declare(strict_types=1);

// Replay the data that the Java tests replay, with the same tolerances: double and float.

require __DIR__ . '/common.php';

use RiceMath\Combustion\Combustion as C;
use RiceMath\Combustion\Options;
use RiceMath\Combustion\System;
use RiceMath\Combustion\Thermo;

$all = species();
$replayed = [];

/** @param array<string, array<string, mixed>> $all */
function thermoList(array $all, string $names): array
{
    $out = [];
    foreach (explode(',', $names) as $n) {
        $s = $all[$n];
        $out[] = new Thermo($s['t'][0], $s['t'][2], fn (int $q, float $t): float => nasa7($s, $q, $t));
    }
    return $out;
}

/** Call the PHP method for one row of cases.tsv; return null when the function is not replayed. */
function callRow(string $fn, array $in, string $index, array $all): ?float
{
    $d = static fn (string $k): float => (float) $in[$k];
    switch ($fn) {
        case 'area_ratio_from_mach':
            return C::areaRatioFromMach($d('gamma'), $d('mach'));
        case 'pressure_ratio_from_mach':
            return C::pressureRatioFromMach($d('gamma'), $d('mach'));
        case 'mach_from_area_ratio':
            return C::machFromAreaRatio($d('gamma'), $d('area_ratio'), (int) ($d('supersonic') != 0));
        case 'characteristic_velocity':
            return C::characteristicVelocity($d('gamma'), $d('r_specific'), $d('t_c'));
        case 'exhaust_velocity':
            return C::exhaustVelocity($d('gamma'), $d('r_specific'), $d('t_c'), $d('pe_pc'));
        case 'thrust_coefficient':
            return C::thrustCoefficient($d('gamma'), $d('pe_pc'), $d('pa_pc'), $d('area_ratio'));
        case 'equivalence_ratio':
            return C::equivalenceRatio(nums($in['valence']), nums($in['fuel']), nums($in['oxidizer']), $d('ratio'));
        case 'stoichiometric_ratio':
            return C::stoichiometricRatio(nums($in['valence']), nums($in['fuel']), nums($in['oxidizer']));
        case 'equilibrium_work_len':
            return (float) C::equilibriumWorkLen((int) $d('n_elements'), (int) $d('n_species'));
        case 'mixture_cp_r':
            return C::mixtureCpR(thermoList($all, $in['species']), nums($in['n']), $d('t'));
        case 'mixture_h_r':
            return C::mixtureHR(thermoList($all, $in['species']), nums($in['n']), $d('t'));
        case 'mixture_u_r':
            return C::mixtureUR(thermoList($all, $in['species']), nums($in['n']), $d('t'));
        case 'mixture_s_r':
            return C::mixtureSR(thermoList($all, $in['species']), nums($in['n']), $d('t'), $d('p_ratio'));
        case 'frozen_gamma':
            return C::frozenGamma(thermoList($all, $in['species']), nums($in['n']), $d('t'));
        case 'solve_dense':
            $a = nums($in['a']);
            $b = nums($in['b']);
            C::solveDense(count($b), $a, $b);
            return $b[(int) substr($index, 2)];
        case 'element_totals':
            $elements = explode(',', $in['elements']);
            $names = explode(',', $in['species']);
            $formula = [];
            foreach ($elements as $e) {
                foreach ($names as $s) {
                    $formula[] = $all[$s]['formula'][$e] ?? 0.0;
                }
            }
            $b = array_fill(0, count($elements), 0.0);
            C::elementTotals($formula, nums($in['n']), $b);
            foreach ($elements as $i => $e) {
                if ($index === "b:$e") {
                    return $b[$i];
                }
            }
            throw new RuntimeException("index $index");
        case 'rocket_frozen':
            $r = C::rocketFrozen(thermoList($all, $in['species']), nums($in['n']), nums($in['molar_mass']), $d('t_c'), $d('pc_pe'));
            return $r->{lcfirst(str_replace('_', '', ucwords($index, '_')))};
        case 'rocket_shifting':
            $sys = systemOf($all, $in);
            $n = array_fill(0, count($sys->thermo), 0.0);
            $r = C::rocketShifting($sys, nums($in['molar_mass']), $d('h_r'), $d('pc_ratio'), $d('pc_pe'), new Options(sqrt(PHP_FLOAT_EPSILON), 200), $n);
            return $r->{lcfirst(str_replace('_', '', ucwords($index, '_')))};
        case 'flame_temperature_hp':
            return C::flameTemperatureHp(thermoList($all, $in['species']), nums($in['reactants']), $d('t_reactants'), nums($in['products']));
        case 'flame_temperature_uv':
            return C::flameTemperatureUv(thermoList($all, $in['species']), nums($in['reactants']), $d('t_reactants'), nums($in['products']));
        default:
            return null;
    }
}

// 1. tests/fixtures/cases.tsv, double.
$counts = [];
foreach (rows(REPO . '/tests/fixtures/cases.tsv', 'function') as $f) {
    if ($f[2] !== '-' || $f[5] !== '-') {
        continue;
    }
    $got = callRow($f[0], inputs($f[3]), $f[4], $all);
    if ($got === null) {
        continue;
    }
    $unit = $f[8] === 'eps' ? PHP_FLOAT_EPSILON : 1.0;
    $limit = (float) $f[10] * $unit * (float) $f[9];
    $counts[$f[0]] = ($counts[$f[0]] ?? 0) + 1;
    near("{$f[0]} {$f[1]} {$f[3]}", $got, (float) $f[6], $limit);
}
check(count($counts) >= 14, 'too few functions replayed: ' . count($counts));
foreach (array_keys($counts) as $name) {
    $replayed[$name] = true;
}

// 2. Reflected shock, double and float.
foreach ([false, true] as $single) {
    $eps = $single ? 2 ** -23 : PHP_FLOAT_EPSILON;
    $suffix = $single ? '_f32' : '';
    $rows = rows(REPO . "/tests/data/reflected_shock$suffix.tsv", 'function');
    check(count($rows) > 0, 'no reflected shock rows');
    foreach ($rows as $c) {
        $r = $single ? C::reflectedShockF32((float) $c[1], (float) $c[2]) : C::reflectedShock((float) $c[1], (float) $c[2]);
        $values = [$r->mach, $r->pRatio, $r->rhoRatio, $r->tRatio];
        $oracle = nums($c[3]);
        $scale = nums($c[4]);
        foreach ($values as $i => $v) {
            near("reflected shock$suffix {$c[1]} {$c[2]}", $v, $oracle[$i], 32 * $eps * $scale[$i]);
        }
    }
    throwsCombustion("reflected shock$suffix invalid", fn () => $single ? C::reflectedShockF32(1.4, 0.0) : C::reflectedShock(1.4, 0.0));
}
$replayed['reflected_shock'] = true;

// 3. Finite-area rocket, double and float, default options and explicit options.
foreach ([false, true] as $single) {
    $suffix = $single ? '_f32' : '';
    $round = $single ? 'f32' : static fn (float $x): float => $x;
    foreach (rows(REPO . "/tests/data/rocket_finite_area$suffix.tsv", 'function') as $c) {
        $coef = $c[1] === '0' ? [[3.5, 0, 0, 0, 0, 0, 0]] : [[3.5, .0001, 0, 0, 0, 0, 0], [4, .0002, 0, 0, 0, 1000, -3]];
        $args = [(float) $c[3], (float) $c[4], (float) $c[5], (float) $c[2]];
        $oracle = nums($c[6]);
        $rtol = (float) $c[8];
        $plain = null;
        foreach ([false, true] as $explicit) {
            $thermo = [];
            foreach ($coef as $a) {
                $a = array_map(static fn ($x): float => $round((float) $x), $a);
                $sp = ['coef' => [$a, $a], 't' => [100.0, 1000.0, 6000.0]];
                $thermo[] = new Thermo(100.0, 6000.0, fn (int $q, float $t): float => nasa7($sp, $q, $t));
            }
            $k = count($thermo);
            $sys = new System($thermo, array_fill(0, $k, 1.0), [1.0]);
            $mass = array_fill(0, $k, $single ? f32(0.028) : 0.028);
            $tol = $single ? sqrt(2 ** -23) : sqrt(PHP_FLOAT_EPSILON);
            $run = function (float $area) use ($single, $explicit, $sys, $mass, $args, $tol, $k): array {
                $ni = $nc = $ne = array_fill(0, $k, 0.0);
                $options = new Options($tol, 200);
                $r = match ([$single, $explicit]) {
                    [false, false] => C::rocketFiniteArea($sys, $mass, $args[0], $args[1], $args[2], $area, $ni, $nc, $ne),
                    [false, true] => C::rocketFiniteAreaWithOptions($sys, $mass, $args[0], $args[1], $args[2], $area, $options, $ni, $nc, $ne),
                    [true, false] => C::rocketFiniteAreaF32($sys, $mass, $args[0], $args[1], $args[2], $area, $ni, $nc, $ne),
                    [true, true] => C::rocketFiniteAreaWithOptionsF32($sys, $mass, $args[0], $args[1], $args[2], $area, $options, $ni, $nc, $ne),
                };
                $z = $r->rocket;
                return [$r->injector->t, $r->injector->pRatio, $r->injector->velocity, $r->injector->nTotal,
                    $r->combustor->t, $r->combustor->pRatio, $r->combustor->velocity, $r->combustor->nTotal,
                    $r->pInfRatio, $z->tChamber, $z->tThroat, $z->ptPc, $z->tExit, $z->velocityExit,
                    $z->areaRatio, $z->cstar, $z->cf, $z->ispVacuum,
                    $k > 1 ? $ni[1] : 0.0, $k > 1 ? $nc[1] : 0.0, $k > 1 ? $ne[1] : 0.0];
            };
            $actual = $run($args[3]);
            throwsCombustion("finite area$suffix invalid", fn () => $run(0.0));
            foreach ($actual as $i => $v) {
                near("FAC$suffix index $i", $v, $oracle[$i], $rtol * max(1.0, abs($oracle[$i])));
            }
            if ($plain === null) {
                $plain = $actual;
            } else {
                check($plain === $actual, 'default and explicit options differ');
            }
        }
    }
}
$replayed['rocket_finite_area'] = true;
$replayed['rocket_finite_area_with_options'] = true;

// 4. A callback that throws: the same exception comes back from the call.
$bad = new Thermo(100.0, 6000.0, static function (int $q, float $t): float {
    throw new LogicException('callback failure');
});
$n1 = $n2 = $n3 = [0.0];
try {
    C::rocketFiniteArea(new System([$bad], [1.0], [1.0]), [0.028], 10500.0, 10.0, 10.0, 2.0, $n1, $n2, $n3);
    failure('callback error lost');
} catch (LogicException) {
    // Expected: the callback error returns to the caller.
}

// 5. Equilibrium data.
$tolO = sqrt(PHP_FLOAT_EPSILON);
$options = new Options($tolO, 200);

/** @param array<string, array<string, mixed>> $all */
function systemOf(array $all, array $in): System
{
    $names = explode(',', $in['species']);
    $elements = explode(',', $in['elements']);
    $thermo = [];
    $formula = [];
    foreach ($names as $s) {
        $sp = $all[$s];
        $thermo[] = new Thermo($sp['t'][0], $sp['t'][2], fn (int $q, float $t): float => nasa7($sp, $q, $t));
    }
    foreach ($elements as $e) {
        foreach ($names as $s) {
            $formula[] = $all[$s]['formula'][$e] ?? 0.0;
        }
    }
    return new System($thermo, $formula, nums($in['b']));
}

$rowsNewton = 0;
foreach (rows(REPO . '/tests/data/equilibrium_newton.tsv', 'function') as $f) {
    $in = inputs($f[3]);
    $sys = systemOf($all, $in);
    $p = (float) $in['p_ratio'];
    $n = array_fill(0, count($sys->thermo), 0.0);
    $r = match ($f[0]) {
        'equilibrium_newton_tp' => C::equilibriumNewtonTp($sys, (float) $in['t'], $p, $options, $n),
        'equilibrium_newton_hp' => C::equilibriumNewtonHp($sys, (float) $in['h_r'], $p, (float) $in['t_start'], $options, $n),
        default => C::equilibriumNewtonSp($sys, (float) $in['s_r'], $p, (float) $in['t_start'], $options, $n),
    };
    $got = match (true) {
        $f[4] === 't' => $r->t,
        $f[4] === 'n_total' => $r->nTotal,
        default => $n[array_search(substr($f[4], 2), explode(',', $in['species']), true)],
    };
    near("{$f[0]} {$f[1]} {$f[4]}", $got, (float) $f[6], (float) $f[9] * (float) $f[10]);
    $rowsNewton++;
}
check($rowsNewton >= 200, "too few newton rows: $rowsNewton");
foreach (['equilibrium_newton_tp', 'equilibrium_newton_hp', 'equilibrium_newton_sp'] as $name) {
    $replayed[$name] = true;
}

$rowsDer = 0;
foreach (rows(REPO . '/tests/data/equilibrium_derivatives.tsv', 'function') as $f) {
    $in = inputs($f[3]);
    $sys = systemOf($all, $in);
    $t = (float) $in['t'];
    $p = (float) $in['p_ratio'];
    $n = array_fill(0, count($sys->thermo), 0.0);
    if ($f[4] === 'sound_speed') {
        $mass = array_map(static fn (string $s): float => $all[$s]['mass'], explode(',', $in['species']));
        $got = C::equilibriumSoundSpeed($sys, $t, $p, $mass, $options, $n);
    } else {
        $d = C::equilibriumDerivatives($sys, $t, $p, $options, $n);
        $got = match ($f[4]) {
            'cp_r' => $d->cpR,
            'cv_r' => $d->cvR,
            'dlnv_dlnt' => $d->dlnvDlnt,
            'dlnv_dlnp' => $d->dlnvDlnp,
            default => $d->gammaS,
        };
    }
    near("{$f[0]} {$f[1]} {$f[4]}", $got, (float) $f[6], (float) $f[9] * (float) $f[10]);
    $rowsDer++;
}
check($rowsDer >= 54, "too few derivative rows: $rowsDer");
$replayed['equilibrium_derivatives'] = true;
$replayed['equilibrium_sound_speed'] = true;

// 6. Condensed and ion data, double and float.
$constant = static fn (float $g): Thermo => new Thermo(200.0, 6000.0, static fn (int $q, float $t): float => match ($q) {
    0, 1 => 0.0,
    2 => -$g,
    default => $g,
});
foreach ([false, true] as $ions) {
    $file = $ions ? 'equilibrium_ions' : 'equilibrium_condensed';
    $rowsPhase = 0;
    foreach (rows(REPO . "/tests/data/$file.tsv", 'function') as $f) {
        $p = (float) $f[1];
        $g = (float) $f[2];
        $bx = (float) $f[$ions ? 4 : 3];
        $by = (float) $f[4];
        $sp = $ions ? [$constant(0.0), $constant($g), $constant((float) $f[3])] : [$constant(0.0), $constant(0.0), $constant($g)];
        $formula = $ions ? [1.0, 1.0, 0.0] : [1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
        $totals = $ions ? [$bx] : [$bx, $by];
        $sys = new System($sp, $formula, $totals);
        $n = [0.0, 0.0, 0.0];
        if ($ions) {
            C::equilibriumIonsTp($sys, [0.0, 1.0, -1.0], 2, 1000.0, $p, $options, $n);
        } else {
            C::equilibriumCondensedTp($sys, 2, 1000.0, $p, $options, $n);
        }
        $tol = (float) $f[7];
        near($file, $n[0], (float) $f[5], $tol * ($ions ? $bx : $bx + $by));
        near($file, $n[2], (float) $f[6], $tol * ($ions ? (float) $f[6] : $bx + $by));
        near("$file balance", $n[1], $ions ? $n[2] : $by, $tol * ($ions ? $n[2] : $bx + $by));
        $opt32 = new Options(sqrt(2 ** -23), 200);
        $n32 = [0.0, 0.0, 0.0];
        if ($ions) {
            C::equilibriumIonsTpF32($sys, [0.0, 1.0, -1.0], 2, 1000.0, $p, $opt32, $n32);
        } else {
            C::equilibriumCondensedTpF32($sys, 2, 1000.0, $p, $opt32, $n32);
        }
        $tol32 = (float) $f[8];
        near("$file f32", $n32[0], (float) $f[5], $tol32 * ($ions ? $bx : $bx + $by));
        near("$file f32", $n32[2], (float) $f[6], $tol32 * ($ions ? (float) $f[6] : $bx + $by));
        near("$file f32 balance", $n32[1], $ions ? $n32[2] : $by, $tol32 * ($ions ? $n32[2] : $bx + $by));
        throwsCombustion("$file zero", fn () => $ions
            ? C::equilibriumIonsTp($sys, [0.0, 1.0, -1.0], 0, 1000.0, $p, $options, $n)
            : C::equilibriumCondensedTp($sys, 0, 1000.0, $p, $options, $n));
        $rowsPhase++;
    }
    check($rowsPhase > 0, "empty phase reference $file");
}
foreach (['equilibrium_condensed_tp', 'equilibrium_ions_tp'] as $name) {
    $replayed[$name] = true;
}

// 7. Names of the functions that have no replay data.
$text = (string) file_get_contents(REPO . '/capi/include/ricemath_combustion.h')
    . (string) file_get_contents(REPO . '/capi/include/ricemath_combustion_uncertain.h');
preg_match_all('/\b(rm_combustion_\w+)\(/', $text, $m);
$missing = [];
foreach (array_unique($m[1]) as $name) {
    $base = preg_replace('/(_f32)?(_u|_propagate)?$/', '', substr($name, strlen('rm_combustion_')));
    $base = preg_replace('/_f32$/', '', (string) $base);
    if (!isset($replayed[(string) $base])) {
        $missing[(string) $base] = true;
    }
}
foreach (array_keys($missing) as $base) {
    echo "NO REPLAY DATA: $base: the Java tests replay no row for it (the coverage test checks that the wrapper exists)\n";
}
echo 'replayed: ' . implode(', ', array_keys($counts)) . "\n";
finish('replay');
