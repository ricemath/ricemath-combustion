<?php

declare(strict_types=1);

namespace RiceMath\Combustion;

/** The one exception of the package. It holds the fields of the error detail of the C library. */
final class CombustionException extends \RuntimeException
{
    private const SET_EXPECTED = 1;
    private const SET_FOUND = 2;
    private const SET_INDEX = 4;
    private const SET_EXPECTED_VALUE = 8;
    private const SET_FOUND_VALUE = 16;

    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $argument = 0,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $text = $kind->name;
        if ($field !== '') {
            $text .= ': ' . $field;
        }
        if ($reason !== '') {
            $text .= ': ' . $reason;
        }
        parent::__construct($text, $kind->value);
    }

    /** Make the exception from a status code and the error detail of the C library. */
    public static function fromDetail(int $status, \FFI\CData $detail): self
    {
        $set = (int) $detail->set;
        return new self(
            ErrorKind::fromCode($status),
            $status >> 8,
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            ($set & self::SET_EXPECTED) !== 0 ? (int) $detail->expected : null,
            ($set & self::SET_FOUND) !== 0 ? (int) $detail->found : null,
            ($set & self::SET_INDEX) !== 0 ? (int) $detail->index : null,
            ($set & self::SET_EXPECTED_VALUE) !== 0 ? (float) $detail->expected_value : null,
            ($set & self::SET_FOUND_VALUE) !== 0 ? (float) $detail->found_value : null,
        );
    }

    /** Make the exception for a C library file that was not found. */
    public static function libraryNotFound(string $reason): self
    {
        return new self(ErrorKind::LibraryNotFound, 0, '', $reason);
    }
}
