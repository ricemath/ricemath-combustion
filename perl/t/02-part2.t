package main;
use 5.020;
use strict;
use warnings;
use autodie;
use English qw(-no_match_vars);
use Test2::V0;
use Math::RiceMath::Combustion ();
use FFI::Platypus;
use File::Temp     qw(tempdir);
use JSON::PP       qw(decode_json);
use File::Basename qw(dirname);

# Exact hex results below are read from one run of the Rust core, not oracle tolerances.
# Compile a test-only species callback so libm and f32 operation order match Rust.
my $dir = tempdir( CLEANUP => 1 );
open my $source, '>', "$dir/species.rs";
print {$source} <DATA>;
close $source;
open my $build, '-|', 'nice', '-n', '10', 'cargo', 'build', '--offline', '--locked', '-j', '2',
    '--message-format=json';
my @build_rows = <$build>;
close $build;
my %libs;

for my $line (@build_rows) {
    my $item = decode_json($line);
    next if $item->{reason} ne 'compiler-artifact';
    for my $path ( @{ $item->{filenames} } ) {
        $libs{ $item->{target}{name} } = $path if $path =~ /\.rlib$/xms;
    }
}
my $library = $libs{ricemath_combustion};
is( system(
        'nice',                              '-n',
        '10',                                'rustc',
        "$dir/species.rs",                   '--edition=2021',
        '--crate-type=cdylib',               "--extern=ricemath_combustion=$library",
        '-Ldependency=' . dirname($library), '-Ldependency=' . dirname( $libs{libm} ),
        '-o',                                "$dir/species.so"
    ),
    0,
    'Rust callbacks built'
);
my $oracle = FFI::Platypus->new( api => 2, lib => ["$dir/species.so"] );
my %evals  = map {
    $_ => $oracle->function(
        $_ eq 'f32' ? 'eval32' : 'eval64',
        [ 'sint32', ( ( $_ eq 'f32' ? 'float' : 'double' ) x 18 ) ],
        $_ eq 'f32' ? 'float' : 'double'
    )
} qw(f32 f64);
sub take { my ( $values, $n ) = @_; return splice @{$values}, 0, $n; }
sub listed { my ($values) = @_; return [ take( $values, shift @{$values} ) ]; }

sub decode {
    my ( $keys, $values, $precision, $name ) = @_;
    my @args;
    for my $key ( @{$keys} ) {
        my $value;
        if ( $key eq 'thermo' || $key eq 'system' ) {
            my @thermo;
            for ( 1 .. shift @{$values} ) {
                my @s = take( $values, 17 );
                push @thermo, {
                    t_low  => $s[0],
                    t_high => $s[2],
                    'eval' => sub {
                        return $evals{$precision}->call( $_[1], $_[2], @s );
                    }
                };
            }
            $value
                = $key eq 'thermo'
                ? \@thermo
                : {
                thermo  => \@thermo,
                formula => listed($values),
                b       => listed($values)
                };
        }
        elsif ( $key eq 'options' ) {
            $value = { tol => shift @{$values}, max_iter => shift @{$values} };
        }
        elsif ( $key =~ /^(?:a|b|n|work|reactants|products)$/xms
            && !( $key eq 'n' && $name eq 'solve_dense' ) )
        {
            my $final
                = $key eq 'b'
                || $key eq 'work'
                || ( $key eq 'products' && $name =~ /^flame_temperature_(?:hp|uv)$/xms );
            $value = $final ? [ take( $values, scalar @{$values} ) ] : listed($values);
        }
        else { $value = shift @{$values}; }
        push @args, $value;
    }
    return @args;
}
open my $rows, '<', $ENV{RICEMATH_COMBUSTION_RESULTS} // 'target/perl/fixture_results.tsv';
my @rows = <$rows>;
close $rows;
my %table = map { $_->[0] => $_ } @Math::RiceMath::Combustion::FUNCTIONS;
my ( %seen, %errors );

sub replay {
    my ($line) = @_;
    chomp $line;
    my ( $tag, $precision, $name, $label, $input, $expected, $kind, $field ) = split /\t/xms, $line;
    return if $tag ne 'R' || !exists $table{$name};
    my $full = $name . ( $precision eq 'f32' ? '_f32' : '' );
    return if !$kind && ( $seen{$full}{$input} || scalar keys %{ $seen{$full} // {} } >= 2 );
    return if $kind  && $errors{$full}++;
    my @values = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $input;
    my @args   = decode( $table{$name}[1], \@values, $precision, $name );
    my $call   = Math::RiceMath::Combustion->can($full);
    my $value;
    my $ok = eval { $value = $call->(@args); 1; };

    if ($kind) {
        my $error = $EVAL_ERROR;
        isa_ok( $error,
            'Math::RiceMath::Combustion::Error::'
                . $Math::RiceMath::Combustion::Error::KINDS[$kind] );
        is( $error->kind,     $kind,                           "$full kind" );
        is( $error->field,    $field eq '-' ? '' : $field,     "$full field" );
        is( $error->position, int( $error->status / 256 ) - 1, "$full position" );
        ok( length "$error", "$full message" );
        return;
    }
    ok( $ok, "$full $label succeeds" ) or diag $EVAL_ERROR;
    my @out
        = ref $value
        ? map { $value->{$_} }
        ( $name eq 'cj_detonation' ? qw(mach p_ratio rho_ratio t_ratio) : qw(t n_total iterations) )
        : ($value);
    @out = ( @{ $args[1] }, @{ $args[2] } ) if $name eq 'solve_dense';
    push @out, @{ $args[4] }, @{ $args[5] } if $name =~ /^equilibrium_(?:tp|hp|sp)$/xms;
    @out = map { unpack 'f', pack 'f', $_ } @out
        if $precision eq 'f32' && $name ne 'equilibrium_work_len';
    is( join( ',', map { unpack 'H*', pack 'd>', $_ } @out ), $expected, "$full Rust bits" );
    $seen{$full}{$input} = 1;
    return;
}
replay($_) for @rows;
for my $full (@Math::RiceMath::Combustion::EXPORT_OK) {
    is( scalar keys %{ $seen{$full} // {} }, 2, "$full two distinct inputs" );
}
open my $pod, '<', 'perl/lib/Math/RiceMath/Combustion.pm';
my $text = do { local $INPUT_RECORD_SEPARATOR = undef; <$pod> };
close $pod;
like( $text, qr/^=item\s+[^\n]*\b\Q$_\E\b/xms, "$_ POD" ) for @Math::RiceMath::Combustion::EXPORT_OK;
my $error = dies { Math::RiceMath::Combustion::solve_dense( 2, [1], [ 1, 2 ] ); };
is( [ $error->status, $error->field, $error->expected, $error->found, $error->index ],
    [ 769,            'a',           4,                1,             undef ],
    'C shape detail and unset number'
);
{
    local $ENV{RICEMATH_COMBUSTION_LIB} = '/missing/combustion.so';
    my $child
        = q{eval { Math::RiceMath::Combustion::cj_detonation(1.4,2) }; print ref($@), ":", "$@";};
    open my $check, '-|', $EXECUTABLE_NAME, '-I', 'perl/lib', '-MMath::RiceMath::Combustion', '-e',
        $child;
    my $message = <$check>;
    close $check;
    like(
        $message,
        qr/LibraryNotFound:.*RICEMATH_COMBUSTION_LIB.*target.*release/xms,
        'Missing library names both places'
    );
}
done_testing();
1;
__DATA__
use ricemath_combustion::{Nasa7, Thermo};
macro_rules! export { ($name:ident, $t:ty) => {
#[no_mangle]
pub extern "C" fn $name(k:i32,t:$t,lo:$t,mid:$t,hi:$t,
a:$t,b:$t,c:$t,d:$t,e:$t,f:$t,g:$t,h:$t,i:$t,j:$t,l:$t,m:$t,n:$t,o:$t)->$t {
let s=Nasa7::new(lo,mid,hi,[a,b,c,d,e,f,g],[h,i,j,l,m,n,o]).unwrap();
match k {0=>s.cp_r(t),1=>s.h_rt(t),2=>s.s_r(t),_=>s.g_rt(t)}.unwrap()
}}; }
export!(eval64,f64); export!(eval32,f32);
