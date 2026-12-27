<?php

// DO NOT EDIT: made by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Combustion;

/** The kind of an error of the library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case OutOfRange = 2;
    case NoSolution = 3;
    case NoConvergence = 4;
    case Singular = 5;
    case NullPointer = 6;
    case Panic = 7;
    case UnknownError = 8;
    case BadStdDev = 9;
    case BadCorrelation = 10;
    case Unavailable = 11;
    case LibraryNotFound = -1;

    /** Return the kind of a status code of the C library. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 0xFF) ?? self::UnknownError;
    }
}
