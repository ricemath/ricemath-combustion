package Math::RiceMath::Combustion::Falloff;
use 5.020;
use strict;
use warnings;
use Carp     qw(croak);
use Exporter qw(import);
use Math::RiceMath::Combustion::FFI;
use Math::RiceMath::Combustion::Error;

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(
    falloff_rate_lindemann falloff_rate_lindemann_f32
    falloff_rate_troe falloff_rate_troe_f32
    falloff_rate_sri falloff_rate_sri_f32
);

my %call;

# Calls one C function. The C types of the inputs come first, then out and detail.
sub invoke {
    my ( $name, $suffix, $types, @args ) = @_;
    my $ffi   = Math::RiceMath::Combustion::FFI::instance();
    my $float = $suffix ? 'float' : 'double';
    $call{ $name . $suffix } //= $ffi->function(
        "rm_combustion_$name$suffix",
        [   ( map { $_ eq 'T' ? $float : $_ } @{$types} ), "$float*",
            'record(Math::RiceMath::Combustion::FFI::Detail)*',
        ],
        'sint32'
    );
    my $out    = 0;
    my $detail = Math::RiceMath::Combustion::FFI::Detail->new;
    my $status = $call{ $name . $suffix }->call( @args, \$out, $detail );
    if ($status) {
        my $kind = $ffi->function( 'rm_combustion_error_kind_name', ['sint32'], 'string' );
        Math::RiceMath::Combustion::Error->throw( $detail, $kind->call($status) );
    }
    return $out;
}

sub lindemann {
    my ( $suffix, @args ) = @_;
    croak 'Wrong argument count' if @args != 3;
    return invoke( 'falloff_rate_lindemann', $suffix, [ ('T') x 3 ], @args );
}

sub troe {
    my ( $suffix, @args ) = @_;
    croak 'Wrong argument count' if @args != 5 && @args != 6;
    my ( $k0, $kinf, $m, $t, $p, $t2 ) = @args;
    croak 'Troe parameters must be [a, t3, t1]' if ref $p ne 'ARRAY' || @{$p} != 3;
    return invoke( 'falloff_rate_troe', $suffix, [ ('T') x 8, 'sint32' ],
        $k0, $kinf, $m, $t, @{$p}, $t2 // 0, defined $t2 ? 1 : 0 );
}

sub sri {
    my ( $suffix, @args ) = @_;
    croak 'Wrong argument count' if @args != 5;
    my ( $k0, $kinf, $m, $t, $p ) = @args;
    croak 'SRI parameters must be [a, b, c, d, e]' if ref $p ne 'ARRAY' || @{$p} != 5;
    return invoke( 'falloff_rate_sri', $suffix, [ ('T') x 9 ], $k0, $kinf, $m, $t, @{$p} );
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

    use Math::RiceMath::Combustion::Falloff
        qw(falloff_rate_lindemann falloff_rate_troe falloff_rate_sri);

    my $k = falloff_rate_lindemann( 2, 4, 2 );
    $k = falloff_rate_troe( 1.5e3, 2.0e6, 40, 1000, [ 0.6, 100, 2000 ] );
    $k = falloff_rate_sri( 1.5e3, 2.0e6, 40, 1000, [ 0.54, 201, 1024, 1, 0 ] );

=head1 DESCRIPTION

Each function returns a rate constant in the unit of C<kinf>. C<k0> is the low-pressure
limit in that unit times m3/mol, C<m> is the third-body concentration in mol/m3 and C<t>
is in K. C<m = 0> gives 0. Each function has a C<_f32> twin in single precision.
The caller gives all rate parameters. Nothing is exported by default.

=head1 FUNCTIONS

=head2 falloff_rate_lindemann

C<falloff_rate_lindemann($k0, $kinf, $m)> returns C<kinf Pr / (1 + Pr)> with
C<Pr = k0 m / kinf>.

=head2 falloff_rate_troe

C<falloff_rate_troe($k0, $kinf, $m, $t, [$a, $t3, $t1], $t2)> returns the Lindemann value
times the Troe broadening factor. C<$t2> (K) is optional.

=head2 falloff_rate_sri

C<falloff_rate_sri($k0, $kinf, $m, $t, [$a, $b, $c, $d, $e])> returns the Lindemann value
times the SRI factor. Use C<d = 1> and C<e = 0> for the three-parameter form.

=head1 ERRORS

An input that is not valid throws a C<Math::RiceMath::Combustion::Error::InvalidInput>
object; C<field> names the input. A wrong argument count or parameter list dies with a
message.

=cut
