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

done_testing;
