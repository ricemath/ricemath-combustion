package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Combustion qw(
    equilibrium_newton_work_len equilibrium_derivatives_work_len
    equilibrium_condensed_work_len equilibrium_ions_work_len
);

# Given the lengths that the Rust core documents, when each function is called, then the length is the same.
my @cases = ( [ 0, 0 ], [ 1, 2 ], [ 3, 7 ] );
for my $case (@cases) {
    my ( $e, $s ) = @{$case};
    my $m  = $e + $s + 2;
    my $e1 = $e + 1;
    my $e2 = $e + 2;
    is( equilibrium_newton_work_len( $e, $s ), $e2 * $e2 + $e2 + 2 * $s, "newton $e $s" );
    is( equilibrium_derivatives_work_len( $e, $s ),
        2 * $e1 * $e1 + 2 * $e1 + 2 * $s,
        "derivatives $e $s"
    );
    is( equilibrium_condensed_work_len( $e, $s ), $m * $m + $m + 4 * $s, "condensed $e $s" );
    is( equilibrium_ions_work_len( $e, $s ),      $m * $m + $m + 4 * $s, "ions $e $s" );
}
done_testing();

1;
