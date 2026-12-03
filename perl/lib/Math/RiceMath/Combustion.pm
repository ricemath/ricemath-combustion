package Math::RiceMath::Combustion;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Symbol   qw(qualify_to_ref);
use Math::RiceMath::Combustion::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
our @FUNCTIONS = (
    [ 'solve_dense',               [qw(n a b)],                                     'void' ],
    [ 'equilibrium_work_len',      [qw(elements species)],                          'scalar' ],
    [ 'equilibrium_tp',            [qw(system t p_ratio options n work)],           'Equilibrium' ],
    [ 'mixture_cp_r',              [qw(thermo n t)],                                'scalar' ],
    [ 'mixture_h_r',               [qw(thermo n t)],                                'scalar' ],
    [ 'mixture_s_r',               [qw(thermo n t p_ratio)],                        'scalar' ],
    [ 'temperature_from_enthalpy', [qw(thermo n h_r)],                              'scalar' ],
    [ 'temperature_from_entropy',  [qw(thermo n s_r p_ratio)],                      'scalar' ],
    [ 'equilibrium_hp',            [qw(system h_r p_ratio options n work)],         'Equilibrium' ],
    [ 'equilibrium_sp',            [qw(system s_r p_ratio options n work)],         'Equilibrium' ],
    [ 'mixture_u_r',               [qw(thermo n t)],                                'scalar' ],
    [ 'flame_temperature_hp',      [qw(thermo reactants t_reactants products)],     'scalar' ],
    [ 'flame_temperature_uv',      [qw(thermo reactants t_reactants products)],     'scalar' ],
    [ 'explosion_pressure_ratio',  [qw(reactants t_reactants products t_products)], 'scalar' ],
    [   'flame_temperature_hp_loss', [qw(thermo reactants t_reactants products heat_loss_r)],
        'scalar'
    ],
    [ 'preheat_temperature_hp', [qw(thermo reactants products t_flame)], 'scalar' ],
    [ 'cj_detonation',          [qw(gamma q_rt)],                        'Detonation' ],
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

Arguments are positional, with array references for slices. Mutable arrays are
updated even on failure. Results are numbers, hash references for structs, or no
value for solve_dense. The _f32 twins use single precision.
Thermo is an array of hashes with ctx (optional), t_low, t_high and eval, a
callback receiving (ctx, kind, t): kinds 0..3 mean cp/R, h/(Rt), s/R, g/(Rt).
Callbacks must not die. System is a hash with thermo, formula and b arrays;
options is a hash with tol and max_iter. Keep arguments disjoint.
The caller supplies coefficients; no species data is included.
RICEMATH_COMBUSTION_LIB selects the shared library; otherwise target/release
under the repository root is used (.so, or .dylib on macOS).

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
