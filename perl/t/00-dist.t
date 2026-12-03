package main;

use 5.020;
use strict;
use warnings;
use autodie;

use English    qw( -no_match_vars );
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import();

sub read_file {
    my ($path) = @_;
    open my $handle, '<', $path;
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle;
    return $text;
}

my $dist = File::Spec->catdir( $Bin,  File::Spec->updir() );
my $root = File::Spec->catdir( $dist, File::Spec->updir() );
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
            return;
        },
    },
    $dist
);

my @manifest = split /\n/xms, read_file( File::Spec->catfile( $dist, 'MANIFEST' ) );
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

my $cargo = read_file( File::Spec->catfile( $root, 'Cargo.toml' ) );
my ($version) = $cargo =~ /^version \s* = \s* " ([^"]+) "/xms;
ok( defined $version, 'Cargo.toml declares a version' );
use Math::RiceMath::Combustion ();
pass('Math::RiceMath::Combustion loads');
is( $Math::RiceMath::Combustion::VERSION,    $version, 'Perl and Cargo versions agree' );
is( \@Math::RiceMath::Combustion::EXPORT_OK, [], 'Initial distribution exports no functions' );

done_testing();

1;
