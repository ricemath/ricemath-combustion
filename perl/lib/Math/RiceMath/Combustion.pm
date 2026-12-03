package Math::RiceMath::Combustion;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Combustion - Ideal-gas combustion thermochemistry through the C library

=head1 SYNOPSIS

    use Math::RiceMath::Combustion ();

=head1 DESCRIPTION

This distribution provides the foundation for Perl bindings to the
ricemath-combustion C library using FFI::Platypus 2.x. It currently exports no
functions. The caller supplies thermodynamic coefficients; no species data is
included.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
