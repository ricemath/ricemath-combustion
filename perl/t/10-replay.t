package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

# Given an unset results variable, fail before reading files or building callbacks.
my $path = $ENV{RICEMATH_COMBUSTION_RESULTS};
die "RICEMATH_COMBUSTION_RESULTS is not set\n" if !defined $path || $path eq '';

# Given the results file, replay every R line through the public Perl functions.
my ( $rows, $end ) = Replay::read_lines($path);
my $replay = Replay->new();
my ( @differences, %seen );
for my $row ( @{$rows} ) {
    my ( $precision, $name ) = @{$row};
    $seen{$precision}{$name}++;
    push @differences, $replay->compare($row);
}
note($_) for @differences[ 0 .. ( @differences < 10 ? $#differences : 9 ) ];
note( scalar @{$rows} . ' replayed lines; ' . scalar @differences . ' differences' );
is( scalar @differences, 0, 'every R line has equal status, result bits and detail field' );

# Given the file, the R count equals END and every function has a line in both precisions.
is( scalar @{$rows}, $end, 'R count equals END' );
for my $precision (qw(f64 f32)) {
    is( [ sort keys %{ $seen{$precision} // {} } ],
        [ sort Replay::function_names() ],
        "$precision covers every function"
    );
}
done_testing();
1;
