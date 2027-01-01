<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper or a line in not-in-this-package.tsv.

require __DIR__ . '/common.php';

$names = [];
foreach (['ricemath_combustion.h', 'ricemath_combustion_uncertain.h'] as $header) {
    $text = file_get_contents(REPO . '/capi/include/' . $header);
    if ($text === false) {
        failure("cannot read $header");
        continue;
    }
    preg_match_all('/\b(rm_combustion_\w+)\(/', $text, $m);
    $names = array_merge($names, $m[1]);
}
$names = array_values(array_unique($names));
check(count($names) > 0, 'no function name found in the C headers');

$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/Combustion.php');
$excused = [];
foreach (rows(dirname(__DIR__) . '/not-in-this-package.tsv', 'function') as $f) {
    check(count($f) === 2 && trim($f[1]) !== '', "bad line in not-in-this-package.tsv: " . implode('|', $f));
    $excused[$f[0]] = $f[1];
}

$wrapped = 0;
foreach ($names as $name) {
    $has = str_contains($wrapper, "->$name(");
    if ($has) {
        $wrapped++;
    }
    check($has || isset($excused[$name]), "function without a PHP call and without a line in not-in-this-package.tsv: $name");
}
foreach (array_keys($excused) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names a function that is not in the headers: $name");
}
// The generated table of the page must list every function.
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
foreach ($names as $name) {
    // The number forms of this language come with their own task.
    if (isset($excused[$name]) && preg_match('/_(ratio|i64)$/', $name)) {
        continue;
    }
    $method = lcfirst(str_replace('_', '', ucwords(substr($name, strlen('rm_combustion_')), '_')));
    check(str_contains($page, "`$method`"), "the page does not name the method $method of $name");
}
echo "functions in the headers: " . count($names) . ", wrapped: $wrapped, excused: " . count($excused) . "\n";
finish('coverage');
