package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use autodie;
use English qw(-no_match_vars);
require Test2::V0;
Test2::V0->import();
use FindBin qw($Bin);
use File::Spec;
use File::Temp qw(tempdir);

# Given a function section of docs/perl.md, when its example runs, then the output equals the text block after it.
my $path = File::Spec->catfile( $Bin, '..', '..', 'docs', 'perl.md' );
open my $handle, '<', $path or croak "Cannot read $path: $ERRNO";
local $INPUT_RECORD_SEPARATOR = undef;
my $document = <$handle>;
close $handle or croak "Cannot close $path: $ERRNO";

my @examples = $document =~ / ^```perl\n (.*?) ^```\n\nOutput:\n\n (?:<!--[^\n]*-->\n\n)? ^```text\n (.*?) ^```\n /xmsg;
ok( scalar @examples >= 2 * 40, 'the page holds an example for each function' );

my $can_run = eval { require FFI::Platypus; 1 };
my $lib     = File::Spec->catdir( $Bin, '..', 'lib' );
my $dir     = tempdir( CLEANUP => 1 );
my $count   = 0;
while ( my ( $code, $want ) = splice @examples, 0, 2 ) {
    $count++;
    like( $code, qr/^use\ Math::RiceMath::Combustion/xms, "example $count imports the module" )
        if $code =~ /^use\ Math/xms;
    next if !$can_run || $code !~ /^use\ Math/xms;
    my $file = File::Spec->catfile( $dir, "example$count.pl" );
    open my $out, '>', $file or croak "Cannot write $file: $ERRNO";
    print {$out} $code or croak "Cannot write $file: $ERRNO";
    close $out or croak "Cannot close $file: $ERRNO";
    my $got = qx{"$^X" "-I$lib" "$file" 2>&1};
    is( $got, $want, "example $count prints the text of the page" );
}
done_testing();
