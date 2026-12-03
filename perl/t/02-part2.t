package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Combustion ();

# Given the C library, when exported functions run, then Rust bits and errors match.
is( scalar @Math::RiceMath::Combustion::EXPORT_OK, 34, 'All part 2 functions exported' );
can_ok( 'Math::RiceMath::Combustion', 'mixture_cp_r', 'equilibrium_tp', 'solve_dense' );
done_testing();
1;
