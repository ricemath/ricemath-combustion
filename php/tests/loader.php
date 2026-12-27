<?php

declare(strict_types=1);

// The loader order: RICEMATH_COMBUSTION_LIB, then php/lib/, then the system search.

require __DIR__ . '/common.php';

use RiceMath\Combustion\ErrorKind;
use RiceMath\Combustion\Library;

$lib = getenv('RICEMATH_COMBUSTION_LIB');
if ($lib === false || !is_file($lib)) {
    fwrite(STDERR, "loader: RICEMATH_COMBUSTION_LIB must name the built library\n");
    exit(1);
}
$candidates = Library::candidates();
check($candidates[0] === $lib, 'the variable comes first');
check(str_ends_with($candidates[1], 'lib' . DIRECTORY_SEPARATOR . Library::fileName()), 'php/lib/ comes second');
check($candidates[2] === Library::fileName(), 'the system search comes last');

/** Run a small program in a new PHP process; return its output and exit code. */
function child(string $code, array $env): array
{
    $file = REPO . '/target/php/loader-child.php';
    if (!is_dir(dirname($file))) {
        mkdir(dirname($file), 0o777, true);
    }
    file_put_contents($file, "<?php\ndeclare(strict_types=1);\nrequire " . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ";\n$code\n");
    $clean = ['PATH' => (string) getenv('PATH'), 'HOME' => (string) getenv('HOME')];
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $file];
    $proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env + $clean);
    $out = (string) stream_get_contents($pipes[1]) . (string) stream_get_contents($pipes[2]);
    $code = proc_close($proc);
    return [$out, $code];
}

$use = 'use RiceMath\Combustion\Combustion; use RiceMath\Combustion\CombustionException;';
$call = 'echo Combustion::areaRatioFromMach(1.4, 2.0), "\n";';

[$out, $code] = child("$use $call", ['RICEMATH_COMBUSTION_LIB' => $lib]);
check($code === 0 && str_contains($out, '1.6875'), "the variable loads the library: $out");

// A bad variable and no other library: the exception names what was tried.
$bad = '/nonexistent/libricemath_combustion_capi.so';
[$out, $code] = child("$use try { $call } catch (CombustionException \$e) { echo \$e->kind->name, ' ', \$e->getMessage(); }", ['RICEMATH_COMBUSTION_LIB' => $bad]);
check(str_contains($out, 'LibraryNotFound'), "kind LibraryNotFound: $out");
check(str_contains($out, $bad), 'the message names the variable path');
check(str_contains($out, 'lib' . DIRECTORY_SEPARATOR . Library::fileName()), 'the message names php/lib/');
check(strpos($out, $bad) < strpos($out, Library::fileName(), strlen($bad) + 1), 'the order of the message is the order of the search');

// php/lib/ is the second place: a bad variable falls through to it.
$placed = dirname(__DIR__) . '/lib/' . Library::fileName();
copy($lib, $placed);
try {
    [$out, $code] = child("$use $call", ['RICEMATH_COMBUSTION_LIB' => $bad]);
    check($code === 0 && str_contains($out, '1.6875'), "php/lib/ is used when the variable fails: $out");
    [$out, $code] = child("$use $call", []);
    check($code === 0 && str_contains($out, '1.6875'), "php/lib/ is used without the variable: $out");
} finally {
    unlink($placed);
}

// The kind exists in the enum.
check(ErrorKind::LibraryNotFound->value === -1, 'LibraryNotFound has value -1');
finish('loader');
