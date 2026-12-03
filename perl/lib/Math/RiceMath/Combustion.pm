package Math::RiceMath::Combustion;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Symbol   qw(qualify_to_ref);
use Math::RiceMath::Combustion::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
our @FUNCTIONS
    = map { my ( $name, $result, @keys ) = split /\s+/xms; [ $name, \@keys, $result ] } (
    'solve_dense void n a b',
    'equilibrium_work_len scalar elements species',
    'equilibrium_tp Equilibrium system t p_ratio options n work',
    'mixture_cp_r scalar thermo n t',
    'mixture_h_r scalar thermo n t',
    'mixture_s_r scalar thermo n t p_ratio',
    'temperature_from_enthalpy scalar thermo n h_r',
    'temperature_from_entropy scalar thermo n s_r p_ratio',
    'equilibrium_hp Equilibrium system h_r p_ratio options n work',
    'equilibrium_sp Equilibrium system s_r p_ratio options n work',
    'mixture_u_r scalar thermo n t',
    'flame_temperature_hp scalar thermo reactants t_reactants products',
    'flame_temperature_uv scalar thermo reactants t_reactants products',
    'explosion_pressure_ratio scalar reactants t_reactants products t_products',
    'flame_temperature_hp_loss scalar thermo reactants t_reactants products heat_loss_r',
    'preheat_temperature_hp scalar thermo reactants products t_flame',
    'cj_detonation Detonation gamma q_rt',
    );

for my $row (@FUNCTIONS) {
    my ( $name, $keys, $result ) = @{$row};
    for my $suffix ( '', '_f32' ) {
        my $call;
        push @EXPORT_OK, $name . $suffix;
        *{ qualify_to_ref( $name . $suffix, __PACKAGE__ ) } = sub {
            $call //= Math::RiceMath::Combustion::FFI::make_function( $name, $keys, $result,
                $suffix );
            return $call->(@_);
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Combustion - Ideal-gas combustion thermochemistry through the C library

=head1 SYNOPSIS

    use Math::RiceMath::Combustion qw(cj_detonation);
    my $state = cj_detonation(1.4, 2);

=head1 DESCRIPTION

Positional arguments use array references for slices and hashes for system/options.
Mutable arrays update even on errors; returns are scalars, struct hashes or void
(solve_dense). The _f32 twins use single precision. Thermo is an array of hashes:
ctx (optional), t_low, t_high, eval. The callback (ctx, kind, t) returns cp/R,
h/(Rt), s/R, g/(Rt) for kinds 0..3 and must not die. System has thermo, formula,
b; options has tol, max_iter. Keep buffers disjoint. No species data is included.
RICEMATH_COMBUSTION_LIB overrides the target/release library under the repository.

=head1 FUNCTIONS

=over

=item solve_dense(n, a, b), solve_dense_f32

=item equilibrium_work_len(elements, species), equilibrium_work_len_f32

=item equilibrium_tp(system, t, p_ratio, options, n, work), equilibrium_tp_f32

=item mixture_cp_r(thermo, n, t), mixture_cp_r_f32

=item mixture_h_r(thermo, n, t), mixture_h_r_f32

=item mixture_s_r(thermo, n, t, p_ratio), mixture_s_r_f32

=item temperature_from_enthalpy(thermo, n, h_r), temperature_from_enthalpy_f32

=item temperature_from_entropy(thermo, n, s_r, p_ratio), temperature_from_entropy_f32

=item equilibrium_hp(system, h_r, p_ratio, options, n, work), equilibrium_hp_f32

=item equilibrium_sp(system, s_r, p_ratio, options, n, work), equilibrium_sp_f32

=item mixture_u_r(thermo, n, t), mixture_u_r_f32

=item flame_temperature_hp(thermo, reactants, t_reactants, products), flame_temperature_hp_f32

=item flame_temperature_uv(thermo, reactants, t_reactants, products), flame_temperature_uv_f32

=item explosion_pressure_ratio(reactants, t_reactants, products, t_products), explosion_pressure_ratio_f32

=item flame_temperature_hp_loss(thermo, reactants, t_reactants, products, heat_loss_r), flame_temperature_hp_loss_f32

=item preheat_temperature_hp(thermo, reactants, products, t_flame), preheat_temperature_hp_f32

=item cj_detonation(gamma, q_rt), cj_detonation_f32

=back

=head1 ERRORS

Calls throw Math::RiceMath::Combustion::Error subclasses InvalidInput,
OutOfRange, NoSolution, NoConvergence, Singular, NullPointer, Panic or
UnknownError. Accessors: status (full C code), kind, kind_name, field, reason,
position (zero-based C argument, -1 if absent), expected, found, index,
expected_value and found_value. Numeric fields absent in C detail are undef.
Each call owns its detail. Stringification gives kind, field and reason.
LibraryNotFound names the environment path and repository fallback.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
