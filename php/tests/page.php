<?php

declare(strict_types=1);

// The page php/README.md: no "in preparation" line, and its example prints what the page says.

require __DIR__ . '/common.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, 'package: in preparation'), 'the page has the line "package: in preparation"');
check(!str_contains($page, 'composer require ricemath/'), 'the page has a composer require command');
foreach (['Maven Central', 'Packagist', 'NuGet', 'Swift package index'] as $index) {
    check(!str_contains($page, $index), "the page names the index $index");
}
check(str_contains($page, '## Release notes'), 'the page has no Release notes header');

$start = strpos($page, '## Quick start');
check($start !== false, 'the page has no Quick start section');
$rest = substr($page, (int) $start);
check(preg_match('/```php\n(.*?)\n```/s', $rest, $code) === 1, 'no php example on the page');
check(preg_match('/It prints:\n\n```text\n(.*?)\n```/s', $rest, $want) === 1, 'no output of the example on the page');

$dir = REPO . '/target/php/example';
if (!is_dir($dir . '/vendor')) {
    mkdir($dir . '/vendor', 0o777, true);
}
// Composer makes vendor/autoload.php for a user; here a small file does the same.
file_put_contents($dir . '/vendor/autoload.php', "<?php\nrequire " . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ";\n");
file_put_contents($dir . '/example.php', $code[1] . "\n");
$cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=stderr', $dir . '/example.php'];
$proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
$out = (string) stream_get_contents($pipes[1]);
$err = (string) stream_get_contents($pipes[2]);
$exit = proc_close($proc);
check($exit === 0 && $err === '', "the example failed: $err");
check(trim($out) === trim($want[1]), "the output of the example differs from the page:\n$out");
finish('page');
