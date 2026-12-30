# Migrating from PHP

Dates use Jiff’s `Timestamp` with a bundled IANA zone. Supply the location explicitly for local dates.
Instants are compared at microsecond precision. JSON uses UTC with six fractional digits.
A local day in Brussels on 31 March 2024 lasts 23 hours. Adding a month to 31 January
2024 produces 2 March. The ISO week containing 1 January can belong to the previous year.

| PHP | Rust |
| --- | --- |
| Period::fromDate | Period::from_date |
| Period::fromIso8601 | Period::from_iso8601 |
| DatePoint::day and related units | DatePointExt::unit |
| Period::snapToDay and related units | snap_to |
| Period::durationGreaterThan and related comparisons | Compare the result of duration_compare with Ordering::Greater |
| Period::dateInterval | date_interval |
| Period::rangeForward | range_forward |
| Period::splitBackwards | split_backwards |
| Sequence::unions | unions |
| GanttChart::stroke | ChartConfig::stroke |

Use the inner vector for push, clear, iteration, sort and indexing. Use iterators for map, filter, any and fold. The get, set, remove and insert methods accept negative indexes.
The union combines overlaps. A merge returns one enclosing interval even if it spans a gap.
When both dates tie, merge and intersection keep the first argument’s flags.
In March, June, September and December, version 5.4.0 returns the next quarter, and in June
and December the next semester. This package returns the one that contains the date, as
upstream’s main branch does since [#146](https://github.com/thephpleague/period/pull/146).

Snapping to ISO years moves the end to the next boundary unless it already lies on one.
Version 5.4.0 can leave the end inside the year, or add a year to an aligned end.

A local time in a repeated hour means its first pass, unless you give an instant in the
second one. A missing local time moves forward past the gap. PHP can pick the second pass,
keep a shifted midnight for the end of a month, or step a range of hours by local time.
Compare those results around clock changes when you migrate.

## Limits and differences

Use native date layouts and explicit time zones. The date parser accepts dates and timestamps.
Relative durations accept signed numeric units, such as `1 month -2 days`. PHP’s free-form
date expressions and recurrence-only DatePeriod inputs are outside this API. Both endpoints
must fit UTC years 1 through 9999. Calendar operations use Jiff’s bundled time zone rules.
Historical results can vary between time zone database releases.

Ranges stop with an error on a step that fails to advance. Sequence operations use native
collection conventions. Charts write plain text without terminal colour codes. Chart width,
padding and label size are bounded.
Use Jiff layouts such as `%Y-%m-%d`.
Duration clock fields use a signed 64-bit microsecond count.
A notation can contain up to 4096 bytes and a layout up to 256. ISO durations allow 256 bytes. Parse RFC 3339 with the special layout `%+`.
Relative durations allow 64 terms. Subtraction stops after one million units of work,
counting each input period and each intermediate period visited. Chart width is 1 to 4096
columns and datasets can contain up to 10,000 rows. Use a smaller window if a limit is reached.
