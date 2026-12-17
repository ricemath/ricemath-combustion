package Math::RiceMath::Combustion::Falloff;
use 5.020;
use strict;
use warnings;
use Carp     qw(croak);
use Exporter qw(import);
use Math::RiceMath::Combustion::FFI;

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(
    falloff_rate_lindemann falloff_rate_lindemann_f32
    falloff_rate_troe falloff_rate_troe_f32
    falloff_rate_sri falloff_rate_sri_f32
);

my %call;

# Calls one C function. p1 to p5 are the fit parameters.
sub invoke {
    my ( $name, $suffix, $keys, @args ) = @_;
    $call{ $name . $suffix }
        //= Math::RiceMath::Combustion::FFI::make_function( $name, [ split q{ }, $keys ],
        'scalar', $suffix );
    return $call{ $name . $suffix }->(@args);
}

sub lindemann {
    my ( $suffix, @args ) = @_;
    return invoke( 'falloff_rate_lindemann', $suffix, 'k0 kinf m', @args );
}

sub troe {
    my ( $suffix, @args ) = @_;
    croak 'Wrong argument count' if @args != 5 && @args != 6;
    my ( $k0, $kinf, $m, $t, $p, $t2 ) = @args;
    croak 'Troe parameters must be [a, t3, t1]' if ref $p ne 'ARRAY' || @{$p} != 3;
    return invoke( 'falloff_rate_troe', $suffix, 'k0 kinf m t p1 p2 p3 t2 has_t2',
        $k0, $kinf, $m, $t, @{$p}, $t2 // 0, defined $t2 ? 1 : 0 );
}

sub sri {
    my ( $suffix, @args ) = @_;
    croak 'Wrong argument count' if @args != 5;
    my ( $k0, $kinf, $m, $t, $p ) = @args;
    croak 'SRI parameters must be [a, b, c, d, e]' if ref $p ne 'ARRAY' || @{$p} != 5;
    return invoke( 'falloff_rate_sri', $suffix, 'k0 kinf m t p1 p2 p3 p4 p5',
        $k0, $kinf, $m, $t, @{$p} );
}

sub falloff_rate_lindemann     { my @args = @_; return lindemann( q{},    @args ); }
sub falloff_rate_lindemann_f32 { my @args = @_; return lindemann( '_f32', @args ); }
sub falloff_rate_troe          { my @args = @_; return troe( q{},    @args ); }
sub falloff_rate_troe_f32      { my @args = @_; return troe( '_f32', @args ); }
sub falloff_rate_sri           { my @args = @_; return sri( q{},    @args ); }
sub falloff_rate_sri_f32       { my @args = @_; return sri( '_f32', @args ); }

1;
__END__

=head1 NAME

Math::RiceMath::Combustion::Falloff - Pressure-dependent falloff rate constants: Lindemann, Troe and SRI

=head1 SYNOPSIS

    use Math::RiceMath::Combustion::Falloff qw(falloff_rate_troe);
    my $k = falloff_rate_troe( 1.5e3, 2.0e6, 40, 1000, [ 0.6, 100, 2000 ] );

=head1 DESCRIPTION

Each function returns a rate constant in the unit of C<kinf>. C<k0> is in that unit times
m3/mol, C<m> in mol/m3 and C<t> in K. C<m = 0> gives 0. Each has a C<_f32> twin.
Nothing is exported by default.

=head1 FUNCTIONS

=head2 falloff_rate_lindemann

C<falloff_rate_lindemann($k0, $kinf, $m)>

=head2 falloff_rate_troe

C<falloff_rate_troe($k0, $kinf, $m, $t, [$a, $t3, $t1], $t2)>, with C<$t2> (K) optional.

=head2 falloff_rate_sri

C<falloff_rate_sri($k0, $kinf, $m, $t, [$a, $b, $c, $d, $e])>

=head1 ERRORS

A bad input throws C<Math::RiceMath::Combustion::Error::InvalidInput>; C<field> names it.
A wrong argument count or parameter list dies.

=cut
