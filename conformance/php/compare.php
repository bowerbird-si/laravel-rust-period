<?php

declare(strict_types=1);

require __DIR__.'/vendor/autoload.php';
require __DIR__.'/oracle.php';

// Print one [input, expected] record per line for the PERIOD_CORPUS test.
mt_srand(27182);
$zones = ['UTC', 'America/New_York', 'Asia/Kathmandu', 'Europe/Brussels',
    'Australia/Lord_Howe', 'Pacific/Chatham', 'Asia/Kolkata'];
$durations = ['P1M', 'P1Y', 'PT1H', 'P1D', 'P2M3DT4H', 'PT0.123456S', 'P7D', 'PT24H', 'P3M'];
for ($n = 0; $n < 21000; ++$n) {
    $epoch = [
        mt_rand(-1000000000, 2000000000),
        strtotime('2024-01-31 12:00 UTC'),
        strtotime('2020-12-31 UTC'),
        strtotime('2024-02-29 UTC'),
        strtotime('2024-03-31 00:30 UTC'),
        strtotime('2024-11-03 05:30 UTC'),
    ][$n % 6];
    $length = mt_rand(1, 604800);
    $offset = [0, $length, -$length, mt_rand(-604800, 604800), intdiv($length, 2)][$n % 5];
    $input = [
        $zones[$n % 7], $epoch, mt_rand(0, 999999), $length, $offset,
        $n % 3 ? $length : mt_rand(1, 604800), $n % 4, ($n >> 2) % 4, $durations[$n % 9],
    ];
    [$input, $expected] = evaluate($input);
    $term = ['-2 days', '1 month -2 days', '-3 months +4 days', '2 years -1 month -1 day', '-9 days'][$n % 5];
    $input[] = $term;
    $start = (new DateTimeImmutable('@'.$epoch))->setTimezone(new DateTimeZone($input[0]))
        ->modify("+{$input[2]} microseconds");
    $shift = League\Period\Duration::fromDateString($term);
    $expected[] = $start->add($shift->dateInterval)->setTimezone(new DateTimeZone('UTC'))
        ->format('Y-m-d\TH:i:s.u\Z');
    echo json_encode([$input, $expected], JSON_THROW_ON_ERROR), "\n";
}
