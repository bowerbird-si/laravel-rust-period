# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
league/period and writes the results to `fixtures/`. The Rust tests compare the package's
output with those fixtures.

```text
conformance/
├── cases/       inputs, one case per call or scenario, each with a stable id
├── php/         the Composer project that pins league/period 5.4.0
├── fixtures/    PHP's output, generated and committed, with provenance
└── generate.sh  the regeneration command named in parity.toml
```

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Never edit a fixture by hand. The php-parity skill describes cases, diffs and differences from PHP.

## Differential run

After Composer installs the pinned project, run `php conformance/php/compare.php`
into a temporary JSON Lines file. Set `PERIOD_CORPUS` to its absolute path and run
`cargo test --test calendar` or the Go twin’s `go test . -run TestCalendar`.
The first 64 of 21,000 records extend the committed regression cases with signed durations.
The stream varies zone, date, fractional seconds, bounds, duration and relative placement and mixed positive and negative calendar terms.
The tests compare each output by position in the array built in `php/oracle.php`.
