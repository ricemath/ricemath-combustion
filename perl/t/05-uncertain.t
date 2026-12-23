package main;
use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use Test2::V0;
use FindBin                    qw($Bin);
use Math::RiceMath::Combustion qw(
    arrhenius_rate reverse_rate_constant mach_from_area_ratio cj_detonation normal_shock
);

plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";

open my $file, '<', "$Bin/../../tests/data/uncertain_reference.tsv";
my @lines = <$file>;
close $file;
ok( @lines >= 40, 'the reference table has 40 rows or more' );

my %outputs = (
    cj_detonation => [qw(mach p_ratio rho_ratio t_ratio)],
    normal_shock  => [qw(mach p_ratio rho_ratio t_ratio p0_ratio)],

);

# Given each row of the reference table, when the uncertain call runs with std_dev 0, then
# value and gradient agree with the table and the value has the bits of the plain call.
for my $line (@lines) {
    chomp $line;
    my ( $name, undef, $flag, $inputs, $k, $value, $grad ) = split /\t/xms, $line;
    my $f = Math::RiceMath::Combustion->can($name);

    # reflected_shock has no uncertain Perl call
    next if !$f || !Math::RiceMath::Combustion::Uncertain::is_uncertain_function($name);
    my @x    = split /,/xms, $inputs;
    my @want = split /,/xms, $grad;
    my @flag = $flag eq q{-} ? () : ( $flag eq 'supersonic' ? 1 : 0 );
    my $r    = $f->( ( map { { value => $_, std_dev => 0 } } @x ), @flag );
    $r = $r->{ $outputs{$name}[$k] } if $outputs{$name};
    my $plain = $f->( @x, @flag );
    $plain = $plain->{ $outputs{$name}[$k] } if $outputs{$name};
    my $scale = 1e-3 * ( sort { $b <=> $a } map {abs} @want )[0];
    ok( abs( $r->{value} - $value ) <= 1e-9 * abs($value), "$name $k value" );
    is( pack( 'd', $r->{value} ),
        pack( 'd', $plain ),
        "$name $k value has the bits of the plain result"
    );
    is( $r->{std_dev}, 0, "$name $k std_dev is 0 for exact inputs" );
    my $i = 0;

    for my $g ( @{ $r->{gradient} } ) {
        my $w = $want[ $i++ ];
        ok( abs( $g - $w ) <= 1e-9 * ( abs($w) > $scale ? abs($w) : $scale ),
            "$name $k gradient $i" );
    }
}

# Given a measured input, when called, then std_dev follows the gradient (independent inputs).
my $a = arrhenius_rate( 1e10, 0.5, 8000, { value => 1000, std_dev => 10 } );
ok( abs( $a->{std_dev} - abs( $a->{gradient}[3] ) * 10 ) <= 1e-9 * $a->{std_dev},
    'std_dev = |g| u' );

# Given a bad std_dev, when called, then an error names std_dev.
for my $bad ( -1, 9**9**9, -sin 9**9**9 ) {
    my $e = dies { reverse_rate_constant( { value => 2, std_dev => $bad }, 1 ) };
    like( "$e", qr/std_dev/xms, "std_dev $bad gives an error that names std_dev" );
}

# Given an Uncertain object, when called, then an error says that correlations would be lost.
my $object = bless { value => 2, std_dev => 0.1 }, 'Math::RiceMath::Uncertain';
like( dies { reverse_rate_constant( $object, 1 ) },
    qr/correlations/xms, 'an Uncertain object gives an error' );

# Given a value near its limit, when called, then the full result and a warning name the input.
my @seen;
my $near = do {
    local $SIG{__WARN__} = sub { push @seen, @_ };
    reverse_rate_constant( { value => 2, std_dev => 1.5 }, 1 );
};
is( $near->{warnings}, ['near_limit: kf'], 'near_limit names the input' );
is( scalar @seen,      1,                  'carp is called once' );
ok( defined $near->{value} && defined $near->{std_dev}, 'the full result is given' );

# Given a nominal value out of range, when called, then it is an error as in the plain call.
ok( dies { reverse_rate_constant( { value => -2, std_dev => 0.1 }, 1 ) }, 'nominal out of range' );

# Given plain numbers, when called, then the result is a plain number.
ok( !ref arrhenius_rate( 1e10, 0.5, 8000, 1000 ), 'plain call returns a number' );
done_testing;

1;
