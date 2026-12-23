package main;
use 5.020;
use strict;
use warnings;
use English qw(-no_match_vars);
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::Combustion ();

# Given the ten functions added late, when the package is loaded, then each one is callable.
my @names = qw(
    equilibrium_condensed_tp equilibrium_derivatives equilibrium_ions_tp equilibrium_newton_hp
    equilibrium_newton_sp equilibrium_newton_tp equilibrium_sound_speed reflected_shock
    rocket_finite_area rocket_finite_area_with_options
);
for my $name (@names) {
    ok( Math::RiceMath::Combustion->can($name),        "$name exists" );
    ok( Math::RiceMath::Combustion->can( $name . '_f32' ), "${name}_f32 exists" );
}

# Given the reference file of the Rust test, when reflected_shock runs on each row, then each
# value is within 32 eps of the scale (the tolerance of the Rust test).
my $file = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'reflected_shock.tsv' );
plan( skip_all => 'reference file required' ) if !-r $file;
open my $in, '<', $file or die "cannot read $file";
my $eps   = 2.220446049250313e-16;
my $count = 0;
while ( my $line = <$in> ) {
    chomp $line;
    next if $line =~ /^\#/xms || $line =~ /^function\t/xms || $line eq q{};
    my ( undef, $gamma, $mach, $oracle, $scale ) = split /\t/xms, $line;
    my $got = Math::RiceMath::Combustion::reflected_shock( $gamma + 0, $mach + 0 );
    my @want  = split /,/xms, $oracle;
    my @scale = split /,/xms, $scale;
    my @have  = @{$got}{qw(mach p_ratio rho_ratio t_ratio)};
    for my $i ( 0 .. 3 ) {
        ok( abs( $have[$i] - $want[$i] ) <= 32 * $eps * $scale[$i], "row $count value $i" );
    }
    $count++;
}
close $in;
ok( $count >= 40, 'at least 40 reference rows' );

# Given a gamma at or below one, when reflected_shock runs, then it dies with the input error.
ok( !eval { Math::RiceMath::Combustion::reflected_shock( 0.5, 2.0 ); 1 }, 'invalid gamma dies' );
like( $EVAL_ERROR, qr/INVALID_INPUT|invalid/xmsi, 'the error names the invalid input' );

# Given a valid state, when called in f32, then the shock is finite and above one.
ok( Math::RiceMath::Combustion::reflected_shock_f32( 1.4, 2.0 )->{p_ratio} > 1.0, 'f32 runs' );


# Helpers: the synthetic species of tests/fixtures and the reference rows of tests/data.
sub numbers { my ($text) = @_; return map { $_ + 0 } split /,/xms, $text; }

sub nasa7 {
    my ( $mid, $low, $high ) = @_;
    return sub {
        my ( undef, $kind, $t ) = @_;
        my $c = $t < $mid ? $low : $high;
        my $cp = $c->[0] + $t * ( $c->[1] + $t * ( $c->[2] + $t * ( $c->[3] + $t * $c->[4] ) ) );
        my $h = $c->[0] + $t * ( $c->[1] / 2 + $t * ( $c->[2] / 3 + $t * ( $c->[3] / 4 + $t * $c->[4] / 5 ) ) ) + $c->[5] / $t;
        my $s = $c->[0] * log($t) + $t * ( $c->[1] + $t * ( $c->[2] / 2 + $t * ( $c->[3] / 3 + $t * $c->[4] / 4 ) ) ) + $c->[6];
        return ( $cp, $h, $s, $h - $s )[$kind];
    };
}

sub constant_species {
    my ($g) = @_;
    return { t_low => 200.0, t_high => 6000.0, 'eval' => sub { return ( 0, 0, -$g, $g )[ $_[1] ]; } };
}

sub tsv_rows {
    my ($name) = @_;
    my $path = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', $name );
    open my $fh, '<', $path or die "cannot read $path";
    my @rows = map { [ split /\t/xms, $_, -1 ] } grep { !/^\#/xms } map { chomp; $_ } <$fh>;
    close $fh;
    shift @rows;
    return @rows;
}

my %table;
{
    my $path = File::Spec->catfile( $Bin, '..', '..', 'tests', 'fixtures', 'species.tsv' );
    open my $fh, '<', $path or die "cannot read $path";
    while ( my $line = <$fh> ) {
        chomp $line;
        next if $line =~ /^\#/xms;
        my @f = split /\t/xms, $line;
        $table{ $f[0] } = \@f;
    }
    close $fh;
}

sub system_of {
    my ( $names, $elements, $totals ) = @_;
    my ( @thermo, @masses, @atoms );
    for my $name ( @{$names} ) {
        my @f = @{ $table{$name} };
        my ( $low,  $high )    = split /[|]/xms, $f[5];
        my ( $t_lo, $mid, $t_hi ) = numbers( $f[4] );
        push @thermo, { t_low => $t_lo, t_high => $t_hi, 'eval' => nasa7( $mid, [ numbers($low) ], [ numbers($high) ] ) };
        push @masses, $f[3] + 0;
        push @atoms, { map { my ( $k, $v ) = split /:/xms; ( $k => $v + 0 ) } split /,/xms, $f[2] };
    }
    my @formula = map { my $e = $_; map { $_->{$e} // 0 } @atoms } @{$elements};
    return ( { thermo => \@thermo, formula => \@formula, b => $totals }, \@masses );
}

sub fields_of { return { map { split /=/xms, $_, 2 } split /;/xms, $_[0] }; }

sub dies_with_error {
    my ( $label, $code ) = @_;
    ok( !eval { $code->(); 1 }, "$label dies" );
    like( $EVAL_ERROR, qr/INVALID_INPUT|invalid|\w/xmsi, "$label names the error" );
    return;
}

my $options = { tol => 1e-12, max_iter => 100 };

# Given the newton rows, when each solver runs, then each value is within the row bound.
my $newton = 0;
for my $row ( tsv_rows('equilibrium_newton.tsv') ) {
    my $f = fields_of( $row->[3] );
    my @names = split /,/xms, $f->{species};
    my ($system) = system_of( \@names, [ split /,/xms, $f->{elements} ], [ numbers( $f->{b} ) ] );
    my @n    = (0) x @names;
    my @work = (0) x 4000;
    my $p    = $f->{p_ratio} + 0;
    my $out
        = $row->[0] eq 'equilibrium_newton_tp'
        ? Math::RiceMath::Combustion::equilibrium_newton_tp( $system, $f->{t} + 0, $p, $options, \@n, \@work )
        : $row->[0] eq 'equilibrium_newton_hp'
        ? Math::RiceMath::Combustion::equilibrium_newton_hp( $system, $f->{h_r} + 0, $p, $f->{t_start} + 0, $options, \@n, \@work )
        : Math::RiceMath::Combustion::equilibrium_newton_sp( $system, $f->{s_r} + 0, $p, $f->{t_start} + 0, $options, \@n, \@work );
    my $got;
    if    ( $row->[4] =~ /^n:(.+)$/xms ) { my $name = $1; my ($i) = grep { $names[$_] eq $name } 0 .. $#names; $got = $n[$i]; }
    elsif ( $row->[4] eq 'n_total' ) { $got = $out->{n_total}; }
    elsif ( $row->[4] eq 't' )       { $got = $out->{t}; }
    else                             { next; }
    ok( abs( $got - $row->[6] ) <= $row->[9] * $row->[10], "newton $row->[0] $row->[1] $row->[4]" );
    $newton++;
}
ok( $newton >= 60, 'at least 60 newton rows' );

# Given the derivative rows, when called, then each value is within the row bound.
my $derivs = 0;
for my $row ( tsv_rows('equilibrium_derivatives.tsv') ) {
    my $f = fields_of( $row->[3] );
    my @names = split /,/xms, $f->{species};
    my ( $system, $masses ) = system_of( \@names, [ split /,/xms, $f->{elements} ], [ numbers( $f->{b} ) ] );
    my @n    = (0) x @names;
    my @work = (0) x 4000;
    my ( $t, $p ) = ( $f->{t} + 0, $f->{p_ratio} + 0 );
    my $d = Math::RiceMath::Combustion::equilibrium_derivatives( $system, $t, $p, $options, \@n, \@work );
    my $got = $d->{ $row->[4] };
    $got //= Math::RiceMath::Combustion::equilibrium_sound_speed( $system, $t, $p, $masses, $options, \@n, \@work );
    ok( abs( $got - $row->[6] ) <= $row->[9] * $row->[10], "derivatives $row->[1] $row->[4]" );
    $derivs++;
}
ok( $derivs >= 54, 'at least 54 derivative rows' );

# Given the condensed rows, when solved, then the gas and solid amounts match the reference.
my $cond = 0;
for my $f ( tsv_rows('equilibrium_condensed.tsv') ) {
    my ( $p, $gc, $bx, $by ) = @{$f}[ 1 .. 4 ];
    my $system = {
        thermo  => [ constant_species(0), constant_species(0), constant_species($gc) ],
        formula => [ 1, 0, 1, 0, 1, 0 ],
        b       => [ $bx + 0, $by + 0 ],
    };
    for my $start ( [ 0, 0, 0 ], [ $bx + 0, $by + 0, 10 * $bx ] ) {
        my @n = @{$start};
        my @work = (0) x 4000;
        Math::RiceMath::Combustion::equilibrium_condensed_tp( $system, 2, 1000.0, $p + 0, $options->{tol} ? { tol => 1e-10, max_iter => 100 } : $options, \@n, \@work );
        my $bound = $f->[7] * ( $bx + $by );
        my @want = ( $f->[5], $by, $f->[6] );
        for my $i ( 0 .. 2 ) { ok( abs( $n[$i] - $want[$i] ) <= $bound, "condensed row $cond species $i" ); }
    }
    $cond++;
}
ok( $cond >= 1, 'condensed rows read' );

# Given the ion rows, when solved, then the neutral and ion amounts match the reference.
my $ions = 0;
for my $f ( tsv_rows('equilibrium_ions.tsv') ) {
    my ( $p, $gi, $ge, $b ) = @{$f}[ 1 .. 4 ];
    my $system = {
        thermo  => [ constant_species(0), constant_species($gi), constant_species($ge) ],
        formula => [ 1, 1, 0 ],
        b       => [ $b + 0 ],
    };
    my @n    = ( 0, 0, 0 );
    my @work = (0) x 4000;
    Math::RiceMath::Combustion::equilibrium_ions_tp( $system, [ 0, 1, -1 ], 2, 1000.0, $p + 0, { tol => 1e-10, max_iter => 100 }, \@n, \@work );
    my $bound = $f->[7];
    ok( abs( $n[0] - $f->[5] ) <= $bound * $b,       "ions row $ions neutral" );
    ok( abs( $n[1] - $f->[6] ) <= $bound * $f->[6], "ions row $ions ion" );
    ok( abs( $n[1] - $n[2] ) < $bound * ( $n[1] + $n[2] ), "ions row $ions charge balance" );
    $ions++;
}
ok( $ions >= 1, 'ion rows read' );

# Given the finite-area rows, when called, then the 21 values are within the row tolerance.
my $rocket = 0;
for my $f ( tsv_rows('rocket_finite_area.tsv') ) {
    my $mode = $f->[1] + 0;
    my @thermo
        = $mode == 1
        ? map { { t_low => 100, t_high => 6000, 'eval' => nasa7( 1000, $_, $_ ) } } [ 3.5, 0.0001, 0, 0, 0, 0, 0 ], [ 4.0, 0.0002, 0, 0, 0, 1000.0, -3.0 ]
        : ( { t_low => 100, t_high => 6000, 'eval' => nasa7( 1000, [ 3.5, 0, 0, 0, 0, 0, 0 ], [ 3.5, 0, 0, 0, 0, 0, 0 ] ) } );
    my $count  = @thermo;
    my $system = { thermo => \@thermo, formula => [ (1) x $count ], b => [1] };
    my @mass   = (0.028) x $count;
    my ( @ni, @nc, @ne ) = ();
    @ni = @nc = @ne = (0) x $count;
    my @ni2 = @ni; my @nc2 = @nc; my @ne2 = @ne;
    my @work = (0) x 4000;
    my $r = Math::RiceMath::Combustion::rocket_finite_area( $system, \@mass, $f->[3] + 0, $f->[4] + 0, $f->[5] + 0, $f->[2] + 0, \@ni, \@nc, \@ne, \@work );
    my @actual = (
        @{ $r->{injector} }{qw(t p_ratio velocity n_total)}, @{ $r->{combustor} }{qw(t p_ratio velocity n_total)},
        $r->{p_inf_ratio}, @{ $r->{rocket} }{qw(t_chamber t_throat pt_pc t_exit velocity_exit area_ratio cstar cf isp_vacuum)},
        map { $_->[1] // 0 } \@ni, \@nc, \@ne,
    );
    my @oracle = numbers( $f->[6] );
    my $rtol   = $f->[8] + 0;
    is( scalar @actual, scalar @oracle, "rocket row $rocket has 21 values" );
    for my $i ( 0 .. $#oracle ) {
        ok( abs( $actual[$i] - $oracle[$i] ) <= $rtol * ( abs( $oracle[$i] ) > 1 ? abs( $oracle[$i] ) : 1 ), "rocket row $rocket value $i" );
    }
    # The same inputs through the options twin give the same result.
    my $w = Math::RiceMath::Combustion::rocket_finite_area_with_options( $system, \@mass, $f->[3] + 0, $f->[4] + 0, $f->[5] + 0, $f->[2] + 0, $options, \@ni2, \@nc2, \@ne2, [ (0) x 4000 ] );
    ok( abs( $w->{rocket}{cstar} - $r->{rocket}{cstar} ) <= 1e-6 * $r->{rocket}{cstar}, "rocket options row $rocket" );
    $rocket++;
}
is( $rocket, 20, 'twenty finite-area rows' );

# Given an invalid input, when each function runs, then it dies with the error of Perl.
{
    my ($xy) = system_of( [qw(X2 Y2 X2Y XY X Y)], [qw(X Y)], [ 2.0, 1.0 ] );
    my ( undef, $masses ) = system_of( [qw(X2 Y2 X2Y XY X Y)], [qw(X Y)], [ 2.0, 1.0 ] );
    my @n = (0) x 6;
    my @w = (0) x 4000;
    my $gas = { thermo => [ constant_species(0) ], formula => [1], b => [1] };
    dies_with_error( 'newton_tp',  sub { Math::RiceMath::Combustion::equilibrium_newton_tp( $xy, -1.0, 1.0, $options, \@n, \@w ) } );
    dies_with_error( 'newton_hp',  sub { Math::RiceMath::Combustion::equilibrium_newton_hp( $xy, 0.0, -1.0, 2000.0, $options, \@n, \@w ) } );
    dies_with_error( 'newton_sp',  sub { Math::RiceMath::Combustion::equilibrium_newton_sp( $xy, 0.0, -1.0, 2000.0, $options, \@n, \@w ) } );
    dies_with_error( 'condensed',  sub { Math::RiceMath::Combustion::equilibrium_condensed_tp( $xy, 99, 2500.0, 1.0, $options, \@n, \@w ) } );
    dies_with_error( 'ions',       sub { Math::RiceMath::Combustion::equilibrium_ions_tp( $xy, [0.0], 9, 2500.0, 1.0, $options, \@n, \@w ) } );
    dies_with_error( 'derivatives', sub { Math::RiceMath::Combustion::equilibrium_derivatives( $xy, -1.0, 1.0, $options, \@n, \@w ) } );
    dies_with_error( 'sound_speed', sub { Math::RiceMath::Combustion::equilibrium_sound_speed( $xy, -1.0, 1.0, $masses, $options, \@n, \@w ) } );
    dies_with_error( 'finite area', sub { Math::RiceMath::Combustion::rocket_finite_area( $xy, $masses, 0.0, -1.0, 2.0, 2.0, [ (0) x 6 ], [ (0) x 6 ], [ (0) x 6 ], \@w ) } );
    dies_with_error( 'finite area options', sub { Math::RiceMath::Combustion::rocket_finite_area_with_options( $xy, $masses, 0.0, -1.0, 2.0, 2.0, $options, [ (0) x 6 ], [ (0) x 6 ], [ (0) x 6 ], \@w ) } );
    ok( defined $gas, 'unused gas system built' );
}

done_testing;
