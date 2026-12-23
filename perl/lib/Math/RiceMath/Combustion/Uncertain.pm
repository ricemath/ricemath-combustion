package Math::RiceMath::Combustion::Uncertain;
use 5.020;
use strict;
use warnings;
use Carp                  qw(carp croak);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Scalar::Util          qw(blessed);
use Math::RiceMath::Combustion::FFI;
use Math::RiceMath::Combustion::Error;
our $VERSION = 'v0.1.2';

# Name => [ inputs (a name that starts with + is a plain flag), outputs ('' for one output) ].
our %TABLE = (
    cj_detonation                  => [ 'gamma q_rt',                        'mach p_ratio rho_ratio t_ratio' ],
    arrhenius_rate                 => [ 'a b ea_r t',                        q{} ],
    reverse_rate_constant          => [ 'kf ln_kc',                          q{} ],
    characteristic_velocity        => [ 'gamma r_specific t_c',              q{} ],
    thrust_coefficient             => [ 'gamma pe_pc ambient_pc area_ratio', q{} ],
    exhaust_velocity               => [ 'gamma r_specific t_c pe_pc',        q{} ],
    area_ratio_from_mach           => [ 'gamma mach',                        q{} ],
    pressure_ratio_from_mach       => [ 'gamma mach',                        q{} ],
    mach_from_area_ratio           => [ 'gamma area_ratio +supersonic',      q{} ],
    normal_shock                   => [ 'gamma mach',                        'mach p_ratio rho_ratio t_ratio p0_ratio' ],
    mach_from_shock_pressure_ratio => [ 'gamma p2_p1',                       q{} ],
    falloff_rate_lindemann         => [ 'k0 kinf m',                         q{} ],
    reflected_shock                => [ 'gamma mach',                        'mach p_ratio rho_ratio t_ratio' ],
);
my %KIND = ( 9 => 'BadStdDev', 10 => 'BadCorrelation', 11 => 'Unavailable' );
my %calls;

sub is_uncertain_function {
    my ($name) = @_;
    return exists $TABLE{$name};
}

sub pointer {
    my ( $text, $keep ) = @_;
    push @{$keep}, \$text;
    my ($pointer) = scalar_to_buffer( ${ $keep->[-1] } );
    return $pointer;
}

sub measured {
    my ( $key, $arg ) = @_;
    return ( $arg, 0 ) if !ref $arg;
    croak "$key: an Uncertain object would lose its correlations; pass { value => ..., std_dev => ... } and use the gradient"
        if blessed($arg) && $arg->isa('Math::RiceMath::Uncertain');
    croak "invalid argument: $key" if ref $arg ne 'HASH' || !defined $arg->{value};
    croak "std_dev is missing: $key" if !defined $arg->{std_dev};
    return ( $arg->{value}, $arg->{std_dev} );
}

sub function_for {
    my ( $name, $suffix, $flag ) = @_;
    my $float = $suffix ? 'float' : 'double';
    my @types = ( ('opaque') x 3, $flag ? 'sint32' : (), ('opaque') x 4, 'record(Math::RiceMath::Combustion::FFI::Detail)*' );
    my $ffi   = Math::RiceMath::Combustion::FFI::instance();
    return $calls{ $name . $suffix } //= [
        $ffi->function( 'rm_combustion_' . $name . $suffix . '_propagate', \@types, 'sint32' ),
        $float eq 'float' ? 'f' : 'd',
    ];
}

sub call {
    my ( $name, $suffix, @args ) = @_;
    my ( $inputs, $outputs ) = @{ $TABLE{$name} };
    my @keys = split /\s+/xms, $inputs;
    croak 'Wrong argument count' if @args != @keys;
    my ( @values, @sds, $flag, @names );
    for my $i ( 0 .. $#keys ) {
        if ( $keys[$i] =~ /\A\+/xms ) { $flag = $args[$i] ? 1 : 0; next; }
        my ( $v, $s ) = measured( $keys[$i], $args[$i] );
        push @values, $v;
        push @sds,    $s;
        push @names,  $keys[$i];
    }
    my ( $call, $pack ) = @{ function_for( $name, $suffix, defined $flag ) };
    my @outs  = $outputs eq q{} ? (q{}) : split /\s+/xms, $outputs;
    my $n     = @names;
    my $m     = @outs;
    my @keep;
    my $width = $pack eq 'f' ? 4 : 8;
    my @buffers = map { "\0" x ( $width * $_ ) } $m, $m;
    push @buffers, "\0" x ( 4 * $m ), "\0" x ( $width * $m * $n );
    my $detail = Math::RiceMath::Combustion::FFI::Detail->new;
    my $status = $call->call(
        pointer( pack( $pack . q{*}, @values ), \@keep ),
        pointer( pack( $pack . q{*}, @sds ),    \@keep ),
        undef,
        ( defined $flag ? $flag : () ),
        ( map { pointer( $_, \@keep ) } @buffers ),
        $detail,
    );
    if ($status) {
        my $kind = $status & 255;
        Math::RiceMath::Combustion::Error->throw( $detail, $KIND{$kind} // 'unknown' );
    }
    my ( $v, $s, $note, $grad ) = map { $_ } @keep[ -4 .. -1 ];
    my @value = unpack $pack . q{*}, ${$v};
    my @sd    = unpack $pack . q{*}, ${$s};
    my @note  = unpack 'l*',         ${$note};
    my @g     = unpack $pack . q{*}, ${$grad};
    my ( %result, @warnings, %unavailable );
    for my $k ( 0 .. $m - 1 ) {
        my $kind     = $note[$k] & 255;
        my $position = int( $note[$k] / 256 ) - 1;
        my $input    = $position >= 0 && $position < $n ? $names[$position] : q{};
        my $entry    = { value => $value[$k], std_dev => $sd[$k], gradient => [ @g[ $k * $n .. ( $k + 1 ) * $n - 1 ] ] };
        if ( $kind == 2 ) {
            $unavailable{ $outs[$k] ne q{} ? $outs[$k] : $name } = "unavailable: no correct standard deviation for this output (input $input)";
            $entry = { value => undef, std_dev => undef, gradient => undef };
        }
        elsif ( $kind == 1 ) {
            my $text = "near_limit: $input";
            push @warnings, $text if !grep { $_ eq $text } @warnings;
        }
        if   ( $outs[$k] eq q{} ) { %result = %{$entry}; }
        else                      { $result{ $outs[$k] } = $entry; }
    }
    carp "$name: $_" for @warnings;
    @result{qw(warnings unavailable)} = ( \@warnings, \%unavailable );
    return \%result;
}
1;
__END__

=head1 NAME

Math::RiceMath::Combustion::Uncertain - Internal: calls with numbers that have an uncertainty

=head1 DESCRIPTION

The functions of L<Math::RiceMath::Combustion> that this table names accept C<{ value =E<gt> $v,
std_dev =E<gt> $s }> for any real argument, mixed with plain numbers. A plain number is exact. The
result has C<value>, C<std_dev> and C<gradient> (for a function with more outputs, one such
record for each output name), C<warnings> and C<unavailable>. The inputs count as independent.

=cut
