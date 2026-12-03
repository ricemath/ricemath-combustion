package Math::RiceMath::Combustion::Error;
use 5.020;
use strict;
use warnings;
use Symbol qw(qualify_to_ref);
use overload q{""} => sub { return $_[0]->{message}; }, fallback => 1;
our @KINDS
    = qw(Ok InvalidInput OutOfRange NoSolution NoConvergence Singular NullPointer Panic UnknownError);
for my $name (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    *{ qualify_to_ref( $name, __PACKAGE__ ) } = sub { return $_[0]->{$name}; };
}

sub throw {
    my ( $class, $detail, $name ) = @_;
    my $status = $detail->code;
    my $kind   = $status & 255;
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $name,
        field     => $detail->field,
        reason    => $detail->reason,
        position  => int( $status / 256 ) - 1
    );
    my $flag = 1;
    for my $key (qw(expected found index expected_value found_value)) {
        $fields{$key} = $detail->$key if $detail->set & $flag;
        $flag *= 2;
    }
    $fields{message} = "$name: $fields{field}: $fields{reason}";
    die bless \%fields, __PACKAGE__ . '::' . ( $KINDS[$kind] // 'UnknownError' );
}

package Math::RiceMath::Combustion::Error::Ok;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::InvalidInput;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::OutOfRange;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::NoSolution;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::NoConvergence;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::Singular;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::NullPointer;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::Panic;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::UnknownError;
use parent -norequire, 'Math::RiceMath::Combustion::Error';

package Math::RiceMath::Combustion::Error::LibraryNotFound;
use parent -norequire, 'Math::RiceMath::Combustion::Error';
1;
