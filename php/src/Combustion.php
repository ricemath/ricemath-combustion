<?php

// DO NOT EDIT: made by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Combustion;

/** One static method for each function of the C library. */
final class Combustion
{
    /** Returns equilibrium workspace length in float values. */
    public static function equilibriumWorkLen(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_work_len($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns equilibrium workspace length in float values. */
    public static function equilibriumWorkLenF32(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_work_len_f32($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mixture heat capacity divided by R. */
    public static function mixtureCpR(array $thermo, array $n, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mixture_cp_r($c_thermo, count($thermo), $c_n, count($n), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mixture heat capacity divided by R. */
    public static function mixtureCpRF32(array $thermo, array $n, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mixture_cp_r_f32($c_thermo, count($thermo), $c_n, count($n), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mixture enthalpy divided by R. */
    public static function mixtureHR(array $thermo, array $n, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mixture_h_r($c_thermo, count($thermo), $c_n, count($n), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mixture enthalpy divided by R. */
    public static function mixtureHRF32(array $thermo, array $n, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mixture_h_r_f32($c_thermo, count($thermo), $c_n, count($n), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mixture entropy divided by R. */
    public static function mixtureSR(array $thermo, array $n, float $t, float $p_ratio): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mixture_s_r($c_thermo, count($thermo), $c_n, count($n), $t, $p_ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mixture entropy divided by R. */
    public static function mixtureSRF32(array $thermo, array $n, float $t, float $p_ratio): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mixture_s_r_f32($c_thermo, count($thermo), $c_n, count($n), $t, $p_ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Temperature at fixed mixture enthalpy. */
    public static function temperatureFromEnthalpy(array $thermo, array $n, float $h_r): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_temperature_from_enthalpy($c_thermo, count($thermo), $c_n, count($n), $h_r, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Temperature at fixed mixture enthalpy. */
    public static function temperatureFromEnthalpyF32(array $thermo, array $n, float $h_r): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_temperature_from_enthalpy_f32($c_thermo, count($thermo), $c_n, count($n), $h_r, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Temperature at fixed mixture entropy. */
    public static function temperatureFromEntropy(array $thermo, array $n, float $s_r, float $p_ratio): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_temperature_from_entropy($c_thermo, count($thermo), $c_n, count($n), $s_r, $p_ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Temperature at fixed mixture entropy. */
    public static function temperatureFromEntropyF32(array $thermo, array $n, float $s_r, float $p_ratio): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_temperature_from_entropy_f32($c_thermo, count($thermo), $c_n, count($n), $s_r, $p_ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Equilibrium at fixed temperature and pressure. */
    public static function equilibriumTp(System $system, float $t, float $p_ratio, Options $options, array &$n): Equilibrium
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_tp($c_system, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Equilibrium::fromC($c_out[0]);
    }

    /** Equilibrium at fixed temperature and pressure. */
    public static function equilibriumTpF32(SystemF32 $system, float $t, float $p_ratio, OptionsF32 $options, array &$n): EquilibriumF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_tp_f32($c_system, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumF32::fromC($c_out[0]);
    }

    /** Equilibrium at fixed enthalpy and pressure. */
    public static function equilibriumHp(System $system, float $h_r, float $p_ratio, Options $options, array &$n): Equilibrium
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_hp($c_system, $h_r, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Equilibrium::fromC($c_out[0]);
    }

    /** Equilibrium at fixed enthalpy and pressure. */
    public static function equilibriumHpF32(SystemF32 $system, float $h_r, float $p_ratio, OptionsF32 $options, array &$n): EquilibriumF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_hp_f32($c_system, $h_r, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumF32::fromC($c_out[0]);
    }

    /** Equilibrium at fixed entropy and pressure. */
    public static function equilibriumSp(System $system, float $s_r, float $p_ratio, Options $options, array &$n): Equilibrium
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_sp($c_system, $s_r, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Equilibrium::fromC($c_out[0]);
    }

    /** Equilibrium at fixed entropy and pressure. */
    public static function equilibriumSpF32(SystemF32 $system, float $s_r, float $p_ratio, OptionsF32 $options, array &$n): EquilibriumF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_sp_f32($c_system, $s_r, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumF32::fromC($c_out[0]);
    }

    /** Returns combined Newton equilibrium workspace length in float values. */
    public static function equilibriumNewtonWorkLen(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_newton_work_len($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns combined Newton equilibrium workspace length in float values. */
    public static function equilibriumNewtonWorkLenF32(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_newton_work_len_f32($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns equilibrium derivatives workspace length in float values. */
    public static function equilibriumDerivativesWorkLen(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_derivatives_work_len($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns equilibrium derivatives workspace length in float values. */
    public static function equilibriumDerivativesWorkLenF32(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_derivatives_work_len_f32($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns condensed-species equilibrium workspace length in float values. */
    public static function equilibriumCondensedWorkLen(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_condensed_work_len($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns condensed-species equilibrium workspace length in float values. */
    public static function equilibriumCondensedWorkLenF32(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_condensed_work_len_f32($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns ion equilibrium workspace length in float values. */
    public static function equilibriumIonsWorkLen(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_ions_work_len($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns ion equilibrium workspace length in float values. */
    public static function equilibriumIonsWorkLenF32(int $elements, int $species): int
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('size_t[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_ions_work_len_f32($elements, $species, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Combined Newton equilibrium at fixed temperature and pressure. */
    public static function equilibriumNewtonTp(System $system, float $t, float $p_ratio, Options $options, array &$n): Equilibrium
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_newton_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_newton_tp($c_system, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Equilibrium::fromC($c_out[0]);
    }

    /** Combined Newton equilibrium at fixed temperature and pressure. */
    public static function equilibriumNewtonTpF32(SystemF32 $system, float $t, float $p_ratio, OptionsF32 $options, array &$n): EquilibriumF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_newton_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_newton_tp_f32($c_system, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumF32::fromC($c_out[0]);
    }

    /** Combined Newton equilibrium at fixed enthalpy and pressure. */
    public static function equilibriumNewtonHp(System $system, float $h_r, float $p_ratio, float $t_start, Options $options, array &$n): Equilibrium
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_newton_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_newton_hp($c_system, $h_r, $p_ratio, $t_start, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Equilibrium::fromC($c_out[0]);
    }

    /** Combined Newton equilibrium at fixed enthalpy and pressure. */
    public static function equilibriumNewtonHpF32(SystemF32 $system, float $h_r, float $p_ratio, float $t_start, OptionsF32 $options, array &$n): EquilibriumF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_newton_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_newton_hp_f32($c_system, $h_r, $p_ratio, $t_start, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumF32::fromC($c_out[0]);
    }

    /** Combined Newton equilibrium at fixed entropy and pressure. */
    public static function equilibriumNewtonSp(System $system, float $s_r, float $p_ratio, float $t_start, Options $options, array &$n): Equilibrium
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_newton_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_newton_sp($c_system, $s_r, $p_ratio, $t_start, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Equilibrium::fromC($c_out[0]);
    }

    /** Combined Newton equilibrium at fixed entropy and pressure. */
    public static function equilibriumNewtonSpF32(SystemF32 $system, float $s_r, float $p_ratio, float $t_start, OptionsF32 $options, array &$n): EquilibriumF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_newton_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_newton_sp_f32($c_system, $s_r, $p_ratio, $t_start, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumF32::fromC($c_out[0]);
    }

    /** Equilibrium with heat capacity, gamma and the derivatives of the state. */
    public static function equilibriumDerivatives(System $system, float $t, float $p_ratio, Options $options, array &$n): EquilibriumDerivatives
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_derivatives_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibriumDerivatives[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_derivatives($c_system, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumDerivatives::fromC($c_out[0]);
    }

    /** Equilibrium with heat capacity, gamma and the derivatives of the state. */
    public static function equilibriumDerivativesF32(SystemF32 $system, float $t, float $p_ratio, OptionsF32 $options, array &$n): EquilibriumDerivativesF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_derivatives_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibriumDerivatives_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_derivatives_f32($c_system, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumDerivativesF32::fromC($c_out[0]);
    }

    /** Equilibrium sound speed of a mixture. */
    public static function equilibriumSoundSpeed(System $system, float $t, float $p_ratio, array $molar_mass, Options $options, array &$n): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_molar_mass = Library::floats('double', $molar_mass);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_work_len', $system);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_sound_speed($c_system, $t, $p_ratio, $c_molar_mass, count($molar_mass), $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return $c_out[0];
    }

    /** Equilibrium sound speed of a mixture. */
    public static function equilibriumSoundSpeedF32(SystemF32 $system, float $t, float $p_ratio, array $molar_mass, OptionsF32 $options, array &$n): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_molar_mass = Library::floats('float', $molar_mass);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_work_len_f32', $system);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_sound_speed_f32($c_system, $t, $p_ratio, $c_molar_mass, count($molar_mass), $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return $c_out[0];
    }

    /** Equilibrium with condensed species at fixed temperature and pressure. */
    public static function equilibriumCondensedTp(System $system, int $gas_species, float $t, float $p_ratio, Options $options, array &$n): Equilibrium
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_condensed_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_condensed_tp($c_system, $gas_species, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Equilibrium::fromC($c_out[0]);
    }

    /** Equilibrium with condensed species at fixed temperature and pressure. */
    public static function equilibriumCondensedTpF32(SystemF32 $system, int $gas_species, float $t, float $p_ratio, OptionsF32 $options, array &$n): EquilibriumF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_condensed_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_condensed_tp_f32($c_system, $gas_species, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumF32::fromC($c_out[0]);
    }

    /** Equilibrium with ions at fixed temperature and pressure. */
    public static function equilibriumIonsTp(System $system, array $charges, int $electron, float $t, float $p_ratio, Options $options, array &$n): Equilibrium
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_charges = Library::floats('double', $charges);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_ions_work_len', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_ions_tp($c_system, $c_charges, count($charges), $electron, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Equilibrium::fromC($c_out[0]);
    }

    /** Equilibrium with ions at fixed temperature and pressure. */
    public static function equilibriumIonsTpF32(SystemF32 $system, array $charges, int $electron, float $t, float $p_ratio, OptionsF32 $options, array &$n): EquilibriumF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_charges = Library::floats('float', $charges);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_ions_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionEquilibrium_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equilibrium_ions_tp_f32($c_system, $c_charges, count($charges), $electron, $t, $p_ratio, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return EquilibriumF32::fromC($c_out[0]);
    }

    /** Solves a dimensionless dense system in place; b receives the solution. */
    public static function solveDense(int $n, array &$a, array &$b): void
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_a = Library::floats('double', $a);
        $c_b = Library::floats('double', $b);
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_solve_dense($n, $c_a, count($a), $c_b, count($b), $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $a = Library::read($c_a, count($a));
        $b = Library::read($c_b, count($b));
    }

    /** Solves a dimensionless dense system in place; b receives the solution. */
    public static function solveDenseF32(int $n, array &$a, array &$b): void
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_a = Library::floats('float', $a);
        $c_b = Library::floats('float', $b);
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_solve_dense_f32($n, $c_a, count($a), $c_b, count($b), $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $a = Library::read($c_a, count($a));
        $b = Library::read($c_b, count($b));
    }

    /** Mixture internal energy divided by R. */
    public static function mixtureUR(array $thermo, array $n, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mixture_u_r($c_thermo, count($thermo), $c_n, count($n), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mixture internal energy divided by R. */
    public static function mixtureURF32(array $thermo, array $n, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mixture_u_r_f32($c_thermo, count($thermo), $c_n, count($n), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Adiabatic flame temperature at constant pressure. */
    public static function flameTemperatureHp(array $thermo, array $reactants, float $t_reactants, array $products): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_reactants = Library::floats('double', $reactants);
        $c_products = Library::floats('double', $products);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_flame_temperature_hp($c_thermo, count($thermo), $c_reactants, count($reactants), $t_reactants, $c_products, count($products), $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Adiabatic flame temperature at constant pressure. */
    public static function flameTemperatureHpF32(array $thermo, array $reactants, float $t_reactants, array $products): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_reactants = Library::floats('float', $reactants);
        $c_products = Library::floats('float', $products);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_flame_temperature_hp_f32($c_thermo, count($thermo), $c_reactants, count($reactants), $t_reactants, $c_products, count($products), $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Adiabatic flame temperature at constant volume. */
    public static function flameTemperatureUv(array $thermo, array $reactants, float $t_reactants, array $products): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_reactants = Library::floats('double', $reactants);
        $c_products = Library::floats('double', $products);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_flame_temperature_uv($c_thermo, count($thermo), $c_reactants, count($reactants), $t_reactants, $c_products, count($products), $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Adiabatic flame temperature at constant volume. */
    public static function flameTemperatureUvF32(array $thermo, array $reactants, float $t_reactants, array $products): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_reactants = Library::floats('float', $reactants);
        $c_products = Library::floats('float', $products);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_flame_temperature_uv_f32($c_thermo, count($thermo), $c_reactants, count($reactants), $t_reactants, $c_products, count($products), $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Closed-vessel explosion pressure ratio. */
    public static function explosionPressureRatio(array $reactants, float $t_reactants, array $products, float $t_products): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_reactants = Library::floats('double', $reactants);
        $c_products = Library::floats('double', $products);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_explosion_pressure_ratio($c_reactants, count($reactants), $t_reactants, $c_products, count($products), $t_products, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Closed-vessel explosion pressure ratio. */
    public static function explosionPressureRatioF32(array $reactants, float $t_reactants, array $products, float $t_products): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_reactants = Library::floats('float', $reactants);
        $c_products = Library::floats('float', $products);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_explosion_pressure_ratio_f32($c_reactants, count($reactants), $t_reactants, $c_products, count($products), $t_products, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Flame temperature at constant pressure with heat loss. */
    public static function flameTemperatureHpLoss(array $thermo, array $reactants, float $t_reactants, array $products, float $heat_loss_r): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_reactants = Library::floats('double', $reactants);
        $c_products = Library::floats('double', $products);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_flame_temperature_hp_loss($c_thermo, count($thermo), $c_reactants, count($reactants), $t_reactants, $c_products, count($products), $heat_loss_r, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Flame temperature at constant pressure with heat loss. */
    public static function flameTemperatureHpLossF32(array $thermo, array $reactants, float $t_reactants, array $products, float $heat_loss_r): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_reactants = Library::floats('float', $reactants);
        $c_products = Library::floats('float', $products);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_flame_temperature_hp_loss_f32($c_thermo, count($thermo), $c_reactants, count($reactants), $t_reactants, $c_products, count($products), $heat_loss_r, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reactant temperature for a given flame temperature. */
    public static function preheatTemperatureHp(array $thermo, array $reactants, array $products, float $t_flame): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_reactants = Library::floats('double', $reactants);
        $c_products = Library::floats('double', $products);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_preheat_temperature_hp($c_thermo, count($thermo), $c_reactants, count($reactants), $c_products, count($products), $t_flame, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reactant temperature for a given flame temperature. */
    public static function preheatTemperatureHpF32(array $thermo, array $reactants, array $products, float $t_flame): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_reactants = Library::floats('float', $reactants);
        $c_products = Library::floats('float', $products);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_preheat_temperature_hp_f32($c_thermo, count($thermo), $c_reactants, count($reactants), $c_products, count($products), $t_flame, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Chapman-Jouguet detonation state. */
    public static function cjDetonation(float $gamma, float $q_rt): Detonation
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('RmCombustionDetonation[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_cj_detonation($gamma, $q_rt, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return Detonation::fromC($c_out[0]);
    }

    /** Chapman-Jouguet detonation state. */
    public static function cjDetonationF32(float $gamma, float $q_rt): DetonationF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('RmCombustionDetonation_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_cj_detonation_f32($gamma, $q_rt, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return DetonationF32::fromC($c_out[0]);
    }

    /** Element totals of a species mixture; b receives the totals. */
    public static function elementTotals(array $formula, array $n, array &$b): void
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_formula = Library::floats('double', $formula);
        $c_n = Library::floats('double', $n);
        $c_b = Library::floats('double', $b);
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_element_totals($c_formula, count($formula), $c_n, count($n), $c_b, count($b), $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $b = Library::read($c_b, count($b));
    }

    /** Element totals of a species mixture; b receives the totals. */
    public static function elementTotalsF32(array $formula, array $n, array &$b): void
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_formula = Library::floats('float', $formula);
        $c_n = Library::floats('float', $n);
        $c_b = Library::floats('float', $b);
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_element_totals_f32($c_formula, count($formula), $c_n, count($n), $c_b, count($b), $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $b = Library::read($c_b, count($b));
    }

    /** Stoichiometric fuel-to-oxidizer ratio. */
    public static function stoichiometricRatio(array $valence, array $fuel, array $oxidizer): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_valence = Library::floats('double', $valence);
        $c_fuel = Library::floats('double', $fuel);
        $c_oxidizer = Library::floats('double', $oxidizer);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_stoichiometric_ratio($c_valence, count($valence), $c_fuel, count($fuel), $c_oxidizer, count($oxidizer), $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Stoichiometric fuel-to-oxidizer ratio. */
    public static function stoichiometricRatioF32(array $valence, array $fuel, array $oxidizer): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_valence = Library::floats('float', $valence);
        $c_fuel = Library::floats('float', $fuel);
        $c_oxidizer = Library::floats('float', $oxidizer);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_stoichiometric_ratio_f32($c_valence, count($valence), $c_fuel, count($fuel), $c_oxidizer, count($oxidizer), $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Equivalence ratio of a fuel and oxidizer mixture. */
    public static function equivalenceRatio(array $valence, array $fuel, array $oxidizer, float $ratio): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_valence = Library::floats('double', $valence);
        $c_fuel = Library::floats('double', $fuel);
        $c_oxidizer = Library::floats('double', $oxidizer);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equivalence_ratio($c_valence, count($valence), $c_fuel, count($fuel), $c_oxidizer, count($oxidizer), $ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Equivalence ratio of a fuel and oxidizer mixture. */
    public static function equivalenceRatioF32(array $valence, array $fuel, array $oxidizer, float $ratio): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_valence = Library::floats('float', $valence);
        $c_fuel = Library::floats('float', $fuel);
        $c_oxidizer = Library::floats('float', $oxidizer);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_equivalence_ratio_f32($c_valence, count($valence), $c_fuel, count($fuel), $c_oxidizer, count($oxidizer), $ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reaction enthalpy divided by R. */
    public static function reactionHR(array $thermo, array $nu, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_nu = Library::floats('double', $nu);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_h_r($c_thermo, count($thermo), $c_nu, count($nu), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reaction enthalpy divided by R. */
    public static function reactionHRF32(array $thermo, array $nu, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_nu = Library::floats('float', $nu);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_h_r_f32($c_thermo, count($thermo), $c_nu, count($nu), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Natural logarithm of the equilibrium constant Kp. */
    public static function reactionLnKp(array $thermo, array $nu, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_nu = Library::floats('double', $nu);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_ln_kp($c_thermo, count($thermo), $c_nu, count($nu), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Natural logarithm of the equilibrium constant Kp. */
    public static function reactionLnKpF32(array $thermo, array $nu, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_nu = Library::floats('float', $nu);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_ln_kp_f32($c_thermo, count($thermo), $c_nu, count($nu), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reaction entropy divided by R. */
    public static function reactionSR(array $thermo, array $nu, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_nu = Library::floats('double', $nu);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_s_r($c_thermo, count($thermo), $c_nu, count($nu), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reaction entropy divided by R. */
    public static function reactionSRF32(array $thermo, array $nu, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_nu = Library::floats('float', $nu);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_s_r_f32($c_thermo, count($thermo), $c_nu, count($nu), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reaction heat capacity divided by R. */
    public static function reactionCpR(array $thermo, array $nu, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_nu = Library::floats('double', $nu);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_cp_r($c_thermo, count($thermo), $c_nu, count($nu), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reaction heat capacity divided by R. */
    public static function reactionCpRF32(array $thermo, array $nu, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_nu = Library::floats('float', $nu);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_cp_r_f32($c_thermo, count($thermo), $c_nu, count($nu), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Natural logarithm of the concentration equilibrium constant Kc. */
    public static function reactionLnKc(array $thermo, array $nu, float $t, float $p_ref): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_nu = Library::floats('double', $nu);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_ln_kc($c_thermo, count($thermo), $c_nu, count($nu), $t, $p_ref, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Natural logarithm of the concentration equilibrium constant Kc. */
    public static function reactionLnKcF32(array $thermo, array $nu, float $t, float $p_ref): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_nu = Library::floats('float', $nu);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reaction_ln_kc_f32($c_thermo, count($thermo), $c_nu, count($nu), $t, $p_ref, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Modified Arrhenius forward rate constant. */
    public static function arrheniusRate(float $a, float $b, float $ea_r, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_arrhenius_rate($a, $b, $ea_r, $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Modified Arrhenius forward rate constant. */
    public static function arrheniusRateF32(float $a, float $b, float $ea_r, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_arrhenius_rate_f32($a, $b, $ea_r, $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reverse rate constant from the forward constant and ln Kc. */
    public static function reverseRateConstant(float $kf, float $ln_kc): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reverse_rate_constant($kf, $ln_kc, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Reverse rate constant from the forward constant and ln Kc. */
    public static function reverseRateConstantF32(float $kf, float $ln_kc): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reverse_rate_constant_f32($kf, $ln_kc, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Net rate of progress of one reaction. */
    public static function rateOfProgress(float $kf, float $kr, array $conc, array $nu): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_conc = Library::floats('double', $conc);
        $c_nu = Library::floats('double', $nu);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rate_of_progress($kf, $kr, $c_conc, count($conc), $c_nu, count($nu), $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Net rate of progress of one reaction. */
    public static function rateOfProgressF32(float $kf, float $kr, array $conc, array $nu): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_conc = Library::floats('float', $conc);
        $c_nu = Library::floats('float', $nu);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rate_of_progress_f32($kf, $kr, $c_conc, count($conc), $c_nu, count($nu), $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Closed-end reflected shock; ratios are region 3 over region 2. */
    public static function reflectedShock(float $gamma, float $mach): ReflectedShock
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('RmCombustionReflectedShock[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reflected_shock($gamma, $mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return ReflectedShock::fromC($c_out[0]);
    }

    /** Closed-end reflected shock; ratios are region 3 over region 2. */
    public static function reflectedShockF32(float $gamma, float $mach): ReflectedShockF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('RmCombustionReflectedShock_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reflected_shock_f32($gamma, $mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return ReflectedShockF32::fromC($c_out[0]);
    }

    /** Equilibrium finite-area combustor and nozzle; default options. */
    public static function rocketFiniteArea(System $system, array $molar_mass, float $h_r, float $pinj_ratio, float $pinj_pe, float $ac_at, array &$n_injector, array &$n_combustor, array &$n_exit): FiniteAreaRocket
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_molar_mass = Library::floats('double', $molar_mass);
        $c_n_injector = Library::floats('double', $n_injector);
        $c_n_combustor = Library::floats('double', $n_combustor);
        $c_n_exit = Library::floats('double', $n_exit);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_work_len', $system);
        $c_out = $ffi->new('RmCombustionFiniteAreaRocket[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rocket_finite_area($c_system, $c_molar_mass, count($molar_mass), $h_r, $pinj_ratio, $pinj_pe, $ac_at, $c_n_injector, count($n_injector), $c_n_combustor, count($n_combustor), $c_n_exit, count($n_exit), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n_injector = Library::read($c_n_injector, count($n_injector));
        $n_combustor = Library::read($c_n_combustor, count($n_combustor));
        $n_exit = Library::read($c_n_exit, count($n_exit));
        return FiniteAreaRocket::fromC($c_out[0]);
    }

    /** Equilibrium finite-area combustor and nozzle; default options. */
    public static function rocketFiniteAreaF32(SystemF32 $system, array $molar_mass, float $h_r, float $pinj_ratio, float $pinj_pe, float $ac_at, array &$n_injector, array &$n_combustor, array &$n_exit): FiniteAreaRocketF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_molar_mass = Library::floats('float', $molar_mass);
        $c_n_injector = Library::floats('float', $n_injector);
        $c_n_combustor = Library::floats('float', $n_combustor);
        $c_n_exit = Library::floats('float', $n_exit);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionFiniteAreaRocket_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rocket_finite_area_f32($c_system, $c_molar_mass, count($molar_mass), $h_r, $pinj_ratio, $pinj_pe, $ac_at, $c_n_injector, count($n_injector), $c_n_combustor, count($n_combustor), $c_n_exit, count($n_exit), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n_injector = Library::read($c_n_injector, count($n_injector));
        $n_combustor = Library::read($c_n_combustor, count($n_combustor));
        $n_exit = Library::read($c_n_exit, count($n_exit));
        return FiniteAreaRocketF32::fromC($c_out[0]);
    }

    /** Equilibrium finite-area combustor and nozzle; caller options. */
    public static function rocketFiniteAreaWithOptions(System $system, array $molar_mass, float $h_r, float $pinj_ratio, float $pinj_pe, float $ac_at, Options $options, array &$n_injector, array &$n_combustor, array &$n_exit): FiniteAreaRocket
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_molar_mass = Library::floats('double', $molar_mass);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n_injector = Library::floats('double', $n_injector);
        $c_n_combustor = Library::floats('double', $n_combustor);
        $c_n_exit = Library::floats('double', $n_exit);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_work_len', $system);
        $c_out = $ffi->new('RmCombustionFiniteAreaRocket[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rocket_finite_area_with_options($c_system, $c_molar_mass, count($molar_mass), $h_r, $pinj_ratio, $pinj_pe, $ac_at, $c_options, $c_n_injector, count($n_injector), $c_n_combustor, count($n_combustor), $c_n_exit, count($n_exit), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n_injector = Library::read($c_n_injector, count($n_injector));
        $n_combustor = Library::read($c_n_combustor, count($n_combustor));
        $n_exit = Library::read($c_n_exit, count($n_exit));
        return FiniteAreaRocket::fromC($c_out[0]);
    }

    /** Equilibrium finite-area combustor and nozzle; caller options. */
    public static function rocketFiniteAreaWithOptionsF32(SystemF32 $system, array $molar_mass, float $h_r, float $pinj_ratio, float $pinj_pe, float $ac_at, OptionsF32 $options, array &$n_injector, array &$n_combustor, array &$n_exit): FiniteAreaRocketF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_molar_mass = Library::floats('float', $molar_mass);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n_injector = Library::floats('float', $n_injector);
        $c_n_combustor = Library::floats('float', $n_combustor);
        $c_n_exit = Library::floats('float', $n_exit);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionFiniteAreaRocket_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rocket_finite_area_with_options_f32($c_system, $c_molar_mass, count($molar_mass), $h_r, $pinj_ratio, $pinj_pe, $ac_at, $c_options, $c_n_injector, count($n_injector), $c_n_combustor, count($n_combustor), $c_n_exit, count($n_exit), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n_injector = Library::read($c_n_injector, count($n_injector));
        $n_combustor = Library::read($c_n_combustor, count($n_combustor));
        $n_exit = Library::read($c_n_exit, count($n_exit));
        return FiniteAreaRocketF32::fromC($c_out[0]);
    }

    /** Frozen specific-heat ratio of a mixture. */
    public static function frozenGamma(array $thermo, array $n, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_frozen_gamma($c_thermo, count($thermo), $c_n, count($n), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Frozen specific-heat ratio of a mixture. */
    public static function frozenGammaF32(array $thermo, array $n, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_frozen_gamma_f32($c_thermo, count($thermo), $c_n, count($n), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Frozen sound speed of a mixture. */
    public static function frozenSoundSpeed(array $thermo, array $n, array $molar_mass, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_molar_mass = Library::floats('double', $molar_mass);
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_frozen_sound_speed($c_thermo, count($thermo), $c_n, count($n), $c_molar_mass, count($molar_mass), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Frozen sound speed of a mixture. */
    public static function frozenSoundSpeedF32(array $thermo, array $n, array $molar_mass, float $t): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_molar_mass = Library::floats('float', $molar_mass);
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_frozen_sound_speed_f32($c_thermo, count($thermo), $c_n, count($n), $c_molar_mass, count($molar_mass), $t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Frozen-composition rocket performance. */
    public static function rocketFrozen(array $thermo, array $n, array $molar_mass, float $t_c, float $pc_pe): Rocket
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo', $thermo, $keep);
        $c_n = Library::floats('double', $n);
        $c_molar_mass = Library::floats('double', $molar_mass);
        $c_out = $ffi->new('RmCombustionRocket[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rocket_frozen($c_thermo, count($thermo), $c_n, count($n), $c_molar_mass, count($molar_mass), $t_c, $pc_pe, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return Rocket::fromC($c_out[0]);
    }

    /** Frozen-composition rocket performance. */
    public static function rocketFrozenF32(array $thermo, array $n, array $molar_mass, float $t_c, float $pc_pe): RocketF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_thermo = Library::thermo('RmCombustionThermo_f32', $thermo, $keep);
        $c_n = Library::floats('float', $n);
        $c_molar_mass = Library::floats('float', $molar_mass);
        $c_out = $ffi->new('RmCombustionRocket_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rocket_frozen_f32($c_thermo, count($thermo), $c_n, count($n), $c_molar_mass, count($molar_mass), $t_c, $pc_pe, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return RocketF32::fromC($c_out[0]);
    }

    /** Characteristic velocity of a perfect gas. */
    public static function characteristicVelocity(float $gamma, float $r_specific, float $t_c): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_characteristic_velocity($gamma, $r_specific, $t_c, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Characteristic velocity of a perfect gas. */
    public static function characteristicVelocityF32(float $gamma, float $r_specific, float $t_c): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_characteristic_velocity_f32($gamma, $r_specific, $t_c, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Thrust coefficient of a perfect gas. */
    public static function thrustCoefficient(float $gamma, float $pe_pc, float $pa_pc, float $area_ratio): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_thrust_coefficient($gamma, $pe_pc, $pa_pc, $area_ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Thrust coefficient of a perfect gas. */
    public static function thrustCoefficientF32(float $gamma, float $pe_pc, float $pa_pc, float $area_ratio): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_thrust_coefficient_f32($gamma, $pe_pc, $pa_pc, $area_ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Exhaust velocity of a perfect gas. */
    public static function exhaustVelocity(float $gamma, float $r_specific, float $t_c, float $pe_pc): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_exhaust_velocity($gamma, $r_specific, $t_c, $pe_pc, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Exhaust velocity of a perfect gas. */
    public static function exhaustVelocityF32(float $gamma, float $r_specific, float $t_c, float $pe_pc): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_exhaust_velocity_f32($gamma, $r_specific, $t_c, $pe_pc, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Area ratio at a Mach number. */
    public static function areaRatioFromMach(float $gamma, float $mach): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_area_ratio_from_mach($gamma, $mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Area ratio at a Mach number. */
    public static function areaRatioFromMachF32(float $gamma, float $mach): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_area_ratio_from_mach_f32($gamma, $mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Pressure ratio at a Mach number. */
    public static function pressureRatioFromMach(float $gamma, float $mach): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_pressure_ratio_from_mach($gamma, $mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Pressure ratio at a Mach number. */
    public static function pressureRatioFromMachF32(float $gamma, float $mach): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_pressure_ratio_from_mach_f32($gamma, $mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mach number at an area ratio; supersonic is 0 or 1. */
    public static function machFromAreaRatio(float $gamma, float $area_ratio, int $supersonic): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_area_ratio($gamma, $area_ratio, $supersonic, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Mach number at an area ratio; supersonic is 0 or 1. */
    public static function machFromAreaRatioF32(float $gamma, float $area_ratio, int $supersonic): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_area_ratio_f32($gamma, $area_ratio, $supersonic, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Normal-shock state across a shock. */
    public static function normalShock(float $gamma, float $mach): Shock
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('RmCombustionShock[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_normal_shock($gamma, $mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return Shock::fromC($c_out[0]);
    }

    /** Normal-shock state across a shock. */
    public static function normalShockF32(float $gamma, float $mach): ShockF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('RmCombustionShock_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_normal_shock_f32($gamma, $mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return ShockF32::fromC($c_out[0]);
    }

    /** Upstream Mach number from the shock pressure ratio. */
    public static function machFromShockPressureRatio(float $gamma, float $p2_p1): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_shock_pressure_ratio($gamma, $p2_p1, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Upstream Mach number from the shock pressure ratio. */
    public static function machFromShockPressureRatioF32(float $gamma, float $p2_p1): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_shock_pressure_ratio_f32($gamma, $p2_p1, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Shifting-equilibrium rocket performance. */
    public static function rocketShifting(System $system, array $molar_mass, float $h_r, float $pc_ratio, float $pc_pe, Options $options, array &$n): Rocket
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem', 'RmCombustionThermo', $system, $keep);
        $c_molar_mass = Library::floats('double', $molar_mass);
        $c_options = Library::options('RmCombustionOptions', $options);
        $c_n = Library::floats('double', $n);
        [$c_work, $n_work] = Library::workspace('double', 'rm_combustion_equilibrium_work_len', $system);
        $c_out = $ffi->new('RmCombustionRocket[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rocket_shifting($c_system, $c_molar_mass, count($molar_mass), $h_r, $pc_ratio, $pc_pe, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return Rocket::fromC($c_out[0]);
    }

    /** Shifting-equilibrium rocket performance. */
    public static function rocketShiftingF32(SystemF32 $system, array $molar_mass, float $h_r, float $pc_ratio, float $pc_pe, OptionsF32 $options, array &$n): RocketF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_system = Library::system('RmCombustionSystem_f32', 'RmCombustionThermo_f32', $system, $keep);
        $c_molar_mass = Library::floats('float', $molar_mass);
        $c_options = Library::options('RmCombustionOptions_f32', $options);
        $c_n = Library::floats('float', $n);
        [$c_work, $n_work] = Library::workspace('float', 'rm_combustion_equilibrium_work_len_f32', $system);
        $c_out = $ffi->new('RmCombustionRocket_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_rocket_shifting_f32($c_system, $c_molar_mass, count($molar_mass), $h_r, $pc_ratio, $pc_pe, $c_options, $c_n, count($n), $c_work, $n_work, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        $n = Library::read($c_n, count($n));
        return RocketF32::fromC($c_out[0]);
    }

    /** Lindemann falloff rate constant. */
    public static function falloffRateLindemann(float $k0, float $kinf, float $m): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_lindemann($k0, $kinf, $m, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Lindemann falloff rate constant. */
    public static function falloffRateLindemannF32(float $k0, float $kinf, float $m): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_lindemann_f32($k0, $kinf, $m, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1. */
    public static function falloffRateTroe(float $k0, float $kinf, float $m, float $t, float $a, float $t3, float $t1, float $t2, int $has_t2): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_troe($k0, $kinf, $m, $t, $a, $t3, $t1, $t2, $has_t2, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1. */
    public static function falloffRateTroeF32(float $k0, float $kinf, float $m, float $t, float $a, float $t3, float $t1, float $t2, int $has_t2): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_troe_f32($k0, $kinf, $m, $t, $a, $t3, $t1, $t2, $has_t2, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** SRI falloff rate constant. */
    public static function falloffRateSri(float $k0, float $kinf, float $m, float $t, float $a, float $b, float $c, float $d, float $e): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('double[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_sri($k0, $kinf, $m, $t, $a, $b, $c, $d, $e, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** SRI falloff rate constant. */
    public static function falloffRateSriF32(float $k0, float $kinf, float $m, float $t, float $a, float $b, float $c, float $d, float $e): float
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_out = $ffi->new('float[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_sri_f32($k0, $kinf, $m, $t, $a, $b, $c, $d, $e, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return $c_out[0];
    }

    /** Returns the low-byte error kind. */
    public static function errorKind(int $code): int
    {
        return Library::ffi()->rm_combustion_error_kind($code);
    }

    /** Returns a static nul-terminated error kind name. */
    public static function errorKindName(int $code): string
    {
        return Library::ffi()->rm_combustion_error_kind_name($code);
    }

    /** Returns the static nul-terminated core version. */
    public static function version(): string
    {
        return Library::ffi()->rm_combustion_version();
    }

    /**  */
    public static function noteText(int $note): string
    {
        return Library::ffi()->rm_combustion_note_text($note);
    }

    /** arrhenius_rate with numbers that have an uncertainty. */
    public static function arrheniusRateU(Measured $a, Measured $b, Measured $ea_r, Measured $t): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_a = Library::measured('rm_measured', $a);
        $c_b = Library::measured('rm_measured', $b);
        $c_ea_r = Library::measured('rm_measured', $ea_r);
        $c_t = Library::measured('rm_measured', $t);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_arrhenius_rate_u($c_a, $c_b, $c_ea_r, $c_t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** arrhenius_rate: inputs (a, b, ea_r, t), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function arrheniusRatePropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 4);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 4);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 16);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 4) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_arrhenius_rate_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 4) : null);
    }

    /** arrhenius_rate_f32 with numbers that have an uncertainty. */
    public static function arrheniusRateF32U(MeasuredF32 $a, MeasuredF32 $b, MeasuredF32 $ea_r, MeasuredF32 $t): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_a = Library::measured('rm_measured_f32', $a);
        $c_b = Library::measured('rm_measured_f32', $b);
        $c_ea_r = Library::measured('rm_measured_f32', $ea_r);
        $c_t = Library::measured('rm_measured_f32', $t);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_arrhenius_rate_f32_u($c_a, $c_b, $c_ea_r, $c_t, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** arrhenius_rate_f32: inputs (a, b, ea_r, t), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function arrheniusRateF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 4);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 4);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 16);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 4) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_arrhenius_rate_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 4) : null);
    }

    /** reverse_rate_constant with numbers that have an uncertainty. */
    public static function reverseRateConstantU(Measured $kf, Measured $ln_kc): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_kf = Library::measured('rm_measured', $kf);
        $c_ln_kc = Library::measured('rm_measured', $ln_kc);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reverse_rate_constant_u($c_kf, $c_ln_kc, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** reverse_rate_constant: inputs (kf, ln_kc), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function reverseRateConstantPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reverse_rate_constant_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** reverse_rate_constant_f32 with numbers that have an uncertainty. */
    public static function reverseRateConstantF32U(MeasuredF32 $kf, MeasuredF32 $ln_kc): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_kf = Library::measured('rm_measured_f32', $kf);
        $c_ln_kc = Library::measured('rm_measured_f32', $ln_kc);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reverse_rate_constant_f32_u($c_kf, $c_ln_kc, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** reverse_rate_constant_f32: inputs (kf, ln_kc), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function reverseRateConstantF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reverse_rate_constant_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** falloff_rate_lindemann with numbers that have an uncertainty. */
    public static function falloffRateLindemannU(Measured $k0, Measured $kinf, Measured $m): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_k0 = Library::measured('rm_measured', $k0);
        $c_kinf = Library::measured('rm_measured', $kinf);
        $c_m = Library::measured('rm_measured', $m);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_lindemann_u($c_k0, $c_kinf, $c_m, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** falloff_rate_lindemann: inputs (k0, kinf, m), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function falloffRateLindemannPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 3);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 3);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 9);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 3) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_lindemann_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 3) : null);
    }

    /** falloff_rate_lindemann_f32 with numbers that have an uncertainty. */
    public static function falloffRateLindemannF32U(MeasuredF32 $k0, MeasuredF32 $kinf, MeasuredF32 $m): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_k0 = Library::measured('rm_measured_f32', $k0);
        $c_kinf = Library::measured('rm_measured_f32', $kinf);
        $c_m = Library::measured('rm_measured_f32', $m);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_lindemann_f32_u($c_k0, $c_kinf, $c_m, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** falloff_rate_lindemann_f32: inputs (k0, kinf, m), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function falloffRateLindemannF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 3);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 3);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 9);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 3) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_lindemann_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 3) : null);
    }

    /** falloff_rate_troe with numbers that have an uncertainty. */
    public static function falloffRateTroeU(Measured $k0, Measured $kinf, Measured $m, Measured $t, Measured $a, Measured $t3, Measured $t1, Measured $t2, int $has_t2): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_k0 = Library::measured('rm_measured', $k0);
        $c_kinf = Library::measured('rm_measured', $kinf);
        $c_m = Library::measured('rm_measured', $m);
        $c_t = Library::measured('rm_measured', $t);
        $c_a = Library::measured('rm_measured', $a);
        $c_t3 = Library::measured('rm_measured', $t3);
        $c_t1 = Library::measured('rm_measured', $t1);
        $c_t2 = Library::measured('rm_measured', $t2);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_troe_u($c_k0, $c_kinf, $c_m, $c_t, $c_a, $c_t3, $c_t1, $c_t2, $has_t2, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** falloff_rate_troe: inputs (k0, kinf, m, t, a, t3, t1, t2), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function falloffRateTroePropagate(array $value, array $std_dev, int $has_t2, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 8);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 8);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 64);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 8) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_troe_propagate($c_value, $c_std_dev, $c_corr, $has_t2, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 8) : null);
    }

    /** falloff_rate_troe_f32 with numbers that have an uncertainty. */
    public static function falloffRateTroeF32U(MeasuredF32 $k0, MeasuredF32 $kinf, MeasuredF32 $m, MeasuredF32 $t, MeasuredF32 $a, MeasuredF32 $t3, MeasuredF32 $t1, MeasuredF32 $t2, int $has_t2): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_k0 = Library::measured('rm_measured_f32', $k0);
        $c_kinf = Library::measured('rm_measured_f32', $kinf);
        $c_m = Library::measured('rm_measured_f32', $m);
        $c_t = Library::measured('rm_measured_f32', $t);
        $c_a = Library::measured('rm_measured_f32', $a);
        $c_t3 = Library::measured('rm_measured_f32', $t3);
        $c_t1 = Library::measured('rm_measured_f32', $t1);
        $c_t2 = Library::measured('rm_measured_f32', $t2);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_troe_f32_u($c_k0, $c_kinf, $c_m, $c_t, $c_a, $c_t3, $c_t1, $c_t2, $has_t2, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** falloff_rate_troe_f32: inputs (k0, kinf, m, t, a, t3, t1, t2), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function falloffRateTroeF32Propagate(array $value, array $std_dev, int $has_t2, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 8);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 8);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 64);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 8) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_troe_f32_propagate($c_value, $c_std_dev, $c_corr, $has_t2, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 8) : null);
    }

    /** falloff_rate_sri with numbers that have an uncertainty. */
    public static function falloffRateSriU(Measured $k0, Measured $kinf, Measured $m, Measured $t, Measured $a, Measured $b, Measured $c, Measured $d, Measured $e): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_k0 = Library::measured('rm_measured', $k0);
        $c_kinf = Library::measured('rm_measured', $kinf);
        $c_m = Library::measured('rm_measured', $m);
        $c_t = Library::measured('rm_measured', $t);
        $c_a = Library::measured('rm_measured', $a);
        $c_b = Library::measured('rm_measured', $b);
        $c_c = Library::measured('rm_measured', $c);
        $c_d = Library::measured('rm_measured', $d);
        $c_e = Library::measured('rm_measured', $e);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_sri_u($c_k0, $c_kinf, $c_m, $c_t, $c_a, $c_b, $c_c, $c_d, $c_e, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** falloff_rate_sri: inputs (k0, kinf, m, t, a, b, c, d, e), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function falloffRateSriPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 9);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 9);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 81);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 9) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_sri_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 9) : null);
    }

    /** falloff_rate_sri_f32 with numbers that have an uncertainty. */
    public static function falloffRateSriF32U(MeasuredF32 $k0, MeasuredF32 $kinf, MeasuredF32 $m, MeasuredF32 $t, MeasuredF32 $a, MeasuredF32 $b, MeasuredF32 $c, MeasuredF32 $d, MeasuredF32 $e): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_k0 = Library::measured('rm_measured_f32', $k0);
        $c_kinf = Library::measured('rm_measured_f32', $kinf);
        $c_m = Library::measured('rm_measured_f32', $m);
        $c_t = Library::measured('rm_measured_f32', $t);
        $c_a = Library::measured('rm_measured_f32', $a);
        $c_b = Library::measured('rm_measured_f32', $b);
        $c_c = Library::measured('rm_measured_f32', $c);
        $c_d = Library::measured('rm_measured_f32', $d);
        $c_e = Library::measured('rm_measured_f32', $e);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_sri_f32_u($c_k0, $c_kinf, $c_m, $c_t, $c_a, $c_b, $c_c, $c_d, $c_e, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** falloff_rate_sri_f32: inputs (k0, kinf, m, t, a, b, c, d, e), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function falloffRateSriF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 9);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 9);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 81);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 9) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_falloff_rate_sri_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 9) : null);
    }

    /** characteristic_velocity with numbers that have an uncertainty. */
    public static function characteristicVelocityU(Measured $gamma, Measured $r_specific, Measured $t_c): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_r_specific = Library::measured('rm_measured', $r_specific);
        $c_t_c = Library::measured('rm_measured', $t_c);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_characteristic_velocity_u($c_gamma, $c_r_specific, $c_t_c, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** characteristic_velocity: inputs (gamma, r_specific, t_c), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function characteristicVelocityPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 3);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 3);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 9);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 3) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_characteristic_velocity_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 3) : null);
    }

    /** characteristic_velocity_f32 with numbers that have an uncertainty. */
    public static function characteristicVelocityF32U(MeasuredF32 $gamma, MeasuredF32 $r_specific, MeasuredF32 $t_c): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_r_specific = Library::measured('rm_measured_f32', $r_specific);
        $c_t_c = Library::measured('rm_measured_f32', $t_c);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_characteristic_velocity_f32_u($c_gamma, $c_r_specific, $c_t_c, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** characteristic_velocity_f32: inputs (gamma, r_specific, t_c), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function characteristicVelocityF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 3);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 3);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 9);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 3) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_characteristic_velocity_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 3) : null);
    }

    /** thrust_coefficient with numbers that have an uncertainty. */
    public static function thrustCoefficientU(Measured $gamma, Measured $pe_pc, Measured $pa_pc, Measured $area_ratio): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_pe_pc = Library::measured('rm_measured', $pe_pc);
        $c_pa_pc = Library::measured('rm_measured', $pa_pc);
        $c_area_ratio = Library::measured('rm_measured', $area_ratio);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_thrust_coefficient_u($c_gamma, $c_pe_pc, $c_pa_pc, $c_area_ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** thrust_coefficient: inputs (gamma, pe_pc, pa_pc, area_ratio), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function thrustCoefficientPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 4);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 4);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 16);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 4) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_thrust_coefficient_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 4) : null);
    }

    /** thrust_coefficient_f32 with numbers that have an uncertainty. */
    public static function thrustCoefficientF32U(MeasuredF32 $gamma, MeasuredF32 $pe_pc, MeasuredF32 $pa_pc, MeasuredF32 $area_ratio): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_pe_pc = Library::measured('rm_measured_f32', $pe_pc);
        $c_pa_pc = Library::measured('rm_measured_f32', $pa_pc);
        $c_area_ratio = Library::measured('rm_measured_f32', $area_ratio);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_thrust_coefficient_f32_u($c_gamma, $c_pe_pc, $c_pa_pc, $c_area_ratio, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** thrust_coefficient_f32: inputs (gamma, pe_pc, pa_pc, area_ratio), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function thrustCoefficientF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 4);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 4);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 16);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 4) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_thrust_coefficient_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 4) : null);
    }

    /** exhaust_velocity with numbers that have an uncertainty. */
    public static function exhaustVelocityU(Measured $gamma, Measured $r_specific, Measured $t_c, Measured $pe_pc): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_r_specific = Library::measured('rm_measured', $r_specific);
        $c_t_c = Library::measured('rm_measured', $t_c);
        $c_pe_pc = Library::measured('rm_measured', $pe_pc);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_exhaust_velocity_u($c_gamma, $c_r_specific, $c_t_c, $c_pe_pc, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** exhaust_velocity: inputs (gamma, r_specific, t_c, pe_pc), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function exhaustVelocityPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 4);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 4);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 16);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 4) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_exhaust_velocity_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 4) : null);
    }

    /** exhaust_velocity_f32 with numbers that have an uncertainty. */
    public static function exhaustVelocityF32U(MeasuredF32 $gamma, MeasuredF32 $r_specific, MeasuredF32 $t_c, MeasuredF32 $pe_pc): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_r_specific = Library::measured('rm_measured_f32', $r_specific);
        $c_t_c = Library::measured('rm_measured_f32', $t_c);
        $c_pe_pc = Library::measured('rm_measured_f32', $pe_pc);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_exhaust_velocity_f32_u($c_gamma, $c_r_specific, $c_t_c, $c_pe_pc, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** exhaust_velocity_f32: inputs (gamma, r_specific, t_c, pe_pc), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function exhaustVelocityF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 4);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 4);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 16);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 4) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_exhaust_velocity_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 4) : null);
    }

    /** area_ratio_from_mach with numbers that have an uncertainty. */
    public static function areaRatioFromMachU(Measured $gamma, Measured $mach): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_mach = Library::measured('rm_measured', $mach);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_area_ratio_from_mach_u($c_gamma, $c_mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** area_ratio_from_mach: inputs (gamma, mach), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function areaRatioFromMachPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_area_ratio_from_mach_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** area_ratio_from_mach_f32 with numbers that have an uncertainty. */
    public static function areaRatioFromMachF32U(MeasuredF32 $gamma, MeasuredF32 $mach): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_mach = Library::measured('rm_measured_f32', $mach);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_area_ratio_from_mach_f32_u($c_gamma, $c_mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** area_ratio_from_mach_f32: inputs (gamma, mach), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function areaRatioFromMachF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_area_ratio_from_mach_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** pressure_ratio_from_mach with numbers that have an uncertainty. */
    public static function pressureRatioFromMachU(Measured $gamma, Measured $mach): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_mach = Library::measured('rm_measured', $mach);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_pressure_ratio_from_mach_u($c_gamma, $c_mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** pressure_ratio_from_mach: inputs (gamma, mach), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function pressureRatioFromMachPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_pressure_ratio_from_mach_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** pressure_ratio_from_mach_f32 with numbers that have an uncertainty. */
    public static function pressureRatioFromMachF32U(MeasuredF32 $gamma, MeasuredF32 $mach): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_mach = Library::measured('rm_measured_f32', $mach);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_pressure_ratio_from_mach_f32_u($c_gamma, $c_mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** pressure_ratio_from_mach_f32: inputs (gamma, mach), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function pressureRatioFromMachF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_pressure_ratio_from_mach_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** mach_from_area_ratio with numbers that have an uncertainty. */
    public static function machFromAreaRatioU(Measured $gamma, Measured $area_ratio, int $supersonic): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_area_ratio = Library::measured('rm_measured', $area_ratio);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_area_ratio_u($c_gamma, $c_area_ratio, $supersonic, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** mach_from_area_ratio: inputs (gamma, area_ratio), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function machFromAreaRatioPropagate(array $value, array $std_dev, int $supersonic, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_area_ratio_propagate($c_value, $c_std_dev, $c_corr, $supersonic, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** mach_from_area_ratio_f32 with numbers that have an uncertainty. */
    public static function machFromAreaRatioF32U(MeasuredF32 $gamma, MeasuredF32 $area_ratio, int $supersonic): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_area_ratio = Library::measured('rm_measured_f32', $area_ratio);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_area_ratio_f32_u($c_gamma, $c_area_ratio, $supersonic, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** mach_from_area_ratio_f32: inputs (gamma, area_ratio), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function machFromAreaRatioF32Propagate(array $value, array $std_dev, int $supersonic, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_area_ratio_f32_propagate($c_value, $c_std_dev, $c_corr, $supersonic, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** mach_from_shock_pressure_ratio with numbers that have an uncertainty. */
    public static function machFromShockPressureRatioU(Measured $gamma, Measured $p2_p1): MeasuredOut
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_p2_p1 = Library::measured('rm_measured', $p2_p1);
        $c_out = $ffi->new('rm_measured_out[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_shock_pressure_ratio_u($c_gamma, $c_p2_p1, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOut::fromC($c_out[0]);
    }

    /** mach_from_shock_pressure_ratio: inputs (gamma, p2_p1), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function machFromShockPressureRatioPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 1);
        $c_out_std_dev = Library::buffer('double', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('double', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_shock_pressure_ratio_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** mach_from_shock_pressure_ratio_f32 with numbers that have an uncertainty. */
    public static function machFromShockPressureRatioF32U(MeasuredF32 $gamma, MeasuredF32 $p2_p1): MeasuredOutF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_p2_p1 = Library::measured('rm_measured_f32', $p2_p1);
        $c_out = $ffi->new('rm_measured_out_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_shock_pressure_ratio_f32_u($c_gamma, $c_p2_p1, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return MeasuredOutF32::fromC($c_out[0]);
    }

    /** mach_from_shock_pressure_ratio_f32: inputs (gamma, p2_p1), 1 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function machFromShockPressureRatioF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 1);
        $c_out_std_dev = Library::buffer('float', 1);
        $c_out_note = Library::buffer('int32_t', 1);
        $c_out_grad = $gradient ? Library::buffer('float', 2) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_mach_from_shock_pressure_ratio_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 1), Library::read($c_out_std_dev, 1), Library::read($c_out_note, 1), $gradient ? Library::read($c_out_grad, 2) : null);
    }

    /** cj_detonation with numbers that have an uncertainty. */
    public static function cjDetonationU(Measured $gamma, Measured $q_rt): DetonationU
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_q_rt = Library::measured('rm_measured', $q_rt);
        $c_out = $ffi->new('RmCombustionDetonationU[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_cj_detonation_u($c_gamma, $c_q_rt, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return DetonationU::fromC($c_out[0]);
    }

    /** cj_detonation: inputs (gamma, q_rt), 4 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function cjDetonationPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 4);
        $c_out_std_dev = Library::buffer('double', 4);
        $c_out_note = Library::buffer('int32_t', 4);
        $c_out_grad = $gradient ? Library::buffer('double', 8) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_cj_detonation_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 4), Library::read($c_out_std_dev, 4), Library::read($c_out_note, 4), $gradient ? Library::read($c_out_grad, 8) : null);
    }

    /** cj_detonation_f32 with numbers that have an uncertainty. */
    public static function cjDetonationF32U(MeasuredF32 $gamma, MeasuredF32 $q_rt): DetonationUF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_q_rt = Library::measured('rm_measured_f32', $q_rt);
        $c_out = $ffi->new('RmCombustionDetonationU_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_cj_detonation_f32_u($c_gamma, $c_q_rt, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return DetonationUF32::fromC($c_out[0]);
    }

    /** cj_detonation_f32: inputs (gamma, q_rt), 4 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function cjDetonationF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 4);
        $c_out_std_dev = Library::buffer('float', 4);
        $c_out_note = Library::buffer('int32_t', 4);
        $c_out_grad = $gradient ? Library::buffer('float', 8) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_cj_detonation_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 4), Library::read($c_out_std_dev, 4), Library::read($c_out_note, 4), $gradient ? Library::read($c_out_grad, 8) : null);
    }

    /** reflected_shock with numbers that have an uncertainty. */
    public static function reflectedShockU(Measured $gamma, Measured $mach): ReflectedShockU
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_mach = Library::measured('rm_measured', $mach);
        $c_out = $ffi->new('RmCombustionReflectedShockU[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reflected_shock_u($c_gamma, $c_mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return ReflectedShockU::fromC($c_out[0]);
    }

    /** reflected_shock: inputs (gamma, mach), 4 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function reflectedShockPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 4);
        $c_out_std_dev = Library::buffer('double', 4);
        $c_out_note = Library::buffer('int32_t', 4);
        $c_out_grad = $gradient ? Library::buffer('double', 8) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reflected_shock_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 4), Library::read($c_out_std_dev, 4), Library::read($c_out_note, 4), $gradient ? Library::read($c_out_grad, 8) : null);
    }

    /** reflected_shock_f32 with numbers that have an uncertainty. */
    public static function reflectedShockF32U(MeasuredF32 $gamma, MeasuredF32 $mach): ReflectedShockUF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_mach = Library::measured('rm_measured_f32', $mach);
        $c_out = $ffi->new('RmCombustionReflectedShockU_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reflected_shock_f32_u($c_gamma, $c_mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return ReflectedShockUF32::fromC($c_out[0]);
    }

    /** reflected_shock_f32: inputs (gamma, mach), 4 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function reflectedShockF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 4);
        $c_out_std_dev = Library::buffer('float', 4);
        $c_out_note = Library::buffer('int32_t', 4);
        $c_out_grad = $gradient ? Library::buffer('float', 8) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_reflected_shock_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 4), Library::read($c_out_std_dev, 4), Library::read($c_out_note, 4), $gradient ? Library::read($c_out_grad, 8) : null);
    }

    /** normal_shock with numbers that have an uncertainty. */
    public static function normalShockU(Measured $gamma, Measured $mach): ShockU
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured', $gamma);
        $c_mach = Library::measured('rm_measured', $mach);
        $c_out = $ffi->new('RmCombustionShockU[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_normal_shock_u($c_gamma, $c_mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return ShockU::fromC($c_out[0]);
    }

    /** normal_shock: inputs (gamma, mach), 5 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function normalShockPropagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('double', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('double', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('double', $corr);
        $c_out_value = Library::buffer('double', 5);
        $c_out_std_dev = Library::buffer('double', 5);
        $c_out_note = Library::buffer('int32_t', 5);
        $c_out_grad = $gradient ? Library::buffer('double', 10) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_normal_shock_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 5), Library::read($c_out_std_dev, 5), Library::read($c_out_note, 5), $gradient ? Library::read($c_out_grad, 10) : null);
    }

    /** normal_shock_f32 with numbers that have an uncertainty. */
    public static function normalShockF32U(MeasuredF32 $gamma, MeasuredF32 $mach): ShockUF32
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        $c_gamma = Library::measured('rm_measured_f32', $gamma);
        $c_mach = Library::measured('rm_measured_f32', $mach);
        $c_out = $ffi->new('RmCombustionShockU_f32[1]');
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_normal_shock_f32_u($c_gamma, $c_mach, $c_out, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return ShockUF32::fromC($c_out[0]);
    }

    /** normal_shock_f32: inputs (gamma, mach), 5 output(s). corr is n x n row-major or NULL; out_grad is outputs x inputs, row-major, or NULL. */
    public static function normalShockF32Propagate(array $value, array $std_dev, ?array $corr = null, bool $gradient = false): Propagated
    {
        $ffi = Library::ffi();
        $keep = new Keep();
        Library::expectLength('value', $value, 2);
        $c_value = Library::floats('float', $value);
        Library::expectLength('std_dev', $std_dev, 2);
        $c_std_dev = Library::floats('float', $std_dev);
        Library::expectLength('corr', $corr, 4);
        $c_corr = $corr === null ? null : Library::floats('float', $corr);
        $c_out_value = Library::buffer('float', 5);
        $c_out_std_dev = Library::buffer('float', 5);
        $c_out_note = Library::buffer('int32_t', 5);
        $c_out_grad = $gradient ? Library::buffer('float', 10) : null;
        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');
        $status = $ffi->rm_combustion_normal_shock_f32_propagate($c_value, $c_std_dev, $c_corr, $c_out_value, $c_out_std_dev, $c_out_note, $c_out_grad, $c_detail);
        Library::check($status, $c_detail[0], $keep);
        return new Propagated(Library::read($c_out_value, 5), Library::read($c_out_std_dev, 5), Library::read($c_out_note, 5), $gradient ? Library::read($c_out_grad, 10) : null);
    }
}
