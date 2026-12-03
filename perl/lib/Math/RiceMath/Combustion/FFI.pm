package Math::RiceMath::Combustion::FFI;
use 5.020;
use strict;
use warnings;
use FFI::Platypus 2.00;
use Carp                  qw(croak);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use File::Basename        qw(dirname);
use File::Spec;
use Math::RiceMath::Combustion::Error;
my $ffi;

sub instance {
    return $ffi if $ffi;
    my $root     = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my $fallback = File::Spec->rel2abs(
        File::Spec->catfile(
            $root,     'target',
            'release', 'libricemath_combustion_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' )
        )
    );
    my $path = $ENV{RICEMATH_COMBUSTION_LIB} // $fallback;
    croak
        bless { message => "Library missing: RICEMATH_COMBUSTION_LIB ($path); fallback $fallback" },
        'Math::RiceMath::Combustion::Error::LibraryNotFound'
        if !-f $path;
    $ffi = FFI::Platypus->new( api => 2, lib => [$path] );
    return $ffi;
}

sub buffer {
    my ( $text, $keep ) = @_;
    push @{$keep}, \$text;
    my ($pointer) = scalar_to_buffer($text);
    return $pointer;
}

sub marshal {
    my ( $key, $value, $suffix, $keep ) = @_;
    my $float = $suffix ? 'float' : 'double';
    my $pack  = $suffix ? 'f*'    : 'd*';
    if ( $key eq 'thermo' ) {
        my @records;
        for my $species ( @{$value} ) {
            my $callback = instance()->closure( $species->{eval} );
            push @{$keep}, $callback;
            my $pointer = instance()->cast( "(opaque,sint32,$float)->$float", 'opaque', $callback );
            my $class   = __PACKAGE__ . '::Thermo' . $suffix;
            push @records,
                $class->new(
                ctx    => $species->{ctx},
                t_low  => $species->{t_low},
                t_high => $species->{t_high},
                'eval' => $pointer
                );
        }
        return ( buffer( join( '', map { ${$_} } @records ) || "\0" x 8, $keep ), scalar @records );
    }
    if ( $key eq 'system' ) {
        my %parts;
        for my $part (qw(thermo formula b)) {
            @parts{ $part, $part . '_len' } = marshal( $part, $value->{$part}, $suffix, $keep );
        }
        my $class = __PACKAGE__ . '::System' . $suffix;
        return $class->new(%parts);
    }
    if ( $key eq 'options' ) {
        my $class = __PACKAGE__ . '::Options' . $suffix;
        return $class->new( %{$value} );
    }
    return ( buffer( pack( $pack, @{$value} ) || "\0" x 8, $keep ), scalar @{$value} );
}

sub argument_types {
    my ( $name, $keys, $suffix ) = @_;
    my $float = $suffix ? 'float' : 'double';
    my @types;
    for my $key ( @{$keys} ) {
        if ( $key eq 'system' || $key eq 'options' ) {
            push @types, 'record(' . __PACKAGE__ . '::' . ucfirst($key) . $suffix . ')';
        }
        elsif ( $key =~ /^(?:thermo|a|b|work|reactants|products)$/xms
            || ( $key eq 'n' && $name ne 'solve_dense' ) )
        {
            push @types, 'opaque', 'size_t';
        }
        else {
            push @types, $name eq 'equilibrium_work_len' || $key eq 'n' ? 'size_t' : $float;
        }
    }
    return @types;
}

sub make_function {
    my ( $name, $keys, $result, $suffix ) = @_;
    my @types = argument_types( $name, $keys, $suffix );
    push @types, 'opaque' if $result ne 'void';
    push @types, 'record(' . __PACKAGE__ . '::Detail)*';
    my $call      = instance()->function( 'rm_combustion_' . $name . $suffix, \@types, 'sint32' );
    my $kind_name = instance()->function( 'rm_combustion_error_kind_name', ['sint32'], 'string' );
    return sub {
        croak 'Wrong argument count' if @_ != @{$keys};
        my ( @args, @keep, @copy );
        for my $i ( 0 .. $#{$keys} ) {
            my $key = $keys->[$i];
            if ( ref $_[$i] ) {
                my @part = marshal( $key, $_[$i], $suffix, \@keep );
                push @args, @part;
                push @copy, [ $_[$i], $keep[-1] ] if $key =~ /^(?:a|b|n|work)$/xms;
            }
            else { push @args, $_[$i]; }
        }
        my $class = __PACKAGE__ . '::' . $result . $suffix;
        my $out   = $result eq 'void' ? undef : $result eq 'scalar' ? "\0" x 8 : $class->new;
        push @args, buffer( ref $out ? ${$out} : $out, \@keep ) if $result ne 'void';
        my $output = $keep[-1];
        my $detail = Math::RiceMath::Combustion::FFI::Detail->new;
        my $status = $call->call( @args, $detail );
        @{ $_->[0] } = unpack( $suffix ? 'f*' : 'd*', ${ $_->[1] } )
            for grep { @{ $_->[0] } } @copy;
        Math::RiceMath::Combustion::Error->throw( $detail, $kind_name->call($status) ) if $status;
        return if $result eq 'void';
        return unpack( $name eq 'equilibrium_work_len' ? 'J' : $suffix ? 'f' : 'd', ${$output} )
            if $result eq 'scalar';
        ${$out} = ${$output};
        my @fields
            = $result eq 'Equilibrium'
            ? qw(t n_total iterations)
            : qw(mach p_ratio rho_ratio t_ratio);
        return { map { $_ => $out->$_ } @fields };
    };
}

use FFI::Platypus::Record ();
my @layouts = (
    'Detail sint32:code uint32:set uint64:expected uint64:found uint64:index double:expected_value double:found_value string(32):field string(128):reason',
    'Thermo opaque:ctx T:t_low T:t_high opaque:eval',
    'System opaque:thermo size_t:thermo_len opaque:formula size_t:formula_len opaque:b size_t:b_len',
    'Options T:tol uint32:max_iter',
    'Equilibrium T:t T:n_total uint32:iterations',
    'Detonation T:mach T:p_ratio T:rho_ratio T:t_ratio',
    'Rocket T:t_chamber T:t_throat T:pt_pc T:t_exit T:velocity_exit T:area_ratio T:cstar T:cf T:isp_vacuum',
    'Shock T:mach T:p_ratio T:rho_ratio T:t_ratio T:p0_ratio',
);
for my $layout (@layouts) {
    my ( $name, @fields ) = split /\s+/xms, $layout;
    for my $suffix ( $name eq 'Detail' ? ('') : ( '', '_f32' ) ) {
        my @parts  = map { split /:/xms } @fields;
        my $source = join ', ',
            map { "'" . ( $_ eq 'T' ? ( $suffix ? 'float' : 'double' ) : $_ ) . "'" } @parts;
        ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Fixed internal record names and C field types only.
        my $ok
            = eval 'package '
            . __PACKAGE__
            . "::$name$suffix; FFI::Platypus::Record::record_layout_1($source); 1;";
        croak $@ if !$ok;
    }
}
1;
