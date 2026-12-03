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
my $module = File::Spec->rel2abs(__FILE__);

sub instance {
    return $ffi if $ffi;
    my $root     = dirname( dirname( dirname( dirname( dirname( dirname($module) ) ) ) ) );
    my $filename = 'libricemath_combustion_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' );
    my $fallback = File::Spec->catfile( $root, 'target', 'release', $filename );
    my $path     = $ENV{RICEMATH_COMBUSTION_LIB} // $fallback;
    croak
        bless { message => "Library missing: RICEMATH_COMBUSTION_LIB ($path); fallback $fallback" },
        'Math::RiceMath::Combustion::Error::LibraryNotFound'
        if !-f $path;
    $ffi = FFI::Platypus->new( api => 2, lib => [$path] );
    setup_records();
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
    my $class = __PACKAGE__ . '::' . ucfirst($key) . $suffix;
    if ( $key eq 'thermo' ) {
        my @records;
        for my $species ( @{$value} ) {
            my $callback = instance()->closure( $species->{eval} );
            push @{$keep}, $callback;
            my $pointer = instance()->cast( "(opaque,sint32,$float)->$float", 'opaque', $callback );
            push @records, $class->new( %{$species}, 'eval' => $pointer );
        }
        return ( buffer( join( '', map { ${$_} } @records ) || "\0" x 8, $keep ), scalar @records );
    }
    if ( $key eq 'system' ) {
        my %parts;
        for my $part (qw(thermo formula b)) {
            @parts{ $part, $part . '_len' } = marshal( $part, $value->{$part}, $suffix, $keep );
        }
        return $class->new(%parts);
    }
    if ( $key eq 'options' ) {
        return $class->new( %{$value} );
    }
    return ( buffer( pack( $suffix ? 'f*' : 'd*', @{$value} ) || "\0" x 8, $keep ),
        scalar @{$value} );
}

sub argument_types {
    my ( $name, $keys, $suffix ) = @_;
    my $float  = $suffix ? 'float' : 'double';
    my %slices = map { $_ => 1 }
        qw(thermo work reactants products formula valence fuel oxidizer nu conc molar_mass);
    return map {
        ( $_ eq 'system' || $_ eq 'options' )
            ? 'record(' . __PACKAGE__ . '::' . ucfirst($_) . $suffix . ')'
            : $slices{$_}
            || ( ( $_ eq 'a' || $_ eq 'b' ) && $name ne 'arrhenius_rate' )
            || ( $_ eq 'n' && $name ne 'solve_dense' ) ? ( 'opaque', 'size_t' )
            : $name eq 'equilibrium_work_len' || $_ eq 'n' ? 'size_t'
            : $_ eq 'supersonic'                           ? 'sint32'
            : $float
    } @{$keys};
}

sub make_function {
    my ( $name, $keys, $result, $suffix ) = @_;
    my @types  = argument_types( $name, $keys, $suffix );
    my $scalar = $name eq 'equilibrium_work_len' ? 'size_t' : $suffix ? 'float' : 'double';
    my $class  = __PACKAGE__ . '::' . $result . $suffix;
    push @types, $result eq 'scalar' ? "$scalar*" : "record($class)*" if $result ne 'void';
    push @types, 'record(' . __PACKAGE__ . '::Detail)*';
    my $call      = instance()->function( 'rm_combustion_' . $name . $suffix, \@types, 'sint32' );
    my $kind_name = instance()->function( 'rm_combustion_error_kind_name', ['sint32'], 'string' );
    return sub {
        croak 'Wrong argument count' if @_ != @{$keys};
        my ( @args, @keep, @copy );
        for my $i ( 0 .. $#{$keys} ) {
            my $key = $keys->[$i];
            if ( ref $_[$i] ) {
                push @args, marshal( $key, $_[$i], $suffix, \@keep );
                push @copy, [ $_[$i], $keep[-1] ]
                    if "$result:$key" =~ /^(?:void:[ab]|(?:Equilibrium|Rocket):(?:n|work))$/xms;
            }
            else { push @args, $_[$i]; }
        }
        my $out = $result eq 'scalar' ? 0 : $result eq 'void' ? undef : $class->new;
        push @args, $result eq 'scalar' ? \$out : $out if $result ne 'void';
        my $detail = Math::RiceMath::Combustion::FFI::Detail->new;
        my $status = $call->call( @args, $detail );
        @{ $_->[0] } = unpack( $suffix ? 'f*' : 'd*', ${ $_->[1] } )
            for grep { @{ $_->[0] } } @copy;
        Math::RiceMath::Combustion::Error->throw( $detail, $kind_name->call($status) ) if $status;
        return      if $result eq 'void';
        return $out if $result eq 'scalar';
        return result_fields( $result, $out );
    };
}

sub result_fields {
    my ( $result, $out ) = @_;
    my %fields = (
        Equilibrium => 't n_total iterations',
        Rocket => 't_chamber t_throat pt_pc t_exit velocity_exit area_ratio cstar cf isp_vacuum',
        Shock  => 'mach p_ratio rho_ratio t_ratio p0_ratio',
        Detonation => 'mach p_ratio rho_ratio t_ratio',
    );
    return { map { $_ => $out->$_ } split /\s+/xms, $fields{$result} };
}

use FFI::Platypus::Record ();

sub setup_records {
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
            my $package = __PACKAGE__ . "::$name$suffix";
            my $code    = "package $package; FFI::Platypus::Record::record_layout_1($source); 1;";
            ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Fixed record names and field types only.
            my $ok = eval $code;
            croak $@ if !$ok;
        }
    }
    return;
}

1;
__END__
=head1 NAME

Math::RiceMath::Combustion::FFI - Internal loader, C records and call marshaling
