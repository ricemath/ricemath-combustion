package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::Combustion ();

my $EPS     = 2.220446049250313e-16;
my $LIB     = 'Math::RiceMath::Combustion';
my $OPTIONS = { tol => 1e-12, max_iter => 100 };
my %TABLE;

# Given a tarball outside the checkout, the reference data is absent: skip.
plan( skip_all => 'repository checkout required: tests/data is absent' )
    if !-d File::Spec->catdir( $Bin, q{..}, q{..}, 'tests', 'data' );

sub data_path {
    my ( $dir, $name ) = @_;
    return File::Spec->catfile( $Bin, q{..}, q{..}, 'tests', $dir, $name );
}

sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path;
    my @lines = <$fh>;
    close $fh;
    chomp @lines;
    return @lines;
}

sub numbers {
    my ($text) = @_;
    my @out;
    for my $item ( split /,/xms, $text ) { push @out, $item + 0; }
    return @out;
}

sub nasa7 {
    my ( $mid, $low, $high ) = @_;
    return sub {
        my ( $self, $kind, $t ) = @_;
        my $c  = $t < $mid ? $low : $high;
        my $cp = $c->[0] + $t * ( $c->[1] + $t * ( $c->[2] + $t * ( $c->[3] + $t * $c->[4] ) ) );
        my $h
            = $c->[0]
            + $t * ( $c->[1] / 2 + $t * ( $c->[2] / 3 + $t * ( $c->[3] / 4 + $t * $c->[4] / 5 ) ) )
            + $c->[5] / $t;
        my $s
            = $c->[0] * log($t)
            + $t * ( $c->[1] + $t * ( $c->[2] / 2 + $t * ( $c->[3] / 3 + $t * $c->[4] / 4 ) ) )
            + $c->[6];
        return ( $cp, $h, $s, $h - $s )[$kind];
    };
}

sub constant_species {
    my ($g) = @_;
    return {
        t_low  => 200.0,
        t_high => 6000.0,
        'eval' => sub { my ( $self, $kind ) = @_; return ( 0, 0, -$g, $g )[$kind]; }
    };
}

sub tsv_rows {
    my ($name) = @_;
    my @rows;
    for my $line ( read_lines( data_path( 'data', $name ) ) ) {
        next if $line =~ /^\#/xms;
        push @rows, [ split /\t/xms, $line, -1 ];
    }
    shift @rows;
    return @rows;
}

sub species_table {
    if ( !%TABLE ) {
        for my $line ( read_lines( data_path( 'fixtures', 'species.tsv' ) ) ) {
            next if $line =~ /^\#/xms;
            my @f = split /\t/xms, $line;
            $TABLE{ $f[0] } = \@f;
        }
    }
    return \%TABLE;
}

sub atoms_of {
    my ($text) = @_;
    my %atoms;
    for my $pair ( split /,/xms, $text ) {
        my ( $k, $v ) = split /:/xms, $pair;
        $atoms{$k} = $v + 0;
    }
    return \%atoms;
}

sub system_of {
    my ( $names, $elements, $totals ) = @_;
    my ( @thermo, @masses, @atoms );
    for my $name ( @{$names} ) {
        my @f = @{ species_table()->{$name} };
        my ( $low, $high ) = split /[|]/xms, $f[5];
        my ( $t_lo, $mid, $t_hi ) = numbers( $f[4] );
        push @thermo,
            {
            t_low  => $t_lo,
            t_high => $t_hi,
            'eval' => nasa7( $mid, [ numbers($low) ], [ numbers($high) ] )
            };
        push @masses, $f[3] + 0;
        push @atoms,  atoms_of( $f[2] );
    }
    my @formula;
    for my $e ( @{$elements} ) {
        for my $a (@atoms) { push @formula, $a->{$e} // 0; }
    }
    return ( { thermo => \@thermo, formula => \@formula, b => $totals }, \@masses );
}

sub fields_of {
    my ($text) = @_;
    my %fields;
    for my $pair ( split /;/xms, $text ) {
        my ( $k, $v ) = split /=/xms, $pair, 2;
        $fields{$k} = $v;
    }
    return \%fields;
}

sub zeros {
    my ($count) = @_;
    return [ (0) x $count ];
}

sub check_names {
    my @list = qw(
        equilibrium_condensed_tp equilibrium_derivatives equilibrium_ions_tp equilibrium_newton_hp
        equilibrium_newton_sp equilibrium_newton_tp equilibrium_sound_speed reflected_shock
        rocket_finite_area rocket_finite_area_with_options
    );
    for my $name (@list) {
        ok( $LIB->can($name),         "$name exists" );
        ok( $LIB->can("${name}_f32"), "${name}_f32 exists" );
    }
    return;
}

sub check_reflected_shock {
    my $count = 0;
    for my $line ( read_lines( data_path( 'data', 'reflected_shock.tsv' ) ) ) {
        next if $line =~ /^\#/xms || $line =~ /^function\t/xms || $line eq q{};
        my ( undef, $gamma, $mach, $oracle, $scale ) = split /\t/xms, $line;
        my $got   = Math::RiceMath::Combustion::reflected_shock( $gamma + 0, $mach + 0 );
        my @want  = numbers($oracle);
        my @scale = numbers($scale);
        my @have  = @{$got}{qw(mach p_ratio rho_ratio t_ratio)};
        for my $i ( 0 .. 3 ) {
            ok( abs( $have[$i] - $want[$i] ) <= 32 * $EPS * $scale[$i], "row $count value $i" );
        }
        $count++;
    }
    ok( $count >= 40, 'at least 40 reference rows' );
    like( dies { Math::RiceMath::Combustion::reflected_shock( 0.5, 2.0 ) },
        qr/\w/xms, 'invalid gamma dies' );
    ok( Math::RiceMath::Combustion::reflected_shock_f32( 1.4, 2.0 )->{p_ratio} > 1.0, 'f32 runs' );
    return;
}

sub run_newton {
    my ( $row, $f, $system, $n, $work ) = @_;
    my $p    = $f->{p_ratio} + 0;
    my %call = (
        equilibrium_newton_tp => sub {
            return Math::RiceMath::Combustion::equilibrium_newton_tp( $system, $f->{t} + 0,
                $p, $OPTIONS, $n, $work );
        },
        equilibrium_newton_hp => sub {
            return Math::RiceMath::Combustion::equilibrium_newton_hp(
                $system,  $f->{h_r} + 0,
                $p,       $f->{t_start} + 0,
                $OPTIONS, $n, $work
            );
        },
        equilibrium_newton_sp => sub {
            return Math::RiceMath::Combustion::equilibrium_newton_sp(
                $system,  $f->{s_r} + 0,
                $p,       $f->{t_start} + 0,
                $OPTIONS, $n, $work
            );
        },
    );
    return $call{ $row->[0] }->();
}

sub newton_value {
    my ( $key, $out, $names, $n ) = @_;
    if ( $key =~ /^n:(.+)$/xms ) {
        my $want = $1;
        for my $i ( 0 .. $#{$names} ) { return $n->[$i] if $names->[$i] eq $want; }
        return;
    }
    return $out->{$key} if $key eq 'n_total' || $key eq 't';
    return;
}

sub check_newton {
    my $done = 0;
    for my $row ( tsv_rows('equilibrium_newton.tsv') ) {
        my $f        = fields_of( $row->[3] );
        my $list     = [ split /,/xms, $f->{species} ];
        my ($system) = system_of( $list, [ split /,/xms, $f->{elements} ], [ numbers( $f->{b} ) ] );
        my $n        = zeros( scalar @{$list} );
        my $out      = run_newton( $row, $f, $system, $n, zeros(4000) );
        my $got      = newton_value( $row->[4], $out, $list, $n );
        next if !defined $got;
        ok( abs( $got - $row->[6] ) <= $row->[9] * $row->[10],
            "newton $row->[0] $row->[1] $row->[4]"
        );
        $done++;
    }
    ok( $done >= 60, 'at least 60 newton rows' );
    return;
}

sub check_derivatives {
    my $done = 0;
    for my $row ( tsv_rows('equilibrium_derivatives.tsv') ) {
        my $f    = fields_of( $row->[3] );
        my $list = [ split /,/xms, $f->{species} ];
        my ( $system, $masses )
            = system_of( $list, [ split /,/xms, $f->{elements} ], [ numbers( $f->{b} ) ] );
        my $n = zeros( scalar @{$list} );
        my ( $t, $p ) = ( $f->{t} + 0, $f->{p_ratio} + 0 );
        my $d = Math::RiceMath::Combustion::equilibrium_derivatives( $system, $t, $p, $OPTIONS, $n,
            zeros(4000) );
        my $got = $d->{ $row->[4] };
        $got //= Math::RiceMath::Combustion::equilibrium_sound_speed( $system, $t, $p, $masses,
            $OPTIONS, $n, zeros(4000) );
        ok( abs( $got - $row->[6] ) <= $row->[9] * $row->[10], "derivatives $row->[1] $row->[4]" );
        $done++;
    }
    ok( $done >= 54, 'at least 54 derivative rows' );
    return;
}

sub check_condensed {
    my $done = 0;
    for my $f ( tsv_rows('equilibrium_condensed.tsv') ) {
        my ( $p, $gc, $bx, $by ) = @{$f}[ 1 .. 4 ];
        my $system = {
            thermo  => [ constant_species(0), constant_species(0), constant_species($gc) ],
            formula => [ 1,       0, 1, 0, 1, 0 ],
            b       => [ $bx + 0, $by + 0 ],
        };
        for my $start ( [ 0, 0, 0 ], [ $bx + 0, $by + 0, 10 * $bx ] ) {
            my @n = @{$start};
            Math::RiceMath::Combustion::equilibrium_condensed_tp( $system, 2, 1000.0, $p + 0,
                { tol => 1e-10, max_iter => 100 },
                \@n, zeros(4000) );
            my $bound = $f->[7] * ( $bx + $by );
            my @want  = ( $f->[5], $by, $f->[6] );
            for my $i ( 0 .. 2 ) {
                ok( abs( $n[$i] - $want[$i] ) <= $bound, "condensed row $done species $i" );
            }
        }
        $done++;
    }
    ok( $done >= 1, 'condensed rows read' );
    return;
}

sub check_ions {
    my $done = 0;
    for my $f ( tsv_rows('equilibrium_ions.tsv') ) {
        my ( $p, $gi, $ge, $b ) = @{$f}[ 1 .. 4 ];
        my $system = {
            thermo  => [ constant_species(0), constant_species($gi), constant_species($ge) ],
            formula => [ 1,                   1,                     0 ],
            b       => [ $b + 0 ],
        };
        my $n = zeros(3);
        Math::RiceMath::Combustion::equilibrium_ions_tp(
            $system, [ 0, 1, -1 ],
            2,       1000.0, $p + 0, { tol => 1e-10, max_iter => 100 },
            $n,      zeros(4000)
        );
        my $bound = $f->[7];
        ok( abs( $n->[0] - $f->[5] ) <= $bound * $b,      "ions row $done neutral" );
        ok( abs( $n->[1] - $f->[6] ) <= $bound * $f->[6], "ions row $done ion" );
        ok( abs( $n->[1] - $n->[2] ) < $bound * ( $n->[1] + $n->[2] ),
            "ions row $done charge balance" );
        $done++;
    }
    ok( $done >= 1, 'ion rows read' );
    return;
}

sub rocket_system {
    my ($mode) = @_;
    my @thermo;
    if ( $mode == 1 ) {
        for my $c ( [ 3.5, 0.0001, 0, 0, 0, 0, 0 ], [ 4.0, 0.0002, 0, 0, 0, 1000.0, -3.0 ] ) {
            push @thermo, { t_low => 100, t_high => 6000, 'eval' => nasa7( 1000, $c, $c ) };
        }
    }
    else {
        my $c = [ 3.5, 0, 0, 0, 0, 0, 0 ];
        push @thermo, { t_low => 100, t_high => 6000, 'eval' => nasa7( 1000, $c, $c ) };
    }
    my $count = scalar @thermo;
    return ( { thermo => \@thermo, formula => [ (1) x $count ], b => [1] },
        [ (0.028) x $count ], $count );
}

sub rocket_values {
    my ( $r, $ni, $nc, $ne ) = @_;
    my @actual = (
        @{ $r->{injector} }{qw(t p_ratio velocity n_total)},
        @{ $r->{combustor} }{qw(t p_ratio velocity n_total)},
        $r->{p_inf_ratio},
        @{ $r->{rocket} }
            {qw(t_chamber t_throat pt_pc t_exit velocity_exit area_ratio cstar cf isp_vacuum)},
    );
    for my $list ( $ni, $nc, $ne ) { push @actual, $list->[1] // 0; }
    return @actual;
}

sub check_rocket {
    my $done = 0;
    for my $f ( tsv_rows('rocket_finite_area.tsv') ) {
        my ( $system, $mass, $count ) = rocket_system( $f->[1] + 0 );
        my ( $ni, $nc, $ne )          = ( zeros($count), zeros($count), zeros($count) );
        my @args = ( $system, $mass, $f->[3] + 0, $f->[4] + 0, $f->[5] + 0, $f->[2] + 0 );
        my $r = Math::RiceMath::Combustion::rocket_finite_area( @args, $ni, $nc, $ne, zeros(4000) );
        my @actual = rocket_values( $r, $ni, $nc, $ne );
        my @oracle = numbers( $f->[6] );
        my $rtol   = $f->[8] + 0;
        is( scalar @actual, scalar @oracle, "rocket row $done has 21 values" );

        for my $i ( 0 .. $#oracle ) {
            my $scale = abs( $oracle[$i] ) > 1 ? abs( $oracle[$i] ) : 1;
            ok( abs( $actual[$i] - $oracle[$i] ) <= $rtol * $scale, "rocket row $done value $i" );
        }
        my $w = Math::RiceMath::Combustion::rocket_finite_area_with_options( @args, $OPTIONS,
            zeros($count), zeros($count), zeros($count), zeros(4000) );
        ok( abs( $w->{rocket}{cstar} - $r->{rocket}{cstar} ) <= 1e-6 * $r->{rocket}{cstar},
            "rocket options row $done" );
        $done++;
    }
    is( $done, 20, 'twenty finite-area rows' );
    return;
}

sub check_invalid_inputs {
    my ( $xy, $masses ) = system_of( [qw(X2 Y2 X2Y XY X Y)], [qw(X Y)], [ 2.0, 1.0 ] );
    my ( $n,  $w )      = ( zeros(6), zeros(4000) );
    my %calls = (
        newton_tp => sub {
            Math::RiceMath::Combustion::equilibrium_newton_tp( $xy, -1.0, 1.0, $OPTIONS, $n, $w );
        },
        newton_hp => sub {
            Math::RiceMath::Combustion::equilibrium_newton_hp( $xy, 0.0, -1.0, 2000.0, $OPTIONS,
                $n, $w );
        },
        newton_sp => sub {
            Math::RiceMath::Combustion::equilibrium_newton_sp( $xy, 0.0, -1.0, 2000.0, $OPTIONS,
                $n, $w );
        },
        condensed => sub {
            Math::RiceMath::Combustion::equilibrium_condensed_tp( $xy, 99, 2500.0, 1.0, $OPTIONS,
                $n, $w );
        },
        ions => sub {
            Math::RiceMath::Combustion::equilibrium_ions_tp( $xy, [0.0], 9, 2500.0, 1.0, $OPTIONS,
                $n, $w );
        },
        derivatives => sub {
            Math::RiceMath::Combustion::equilibrium_derivatives( $xy, -1.0, 1.0, $OPTIONS, $n, $w );
        },
        sound_speed => sub {
            Math::RiceMath::Combustion::equilibrium_sound_speed( $xy, -1.0, 1.0, $masses, $OPTIONS,
                $n, $w );
        },
        finite_area => sub {
            Math::RiceMath::Combustion::rocket_finite_area( $xy, $masses, 0.0, -1.0, 2.0, 2.0,
                zeros(6), zeros(6), zeros(6), $w );
        },
        finite_area_options => sub {
            Math::RiceMath::Combustion::rocket_finite_area_with_options( $xy, $masses, 0.0, -1.0,
                2.0, 2.0, $OPTIONS, zeros(6), zeros(6), zeros(6), $w );
        },
    );
    for my $label ( sort keys %calls ) {
        like( dies { $calls{$label}->() }, qr/\w/xms, "$label dies with the error" );
    }
    return;
}

check_names();
check_reflected_shock();
check_newton();
check_derivatives();
check_condensed();
check_ions();
check_rocket();
check_invalid_inputs();
done_testing();

1;
