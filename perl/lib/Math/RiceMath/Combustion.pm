package Math::RiceMath::Combustion;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Symbol   qw(qualify_to_ref);
use Math::RiceMath::Combustion::FFI;
use Math::RiceMath::Combustion::Uncertain;
our $VERSION = 'v0.1.2';
our @EXPORT_OK;
our @FUNCTIONS = (
    'solve_dense void n a b',
    'equilibrium_work_len scalar elements species',
    'equilibrium_newton_work_len scalar elements species',
    'equilibrium_derivatives_work_len scalar elements species',
    'equilibrium_condensed_work_len scalar elements species',
    'equilibrium_ions_work_len scalar elements species',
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
    'element_totals void formula n b',
    'stoichiometric_ratio scalar valence fuel oxidizer',
    'equivalence_ratio scalar valence fuel oxidizer ratio',
    'reaction_h_r scalar thermo nu t',
    'reaction_ln_kp scalar thermo nu t',
    'reaction_s_r scalar thermo nu t',
    'reaction_cp_r scalar thermo nu t',
    'reaction_ln_kc scalar thermo nu t p_ref',
    'arrhenius_rate scalar a b ea_r t',
    'reverse_rate_constant scalar kf ln_kc',
    'rate_of_progress scalar kf kr conc nu',
    'frozen_gamma scalar thermo n t',
    'frozen_sound_speed scalar thermo n molar_mass t',
    'rocket_frozen Rocket thermo n molar_mass t_c pc_pe',
    'characteristic_velocity scalar gamma r_specific t_c',
    'thrust_coefficient scalar gamma pe_pc ambient_pc area_ratio',
    'exhaust_velocity scalar gamma r_specific t_c pe_pc',
    'area_ratio_from_mach scalar gamma mach',
    'pressure_ratio_from_mach scalar gamma mach',
    'mach_from_area_ratio scalar gamma area_ratio supersonic',
    'normal_shock Shock gamma mach',
    'mach_from_shock_pressure_ratio scalar gamma p2_p1',
    'rocket_shifting Rocket system molar_mass h_r pc_ratio pc_pe options n work',
    'equilibrium_condensed_tp Equilibrium system gas_species t p_ratio options n work',
    'equilibrium_derivatives EquilibriumDerivatives system t p_ratio options n work',
    'equilibrium_ions_tp Equilibrium system charges electron t p_ratio options n work',
    'equilibrium_newton_tp Equilibrium system t p_ratio options n work',
    'equilibrium_newton_hp Equilibrium system h_r p_ratio t_start options n work',
    'equilibrium_newton_sp Equilibrium system s_r p_ratio t_start options n work',
    'equilibrium_sound_speed scalar system t p_ratio molar_mass options n work',
    'reflected_shock ReflectedShock gamma mach',
    'rocket_finite_area FiniteAreaRocket system molar_mass h_r pinj_ratio pinj_pe ac_at n_injector n_combustor n_exit work',
    'rocket_finite_area_with_options FiniteAreaRocket system molar_mass h_r pinj_ratio pinj_pe ac_at options n_injector n_combustor n_exit work',
);

for my $row (@FUNCTIONS) {
    my ( $name, $result, @keys ) = split /\s+/xms, $row;
    for my $suffix ( '', '_f32' ) {
        my $call;
        my $measured = Math::RiceMath::Combustion::Uncertain::is_uncertain_function($name);
        push @EXPORT_OK, $name . $suffix;
        *{ qualify_to_ref( $name . $suffix, __PACKAGE__ ) } = sub {
            return Math::RiceMath::Combustion::Uncertain::call( $name, $suffix, @_ )
                if $measured && grep {ref} @_;
            $call //= Math::RiceMath::Combustion::FFI::make_function( $name, \@keys, $result,
                $suffix );
            return $call->(@_);
        };
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Combustion - Ideal-gas combustion thermochemistry: equilibrium, flame temperature, detonation, rate and rocket functions

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(solve_dense stoichiometric_ratio normal_shock);

    my @matrix = ( 2, 1, 1, 3 );
    my @rhs    = ( 5, 10 );
    solve_dense( 2, \@matrix, \@rhs );
    printf "Linear solution: %.6f %.6f\n", @rhs;
    printf "Oxidizer/fuel ratio: %.6f\n",
        stoichiometric_ratio( [ 1, -1 ], [ 2, 0 ], [ 0, 1 ] );
    my $shock = normal_shock( 1.4, 2 );
    printf "Shock pressure ratio: %.6f\n", $shock->{p_ratio};

=head1 DESCRIPTION

This module calculates ideal-gas combustion thermochemistry. It covers chemical equilibrium, flame temperature, detonation, reaction rates, nozzle flow, shocks and rocket performance. It calls the verified Rust core through the C<ricemath-combustion-capi> C shared library. The link uses L<FFI::Platypus>. Prebuilt binaries are at L<https://github.com/ricemath/ricemath-combustion/releases>. You can also set C<RICEMATH_COMBUSTION_LIB> to the full path of the library.

Positional arguments use array references for slices and hashes for system and options. Mutable arrays update even on errors. Returns are scalars, struct hashes or void (C<solve_dense> and C<element_totals>). The C<_f32> twins use single precision.

Thermo is an array of hashes with C<ctx> (optional), C<t_low>, C<t_high> and C<eval>. The callback C<(ctx, kind, t)> returns cp/R, h/(Rt), s/R and g/(Rt) for kinds 0 to 3. It must not die. System has C<thermo>, C<formula> and C<b>. Options has C<tol> and C<max_iter>.

Rocket returns C<t_chamber>, C<t_throat>, C<pt_pc>, C<t_exit>, C<velocity_exit>, C<area_ratio>, C<cstar>, C<cf> and C<isp_vacuum>. Normal shock returns C<mach>, C<p_ratio>, C<rho_ratio>, C<t_ratio> and C<p0_ratio>. The supersonic selector is an integer (0 or 1). C<ambient_pc> is the ambient/chamber pressure ratio.

Keep buffers disjoint. No species data is included. The caller gives the coefficients.

=head1 INSTALLATION

Install the prebuilt C<ricemath-combustion-capi> shared library from L<https://github.com/ricemath/ricemath-combustion/releases>. Set C<RICEMATH_COMBUSTION_LIB> to its full path, or install it in the system library path. Then install the module:

    cpanm Math::RiceMath::Combustion

The module needs Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer. The tests also need L<Test2::V0>.

=head1 EXPORTS

Nothing is exported by default. Name the functions that you need in the C<use> line. Each function also has a C<_f32> twin. All of them are in C<@EXPORT_OK>.

    use Math::RiceMath::Combustion qw(normal_shock normal_shock_f32);

=head1 FUNCTIONS

Each function has a C<_f32> twin that takes the same arguments and uses single precision (binary32).

=head2 solve_dense

In plain words: Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

Call: C<use Math::RiceMath::Combustion qw(solve_dense);> then C<solve_dense($n, $a, $b)>. The twin C<solve_dense_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<n>: integer; none; The size of the system.; 1 or more.

C<a>: array reference of numbers; none; The matrix, row by row. The function changes it.; C<n*n> finite numbers.

C<b>: array reference of numbers; none; The right side. It holds the answer after the call.; C<n> finite numbers.


Result: Nothing. The answer replaces C<b>. Perl gives: void; updates C<a>, C<b>.

Errors: The call throws an exception object when a size is wrong, a number is not finite, or the matrix is singular (has no single answer). The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(solve_dense);

    my @a = ( 2, 1, 1, 3 );
    my @rhs = ( 5, 10 );
    solve_dense( 2, \@a, \@rhs );
    printf "%.6g %.6g\n", @rhs;

Output:

    1 3

Method: Gaussian elimination with partial pivoting.

Single-precision twin, same arguments:

    # solve_dense_f32 takes the same arguments as solve_dense.
    # Use: solve_dense_f32(...)

=head2 equilibrium_work_len

In plain words: Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_work_len);> then C<equilibrium_work_len($elements, $species)>. The twin C<equilibrium_work_len_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<elements>: integer; none; The number of elements.; 0 or more.

C<species>: integer; none; The number of species.; 0 or more.


Result: The length that the C<work> list must have. Perl gives: integer.

Errors: The call throws an exception object when it does not fail. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_work_len);

    print equilibrium_work_len( 1, 2 ), "\n";

Output:

    10

Method: It computes the size of the matrix and the vectors that the solver uses.

Single-precision twin, same arguments:

    # equilibrium_work_len_f32 takes the same arguments as equilibrium_work_len.
    # Use: equilibrium_work_len_f32(...)

=head2 equilibrium_newton_work_len

In plain words: Tells you how much work space the Newton equilibrium solves need. Ask it before you make the work list.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_newton_work_len);> then C<equilibrium_newton_work_len($elements, $species)>. The twin C<equilibrium_newton_work_len_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<elements>: integer; none; The number of elements.; 0 or more.

C<species>: integer; none; The number of species.; 0 or more.


Result: The length that the C<work> list must have. Perl gives: integer.

Errors: The call throws an exception object when it does not fail. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_newton_work_len);

    print equilibrium_newton_work_len( 1, 2 ), "\n";

Output:

    16

Method: It counts the square matrix of the Newton step, its right side and two lists of the species size.

Single-precision twin, same arguments:

    # equilibrium_newton_work_len_f32 takes the same arguments as equilibrium_newton_work_len.
    # Use: equilibrium_newton_work_len_f32(...)

=head2 equilibrium_derivatives_work_len

In plain words: Tells you how much work space the equilibrium derivative solves need. Ask it before you make the work list.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_derivatives_work_len);> then C<equilibrium_derivatives_work_len($elements, $species)>. The twin C<equilibrium_derivatives_work_len_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<elements>: integer; none; The number of elements.; 0 or more.

C<species>: integer; none; The number of species.; 0 or more.


Result: The length that the C<work> list must have. Perl gives: integer.

Errors: The call throws an exception object when it does not fail. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_derivatives_work_len);

    print equilibrium_derivatives_work_len( 1, 2 ), "\n";

Output:

    16

Method: It counts the two square matrices of the derivative solve, their vectors and two lists of the species size.

Single-precision twin, same arguments:

    # equilibrium_derivatives_work_len_f32 takes the same arguments as equilibrium_derivatives_work_len.
    # Use: equilibrium_derivatives_work_len_f32(...)

=head2 equilibrium_condensed_work_len

In plain words: Tells you how much work space the condensed-phase equilibrium solve needs. Ask it before you make the work list.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_condensed_work_len);> then C<equilibrium_condensed_work_len($elements, $species)>. The twin C<equilibrium_condensed_work_len_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<elements>: integer; none; The number of elements.; 0 or more.

C<species>: integer; none; The number of species.; 0 or more.


Result: The length that the C<work> list must have. Perl gives: integer.

Errors: The call throws an exception object when it does not fail. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_condensed_work_len);

    print equilibrium_condensed_work_len( 1, 2 ), "\n";

Output:

    38

Method: It counts the square matrix of the condensed solve, its right side and four lists of the species size.

Single-precision twin, same arguments:

    # equilibrium_condensed_work_len_f32 takes the same arguments as equilibrium_condensed_work_len.
    # Use: equilibrium_condensed_work_len_f32(...)

=head2 equilibrium_ions_work_len

In plain words: Tells you how much work space the ion equilibrium solve needs. Ask it before you make the work list.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_ions_work_len);> then C<equilibrium_ions_work_len($elements, $species)>. The twin C<equilibrium_ions_work_len_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<elements>: integer; none; The number of elements.; 0 or more.

C<species>: integer; none; The number of species.; 0 or more.


Result: The length that the C<work> list must have. Perl gives: integer.

Errors: The call throws an exception object when it does not fail. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_ions_work_len);

    print equilibrium_ions_work_len( 1, 2 ), "\n";

Output:

    38

Method: It gives the same length as C<equilibrium_condensed_work_len>.

Single-precision twin, same arguments:

    # equilibrium_ions_work_len_f32 takes the same arguments as equilibrium_ions_work_len.
    # Use: equilibrium_ions_work_len_f32(...)

=head2 equilibrium_tp

In plain words: Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_tp);> then C<equilibrium_tp($system, $t, $p_ratio, $options, $n, $work)>. The twin C<equilibrium_tp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<t>: number; K; The temperature.; Finite and above 0.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>.


Result: The temperature, the total moles and the number of iterations. The moles of each species are in C<n>. Perl gives: Equilibrium hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_tp equilibrium_work_len);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    my $system  = { thermo => $thermo, formula => [ 1, 2 ], b => [3] };
    my $options = { tol => 1e-8, max_iter => 200 };
    my $n       = [ 1, 1 ];
    my $work    = [ (0) x equilibrium_work_len( 1, 2 ) ];
    my $eq = equilibrium_tp( $system, 2000, 1, $options, $n, $work );
    printf "%.6g %.6g\n", @{$eq}{qw(t n_total)};

Output:

    2000 3

Method: It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

Single-precision twin, same arguments:

    # equilibrium_tp_f32 takes the same arguments as equilibrium_tp.
    # Use: equilibrium_tp_f32(...)

=head2 mixture_cp_r

In plain words: Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

Call: C<use Math::RiceMath::Combustion qw(mixture_cp_r);> then C<mixture_cp_r($thermo, $n, $t)>. The twin C<mixture_cp_r_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles of each species.; 0 or more; the total is above 0; same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The heat capacity divided by R, in the unit of C<n> (moles). Perl gives: number.

Errors: The call throws an exception object when C<n> has the wrong length or a bad number, C<t> is not valid, or C<t> is outside the range of a species. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(mixture_cp_r);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", mixture_cp_r( $thermo, [ 1, 2 ], 500 );

Output:

    12.5

Method: It adds the heat capacity of each species, weighted by its moles.

Single-precision twin, same arguments:

    # mixture_cp_r_f32 takes the same arguments as mixture_cp_r.
    # Use: mixture_cp_r_f32(...)

=head2 mixture_h_r

In plain words: Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

Call: C<use Math::RiceMath::Combustion qw(mixture_h_r);> then C<mixture_h_r($thermo, $n, $t)>. The twin C<mixture_h_r_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles of each species.; 0 or more; the total is above 0; same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The enthalpy divided by R, in mole kelvin. Perl gives: number.

Errors: The call throws an exception object when C<n> is not valid, C<t> is not valid, or C<t> is outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(mixture_h_r);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", mixture_h_r( $thermo, [ 1, 2 ], 500 );

Output:

    -750

Method: It adds the enthalpy of each species, weighted by its moles.

Single-precision twin, same arguments:

    # mixture_h_r_f32 takes the same arguments as mixture_h_r.
    # Use: mixture_h_r_f32(...)

=head2 mixture_s_r

In plain words: Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

Call: C<use Math::RiceMath::Combustion qw(mixture_s_r);> then C<mixture_s_r($thermo, $n, $t, $p_ratio)>. The twin C<mixture_s_r_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles of each species.; 0 or more; the total is above 0; same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.


Result: The entropy divided by R, with the term for the mixing of the species. Perl gives: number.

Errors: The call throws an exception object when C<n>, C<t> or C<p_ratio> is not valid, or C<t> is outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(mixture_s_r);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", mixture_s_r( $thermo, [ 1, 2 ], 500, 1 );

Output:

    96.5921

Method: It adds the entropy of each species, the mixing term and the pressure term.

Single-precision twin, same arguments:

    # mixture_s_r_f32 takes the same arguments as mixture_s_r.
    # Use: mixture_s_r_f32(...)

=head2 temperature_from_enthalpy

In plain words: Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

Call: C<use Math::RiceMath::Combustion qw(temperature_from_enthalpy);> then C<temperature_from_enthalpy($thermo, $n, $h_r)>. The twin C<temperature_from_enthalpy_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles of each species.; 0 or more; the total is above 0; same length as C<thermo>.

C<h_r>: number; mol K; The enthalpy divided by R.; Finite.


Result: The temperature in K. Perl gives: number.

Errors: The call throws an exception object when C<n> or C<h_r> is not valid, the species ranges do not overlap, C<h_r> is outside the range, or the search does not finish in 200 steps. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(temperature_from_enthalpy);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", temperature_from_enthalpy( $thermo, [ 1, 2 ], 6000 );

Output:

    1040

Method: It searches the temperature range with a bracketing root search.

Single-precision twin, same arguments:

    # temperature_from_enthalpy_f32 takes the same arguments as temperature_from_enthalpy.
    # Use: temperature_from_enthalpy_f32(...)

=head2 temperature_from_entropy

In plain words: Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

Call: C<use Math::RiceMath::Combustion qw(temperature_from_entropy);> then C<temperature_from_entropy($thermo, $n, $s_r, $p_ratio)>. The twin C<temperature_from_entropy_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles of each species.; 0 or more; the total is above 0; same length as C<thermo>.

C<s_r>: number; mol; The entropy divided by R.; Finite.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.


Result: The temperature in K. Perl gives: number.

Errors: The call throws an exception object when an input is not valid, the species ranges do not overlap, C<s_r> is outside the range, or the search does not finish in 200 steps. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(temperature_from_entropy);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", temperature_from_entropy( $thermo, [ 1, 2 ], 100, 1 );

Output:

    656.706

Method: It searches the temperature range with a bracketing root search.

Single-precision twin, same arguments:

    # temperature_from_entropy_f32 takes the same arguments as temperature_from_entropy.
    # Use: temperature_from_entropy_f32(...)

=head2 equilibrium_hp

In plain words: Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_hp);> then C<equilibrium_hp($system, $h_r, $p_ratio, $options, $n, $work)>. The twin C<equilibrium_hp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<h_r>: number; mol K; The enthalpy divided by R.; Finite.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>.


Result: The temperature, the total moles and the iterations. The moles are in C<n>. Perl gives: Equilibrium hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input is not valid, C<h_r> is outside the range of the data, or the inner solve fails. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_hp equilibrium_work_len);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    my $system  = { thermo => $thermo, formula => [ 1, 2 ], b => [3] };
    my $options = { tol => 1e-8, max_iter => 200 };
    my $n       = [ 1, 1 ];
    my $work    = [ (0) x equilibrium_work_len( 1, 2 ) ];
    my $eq = equilibrium_hp( $system, 6000, 1, $options, $n, $work );
    printf "%.6g %.6g\n", @{$eq}{qw(t n_total)};

Output:

    857.143 3

Method: It searches the temperature at which the equilibrium mixture holds the given enthalpy.

Single-precision twin, same arguments:

    # equilibrium_hp_f32 takes the same arguments as equilibrium_hp.
    # Use: equilibrium_hp_f32(...)

=head2 equilibrium_sp

In plain words: Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_sp);> then C<equilibrium_sp($system, $s_r, $p_ratio, $options, $n, $work)>. The twin C<equilibrium_sp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<s_r>: number; mol; The entropy divided by R.; Finite.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>.


Result: The temperature, the total moles and the iterations. The moles are in C<n>. Perl gives: Equilibrium hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input is not valid, C<s_r> is outside the range of the data, or the inner solve fails. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_sp equilibrium_work_len);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    my $system  = { thermo => $thermo, formula => [ 1, 2 ], b => [3] };
    my $options = { tol => 1e-8, max_iter => 200 };
    my $n       = [ 1, 1 ];
    my $work    = [ (0) x equilibrium_work_len( 1, 2 ) ];
    my $eq = equilibrium_sp( $system, 90, 1, $options, $n, $work );
    printf "%.6g %.6g\n", @{$eq}{qw(t n_total)};

Output:

    1265.04 3

Method: It searches the temperature at which the equilibrium mixture has the given entropy.

Single-precision twin, same arguments:

    # equilibrium_sp_f32 takes the same arguments as equilibrium_sp.
    # Use: equilibrium_sp_f32(...)

=head2 mixture_u_r

In plain words: Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

Call: C<use Math::RiceMath::Combustion qw(mixture_u_r);> then C<mixture_u_r($thermo, $n, $t)>. The twin C<mixture_u_r_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles of each species.; 0 or more; the total is above 0; same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The internal energy divided by R, in mole kelvin. Perl gives: number.

Errors: The call throws an exception object when C<n> or C<t> is not valid, or C<t> is outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(mixture_u_r);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", mixture_u_r( $thermo, [ 1, 2 ], 500 );

Output:

    -2250

Method: It takes the enthalpy and subtracts the moles times the temperature.

Single-precision twin, same arguments:

    # mixture_u_r_f32 takes the same arguments as mixture_u_r.
    # Use: mixture_u_r_f32(...)

=head2 flame_temperature_hp

In plain words: Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

Call: C<use Math::RiceMath::Combustion qw(flame_temperature_hp);> then C<flame_temperature_hp($thermo, $reactants, $t_reactants, $products)>. The twin C<flame_temperature_hp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<reactants>: array reference of numbers; mol; The moles of each species in the reactants.; Same length as C<thermo>.

C<t_reactants>: number; K; The reactant temperature.; Above 0; inside the species range.

C<products>: array reference of numbers; mol; The moles of each species in the products.; Same length as C<thermo>.


Result: The flame temperature in K. Perl gives: number.

Errors: The call throws an exception object when an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(flame_temperature_hp);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", flame_temperature_hp( $thermo, [ 1, 0 ], 300, [ 0, 1 ] );

Output:

    677.778

Method: It finds the temperature at which the products hold the heat energy of the reactants.

Single-precision twin, same arguments:

    # flame_temperature_hp_f32 takes the same arguments as flame_temperature_hp.
    # Use: flame_temperature_hp_f32(...)

=head2 flame_temperature_uv

In plain words: Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

Call: C<use Math::RiceMath::Combustion qw(flame_temperature_uv);> then C<flame_temperature_uv($thermo, $reactants, $t_reactants, $products)>. The twin C<flame_temperature_uv_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<reactants>: array reference of numbers; mol; The moles of each species in the reactants.; Same length as C<thermo>.

C<t_reactants>: number; K; The reactant temperature.; Above 0; inside the species range.

C<products>: array reference of numbers; mol; The moles of each species in the products.; Same length as C<thermo>.


Result: The flame temperature in K. Perl gives: number.

Errors: The call throws an exception object when an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(flame_temperature_uv);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", flame_temperature_uv( $thermo, [ 1, 0 ], 300, [ 0, 1 ] );

Output:

    785.714

Method: It finds the temperature at which the products hold the internal energy of the reactants.

Single-precision twin, same arguments:

    # flame_temperature_uv_f32 takes the same arguments as flame_temperature_uv.
    # Use: flame_temperature_uv_f32(...)

=head2 explosion_pressure_ratio

In plain words: Tells you how many times the pressure rises when a mixture burns in a closed vessel.

Call: C<use Math::RiceMath::Combustion qw(explosion_pressure_ratio);> then C<explosion_pressure_ratio($reactants, $t_reactants, $products, $t_products)>. The twin C<explosion_pressure_ratio_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<reactants>: array reference of numbers; mol; The moles of the reactants.; 0 or more.

C<t_reactants>: number; K; The reactant temperature.; Above 0; inside the species range.

C<products>: array reference of numbers; mol; The moles of the products.; 0 or more.

C<t_products>: number; K; The product temperature.; Above 0.


Result: The final pressure divided by the start pressure, with no unit. Perl gives: number.

Errors: The call throws an exception object when a list or a temperature is not valid, or the lists differ in length. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(explosion_pressure_ratio);

    printf "%.6g\n", explosion_pressure_ratio( [ 1, 0 ], 300, [ 0, 1 ], 900 );

Output:

    3

Method: It uses the ideal gas law for the total moles and the temperatures.

Single-precision twin, same arguments:

    # explosion_pressure_ratio_f32 takes the same arguments as explosion_pressure_ratio.
    # Use: explosion_pressure_ratio_f32(...)

=head2 flame_temperature_hp_loss

In plain words: Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

Call: C<use Math::RiceMath::Combustion qw(flame_temperature_hp_loss);> then C<flame_temperature_hp_loss($thermo, $reactants, $t_reactants, $products, $heat_loss_r)>. The twin C<flame_temperature_hp_loss_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<reactants>: array reference of numbers; mol; The moles of each species in the reactants.; Same length as C<thermo>.

C<t_reactants>: number; K; The reactant temperature.; Above 0; inside the species range.

C<products>: array reference of numbers; mol; The moles of each species in the products.; Same length as C<thermo>.

C<heat_loss_r>: number; mol K; The heat lost, divided by R.; Finite.


Result: The flame temperature in K. Perl gives: number.

Errors: The call throws an exception object when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(flame_temperature_hp_loss);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", flame_temperature_hp_loss( $thermo, [ 1, 0 ], 300, [ 0, 1 ], 100 );

Output:

    655.556

Method: It finds the temperature at which the products hold the heat of the reactants minus the loss.

Single-precision twin, same arguments:

    # flame_temperature_hp_loss_f32 takes the same arguments as flame_temperature_hp_loss.
    # Use: flame_temperature_hp_loss_f32(...)

=head2 preheat_temperature_hp

In plain words: Tells you how warm you must heat the reactants to reach a flame temperature that you want.

Call: C<use Math::RiceMath::Combustion qw(preheat_temperature_hp);> then C<preheat_temperature_hp($thermo, $reactants, $products, $t_flame)>. The twin C<preheat_temperature_hp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<reactants>: array reference of numbers; mol; The moles of the reactants.; Same length as C<thermo>.

C<products>: array reference of numbers; mol; The moles of each species in the products.; Same length as C<thermo>.

C<t_flame>: number; K; The flame temperature.; Above 0; inside the species range.


Result: The start temperature of the reactants in K. Perl gives: number.

Errors: The call throws an exception object when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(preheat_temperature_hp);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", preheat_temperature_hp( $thermo, [ 1, 0 ], [ 0, 1 ], 700 );

Output:

    328.571

Method: It computes the heat of the products and searches for the reactant temperature with that heat.

Single-precision twin, same arguments:

    # preheat_temperature_hp_f32 takes the same arguments as preheat_temperature_hp.
    # Use: preheat_temperature_hp_f32(...)

=head2 cj_detonation

In plain words: Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

Call: C<use Math::RiceMath::Combustion qw(cj_detonation);> then C<cj_detonation($gamma, $q_rt)>. The twin C<cj_detonation_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<q_rt>: number; none; The heat released divided by R and the start temperature.; Finite and above 0.


Result: Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. Perl gives: Detonation hash.

Errors: The call throws an exception object when C<gamma> or C<q_rt> is not valid, or the result is not finite. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(cj_detonation);

    my $d = cj_detonation( 1.4, 10 );
    printf "%.6g %.6g %.6g %.6g\n", @{$d}{qw(mach p_ratio rho_ratio t_ratio)};

Output:

    3.95606 9.54606 1.63946 5.82268

Method: It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

Single-precision twin, same arguments:

    # cj_detonation_f32 takes the same arguments as cj_detonation.
    # Use: cj_detonation_f32(...)

=head2 element_totals

In plain words: Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

Call: C<use Math::RiceMath::Combustion qw(element_totals);> then C<element_totals($formula, $n, $b)>. The twin C<element_totals_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<formula>: array reference of numbers; atoms; The number of atoms of each element in each species, row by row for each element.; Finite, 0 or more.

C<n>: array reference of numbers; mol; The moles of each species.; Same length as the species.

C<b>: array reference of numbers; mol; The element totals. The function writes them.; One for each element.


Result: The moles of atoms of each element, written into C<b>. Perl gives: void; updates C<b>.

Errors: The call throws an exception object when C<b> is empty, C<n> has a bad number or the wrong size for C<formula>, or a formula number is not finite. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(element_totals);

    my @totals = (0);
    element_totals( [ 1, 2 ], [ 1, 1 ], \@totals );
    print "@totals\n";

Output:

    3

Method: It multiplies the formula matrix by the moles.

Single-precision twin, same arguments:

    # element_totals_f32 takes the same arguments as element_totals.
    # Use: element_totals_f32(...)

=head2 stoichiometric_ratio

In plain words: Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

Call: C<use Math::RiceMath::Combustion qw(stoichiometric_ratio);> then C<stoichiometric_ratio($valence, $fuel, $oxidizer)>. The twin C<stoichiometric_ratio_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<valence>: array reference of numbers; none; The valence of each element.; One value for each element.

C<fuel>: array reference of numbers; mol; The moles of each element in the fuel.; Same length as C<valence>.

C<oxidizer>: array reference of numbers; mol; The moles of each element in the oxidizer.; Same length as C<valence>.


Result: The units of oxidizer for each unit of fuel. Perl gives: number.

Errors: The call throws an exception object when the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(stoichiometric_ratio);

    printf "%.6g\n", stoichiometric_ratio( [ 4, -2 ], [ 1, 0 ], [ 0, 1 ] );

Output:

    2

Method: It divides the valence sum of the fuel by the valence sum of the oxidizer.

Single-precision twin, same arguments:

    # stoichiometric_ratio_f32 takes the same arguments as stoichiometric_ratio.
    # Use: stoichiometric_ratio_f32(...)

=head2 equivalence_ratio

In plain words: Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

Call: C<use Math::RiceMath::Combustion qw(equivalence_ratio);> then C<equivalence_ratio($valence, $fuel, $oxidizer, $ratio)>. The twin C<equivalence_ratio_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<valence>: array reference of numbers; none; The valence of each element.; One value for each element.

C<fuel>: array reference of numbers; mol; The moles of each element in the fuel.; Same length as C<valence>.

C<oxidizer>: array reference of numbers; mol; The moles of each element in the oxidizer.; Same length as C<valence>.

C<ratio>: number; none; The fuel to oxidizer ratio.; Above 0.


Result: The equivalence ratio, with no unit. Perl gives: number.

Errors: The call throws an exception object when the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or C<ratio> is not above 0. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equivalence_ratio);

    printf "%.6g\n", equivalence_ratio( [ 4, -2 ], [ 1, 0 ], [ 0, 1 ], 4 );

Output:

    0.5

Method: It divides the stoichiometric ratio by your ratio.

Single-precision twin, same arguments:

    # equivalence_ratio_f32 takes the same arguments as equivalence_ratio.
    # Use: equivalence_ratio_f32(...)

=head2 reaction_h_r

In plain words: Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

Call: C<use Math::RiceMath::Combustion qw(reaction_h_r);> then C<reaction_h_r($thermo, $nu, $t)>. The twin C<reaction_h_r_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<nu>: array reference of numbers; none; The signed coefficient of each species (products above 0, reactants below 0).; Same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The reaction enthalpy divided by R, in K. Perl gives: number.

Errors: The call throws an exception object when C<nu> has the wrong length or a bad number, or C<t> is not valid or outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(reaction_h_r);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", reaction_h_r( $thermo, [ -1, 1 ], 500 );

Output:

    -1500

Method: It adds the enthalpy of each species, weighted by its coefficient.

Single-precision twin, same arguments:

    # reaction_h_r_f32 takes the same arguments as reaction_h_r.
    # Use: reaction_h_r_f32(...)

=head2 reaction_ln_kp

In plain words: Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

Call: C<use Math::RiceMath::Combustion qw(reaction_ln_kp);> then C<reaction_ln_kp($thermo, $nu, $t)>. The twin C<reaction_ln_kp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<nu>: array reference of numbers; none; The signed coefficient of each species (products above 0, reactants below 0).; Same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The natural logarithm of the equilibrium constant, with no unit. Perl gives: number.

Errors: The call throws an exception object when C<nu> has the wrong length or a bad number, or C<t> is not valid or outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(reaction_ln_kp);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", reaction_ln_kp( $thermo, [ -1, 1 ], 500 );

Output:

    10.2146

Method: It adds the free energy of each species, weighted by its coefficient, and changes the sign.

Single-precision twin, same arguments:

    # reaction_ln_kp_f32 takes the same arguments as reaction_ln_kp.
    # Use: reaction_ln_kp_f32(...)

=head2 reaction_s_r

In plain words: Tells you how much the disorder of the energy changes in a reaction.

Call: C<use Math::RiceMath::Combustion qw(reaction_s_r);> then C<reaction_s_r($thermo, $nu, $t)>. The twin C<reaction_s_r_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<nu>: array reference of numbers; none; The signed coefficient of each species (products above 0, reactants below 0).; Same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The reaction entropy divided by R. Perl gives: number.

Errors: The call throws an exception object when C<nu> or C<t> is not valid, or C<t> is outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(reaction_s_r);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", reaction_s_r( $thermo, [ -1, 1 ], 500 );

Output:

    7.21461

Method: It adds the entropy of each species, weighted by its coefficient.

Single-precision twin, same arguments:

    # reaction_s_r_f32 takes the same arguments as reaction_s_r.
    # Use: reaction_s_r_f32(...)

=head2 reaction_cp_r

In plain words: Tells you how the heat of a reaction changes when the temperature rises.

Call: C<use Math::RiceMath::Combustion qw(reaction_cp_r);> then C<reaction_cp_r($thermo, $nu, $t)>. The twin C<reaction_cp_r_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<nu>: array reference of numbers; none; The signed coefficient of each species (products above 0, reactants below 0).; Same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The reaction heat capacity divided by R. Perl gives: number.

Errors: The call throws an exception object when C<nu> or C<t> is not valid, or C<t> is outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(reaction_cp_r);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", reaction_cp_r( $thermo, [ -1, 1 ], 500 );

Output:

    1

Method: It adds the heat capacity of each species, weighted by its coefficient.

Single-precision twin, same arguments:

    # reaction_cp_r_f32 takes the same arguments as reaction_cp_r.
    # Use: reaction_cp_r_f32(...)

=head2 reaction_ln_kc

In plain words: Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

Call: C<use Math::RiceMath::Combustion qw(reaction_ln_kc);> then C<reaction_ln_kc($thermo, $nu, $t, $p_ref)>. The twin C<reaction_ln_kc_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<nu>: array reference of numbers; none; The signed coefficient of each species (products above 0, reactants below 0).; Same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.

C<p_ref>: number; none; The reference pressure.; Above 0.


Result: The natural logarithm of the concentration equilibrium constant. Perl gives: number.

Errors: The call throws an exception object when C<nu>, C<p_ref> or C<t> is not valid, or C<t> is outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(reaction_ln_kc);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", reaction_ln_kc( $thermo, [ -1, 1 ], 500, 1 );

Output:

    10.2146

Method: It takes the logarithm of the pressure constant and adds a term for the change in moles.

Single-precision twin, same arguments:

    # reaction_ln_kc_f32 takes the same arguments as reaction_ln_kc.
    # Use: reaction_ln_kc_f32(...)

=head2 arrhenius_rate

In plain words: Tells you how fast a reaction goes at a given temperature.

Call: C<use Math::RiceMath::Combustion qw(arrhenius_rate);> then C<arrhenius_rate($a, $b, $ea_r, $t)>. The twin C<arrhenius_rate_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<a>: number; depends on the rate; The pre-exponential factor.; Finite and 0 or more.

C<b>: number; none; The temperature exponent.; Finite.

C<ea_r>: number; K; The activation energy divided by R.; Finite.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The rate constant, in logarithmic form. Perl gives: number.

Errors: The call throws an exception object when an input is not valid or the result is not finite. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(arrhenius_rate);

    printf "%.6g\n", arrhenius_rate( 1000, 0, 500, 1000 );

Output:

    606.531

Method: It uses the Arrhenius formula in logarithmic form.

Single-precision twin, same arguments:

    # arrhenius_rate_f32 takes the same arguments as arrhenius_rate.
    # Use: arrhenius_rate_f32(...)

=head2 reverse_rate_constant

In plain words: Tells you how fast a reaction runs backward when you know its forward speed and its balance.

Call: C<use Math::RiceMath::Combustion qw(reverse_rate_constant);> then C<reverse_rate_constant($kf, $ln_kc)>. The twin C<reverse_rate_constant_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<kf>: number; depends on the reaction; The forward rate constant.; Finite and above 0.

C<ln_kc>: number; none; The natural logarithm of Kc.; Finite.


Result: The reverse rate constant. Perl gives: number.

Errors: The call throws an exception object when an input is not valid or the result is not finite. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(reverse_rate_constant);

    printf "%.6g\n", reverse_rate_constant( 100, 2 );

Output:

    13.5335

Method: It divides the forward rate constant by the equilibrium constant.

Single-precision twin, same arguments:

    # reverse_rate_constant_f32 takes the same arguments as reverse_rate_constant.
    # Use: reverse_rate_constant_f32(...)

=head2 rate_of_progress

In plain words: Tells you how fast a reaction moves forward, net of the backward movement.

Call: C<use Math::RiceMath::Combustion qw(rate_of_progress);> then C<rate_of_progress($kf, $kr, $conc, $nu)>. The twin C<rate_of_progress_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<kf>: number; depends on the reaction; The forward rate constant.; Finite and 0 or more.

C<kr>: number; none; See the call.; Finite.

C<conc>: array reference of numbers; mol/m3; The concentration of each species.; 0 or more.

C<nu>: array reference of numbers; none; The signed coefficient of each species.; Same length as C<conc>.


Result: The net rate. Perl gives: number.

Errors: The call throws an exception object when an input is not valid, the lists differ in length, or the result is not finite. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(rate_of_progress);

    printf "%.6g\n", rate_of_progress( 2, 0.5, [ 1, 3 ], [ -1, 1 ] );

Output:

    0.5

Method: It uses the law of mass action for the forward and the reverse step.

Single-precision twin, same arguments:

    # rate_of_progress_f32 takes the same arguments as rate_of_progress.
    # Use: rate_of_progress_f32(...)

=head2 frozen_gamma

In plain words: Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

Call: C<use Math::RiceMath::Combustion qw(frozen_gamma);> then C<frozen_gamma($thermo, $n, $t)>. The twin C<frozen_gamma_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles of each species.; 0 or more; the total is above 0; same length as C<thermo>.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: Gamma, with no unit. Perl gives: number.

Errors: The call throws an exception object when C<n> or C<t> is not valid, or C<t> is outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(frozen_gamma);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", frozen_gamma( $thermo, [ 1, 2 ], 500 );

Output:

    1.31579

Method: It divides the heat capacity by the heat capacity minus the total moles.

Single-precision twin, same arguments:

    # frozen_gamma_f32 takes the same arguments as frozen_gamma.
    # Use: frozen_gamma_f32(...)

=head2 frozen_sound_speed

In plain words: Tells you how fast sound moves in a mixture whose make-up stays fixed.

Call: C<use Math::RiceMath::Combustion qw(frozen_sound_speed);> then C<frozen_sound_speed($thermo, $n, $molar_mass, $t)>. The twin C<frozen_sound_speed_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles of each species.; 0 or more; the total is above 0; same length as C<thermo>.

C<molar_mass>: array reference of numbers; kg/mol; The molar mass of each species.; Above 0.

C<t>: number; K; The temperature.; Finite and above 0; inside the range of each species.


Result: The speed of sound in m/s. Perl gives: number.

Errors: The call throws an exception object when C<n>, C<molar_mass> or C<t> is not valid, or C<t> is outside a species range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(frozen_sound_speed);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    printf "%.6g\n", frozen_sound_speed( $thermo, [ 1, 2 ], [ 0.002, 0.004 ], 500 );

Output:

    1281.02

Method: It uses gamma, the gas constant, the temperature and the mean molar mass.

Single-precision twin, same arguments:

    # frozen_sound_speed_f32 takes the same arguments as frozen_sound_speed.
    # Use: frozen_sound_speed_f32(...)

=head2 rocket_frozen

In plain words: Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

Call: C<use Math::RiceMath::Combustion qw(rocket_frozen);> then C<rocket_frozen($thermo, $n, $molar_mass, $t_c, $pc_pe)>. The twin C<rocket_frozen_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<thermo>: array reference of species hash references; none; The species data, one value for each species.; Not empty. Each value must hold the temperature.

C<n>: array reference of numbers; mol; The moles in the chamber.; 0 or more; the total is above 0.

C<molar_mass>: array reference of numbers; kg/mol; The molar mass of each species.; Above 0; same length as C<n>.

C<t_c>: number; K; The chamber temperature.; Above 0; inside the species range.

C<pc_pe>: number; none; The chamber pressure divided by the exit pressure.; Above 1.


Result: A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). Perl gives: Rocket hash.

Errors: The call throws an exception object when an input is not valid, a temperature is outside a species range, or an inner search fails. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(rocket_frozen);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    my $r = rocket_frozen( $thermo, [ 1, 2 ], [ 0.002, 0.004 ], 2500, 50 );
    printf "%.6g %.6g %.6g\n", @{$r}{qw(t_exit velocity_exit area_ratio)};

Output:

    977.659 5625.27 5.8165

Method: It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

Single-precision twin, same arguments:

    # rocket_frozen_f32 takes the same arguments as rocket_frozen.
    # Use: rocket_frozen_f32(...)

=head2 characteristic_velocity

In plain words: Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

Call: C<use Math::RiceMath::Combustion qw(characteristic_velocity);> then C<characteristic_velocity($gamma, $r_specific, $t_c)>. The twin C<characteristic_velocity_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<r_specific>: number; J/(kg K); The specific gas constant.; Above 0.

C<t_c>: number; K; The chamber temperature.; Above 0; inside the species range.


Result: The characteristic velocity in m/s. Perl gives: number.

Errors: The call throws an exception object when an input is not finite or not in its range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(characteristic_velocity);

    printf "%.6g\n", characteristic_velocity( 1.4, 300, 3000 );

Output:

    1385.48

Method: It uses the closed-form relation for a gas with constant gamma.

Single-precision twin, same arguments:

    # characteristic_velocity_f32 takes the same arguments as characteristic_velocity.
    # Use: characteristic_velocity_f32(...)

=head2 thrust_coefficient

In plain words: Tells you how much a nozzle multiplies the chamber pressure into thrust.

Call: C<use Math::RiceMath::Combustion qw(thrust_coefficient);> then C<thrust_coefficient($gamma, $pe_pc, $ambient_pc, $area_ratio)>. The twin C<thrust_coefficient_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<pe_pc>: number; none; The exit pressure divided by the chamber pressure.; Above 0 and below 1.

C<ambient_pc>: number; none; The ambient pressure divided by the chamber pressure.; 0 or more.

C<area_ratio>: number; none; The exit area divided by the throat area.; 1 or more.


Result: The thrust coefficient, with no unit. Perl gives: number.

Errors: The call throws an exception object when an input is not finite or not in its range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(thrust_coefficient);

    printf "%.6g\n", thrust_coefficient( 1.4, 0.02, 0.01, 8 );

Output:

    1.56617

Method: It uses the closed-form relation, with a term for the outside pressure.

Single-precision twin, same arguments:

    # thrust_coefficient_f32 takes the same arguments as thrust_coefficient.
    # Use: thrust_coefficient_f32(...)

=head2 exhaust_velocity

In plain words: Tells you how fast the gas leaves the nozzle.

Call: C<use Math::RiceMath::Combustion qw(exhaust_velocity);> then C<exhaust_velocity($gamma, $r_specific, $t_c, $pe_pc)>. The twin C<exhaust_velocity_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<r_specific>: number; J/(kg K); The specific gas constant.; Above 0.

C<t_c>: number; K; The chamber temperature.; Above 0; inside the species range.

C<pe_pc>: number; none; The exit pressure divided by the chamber pressure.; Above 0 and below 1.


Result: The exit speed in m/s. Perl gives: number.

Errors: The call throws an exception object when an input is not finite or not in its range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(exhaust_velocity);

    printf "%.6g\n", exhaust_velocity( 1.4, 300, 3000, 0.02 );

Output:

    2059.06

Method: It uses the closed-form relation for an ideal, smooth expansion.

Single-precision twin, same arguments:

    # exhaust_velocity_f32 takes the same arguments as exhaust_velocity.
    # Use: exhaust_velocity_f32(...)

=head2 area_ratio_from_mach

In plain words: Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

Call: C<use Math::RiceMath::Combustion qw(area_ratio_from_mach);> then C<area_ratio_from_mach($gamma, $mach)>. The twin C<area_ratio_from_mach_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<mach>: number; none; The Mach number.; Above 0.


Result: The local area divided by the throat area. Perl gives: number.

Errors: The call throws an exception object when C<gamma> or C<mach> is not finite or not in its range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(area_ratio_from_mach);

    printf "%.6g\n", area_ratio_from_mach( 1.4, 2 );

Output:

    1.6875

Method: It uses the closed-form area-Mach relation.

Single-precision twin, same arguments:

    # area_ratio_from_mach_f32 takes the same arguments as area_ratio_from_mach.
    # Use: area_ratio_from_mach_f32(...)

=head2 pressure_ratio_from_mach

In plain words: Tells you how far the pressure drops in a nozzle at a given Mach number.

Call: C<use Math::RiceMath::Combustion qw(pressure_ratio_from_mach);> then C<pressure_ratio_from_mach($gamma, $mach)>. The twin C<pressure_ratio_from_mach_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<mach>: number; none; The Mach number.; Above 0.


Result: The local pressure divided by the chamber pressure. Perl gives: number.

Errors: The call throws an exception object when C<gamma> or C<mach> is not finite or not in its range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(pressure_ratio_from_mach);

    printf "%.6g\n", pressure_ratio_from_mach( 1.4, 2 );

Output:

    0.127805

Method: It uses the closed-form smooth-flow pressure relation.

Single-precision twin, same arguments:

    # pressure_ratio_from_mach_f32 takes the same arguments as pressure_ratio_from_mach.
    # Use: pressure_ratio_from_mach_f32(...)

=head2 mach_from_area_ratio

In plain words: Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

Call: C<use Math::RiceMath::Combustion qw(mach_from_area_ratio);> then C<mach_from_area_ratio($gamma, $area_ratio, $supersonic)>. The twin C<mach_from_area_ratio_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<area_ratio>: number; none; The exit area divided by the throat area.; 1 or more.

C<supersonic>: integer, 0 or 1; none; C<true> for the supersonic answer, C<false> for the subsonic one.; none


Result: The Mach number. At area ratio 1 it is 1. Perl gives: number.

Errors: The call throws an exception object when an input is not valid, the search has no answer in its range, or the search does not finish. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(mach_from_area_ratio);

    printf "%.6g\n", mach_from_area_ratio( 1.4, 1.6875, 1 );

Output:

    2

Method: It solves the area-Mach relation for the branch that you choose.

Single-precision twin, same arguments:

    # mach_from_area_ratio_f32 takes the same arguments as mach_from_area_ratio.
    # Use: mach_from_area_ratio_f32(...)

=head2 normal_shock

In plain words: Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

Call: C<use Math::RiceMath::Combustion qw(normal_shock);> then C<normal_shock($gamma, $mach)>. The twin C<normal_shock_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<mach>: number; none; The Mach number.; Above 0.


Result: Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. Perl gives: Shock hash.

Errors: The call throws an exception object when C<gamma> or C<mach> is not finite or not in its range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(normal_shock);

    my $s = normal_shock( 1.4, 2 );
    printf "%.6g %.6g %.6g %.6g %.6g\n", @{$s}{qw(mach p_ratio rho_ratio t_ratio p0_ratio)};

Output:

    0.57735 4.5 2.66667 1.6875 0.720874

Method: It uses the closed-form shock relations.

=head2 mach_from_shock_pressure_ratio

In plain words: Tells you how fast a shock moves when you know how much it raises the pressure.

Call: C<use Math::RiceMath::Combustion qw(mach_from_shock_pressure_ratio);> then C<mach_from_shock_pressure_ratio($gamma, $p2_p1)>. The twin C<mach_from_shock_pressure_ratio_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The heat capacity ratio.; Finite and above 1.

C<p2_p1>: number; none; See the call.; Finite.


Result: The Mach number in front of the shock. Perl gives: number.

Errors: The call throws an exception object when C<gamma> or C<p2_p1> is not finite or not in its range. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(mach_from_shock_pressure_ratio);

    printf "%.6g\n", mach_from_shock_pressure_ratio( 1.4, 4.5 );

Output:

    2

Method: It inverts the closed-form shock relation.

Single-precision twin, same arguments:

    # mach_from_shock_pressure_ratio_f32 takes the same arguments as mach_from_shock_pressure_ratio.
    # Use: mach_from_shock_pressure_ratio_f32(...)

=head2 rocket_shifting

In plain words: Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

Call: C<use Math::RiceMath::Combustion qw(rocket_shifting);> then C<rocket_shifting($system, $molar_mass, $h_r, $pc_ratio, $pc_pe, $options, $n, $work)>. The twin C<rocket_shifting_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<molar_mass>: array reference of numbers; kg/mol; The molar mass of each species.; Above 0; same length as C<n>.

C<h_r>: number; mol K; The reactant enthalpy divided by R.; Finite.

C<pc_ratio>: number; none; The chamber pressure divided by the data pressure.; Above 0.

C<pc_pe>: number; none; The chamber pressure divided by the exit pressure.; Above 1.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>.


Result: A rocket result, as for C<rocket_frozen>. The exit moles are in C<n>. Perl gives: Rocket hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input is not valid, an equilibrium solve fails, or the throat search fails. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_work_len mixture_h_r rocket_shifting);

    sub species {
        my ( $cp, $h, $s ) = @_;
        return {
            t_low  => 200,
            t_high => 3000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $hrt = $cp + $h / $t;
                my $sr  = $cp * log($t) + $s;
                return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
            },
        };
    }
    my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
    my $system  = { thermo => $thermo, formula => [ 1, 2 ], b => [3] };
    my $options = { tol => 1e-8, max_iter => 200 };
    my $n       = [ 1, 1 ];
    my $work    = [ (0) x equilibrium_work_len( 1, 2 ) ];
    my $h_r = mixture_h_r( $thermo, [ 1, 1 ], 2500 );
    my $r = rocket_shifting( $system, [ 0.002, 0.004 ], $h_r, 1, 50, $options, $n, $work );
    printf "%.6g %.6g %.6g\n", @{$r}{qw(t_chamber velocity_exit area_ratio)};

Output:

    1809.52 5952.96 5.15848

Method: It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

Single-precision twin, same arguments:

    # rocket_shifting_f32 takes the same arguments as rocket_shifting.
    # Use: rocket_shifting_f32(...)

=head2 reflected_shock

In plain words: Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

Call: C<use Math::RiceMath::Combustion qw(reflected_shock);> then C<reflected_shock($gamma, $mach)>. The twin C<reflected_shock_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<gamma>: number; none; The ratio of heat capacities of the gas.; Finite and above 1.

C<mach>: number; none; The Mach number of the incident shock.; Finite and at least 1.


Result: The Mach number, the pressure ratio, the density ratio and the temperature ratio of the reflected shock. Perl gives: hash reference with C<mach>, C<p_ratio>, C<rho_ratio>, C<t_ratio>.

Errors: The call throws an exception object when C<gamma> or C<mach> is not finite or not in its range. The class is C<Math::RiceMath::Combustion::Error::> and the kind name is C<InvalidInput>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(reflected_shock);

    my $r = reflected_shock( 1.4, 2.0 );
    printf "%.6g %.6g %.6g %.6g\n", @{$r}{qw(mach p_ratio rho_ratio t_ratio)};

Output:

    1.73205 3.33333 2.25 1.48148

Method: It uses the closed-form relations for a reflected shock.

Single-precision twin, same arguments:

    # reflected_shock_f32 takes the same arguments as reflected_shock.
    # Use: reflected_shock_f32(...)

=head2 equilibrium_sound_speed

In plain words: Find sound speed at equilibrium.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_sound_speed);> then C<equilibrium_sound_speed($system, $t, $p_ratio, $molar_mass, $options, $n, $work)>. The twin C<equilibrium_sound_speed_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<t>: number; K; The temperature.; Finite and above 0.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<molar_mass>: array reference of numbers; kg/mol; The mass of one mole of each species.; Each above 0; same length as the species.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: The speed of sound in m/s. Perl gives: number; updates C<n>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_sound_speed);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $a = equilibrium_sound_speed( $system, 1000, 1, [ 0.001, 0.002 ], $options, [ 1, 0.5 ], [ (0) x 4000 ] );
    printf "%.6g\n", $a;

Output:

    3722.42

Method: It uses C<gamma_s> of C<equilibrium_derivatives> and the mean molar mass.

Single-precision twin, same arguments:

    # equilibrium_sound_speed_f32 takes the same arguments as equilibrium_sound_speed.
    # Use: equilibrium_sound_speed_f32(...)

=head2 equilibrium_derivatives

In plain words: Find heat capacity and sound gamma at equilibrium.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_derivatives);> then C<equilibrium_derivatives($system, $t, $p_ratio, $options, $n, $work)>. The twin C<equilibrium_derivatives_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<t>: number; K; The temperature.; Finite and above 0.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: A hash reference with C<equilibrium> (a hash with C<t>, C<n_total>, C<iterations>), C<cp_r>, C<cv_r>, C<dlnv_dlnt>, C<dlnv_dlnp>, C<gamma> and C<gamma_s>. Perl gives: EquilibriumDerivatives hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_derivatives);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $d = equilibrium_derivatives( $system, 1000, 1, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
    printf "%.6g %.6g %.6g\n", @{$d}{qw(cp_r cv_r gamma_s)};

Output:

    5.00031 3.00007 1.66664

Method: It solves the equilibrium and then solves the linear equations for the derivatives of the make-up.

Single-precision twin, same arguments:

    # equilibrium_derivatives_f32 takes the same arguments as equilibrium_derivatives.
    # Use: equilibrium_derivatives_f32(...)

=head2 equilibrium_newton_tp

In plain words: Solve at fixed temperature and pressure.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_newton_tp);> then C<equilibrium_newton_tp($system, $t, $p_ratio, $options, $n, $work)>. The twin C<equilibrium_newton_tp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<t>: number; K; The temperature.; Finite and above 0.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: The temperature, the total moles and the number of iterations. The moles of each species are in C<n>. Perl gives: Equilibrium hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_newton_tp);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $eq = equilibrium_newton_tp( $system, 1000, 1, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
    printf "%.6g %.6g %d\n", @{$eq}{qw(t n_total iterations)};

Output:

    1000 1.99988 10

Method: It solves the equilibrium conditions with a Newton iteration; it gives the same state as C<equilibrium_tp>.

Single-precision twin, same arguments:

    # equilibrium_newton_tp_f32 takes the same arguments as equilibrium_newton_tp.
    # Use: equilibrium_newton_tp_f32(...)

=head2 equilibrium_newton_hp

In plain words: Solve at fixed enthalpy and pressure.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_newton_hp);> then C<equilibrium_newton_hp($system, $h_r, $p_ratio, $t_start, $options, $n, $work)>. The twin C<equilibrium_newton_hp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<h_r>: number; K; The enthalpy divided by the gas constant R.; Finite.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<t_start>: number; K; The first guess of the temperature.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: The temperature that was found, the total moles and the number of iterations. The moles of each species are in C<n>. Perl gives: Equilibrium hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_newton_hp);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $eq = equilibrium_newton_hp( $system, 1000, 1, 1000, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
    printf "%.6g %.6g %d\n", @{$eq}{qw(t n_total iterations)};

Output:

    498.298 1.99943 9

Method: It adds the temperature to the Newton unknowns and keeps the enthalpy fixed.

Single-precision twin, same arguments:

    # equilibrium_newton_hp_f32 takes the same arguments as equilibrium_newton_hp.
    # Use: equilibrium_newton_hp_f32(...)

=head2 equilibrium_newton_sp

In plain words: Solve at fixed entropy and pressure.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_newton_sp);> then C<equilibrium_newton_sp($system, $s_r, $p_ratio, $t_start, $options, $n, $work)>. The twin C<equilibrium_newton_sp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<s_r>: number; none; The entropy divided by the gas constant R.; Finite.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<t_start>: number; K; The first guess of the temperature.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: The temperature that was found, the total moles and the number of iterations. The moles of each species are in C<n>. Perl gives: Equilibrium hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_newton_sp);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $eq = equilibrium_newton_sp( $system, 50, 1, 1000, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
    printf "%.6g %.6g %d\n", @{$eq}{qw(t n_total iterations)};

Output:

    2203.06 1.99997 11

Method: It adds the temperature to the Newton unknowns and keeps the entropy fixed.

Single-precision twin, same arguments:

    # equilibrium_newton_sp_f32 takes the same arguments as equilibrium_newton_sp.
    # Use: equilibrium_newton_sp_f32(...)

=head2 equilibrium_condensed_tp

In plain words: Finds the gas and solid or liquid amounts at a given temperature and pressure.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_condensed_tp);> then C<equilibrium_condensed_tp($system, $gas_species, $t, $p_ratio, $options, $n, $work)>. The twin C<equilibrium_condensed_tp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<gas_species>: integer; none; The number of species that are gas. The species after them are condensed.; From 0 to the number of species.

C<t>: number; K; The temperature.; Finite and above 0.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: The temperature, the total moles and the number of iterations. The moles of each species are in C<n>. Perl gives: Equilibrium hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_condensed_tp);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $eq = equilibrium_condensed_tp( $system, 1, 1000, 1, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
    printf "%.6g %.6g %d\n", @{$eq}{qw(t n_total iterations)};

Output:

    1000 2 6

Method: It solves the gas equilibrium and adds or drops the condensed species until the conditions hold.

Single-precision twin, same arguments:

    # equilibrium_condensed_tp_f32 takes the same arguments as equilibrium_condensed_tp.
    # Use: equilibrium_condensed_tp_f32(...)

=head2 equilibrium_ions_tp

In plain words: Finds charged gas amounts while keeping total charge zero.

Call: C<use Math::RiceMath::Combustion qw(equilibrium_ions_tp);> then C<equilibrium_ions_tp($system, $charges, $electron, $t, $p_ratio, $options, $n, $work)>. The twin C<equilibrium_ions_tp_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<charges>: array reference of numbers; e; The electric charge of each species, in units of the proton charge.; One whole number for each species; at least one positive.

C<electron>: integer; none; The index of the electron species.; The index of an atomless species of charge -1.

C<t>: number; K; The temperature.; Finite and above 0.

C<p_ratio>: number; none; The pressure divided by the pressure of the species data.; Finite and above 0.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n>: array reference of numbers; mol; The start moles of each species. The function writes the result.; Same length as the species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: The temperature, the total moles and the number of iterations. The moles of each species are in C<n>. Perl gives: Equilibrium hash; updates C<n>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: This example uses a system with no electron species, so it shows the error that the function gives. Use a system that has an atomless species of charge -1 for a real solve.

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(equilibrium_ions_tp);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $ok = eval { equilibrium_ions_tp( $system, [ 1, 0 ], 1, 1000, 1, $options, [ 1, 0.5 ], [ (0) x 4000 ] ); 1 };
    if ( !$ok ) {
        my $error = $@;
        die $error if !ref $error || !$error->isa('Math::RiceMath::Combustion::Error');
        printf "%s %s\n", $error->kind_name, $error->field;
    }

Output:

    invalid_input electron

Method: It adds the charge balance to the atom balance and solves for the ion and electron moles.

Single-precision twin, same arguments:

    # equilibrium_ions_tp_f32 takes the same arguments as equilibrium_ions_tp.
    # Use: equilibrium_ions_tp_f32(...)

=head2 rocket_finite_area

In plain words: Find the gas states and nozzle performance when the combustion chamber has a finite area.

Call: C<use Math::RiceMath::Combustion qw(rocket_finite_area);> then C<rocket_finite_area($system, $molar_mass, $h_r, $pinj_ratio, $pinj_pe, $ac_at, $n_injector, $n_combustor, $n_exit, $work)>. The twin C<rocket_finite_area_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<molar_mass>: array reference of numbers; kg/mol; The mass of one mole of each species.; Each above 0; same length as the species.

C<h_r>: number; K; The enthalpy divided by the gas constant R.; Finite.

C<pinj_ratio>: number; none; The injector pressure divided by the pressure of the species data.; Finite and above 0.

C<pinj_pe>: number; none; The injector pressure divided by the exit pressure.; Finite and above 1.

C<ac_at>: number; none; The combustor area divided by the throat area.; Finite and above 1.

C<n_injector>: array reference of numbers; mol; The moles of each species at the injector. The function writes the result here.; One value for each species.

C<n_combustor>: array reference of numbers; mol; The moles of each species at the end of the combustor. The function writes the result here.; One value for each species.

C<n_exit>: array reference of numbers; mol; The moles of each species at the exit. The function writes the result here.; One value for each species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: A hash reference with C<injector> and C<combustor> (each a hash with C<t>, C<p_ratio>, C<velocity>, C<n_total>), C<p_inf_ratio> and C<rocket> (a hash with C<t_chamber>, C<t_throat>, C<pt_pc>, C<t_exit>, C<velocity_exit>, C<area_ratio>, C<cstar>, C<cf>, C<isp_vacuum>). Perl gives: FiniteAreaRocket hash; updates C<n_injector>, C<n_combustor>, C<n_exit>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(rocket_finite_area);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $r = rocket_finite_area(
        $system, [ 0.001, 0.002 ], 15000, 1, 100, 2, [ 1, 0.5 ], [ 1, 0.5 ], [ 1, 0.5 ], [ (0) x 4000 ]
    );
    printf "%.6g %.6g %.6g\n", $r->{injector}{t}, $r->{combustor}{p_ratio}, $r->{rocket}{isp_vacuum};

Output:

    3298.16 0.87095 11131.1

Method: It solves the injector state, the combustor state with momentum loss, and then the nozzle expansion.

Single-precision twin, same arguments:

    # rocket_finite_area_f32 takes the same arguments as rocket_finite_area.
    # Use: rocket_finite_area_f32(...)

=head2 rocket_finite_area_with_options

In plain words: Find the finite-area chamber and nozzle result with your chosen solve limits.

Call: C<use Math::RiceMath::Combustion qw(rocket_finite_area_with_options);> then C<rocket_finite_area_with_options($system, $molar_mass, $h_r, $pinj_ratio, $pinj_pe, $ac_at, $options, $n_injector, $n_combustor, $n_exit, $work)>. The twin C<rocket_finite_area_with_options_f32> takes the same arguments and uses single precision (binary32).

Inputs: 

C<system>: hash reference with C<thermo>, C<formula>, C<b>; none; The species and elements, made by C<NewSystem>.; Valid C<System>.

C<molar_mass>: array reference of numbers; kg/mol; The mass of one mole of each species.; Each above 0; same length as the species.

C<h_r>: number; K; The enthalpy divided by the gas constant R.; Finite.

C<pinj_ratio>: number; none; The injector pressure divided by the pressure of the species data.; Finite and above 0.

C<pinj_pe>: number; none; The injector pressure divided by the exit pressure.; Finite and above 1.

C<ac_at>: number; none; The combustor area divided by the throat area.; Finite and above 1.

C<options>: hash reference with C<tol>, C<max_iter>; none; The solver settings.; C<Tol> between 0 and 1; C<MaxIter> at least 1.

C<n_injector>: array reference of numbers; mol; The moles of each species at the injector. The function writes the result here.; One value for each species.

C<n_combustor>: array reference of numbers; mol; The moles of each species at the end of the combustor. The function writes the result here.; One value for each species.

C<n_exit>: array reference of numbers; mol; The moles of each species at the exit. The function writes the result here.; One value for each species.

C<work>: array reference of numbers; none; A work slice that the function uses.; Length C<EquilibriumWorkLen(elements, species)>, or 4000 for small systems.


Result: A hash reference with C<injector> and C<combustor> (each a hash with C<t>, C<p_ratio>, C<velocity>, C<n_total>), C<p_inf_ratio> and C<rocket> (a hash with C<t_chamber>, C<t_throat>, C<pt_pc>, C<t_exit>, C<velocity_exit>, C<area_ratio>, C<cstar>, C<cf>, C<isp_vacuum>). Perl gives: FiniteAreaRocket hash; updates C<n_injector>, C<n_combustor>, C<n_exit>, C<work>.

Errors: The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is C<Math::RiceMath::Combustion::Error::> and a kind name such as C<InvalidInput>, C<OutOfRange>, C<NoSolution>, C<NoConvergence> or C<Singular>. Read C<kind_name>, C<field> and C<reason>, then correct that input. See Errors.

Example: 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Combustion qw(rocket_finite_area_with_options);

    sub species {
        my ( $cp, $h0, $s0 ) = @_;
        return {
            t_low  => 200,
            t_high => 6000,
            eval   => sub {
                my ( undef, $kind, $t ) = @_;
                my $h = $h0 + $cp * ( $t - 298.15 );
                my $s = $s0 + $cp * log( $t / 298.15 );
                return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
            },
        };
    }
    my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
    my $options = { tol => 1e-10, max_iter => 100 };
    my $r = rocket_finite_area_with_options(
        $system, [ 0.001, 0.002 ], 15000, 1, 100, 2, $options, [ 1, 0.5 ], [ 1, 0.5 ], [ 1, 0.5 ], [ (0) x 4000 ]
    );
    printf "%.6g %.6g %.6g\n", $r->{injector}{t}, $r->{combustor}{p_ratio}, $r->{rocket}{isp_vacuum};

Output:

    3298.16 0.87095 11131.1

Method: It is the method of C<rocket_finite_area>, with the C<tol> and C<max_iter> of C<options>.

Single-precision twin, same arguments:

    # rocket_finite_area_with_options_f32 takes the same arguments as rocket_finite_area_with_options.
    # Use: rocket_finite_area_with_options_f32(...)

=head1 ERRORS

Catch failures with C<eval>, save C<$@> at once, and use C<< ->isa >> to tell the classes apart. Check C<ref> first: wrong argument counts and Perl marshaling errors can throw ordinary Perl errors before C is called. Native exceptions inherit from C<Math::RiceMath::Combustion::Error>. The classes are:

=over 4

=item C<Math::RiceMath::Combustion::Error::InvalidInput>

Kind 1. Thrown when the C library reports this kind. Read C<kind_name>, C<field> and C<reason>.

=item C<Math::RiceMath::Combustion::Error::OutOfRange>

Kind 2. Thrown when the C library reports this kind. Read C<kind_name>, C<field> and C<reason>.

=item C<Math::RiceMath::Combustion::Error::NoSolution>

Kind 3. Thrown when the C library reports this kind. Read C<kind_name>, C<field> and C<reason>.

=item C<Math::RiceMath::Combustion::Error::NoConvergence>

Kind 4. Thrown when the C library reports this kind. Read C<kind_name>, C<field> and C<reason>.

=item C<Math::RiceMath::Combustion::Error::Singular>

Kind 5. Thrown when the C library reports this kind. Read C<kind_name>, C<field> and C<reason>.

=item C<Math::RiceMath::Combustion::Error::NullPointer>

Kind 6. Thrown when the C library reports this kind. Read C<kind_name>, C<field> and C<reason>.

=item C<Math::RiceMath::Combustion::Error::Panic>

Kind 7. Thrown when the C library reports this kind. Read C<kind_name>, C<field> and C<reason>.

=item C<Math::RiceMath::Combustion::Error::UnknownError>

Kind 8. Thrown when the C library reports this kind. Read C<kind_name>, C<field> and C<reason>.

=item C<Math::RiceMath::Combustion::Error::LibraryNotFound>

Thrown when the module finds no native library. It stringifies with the selected path and the fallback path. It has no native diagnostic fields.

=back

The accessors are C<status> (the complete encoded C code), C<kind> (low byte), C<kind_name>, C<field> (the native argument name), C<reason>, and C<position> (the zero-based C argument position; -1 if absent). C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> return C<undef> when the native detail does not have them. Exceptions stringify as kind name, field and reason. Each call owns its detail. There is no shared last-error state.

=head1 NUMBER TYPES AND ACCURACY

Unsuffixed functions use binary64 (a Perl number as a C double). The C<_f32> twins round the inputs to binary32 and return Perl numbers. Counts and C<supersonic> are integers. C<equilibrium_work_len> returns an integer in both precisions. Both precisions use the Rust core and its libm math.

Equal inputs and callback results give the result bits of the Rust core, because the module calls the same compiled library. Perl callbacks that do their own math need not match those bits. The tests replay the results that the native library gives for the test table, and compare the Perl results with them.

=head1 SEE ALSO

L<Math::RiceMath::Combustion::Error>, L<Math::RiceMath::Combustion::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-combustion/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>

=head1 SUPPORT

Report a fault or ask a question at L<https://github.com/ricemath/ricemath-combustion/issues>. The documentation is at L<https://metacpan.org/pod/Math::RiceMath::Combustion>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright Kevin J. Rice. L<https://justanyone.com>

This library is licensed under MIT OR Apache-2.0.

=cut
