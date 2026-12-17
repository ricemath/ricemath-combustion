package main;
use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use Test2::V0;
use FindBin                             qw($Bin);
use Math::RiceMath::Combustion::Falloff qw(
    falloff_rate_lindemann falloff_rate_troe falloff_rate_sri
);

# Given a tree outside a git clone, skip: the Rust reference table is not there.
plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";

open my $file, '<', "$Bin/../../tests/data/falloff.tsv";
my @lines = grep { !/\A\#/xms } <$file>;
close $file;
shift @lines;
is( scalar @lines, 10, 'the Rust table has 10 rows' );

# Given each row of the Rust table, when called, then it agrees as in tests/falloff.rs.
for my $line (@lines) {
    chomp $line;
    my ( $name, $k0, $kinf, $m, $t, $text, @expected ) = split /\t/xms, $line;
    my @p = grep { $_ ne q{-} } split /,/xms, $text;
    for my $case ( [ q{}, 1e-13 ], [ '_f32', 5e-5 ] ) {
        my ( $suffix, $tolerance ) = @{$case};
        my $call = Math::RiceMath::Combustion::Falloff->can( $name . $suffix );
        my @args = ( $k0, $kinf, $m );
        push @args, $t, [ @p[ 0 .. 2 ] ], $p[3] if $name eq 'falloff_rate_troe';
        push @args, $t, \@p if $name eq 'falloff_rate_sri';
        my $value = $call->(@args);
        for my $want (@expected) {
            ok( abs( $value - $want ) <= $tolerance * abs $want, "$name$suffix $value near $want" );
        }
    }
}

# Given a bad input, when called, then the error names the same field as Rust.
my @troe = ( 0.6, 100, 2000 );
for my $row (
    [ 'k0',     sub { falloff_rate_lindemann( 0,  1,  1 ) } ],
    [ 'kinf',   sub { falloff_rate_lindemann( 1, -1,  1 ) } ],
    [ 'm',      sub { falloff_rate_lindemann( 1,  1, -1 ) } ],
    [ 't',      sub { falloff_rate_troe( 1, 1, 1, 0,   \@troe ) } ],
    [ 'f_cent', sub { falloff_rate_troe( 1, 1, 1, 900, [ 9, 1e4, 1 ] ) } ],
    [ 'base',   sub { falloff_rate_sri( 1, 1, 1, 900, [ -9, 0, 1,    1, 0 ] ) } ],
    [ 'result', sub { falloff_rate_sri( 1, 1, 1, 900, [  1, 1, 1000, 1, 1000 ] ) } ],
    )
{
    my ( $field, $call ) = @{$row};
    my $error = dies { $call->(); };
    isa_ok( $error, 'Math::RiceMath::Combustion::Error::InvalidInput' );
    is( $error->field, $field, "error names $field" );
}
is( falloff_rate_lindemann( 2, 3, 0 ),                 0, 'm = 0 gives 0' );
like( dies { falloff_rate_troe( 1, 1, 1, 900, [1] ) }, qr/Troe[ ]parameters/xms, 'Troe list' );
like( dies { falloff_rate_sri( 1, 1, 1, 900, [1] ) },  qr/SRI[ ]parameters/xms,  'SRI list' );
like( dies { falloff_rate_lindemann( 1, 1 ) },         qr/argument[ ]count/xms,  'count' );
done_testing();
1;
