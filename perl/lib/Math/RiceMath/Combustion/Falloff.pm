package Math::RiceMath::Combustion::Falloff;
use 5.020;
use strict;
use warnings;
use Carp     qw(croak);
use Exporter qw(import);
use Symbol   qw(qualify_to_ref);
use Math::RiceMath::Combustion::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;

# The C arguments of each form, then the length and error text of its parameter list.
my %forms = (
    lindemann => ['k0 kinf m'],
    troe      => [ 'k0 kinf m t p1 p2 p3 t2 has_t2', 3, 'Troe parameters must be [a, t3, t1]' ],
    sri       => [ 'k0 kinf m t p1 p2 p3 p4 p5',     5, 'SRI parameters must be [a, b, c, d, e]' ],
);

for my $form (qw(lindemann troe sri)) {
    my ( $keys, $length, $message ) = @{ $forms{$form} };
    for my $suffix ( q{}, '_f32' ) {
        my $call;
        push @EXPORT_OK, "falloff_rate_$form$suffix";
        *{ qualify_to_ref( "falloff_rate_$form$suffix", __PACKAGE__ ) } = sub {
            my @args = @_;
            if ($length) {
                my $t2 = $form eq 'troe' && @args == 6 ? pop @args : undef;
                croak 'Wrong argument count' if @args != 5;
                my $p = pop @args;
                croak $message if ref $p ne 'ARRAY' || @{$p} != $length;
                push @args, @{$p};
                push @args, $t2 // 0, defined $t2 ? 1 : 0 if $form eq 'troe';
            }
            $call
                //= Math::RiceMath::Combustion::FFI::make_function( "falloff_rate_$form",
                [ split q{ }, $keys ],
                'scalar', $suffix );
            return $call->(@args);
        };
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Combustion::Falloff - Lindemann, Troe and SRI falloff rate constants

=head1 SYNOPSIS

    use Math::RiceMath::Combustion::Falloff qw(falloff_rate_troe);
    my $k = falloff_rate_troe( 1.5e3, 2.0e6, 40, 1000, [ 0.6, 100, 2000 ] );

=head1 DESCRIPTION

Each function returns a rate constant in the unit of C<kinf>. C<k0> is in that unit times
m3/mol, C<m> in mol/m3 and C<t> in K. Each has a C<_f32> twin. A bad input throws
C<Math::RiceMath::Combustion::Error::InvalidInput>.

=head1 FUNCTIONS

C<falloff_rate_lindemann($k0, $kinf, $m)>

C<falloff_rate_troe($k0, $kinf, $m, $t, [$a, $t3, $t1], $t2)>, with C<$t2> (K) optional.

C<falloff_rate_sri($k0, $kinf, $m, $t, [$a, $b, $c, $d, $e])>

=cut
