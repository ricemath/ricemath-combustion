package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use Test2::V0;
use FindBin    qw($Bin);
use File::Find ();
use File::Spec;
use File::Temp   qw(tempfile);
use Pod::Checker ();

my $root = File::Spec->catdir( $Bin,  File::Spec->updir );
my $lib  = File::Spec->catdir( $root, 'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Combustion.pm) );

sub slurp {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot read $path: $ERRNO";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $ERRNO";
    return $text;
}

# Given every .pm file under lib/, when Pod::Checker runs, then it finds 0 errors and 0 warnings.
my @files;
File::Find::find(
    { wanted => sub { push @files, $File::Find::name if /[.]pm\z/xms }, no_chdir => 1 }, $lib );
ok( scalar @files >= 3, 'the module files are found' );
for my $file ( sort @files ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "Cannot open null: $ERRNO";
    $checker->parse_from_file( $file, $null );
    close $null or croak "Cannot close null: $ERRNO";
    is( [ $checker->num_errors, $checker->num_warnings ], [ 0, 0 ], "POD is clean in $file" );
}

# Given the main module, when its POD is read, then the 13 sections are in order.
my $text     = slurp($main);
my @expected = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @found = $text =~ /^=head1[ ]+(.+?)\s*$/xmsg;
is( \@found, \@expected, 'the 13 sections are in order' );
like( $text, qr{https://justanyone[.]com}xms, 'the author site is named' );

# Given the export list, when the POD is read, then every function has a non-empty =head2 entry.
my %body;
while ( $text =~ /^=head2[ ]+(\S+)\s*\n(.*?)(?=^=head[12]|^=cut)/xmsg ) {
    $body{$1} = $2;
}
my $loaded = eval { require Math::RiceMath::Combustion; 1 };
my @exports
    = $loaded
    ? @Math::RiceMath::Combustion::EXPORT_OK
    : map { ( $_, $_ . '_f32' ) } $text =~ /^[ ]{4}'(\w+)[ ]/xmsg;
ok( scalar @exports >= 80, 'the export list is found' );
for my $name (@exports) {
    next if $name =~ /_f32\z/xms;    # the twin is documented in its base entry
    ok( defined $body{$name} && $body{$name} =~ /\S/xms, "POD documents $name" );
}

# Given the SYNOPSIS, when it runs, then it exits 0, prints output and is not only $VERSION.
my ($synopsis) = $text =~ /^=head1[ ]+SYNOPSIS\s*\n(.*?)^=head1/xms;
ok( defined $synopsis, 'the SYNOPSIS exists' );
my $code = join "\n", map {s/^[ ]{4}//xmsr} grep { /^(?:[ ]{4}|\t)/xms || !/\S/xms } split /\n/xms,
    $synopsis;
unlike( $code, qr/print[^;]*\$VERSION|\$VERSION\s*;/xms, 'the SYNOPSIS does not print $VERSION' );
SKIP: {
    my $have = $loaded && eval { Math::RiceMath::Combustion::solve_dense( 1, [1], [1] ); 1 };
    skip 'no native library', 2 if !$have;
    my ( $fh, $script ) = tempfile( 'synopsis-XXXXXX', SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $code or croak "Cannot write: $ERRNO";
    close $fh         or croak "Cannot close: $ERRNO";
    open my $run, q{-|}, $EXECUTABLE_NAME, "-I$lib", $script or croak "Cannot run: $ERRNO";
    my $output = do { local $INPUT_RECORD_SEPARATOR = undef; <$run> };
    close $run;
    is( $CHILD_ERROR, 0, 'the SYNOPSIS exits 0' );
    like( $output // q{}, qr/\S/xms, 'the SYNOPSIS prints output' );
}

# Given the dist, when Changes is read, then it names the current version.
my $changes = slurp( File::Spec->catfile( $root, 'Changes' ) );
my ($version) = $text =~ /^our[ ]+[\$]VERSION[ ]*=[ ]*'v?([^']+)'/xms;
like( $changes, qr/\Qv$version\E|\Q$version\E/xms, 'Changes mentions the version' );

done_testing();

1;
